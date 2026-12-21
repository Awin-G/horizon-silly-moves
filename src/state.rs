//! Per-player state for the render hook and configuration persistence.
//!
//! `living_model_posed` only receives the render state (`walk_animation_pos`,
//! `walk_animation_speed`, `pose`, `age`, `is_in_water`, ...). It does not say
//! whether a model is on the ground, sprinting, hurt, riding, climbing, using
//! an item or how much health it has. This module keeps one snapshot per
//! player, refreshed every frame:
//!
//! - `render_frame_pre` (`frame`) runs at the start of every frame: it starts
//!   the frame's arm observation table empty, reads the **local** player from
//!   the host (`on_ground`, `sprinting`, `velocity`, `health`/`max_health`,
//!   `using_item` with its hand and use ticks, hurt timer, passenger and
//!   climbing state) and, while playing, reads `sillymoves.txt` on the first
//!   frame in a world.
//! - `get_arm_pose` (`observe_arm`) runs during the frame's humanoid arm
//!   extraction, once per non-empty hand: it records the use hand, elapsed
//!   use ticks, use animation and swing state per entity. The hook never
//!   changes the arm pose; it only feeds this table. Because it is only asked
//!   for a non-empty hand, an entity with empty hands has no entry, which is
//!   how a stopped use or swing is told from a running one.
//! - `render_player_pre` (`player_pre`) runs once per visible player with the
//!   host (and that player's `MobRender`): it refreshes the **hurt** and
//!   passenger flags, and for other players reads what a client can legally
//!   know: `velocity` (so jump/fall/sprint are inferred), `passenger`, the
//!   hurt timer and, from the frame's arm observation, item use and swing
//!   state. Other players' health and climbing flag are still not readable on
//!   a client (`living_health` resolves only the local player and tracked
//!   mobs hold no usable health; `PlayerMotion` is the local body), so those
//!   states stay local-only. See `README.md` for the details.
//!
//! `render_frame_pre` runs before the frame's `get_arm_pose` calls, which in
//! turn run before `render_player_pre` and `living_model_posed`; the item-use
//! observation table is therefore fresh when the other players are refreshed
//! and when `living_model_posed` looks the snapshot up by entity id
//! (`minecraft:player#main` carries the server id for the local player and
//! the tracked id for others).
//!
//! The configuration file is read on world entry: leaving the world (the
//! local player disappears on the title screen or a disconnect) drops the
//! `config_loaded` flag in `tick`/`frame`, so the next world entry reads the
//! file again.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use mod_api::{ClientHost, ConfigPath, GetArmPoseEvent, Hand, UseAnimation};

use crate::config::Config;

pub const MOD_ID: &str = "sillymoves";
pub const CONFIG_FILE: &str = "sillymoves.txt";
pub const TOGGLE_KEY: &str = "toggle";

#[derive(Clone, Copy, Debug)]
pub struct PlayerState {
    /// False until this player has been seen this world.
    pub valid: bool,
    pub id: u32,
    pub is_local: bool,
    pub on_ground: bool,
    pub sprinting: bool,
    /// 1.0 when full health (also the value for other players, whose health
    /// a client cannot read).
    pub health_frac: f32,
    pub velocity_y: f32,
    pub using_item: bool,
    /// Use animation of the item in use (`None` when not using, or when the
    /// frame's `get_arm_pose` observation is missing: the animation layer then
    /// falls back to its generic item-use pose).
    pub use_animation: UseAnimation,
    /// Elapsed use ticks of the item in use (0 when not using).
    pub use_ticks: i32,
    /// Hand holding the item in use (`None` when not using or unknown).
    pub use_hand: Option<Hand>,
    /// Whether an attack/use swing is running (`LivingEntity.isSwinging`).
    pub swinging: bool,
    /// 0..1 hurt flinch weight (`hurtTime` ticks / 4, clamped).
    pub hurt: f32,
    /// Riding a vehicle (`Entity.isPassenger`).
    pub riding: bool,
    /// On a climbable block (local player only; see module docs).
    pub climbing: bool,
    /// Local player's last frame was airborne (landing squash detection).
    was_airborne: bool,
    /// Other players: latched while falling, so landing can be told from the
    /// vertical velocity alone.
    falling: bool,
    land_ticks: f32,
    /// 0..1 landing squash.
    pub land: f32,
}

