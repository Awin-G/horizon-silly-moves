//! Silly Moves (Horizon native) — a self-designed third-person player animation
//! set in the spirit of Silly Moves: idle breathing and sway, walk/run arm swing,
//! stride and body bounce, jump/fall/landing, sneak, low health, hurt, swim,
//! crawl, climb, elytra and riding, plus small head motions.
//!
//! It is a clean-room implementation for Horizon's `living_model_posed` hook and
//! contains no assets, models or animation data from the All-Rights-Reserved
//! Silly Moves pack. See `README.md` and `ROADMAP.md` for the upstream, the CEM
//! findings and the limits.

mod anim;
pub mod cem_state;
mod config;
mod state;

use mod_api::{
    ClientHost, ClientTickPreEvent, Flow, Hooks, KeyRegistration, LoopContext, Registrar,
    RegistrationContext, RenderFramePreEvent, RenderPlayerPreEvent,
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

    /// Once per visible player, before its model is posed: refreshes the
    /// per-player snapshot (hurt timer and, for other players, velocity,
    /// passenger state and inferred sprint/airborne).
    fn render_player_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut RenderPlayerPreEvent<'_>,
    ) -> Flow {
        state::player_pre(
            host,
            event.player.id,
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
            using_item: if is_local { st.using_item } else { false },
            land: st.land,
            hurt: st.hurt,
            riding: st.riding,
            climbing: if is_local { st.climbing } else { false },
        };
        anim::animate(event.model, event.layer, &input, &cfg);
    }
}
