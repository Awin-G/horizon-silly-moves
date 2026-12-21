//! Silly Moves (Horizon native) — a self-designed third-person player animation
//! set in the spirit of Silly Moves: idle breathing and sway, walk/run arm swing,
//! stride and body bounce, jump/fall/landing, sneak, low health, hurt, swim,
//! crawl, climb, elytra and riding, wading and floating, low-health sneak and
//! crawl variants, item-use poses, swing follow-through and small head
//! motions, plus an opt-in first-person body.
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
    ArmPose, ClientHost, ClientTickPreEvent, FirstPersonBody, FirstPersonBodyLayer, Flow,
    GetArmPoseEvent, Hooks, HumanoidPart, KeyRegistration, LoopContext, Registrar,
    RegistrationContext, RenderFirstPersonBodyEvent, RenderFramePreEvent, RenderPlayerPreEvent,
};

use crate::config::Config;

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

    /// Decide whether the local player has a world-view body in plain first
    /// person. Off by default (`first_person_body`): vanilla first person is
    /// left untouched. When on, the ordinary animated player model is drawn in
    /// first person too, with the head and head layers hidden (the camera sits
    /// where the head is) and the world body's held items hidden (the usual
    /// first-person hand pass still draws the hand and item). Never asked in
    /// third person, spectator, free camera, sleep or death, so those views are
    /// unchanged.
    fn render_first_person_body(
        &self,
        _host: &dyn ClientHost,
        event: &mut RenderFirstPersonBodyEvent<'_>,
    ) {
        let cfg = state::config();
        apply_first_person_body(&cfg, event.player.yaw, event.body);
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

/// Applies the first-person body choice from `cfg` to `body` (pure, so the
/// hidden parts and layers are unit-tested). Off when either `enabled` or
/// `first_person_body` is false, leaving vanilla first person as it is.
///
/// The camera sits where the head is, so the head (and the hat with it) and
/// every head-mounted layer are hidden; the head-mounted cosmetics go with
/// the head. The world body's held items are hidden because the separate
/// first-person hand pass already draws the hand and the item: showing both
/// would duplicate them (a spyglass held to the eye would appear twice). The
/// arms, torso, legs, stuck items and elytra stay, so the ordinary body
/// animation (walk arm swing, sneak, low health, item use on the head/torso,
/// landing, ...) is visible in first person. The cape is hidden by name: it
/// has no layer switch and would swing between the camera and the body.
pub(crate) fn apply_first_person_body(cfg: &Config, yaw: f32, body: &mut FirstPersonBody) {
    if !cfg.enabled || !cfg.first_person_body {
        return;
    }
    body.show = true;
    // The body is drawn 0.22 blocks behind the camera along the way the player
    // faces (the camera stays at the eye): the torso is not plastered over the
    // view when looking down, and the legs/feet appear at the bottom of the
    // view when looking steeply down. `yaw` is `Entity.getYRot`: 0 south, 90
    // west, so the facing is `(-sin, 0, cos)` and back is `(sin, 0, -cos)`.
    let (sin, cos) = yaw.to_radians().sin_cos();
    body.offset = [0.22 * sin, 0.0, -0.22 * cos];
    body.hidden.hide(HumanoidPart::Head);
    for layer in [
        FirstPersonBodyLayer::HeldItems,
        FirstPersonBodyLayer::Helmet,
        FirstPersonBodyLayer::HeadItem,
        FirstPersonBodyLayer::Ears,
        FirstPersonBodyLayer::Cosmetics,
    ] {
        body.hide_layer(layer);
    }
    let _ = body.hidden.hide_named("cape");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body_with(cfg: &Config) -> FirstPersonBody {
        let mut body = FirstPersonBody::default();
        apply_first_person_body(cfg, 0.0, &mut body);
        body
    }

    #[test]
    fn first_person_body_is_opt_in_and_off_when_disabled() {
        // Default config: nothing changes in first person.
        let body = body_with(&Config::default());
        assert!(!body.show, "off by default");
        assert_eq!(body.offset, [0.0; 3]);
        assert!(body.hidden.is_empty());
        assert!(!body.layer_hidden(FirstPersonBodyLayer::HeldItems));

        let on = Config {
            first_person_body: true,
            ..Config::default()
        };
        let body = body_with(&on);
        assert!(body.show);
        // At yaw 0 (facing south) the body is moved 0.22 back (north).
        assert_eq!(body.offset, [0.0, 0.0, -0.22]);
        // A disabled master switch wins over the opt-in.
        let off = Config {
            enabled: false,
            ..on
        };
        let body2 = body_with(&off);
        assert!(
            !body2.show && body2.hidden.is_empty() && body2.offset == [0.0; 3],
            "disabled: no show, no hidden parts, no offset"
        );
        assert!(!body2.layer_hidden(FirstPersonBodyLayer::HeldItems));
    }

    /// `(HeldItems, Helmet, HeadItem, Ears, Cosmetics, CustomLayers)` hidden?
    fn body_layer_checks(body: &FirstPersonBody) -> (bool, bool, bool, bool, bool, bool) {
        (
            body.layer_hidden(FirstPersonBodyLayer::HeldItems),
            body.layer_hidden(FirstPersonBodyLayer::Helmet),
            body.layer_hidden(FirstPersonBodyLayer::HeadItem),
            body.layer_hidden(FirstPersonBodyLayer::Ears),
            body.layer_hidden(FirstPersonBodyLayer::Cosmetics),
            body.layer_hidden(FirstPersonBodyLayer::CustomLayers),
        )
    }

    #[test]
    fn first_person_body_hides_the_head_head_layers_held_items_and_cape() {
        let cfg = Config {
            first_person_body: true,
            ..Config::default()
        };
        let body = body_with(&cfg);
        assert!(body.show);
        // The camera sits in the head: the head (and its hat) is hidden, and
        // so are the head-mounted layers and the held items (the hand pass
        // draws those).
        assert!(body.hidden.contains(HumanoidPart::Head));
        assert!(!body.hidden.contains(HumanoidPart::Body));
        assert!(!body.hidden.contains(HumanoidPart::RightArm));
        assert!(!body.hidden.contains(HumanoidPart::LeftArm));
        assert!(!body.hidden.contains(HumanoidPart::RightLeg));
        assert!(!body.hidden.contains(HumanoidPart::LeftLeg));
        assert!(body.hidden.contains_named("cape"));
        let (held, helmet, head_item, ears, cosmetics, custom) = body_layer_checks(&body);
        assert!(held && helmet && head_item && ears && cosmetics);
        // Custom layers, stuck items and elytra stay visible.
        assert!(!custom);
        assert!(!body.layer_hidden(FirstPersonBodyLayer::StuckItems));
        assert!(!body.layer_hidden(FirstPersonBodyLayer::Elytra));
        // The offset is 0.22 blocks back along the facing: yaw 0 faces south
        // (+z) so back is north (-z); yaw 90 faces west (-x) so back is east
        // (+x); yaw 180 faces north so back is south; and the vertical stays 0.
        assert_eq!(body.offset, [0.0, 0.0, -0.22]);
        let mut b = FirstPersonBody::default();
        apply_first_person_body(&cfg, 90.0, &mut b);
        assert!((b.offset[0] - 0.22).abs() < 1e-6 && b.offset[2].abs() < 1e-6);
        let mut b = FirstPersonBody::default();
        apply_first_person_body(&cfg, 180.0, &mut b);
        assert!((b.offset[2] - 0.22).abs() < 1e-6 && b.offset[0].abs() < 1e-6);
        let mut b = FirstPersonBody::default();
        apply_first_person_body(&cfg, -90.0, &mut b);
        assert!((b.offset[0] + 0.22).abs() < 1e-6 && b.offset[2].abs() < 1e-6);
        assert_eq!(b.offset[1], 0.0);
    }
}