impl Default for PlayerState {
    fn default() -> Self {
        Self {
            valid: false,
            id: 0,
            is_local: false,
            on_ground: true,
            sprinting: false,
            health_frac: 1.0,
            velocity_y: 0.0,
            using_item: false,
            use_animation: UseAnimation::None,
            use_ticks: 0,
            use_hand: None,
            swinging: false,
            hurt: 0.0,
            riding: false,
            climbing: false,
            was_airborne: false,
            falling: false,
            land_ticks: 0.0,
            land: 0.0,
        }
    }
}

/// One frame's `get_arm_pose` reading for an entity: what the item use and
/// swing state was when its humanoid model's arms were extracted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ArmObservation {
    /// Hand using an item, `None` when no item is in use.
    pub use_hand: Option<Hand>,
    /// Elapsed item-use ticks at extraction.
    pub ticks_using_item: i32,
    /// Use animation of the item in use (`None` when no item is in use).
    pub use_animation: UseAnimation,
    /// Whether an attack/use swing is running (`LivingEntity.isSwinging`).
    pub is_swinging: bool,
    /// Whether the entity's main arm is its left one.
    pub main_arm_left: bool,
}

/// Effective item-use and swing inputs for a posed player, merged from the
/// player snapshot and this frame's `get_arm_pose` observation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UseInputs {
    pub using_item: bool,
    pub use_animation: UseAnimation,
    pub use_ticks: i32,
    pub use_hand: Option<Hand>,
    pub main_arm_left: bool,
    pub swinging: bool,
}

impl Default for UseInputs {
    fn default() -> Self {
        Self {
            using_item: false,
            use_animation: UseAnimation::None,
            use_ticks: 0,
            use_hand: None,
            main_arm_left: false,
            swinging: false,
        }
    }
}

pub struct ModState {
    players: HashMap<u32, PlayerState>,
    /// This frame's `get_arm_pose` observations by entity id (cleared in
    /// `frame`, filled during the frame's humanoid extraction).
    arm: HashMap<u32, ArmObservation>,
    pub cfg: Config,
    config_loaded: bool,
    /// Ticks elapsed since the last frame (0 while paused), for landing timers.
    dt_ticks: f32,
}

impl ModState {
    fn new() -> Self {
        Self {
            players: HashMap::new(),
            arm: HashMap::new(),
            cfg: Config::default(),
            config_loaded: false,
            dt_ticks: 1.0,
        }
    }
}

static STATE: OnceLock<Mutex<ModState>> = OnceLock::new();

fn with<R>(f: impl FnOnce(&mut ModState) -> R) -> R {
    let state = STATE.get_or_init(|| Mutex::new(ModState::new()));
    let mut guard = state.lock().unwrap_or_else(|poison| poison.into_inner());
    f(&mut guard)
}

/// Drops everything that belongs to a world: player snapshots, this frame's
/// arm observations and the configuration-loaded flag. Called on the title
/// screen / outside a world so the next world entry reads the config again.
fn leave_world(s: &mut ModState) {
    s.players.clear();
    s.arm.clear();
    s.config_loaded = false;
    s.dt_ticks = 1.0;
}

pub fn config() -> Config {
    with(|s| s.cfg)
}

pub fn player(id: u32) -> Option<PlayerState> {
    with(|s| s.players.get(&id).copied())
}

/// Records this frame's `get_arm_pose` reading for an entity. The hook only
/// observes the state (the avatar keeps the arm pose vanilla chose); the
/// table is cleared at the start of the next frame in `frame`.
pub fn observe_arm(event: &GetArmPoseEvent<'_>) {
    let humanoid = event.humanoid;
    let obs = ArmObservation {
        use_hand: humanoid.use_hand,
        ticks_using_item: humanoid.ticks_using_item,
        use_animation: humanoid.use_animation,
        is_swinging: humanoid.is_swinging,
        main_arm_left: humanoid.main_arm_left,
    };
    with(|s| {
        s.arm.insert(event.entity_id, obs);
    });
}

/// This frame's item-use and swing reading for an entity, when its humanoid
/// model was extracted this frame with a non-empty hand.
pub fn arm_observation(id: u32) -> Option<ArmObservation> {
    with(|s| s.arm.get(&id).copied())
}

