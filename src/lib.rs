//! Silly Moves (Horizon native) — a self-designed third-person player animation
//! set in the spirit of Silly Moves: idle breathing and sway, walk/run arm swing,
//! stride and body bounce, jump/fall/landing, sneak, low health, hurt, swim,
//! crawl, climb, elytra and riding, item-use poses, swing follow-through and
//! small head motions.
//!
//! It is a clean-room implementation for Horizon's `living_model_posed` hook,
//! with item-use and swing state observed through `get_arm_pose` (never
//! replacing the arm pose), and contains no assets, models or animation data
//! from the All-Rights-Reserved Silly Moves pack. See `README.md` and `NOTICE`
//! for the upstream, the CEM findings and the limits.

mod anim;
pub mod cem_state;
mod config;
mod state;

use mod_api::{
    ArmPose, ClientHost, ClientTickPreEvent, Flow, GetArmPoseEvent, Hooks, KeyRegistration,
    LoopContext, Registrar, RegistrationContext, RenderFramePreEvent, RenderPlayerPreEvent,
};

#[derive(Default)]
pub struct SillyMoves;

#[mod_api::horizon_mod]
impl Hooks for SillyMoves {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        registrar.register_key_mapping(
            KeyRegistration::new(state::TOGGLE_KEY, "key.keyboard.g")
                .label("Silly Moves: toggle animations")
                .category("Silly Moves"),
        );
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPreEvent) {
        state::tick(host);
    }

    fn render_frame_pre(&self, host: &mut dyn ClientHost, event: &mut RenderFramePreEvent) {
        state::frame(host, event.elapsed);
    }

    /// Runs during each frame's humanoid arm extraction, once per non-empty
    /// hand, for the local player, other players and humanoid mobs. It only
    /// observes the state (use hand, use ticks, use animation, swing flag and
    /// handedness); returning `None` leaves the arm pose to vanilla and to the
    /// item's own `arm_pose` declaration. The observed state feeds the
    /// item-use and swing layers in `living_model_posed`, including for other
    /// players, whose use state was previously unreadable.
    fn get_arm_pose(
        &self,
        _host: &dyn ClientHost,
        event: &mut GetArmPoseEvent<'_>,
    ) -> Option<ArmPose> {
        state::observe_arm(event);
        None
    }

    /// Once per visible player, before its model is posed: refreshes the
    /// per-player snapshot (hurt timer, death timer and, for other players,
    /// the synced on-ground flag fused with velocity, passenger state and this
    /// frame's item-use and swing observation). A player not drawn in the
    /// previous frame starts a fresh airborne/landing history, and snapshots
    /// unseen for a while are expired.
    fn render_player_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut RenderPlayerPreEvent<'_>,
    ) -> Flow {
        state::player_pre(
            host,
            event.player.id,
            event.player.on_ground,
            event.player.death_time,
            event.who.local,
            event.player.hurt_time,
        );
        Flow::Continue
    }

    fn living_model_posed(
        &self,
        _context: &dyn LoopContext,
        event: &mut mod_api::LivingModelPosedEvent<'_>,
    ) {
        let Some(living) = event.entity.living else {
            return;
        };
        let cfg = state::config();
        let st = state::player(event.entity.id);
        let is_local = st.is_some_and(|s| s.valid && s.is_local);
        // A loaded CEM player model (the original Silly Moves pack) gets the
        // local player when the native state bridge is present and the config
        // asks for it; other players still use our state (their CEM inputs are
        // not bridged).
        if cfg.yield_to_cem && is_local && cem_state::player_model_present() {
            return;
        }
        let st = st.unwrap_or_default();
        let obs = state::arm_observation(event.entity.id);
        let use_in = state::use_inputs(&st, is_local, obs);
        // Death ticks since death for the settle layer: the pose event's
        // `living.death_time` carries the partial tick; `MobRender.death_time`
        // from the snapshot is the fallback (both read the rendered player's
        // `death_time`, 0 while alive).
        let death_time = if living.death_time > 0.0 {
            living.death_time
        } else {
            st.death_time as f32
        };
        let input = anim::Input {
            age: event.entity.age,
            walk_pos: living.walk_animation_pos,
            walk_speed: living.walk_animation_speed,
            pose: Some(living.pose),
            in_water: living.is_in_water,
            is_local,
            on_ground: st.on_ground,
            sprinting: st.sprinting,
            health_frac: if is_local { st.health_frac } else { 1.0 },
            velocity_y: st.velocity_y,
            using_item: use_in.using_item,
            use_animation: use_in.use_animation,
            use_ticks: use_in.use_ticks,
            use_hand: use_in.use_hand,
            main_arm_left: use_in.main_arm_left,
            swinging: use_in.swinging,
            death_time,
            land: st.land,
            hurt: st.hurt,
            riding: st.riding,
            climbing: if is_local { st.climbing } else { false },
        };
        anim::animate(event.model, event.layer, &input, &cfg);
    }
}
