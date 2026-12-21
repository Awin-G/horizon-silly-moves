//! Per-player state for the render hook and configuration persistence.
//!
//! `living_model_posed` only receives the render state (`walk_animation_pos`,
//! `walk_animation_speed`, `pose`, `age`, `is_in_water`, ...). It does not say
//! whether a model is on the ground, sprinting, hurt, riding, climbing or how
//! much health it has. This module keeps one snapshot per player, refreshed
//! every frame:
//!
//! - `render_frame_pre` (`frame`) reads the **local** player from the host:
//!   `on_ground`, `sprinting`, `velocity`, `health`/`max_health`,
//!   `using_item`, hurt timer, passenger and climbing state.
//! - `render_player_pre` (`player_pre`) runs once per visible player with the
//!   host (and that player's `MobRender`): it refreshes the **hurt** and
//!   passenger flags, and for other players reads what a client can legally
//!   know: `velocity` (so jump/fall/sprint are inferred), `passenger` and the
//!   hurt timer. Other players' health, `using_item` and climbing are not
//!   readable on a client (`living_health` resolves only the local player and
//!   tracked mobs hold no usable health; `PlayerMotion` is the local body), so
//!   those states stay local-only. See `README.md` for the details.
//!
//! Both hooks fire before the player's model is posed, so `living_model_posed`
//! looks the snapshot up by the entity id it reports (`minecraft:player#main`
//! carries the server id for the local player and the tracked id for others).

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use mod_api::{ClientHost, ConfigPath};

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

pub struct ModState {
    players: HashMap<u32, PlayerState>,
    pub cfg: Config,
    config_loaded: bool,
    /// Ticks elapsed since the last frame (0 while paused), for landing timers.
    dt_ticks: f32,
}

impl ModState {
    fn new() -> Self {
        Self {
            players: HashMap::new(),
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

pub fn config() -> Config {
    with(|s| s.cfg)
}

pub fn player(id: u32) -> Option<PlayerState> {
    with(|s| s.players.get(&id).copied())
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
        with(|s| {
            s.players.clear();
            s.dt_ticks = 1.0;
        });
        return;
    };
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
    let using_item = host.local_item_use().is_some();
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
    if local {
        with(|s| {
            if let Some(st) = s.players.get_mut(&id) {
                st.hurt = hurt;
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
        // A client gets no on-ground flag for other players. Vertical velocity
        // tells a jump (rising) from a fall (falling); the fall latch ends at
        // the landing velocity and starts the squash.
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
        st.using_item = false;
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
}