/// Merges a player snapshot with this frame's arm observation.
///
/// The local player's `using_item`, use hand and use ticks come from the host
/// (`local_item_use`, stored in `frame`); the observation adds the use
/// animation and the swing flag and supplies the use ticks while the
/// observation agrees that an item is in use. A remote player's whole use and
/// swing state comes from the observation: `get_arm_pose` is asked only for
/// non-empty hands, so no observation means the player is using nothing and
/// no stale state is kept. A missing observation never removes the local
/// player's `using_item`; it only leaves the animation on the generic layer.
pub fn use_inputs(st: &PlayerState, is_local: bool, obs: Option<ArmObservation>) -> UseInputs {
    if is_local {
        let using = st.using_item;
        let observed_use = obs.filter(|o| o.use_hand.is_some());
        UseInputs {
            using_item: using,
            use_animation: if using {
                obs.map_or(UseAnimation::None, |o| o.use_animation)
            } else {
                UseAnimation::None
            },
            use_ticks: if using {
                observed_use.map_or(st.use_ticks, |o| o.ticks_using_item)
            } else {
                0
            },
            use_hand: if using {
                st.use_hand.or(observed_use.and_then(|o| o.use_hand))
            } else {
                None
            },
            main_arm_left: obs.is_some_and(|o| o.main_arm_left),
            swinging: obs.is_some_and(|o| o.is_swinging),
        }
    } else if let Some(o) = obs {
        let using = o.use_hand.is_some();
        UseInputs {
            using_item: using,
            use_animation: if using {
                o.use_animation
            } else {
                UseAnimation::None
            },
            use_ticks: if using { o.ticks_using_item } else { 0 },
            use_hand: o.use_hand,
            main_arm_left: o.main_arm_left,
            swinging: o.is_swinging,
        }
    } else {
        UseInputs::default()
    }
}

fn store_use_inputs(st: &mut PlayerState, inputs: UseInputs) {
    st.using_item = inputs.using_item;
    st.use_animation = inputs.use_animation;
    st.use_ticks = inputs.use_ticks;
    st.use_hand = inputs.use_hand;
    st.swinging = inputs.swinging;
}

pub fn load_config(host: &dyn ClientHost) {
    if with(|s| s.config_loaded) {
        return;
    }
    let Ok(path) = ConfigPath::new(CONFIG_FILE) else {
        return;
    };
    let cfg = match host.config_files().read(&path) {
        Ok(bytes) => match String::from_utf8(bytes) {
            Ok(text) => Config::from_json(&text).unwrap_or_else(|err| {
                eprintln!("sillymoves: config/{CONFIG_FILE} ignored: {err}");
                Config::default()
            }),
            Err(_) => {
                eprintln!("sillymoves: config/{CONFIG_FILE} is not UTF-8; using defaults");
                Config::default()
            }
        },
        Err(_) => Config::default(),
    };
    with(|s| {
        s.cfg = cfg;
        s.config_loaded = true;
    });
}

pub fn save_config(host: &dyn ClientHost) {
    let Ok(path) = ConfigPath::new(CONFIG_FILE) else {
        return;
    };
    let text = config().to_json();
    if let Err(err) = host.config_files().write(&path, text.as_bytes()) {
        eprintln!("sillymoves: failed to write config/{CONFIG_FILE}: {err:?}");
    }
}

/// Flips the master switch, saves, and returns the new state.
pub fn toggle_enabled(host: &dyn ClientHost) -> bool {
    let enabled = with(|s| {
        s.cfg.enabled = !s.cfg.enabled;
        s.cfg.enabled
    });
    save_config(host);
    enabled
}

/// Steps the local player's landing-squash timer. A landing is the first
/// grounded frame after an airborne one and starts the 7-tick decay. Every
/// other frame — steady ground or still in the air — only decays it, so a
/// standing player is never held in a landing squash.
fn advance_landing(
    land_ticks: &mut f32,
    dt_ticks: f32,
    on_ground: bool,
    was_airborne: bool,
    valid: bool,
) {
    if on_ground && was_airborne && valid {
        *land_ticks = 7.0;
    } else {
        *land_ticks = (*land_ticks - dt_ticks).max(0.0);
    }
}

/// Runs once per frame before the world is drawn: refreshes the local player
/// snapshot and steps the landing timer.
pub fn frame(host: &mut dyn ClientHost, elapsed: Duration) {
    let Some(player) = host.local_player() else {
        // No world (title screen, disconnect): forget the world's state so the
        // next world entry reads `sillymoves.txt` again.
        with(leave_world);
        return;
    };
    // A new frame's arm observation table; `get_arm_pose` fills it during this
    // frame's humanoid extraction, before any player model is posed.
    with(|s| s.arm.clear());
    if host.playing() {
        load_config(host);
    }
    let entity = player.entity();
    let id = entity.id();
    let on_ground = host.local_is_on_ground();
    let sprinting = entity.is_sprinting(host).unwrap_or(false);
    let velocity = entity.velocity(host).unwrap_or([0.0; 3]);
    let living = host.living(entity);
    let health = living.and_then(|l| l.health(host));
    let max_health = living.and_then(|l| l.max_health(host));
    let health_frac = match (health, max_health) {
        (Some(h), Some(m)) if m > 0.0 => (h / m).clamp(0.0, 1.0),
        _ => 1.0,
    };
    let (using_item, use_ticks, use_hand) = match host.local_item_use() {
        Some(use_) => (true, use_.ticks_used, Some(use_.hand)),
        None => (false, 0, None),
    };
    let hurt_ticks = entity.hurt_time(host).unwrap_or(0);
    let riding = entity.is_passenger(host).unwrap_or(false);
    let climbing = living.and_then(|l| l.is_climbing(host)).unwrap_or(false);
    let dt_ticks = if host.is_paused() {
        0.0
    } else {
        (elapsed.as_secs_f32() * 20.0).clamp(0.0, 2.0)
    };
    with(|s| {
        s.dt_ticks = dt_ticks;
        let st = s.players.entry(id).or_insert_with(|| PlayerState {
            id,
            ..PlayerState::default()
        });
        let was_airborne = st.was_airborne;
        let valid = st.valid;
        advance_landing(&mut st.land_ticks, dt_ticks, on_ground, was_airborne, valid);
        st.valid = true;
        st.id = id;
        st.is_local = true;
        st.on_ground = on_ground;
        st.sprinting = sprinting;
        st.health_frac = health_frac;
        st.velocity_y = velocity[1] as f32;
        st.using_item = using_item;
        // The use animation and swing state are filled from `get_arm_pose`
        // once the frame's arms are extracted (`player_pre`, `living_model_posed`).
        st.use_ticks = use_ticks;
        st.use_hand = use_hand;
        st.use_animation = UseAnimation::None;
        st.swinging = false;
        st.hurt = (hurt_ticks.clamp(0, 4) as f32) / 4.0;
        st.riding = riding;
        st.climbing = climbing;
        st.was_airborne = !on_ground;
        st.falling = false;
        st.land = (st.land_ticks / 7.0).powi(2);
    });
}

/// Refreshes one rendered player from `render_player_pre` (before the model
/// is posed). `hurt_time` is the rendered player's `hurtTime` (`MobRender`).
pub fn player_pre(host: &dyn ClientHost, id: u32, local: bool, hurt_time: i32) {
    let hurt = (hurt_time.clamp(0, 4) as f32) / 4.0;
    // `get_arm_pose` ran during this frame's extraction, before this hook.
    let obs = arm_observation(id);
    if local {
        with(|s| {
            if let Some(st) = s.players.get_mut(&id) {
                st.hurt = hurt;
                let inputs = use_inputs(st, true, obs);
                store_use_inputs(st, inputs);
            }
        });
        return;
    }
    let entity = host.entity(id);
    let velocity = entity.and_then(|e| e.velocity(host)).unwrap_or([0.0; 3]);
    let vy = velocity[1] as f32;
    let horizontal = (velocity[0] * velocity[0] + velocity[2] * velocity[2]).sqrt() as f32;
    let riding = entity.and_then(|e| e.is_passenger(host)).unwrap_or(false);
    with(|s| {
        let dt = s.dt_ticks;
        let st = s.players.entry(id).or_insert_with(|| PlayerState {
            id,
            ..PlayerState::default()
        });
        if !st.valid || st.is_local {
            *st = PlayerState {
                valid: true,
                id,
                ..PlayerState::default()
            };
        }
        // The client does sync an on-ground flag for other players
        // (`MobRender.on_ground`), but this path does not use it yet: vertical
        // velocity tells a jump (rising) from a fall (falling); the fall latch
        // ends at the landing velocity and starts the squash.
        if vy < -0.06 {
            st.falling = true;
        } else if st.falling && vy > -0.02 {
            st.falling = false;
            st.land_ticks = 7.0;
        }
        let air = vy > 0.045 || vy < -0.06 || st.falling;
        // Sprinting is not synced for other players either: walking is about
        // 0.216 blocks/tick, sprinting about 0.28.
        let sprint = horizontal > 0.25;
        st.on_ground = !air;
        st.sprinting = sprint;
        st.velocity_y = vy;
        // Item use and swing state for another player come from this frame's
        // `get_arm_pose` observation; with none, nothing is in use and no
        // stale state is kept.
        let inputs = use_inputs(st, false, obs);
        store_use_inputs(st, inputs);
        st.health_frac = 1.0;
        st.hurt = hurt;
        st.riding = riding;
        st.climbing = false;
        st.land_ticks = (st.land_ticks - dt).max(0.0);
        st.land = (st.land_ticks / 7.0).powi(2);
    });
}

/// The configuration toggle key, consumed in `client_tick_pre`.
pub fn tick(host: &mut dyn ClientHost) {
    // `client_tick_pre` also runs on the title screen and while disconnected;
    // with no local player the world is being left, so drop the snapshot and
    // the config flag. The next world entry then reads `sillymoves.txt` again.
    if host.local_player().is_none() {
        with(leave_world);
    }
    if host.consume_click(MOD_ID, TOGGLE_KEY) {
        let enabled = toggle_enabled(host);
        let text = if enabled {
            "Silly Moves: animations ON"
        } else {
            "Silly Moves: animations OFF"
        };
        let _ = host.chat_line(mod_api::Text::literal(text));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn squash(ticks: f32) -> f32 {
        (ticks / 7.0).powi(2)
    }

    #[test]
    fn landing_starts_only_between_air_and_ground() {
        // Standing still never starts nor refreshes the squash.
        let mut t = 0.0;
        for _ in 0..10 {
            advance_landing(&mut t, 1.0, true, false, true);
            assert_eq!(t, 0.0);
        }
        // Airborne frames do not start it either.
        for _ in 0..10 {
            advance_landing(&mut t, 1.0, false, true, true);
            assert_eq!(t, 0.0);
        }
        // Arriving on the ground starts a full squash...
        advance_landing(&mut t, 1.0, true, true, true);
        assert_eq!(t, 7.0);
        assert_eq!(squash(t), 1.0);
        // ...which decays over the following seven grounded ticks.
        for expected in [6.0, 5.0, 4.0, 3.0, 2.0, 1.0, 0.0] {
            advance_landing(&mut t, 1.0, true, false, true);
            assert_eq!(t, expected);
        }
        // A discontinuous dt (e.g. a lag spike) clamps at zero.
        let mut t = 2.0;
        advance_landing(&mut t, 5.0, true, false, true);
        assert_eq!(t, 0.0);
        // The first valid frame of a player never counts as a landing.
        let mut t = 7.0;
        advance_landing(&mut t, 1.0, true, true, false);
        assert_eq!(t, 6.0);
        // A second landing restarts the squash.
        let mut t = 1.0;
        advance_landing(&mut t, 1.0, true, true, true);
        assert_eq!(t, 7.0);
    }

    fn local_state(using_item: bool, ticks: i32, hand: Option<Hand>) -> PlayerState {
        PlayerState {
            valid: true,
            id: 7,
            is_local: true,
            using_item,
            use_ticks: ticks,
            use_hand: hand,
            ..PlayerState::default()
        }
    }

    fn observation(
        use_hand: Option<Hand>,
        ticks: i32,
        animation: UseAnimation,
        swinging: bool,
        main_arm_left: bool,
    ) -> ArmObservation {
        ArmObservation {
            use_hand,
            ticks_using_item: ticks,
            use_animation: animation,
            is_swinging: swinging,
            main_arm_left,
        }
    }

    #[test]
    fn leaving_a_world_drops_state_and_the_config_flag() {
        let mut s = ModState::new();
        s.cfg.enabled = false;
        s.config_loaded = true;
        s.players.insert(7, local_state(true, 4, Some(Hand::Main)));
        s.arm.insert(
            7,
            observation(Some(Hand::Main), 4, UseAnimation::Eat, false, false),
        );
        leave_world(&mut s);
        // The next world entry reloads the config and starts from fresh
        // snapshots; the in-memory config copy is kept until then.
        assert!(!s.config_loaded);
        assert!(!s.cfg.enabled);
        assert!(s.players.is_empty());
        assert!(s.arm.is_empty());
        assert_eq!(s.dt_ticks, 1.0);
    }

    #[test]
    fn local_use_is_the_host_state_with_the_observation_added() {
        // Using: host state says which hand and how long; the observation adds
        // the use animation, the swing flag and (while it agrees) the ticks.
        let st = local_state(true, 6, Some(Hand::Main));
        let obs = observation(Some(Hand::Main), 7, UseAnimation::Drink, true, true);
        let u = use_inputs(&st, true, Some(obs));
        assert!(u.using_item);
        assert_eq!(u.use_animation, UseAnimation::Drink);
        assert_eq!(u.use_ticks, 7);
        assert_eq!(u.use_hand, Some(Hand::Main));
        assert!(u.main_arm_left);
        assert!(u.swinging);

        // No observation (model not extracted this frame): the host still
        // reports the use; the animation falls back to the generic layer.
        let u = use_inputs(&st, true, None);
        assert!(u.using_item);
        assert_eq!(u.use_animation, UseAnimation::None);
        assert_eq!(u.use_ticks, 6);
        assert_eq!(u.use_hand, Some(Hand::Main));
        assert!(!u.swinging);

        // An observation without a use hand does not invent one, and a use
        // animation from an unrelated state never leaks in while not using.
        let obs = observation(None, 9, UseAnimation::Bow, false, false);
        let u = use_inputs(&st, true, Some(obs));
        assert!(u.using_item);
        assert_eq!(u.use_ticks, 6);

        // Not using: an older use state is ignored, but a swing that is
        // running while no item is in use still comes through.
        let idle = local_state(false, 5, Some(Hand::Off));
        let obs = observation(Some(Hand::Main), 9, UseAnimation::Eat, true, false);
        let u = use_inputs(&idle, true, Some(obs));
        assert!(!u.using_item);
        assert_eq!(u.use_animation, UseAnimation::None);
        assert_eq!(u.use_ticks, 0);
        assert_eq!(u.use_hand, None);
        assert!(u.swinging);
    }

    #[test]
    fn remote_use_and_swing_come_from_the_observation_only() {
        // A stale snapshot (as if the player had been using an item or
        // swinging a moment ago) must not survive a frame without its own
        // observation.
        let stale = PlayerState {
            valid: true,
            id: 9,
            using_item: true,
            use_animation: UseAnimation::Eat,
            use_ticks: 12,
            use_hand: Some(Hand::Main),
            swinging: true,
            ..PlayerState::default()
        };
        let gone = use_inputs(&stale, false, None);
        assert!(!gone.using_item);
        assert_eq!(gone.use_animation, UseAnimation::None);
        assert_eq!(gone.use_ticks, 0);
        assert_eq!(gone.use_hand, None);
        assert!(!gone.swinging);

        // Using in the off hand: the whole use state comes from the reading.
        let obs = observation(Some(Hand::Off), 5, UseAnimation::Spyglass, false, true);
        let u = use_inputs(&stale, false, Some(obs));
        assert!(u.using_item);
        assert_eq!(u.use_animation, UseAnimation::Spyglass);
        assert_eq!(u.use_ticks, 5);
        assert_eq!(u.use_hand, Some(Hand::Off));
        assert!(u.main_arm_left);
        assert!(!u.swinging);

        // A swing while no item is in use: `is_swinging` is true but there is
        // no use state to carry.
        let obs = observation(None, 0, UseAnimation::None, true, false);
        let u = use_inputs(&stale, false, Some(obs));
        assert!(!u.using_item);
        assert_eq!(u.use_animation, UseAnimation::None);
        assert_eq!(u.use_ticks, 0);
        assert_eq!(u.use_hand, None);
        assert!(u.swinging);
        assert!(!u.main_arm_left);
    }
}
