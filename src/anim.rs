//! Self-designed "Silly Moves style" player animation.
//!
//! Everything here is our own maths: deltas added to the poses vanilla's
//! `HumanoidModel.setupAnim` has already written, then handed back through
//! `FrameModelPoseEdit`. No asset, model or animation data from Silly Moves
//! (which is All Rights Reserved) is used, read or reproduced.
//!
//! Coordinates (vanilla `ModelPart` space, in texels and radians):
//! - `root` sits at shoulder height; translating it moves the whole model
//!   (feet included), rotating it tilts the whole body around the shoulders.
//! - `head`/`body`/`right_arm`/`left_arm`/`right_leg`/`left_leg` are siblings;
//!   `body` is the torso only, so a torso lean is paired with the same pitch
//!   on the head and arms.
//! - `+x_rot` swings a hanging limb backwards, `-x_rot` forwards;
//!   `+z_rot` moves the right arm outward and the left arm inward;
//!   `+y` is down.
//!
//! The state machine picks one of: idle, walk, run, sneak (idle/walk),
//! airborne (jump, fall, landing), swim, crawl, elytra, climb, ride, wading
//! (in water on the ground) and floating (in water off the ground, not in the
//! swim pose), and layers hurt, low health (with sneak and crawl variants),
//! item use and swing follow-through over the grounded poses. Weights come from the per-player state snapshot
//! (`state.rs`): `walk_animation_speed`, on-ground, sprinting, vertical
//! velocity, health (local), hurt timer, riding, climbing, and the item-use
//! and swing state observed through `get_arm_pose` for the local player and
//! for other players. Another player's on-ground flag is the fused synced
//! `MobRender.on_ground` state; `death_time` fades the ordinary layers out and
//! brings a light settle pose in while a death is in progress.
//!
//! The item-use layer is original maths like the rest: it never touches the
//! arm holding the used item (vanilla's use pose and the item's own arm_pose
//! stay in charge) and only adds head, torso, leg and root motion plus, in
//! one-handed uses, a very light compensation on the free arm. Each use family
//! (eating, drinking, blocking, aiming a bow/crossbow/trident/spear, looking
//! through a spyglass, playing a horn, brushing, and a generic layer for a
//! missing or unknown animation) is a deterministic function of the model age
//! and the use ticks.

use mod_api::{FrameModelPoseEdit, Hand, PartPose, Pose, UseAnimation};

use crate::config::Config;

/// One frame's state for the model being posed.
#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    /// `ageInTicks`, partial tick included.
    pub age: f32,
    /// `walkAnimationPos` (limb swing position).
    pub walk_pos: f32,
    /// `walkAnimationSpeed`, 0 standing .. 1.
    pub walk_speed: f32,
    /// `Entity.getPose` of the model's entity.
    pub pose: Option<Pose>,
    pub in_water: bool,
    /// Whether this is the window's own player (health, using-item and
    /// climbing are only known for it).
    pub is_local: bool,
    /// Local player: the host's on-ground flag. Other players: the fused
    /// ground state from the synced `MobRender.on_ground` and velocity
    /// (`state::advance_remote_ground`).
    pub on_ground: bool,
    pub sprinting: bool,
    /// 0..1; 1 when full health.
    pub health_frac: f32,
    /// Vertical velocity, blocks a tick (positive up).
    pub velocity_y: f32,
    /// Whether an item is in use (local player: host `local_item_use`; other
    /// players: this frame's `get_arm_pose` observation).
    pub using_item: bool,
    /// Use animation of the item in use; `UseAnimation::None` when unknown,
    /// which falls back to the generic item-use layer.
    pub use_animation: UseAnimation,
    /// Ticks the item has been in use (0 when not using); the layer eases in
    /// over the first two ticks.
    pub use_ticks: i32,
    /// Hand holding the item in use (`None` when not using or unknown).
    pub use_hand: Option<Hand>,
    /// Whether the main arm is the left arm (handedness of the use stance).
    pub main_arm_left: bool,
    /// Whether an attack/use swing is running (`LivingEntity.isSwinging`).
    pub swinging: bool,
    /// Ticks since this player died (partial tick included), 0 while alive:
    /// the pose event's `living.death_time`, or `MobRender.death_time` when
    /// the former is absent. Non-zero fades the ordinary layers out and
    /// brings the death settle layer in.
    pub death_time: f32,
    /// 0..1 landing squash, 0 when not landing.
    pub land: f32,
    /// 0..1 hurt flinch weight, 0 when not hurt.
    pub hurt: f32,
    pub riding: bool,
    pub climbing: bool,
}

#[derive(Clone, Copy, Debug)]
struct Parts {
    root: PartPose,
    head: PartPose,
    body: PartPose,
    right_arm: PartPose,
    left_arm: PartPose,
    right_leg: PartPose,
    left_leg: PartPose,
}

const NAMES: [&str; 7] = [
    "root",
    "head",
    "body",
    "right_arm",
    "left_arm",
    "right_leg",
    "left_leg",
];

impl Parts {
    fn read(model: &FrameModelPoseEdit) -> Option<Self> {
        Some(Self {
            root: model.pose_by_name("root")?,
            head: model.pose_by_name("head")?,
            body: model.pose_by_name("body")?,
            right_arm: model.pose_by_name("right_arm")?,
            left_arm: model.pose_by_name("left_arm")?,
            right_leg: model.pose_by_name("right_leg")?,
            left_leg: model.pose_by_name("left_leg")?,
        })
    }
    fn list(&self) -> [PartPose; 7] {
        [
            self.root,
            self.head,
            self.body,
            self.right_arm,
            self.left_arm,
            self.right_leg,
            self.left_leg,
        ]
    }
    fn from_list(p: [PartPose; 7]) -> Self {
        Self {
            root: p[0],
            head: p[1],
            body: p[2],
            right_arm: p[3],
            left_arm: p[4],
            right_leg: p[5],
            left_leg: p[6],
        }
    }
    fn write(&self, model: &mut FrameModelPoseEdit) {
        for (name, pose) in NAMES.iter().zip(self.list()) {
            if pose.is_finite() {
                let _ = model.set_pose_by_name(name, pose);
            }
        }
    }
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Blends one edited pose back toward the pose vanilla wrote, for `strength`.
fn blend(orig: PartPose, cur: PartPose, k: f32) -> PartPose {
    let mix = |a: f32, b: f32| a + (b - a) * k;
    // `PartPose` is non-exhaustive: start from its constructor, then set scale.
    let mut out = PartPose::offset_and_rotation(
        mix(orig.x, cur.x),
        mix(orig.y, cur.y),
        mix(orig.z, cur.z),
        mix(orig.x_rot, cur.x_rot),
        mix(orig.y_rot, cur.y_rot),
        mix(orig.z_rot, cur.z_rot),
    );
    out.x_scale = mix(orig.x_scale, cur.x_scale);
    out.y_scale = mix(orig.y_scale, cur.y_scale);
    out.z_scale = mix(orig.z_scale, cur.z_scale);
    out
}

/// Applies `strength`, checks finiteness and writes the edited poses back.
fn finish(model: &mut FrameModelPoseEdit, orig: Parts, p: Parts, strength: f32) -> bool {
    let k = strength.clamp(0.0, 2.0);
    if k <= 0.0 {
        return false;
    }
    let mut out = orig.list();
    if (k - 1.0).abs() > f32::EPSILON {
        let curs = p.list();
        for i in 0..7 {
            out[i] = blend(out[i], curs[i], k);
        }
    } else {
        out = p.list();
    }
    if !out.iter().all(|pose| pose.is_finite()) {
        return false;
    }
    Parts::from_list(out).write(model);
    true
}

/// Finishes a pose with the death layer: the ordinary layers are scaled by
/// `alive` (fading out over the first ticks of a death) and, when `death` is
/// positive, the settle pose is added on top of what was written. With no
/// death in progress this is exactly [`finish`] with `cfg.strength`.
fn finish_death(
    model: &mut FrameModelPoseEdit,
    orig: Parts,
    p: Parts,
    cfg: &Config,
    death: f32,
    alive: f32,
    main_arm_left: bool,
) -> bool {
    let strength = cfg.strength;
    let wrote = finish(model, orig, p, strength * alive);
    let weight = (death * strength).clamp(0.0, 1.0);
    if weight <= 0.0 || strength <= 0.0 {
        return wrote;
    }
    // The living layers are already blended (or the model still holds the
    // vanilla pose when `alive` reached zero): add the death pose on top.
    let mut q = Parts::read(model).unwrap_or(orig);
    apply_death_pose(&mut q, weight, main_arm_left);
    q.write(model);
    true
}

/// Item-use families: each gets its own original layer of head, torso and leg
/// motion while the arm holding the item stays with vanilla's use pose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UseFamily {
    /// Eating: head down with a small chewing rhythm.
    Eat,
    /// Drinking: head back and chest up with a slow sway.
    Drink,
    /// Blocking with a shield: a low, braced guard with the shield-side foot
    /// forward.
    Block,
    /// Aiming or holding out a weapon (bow, crossbow, trident, spear): a
    /// braced stance with a slight side lean and steady breathing.
    Aim,
    /// Looking through a spyglass: head kept level and still, body leaning
    /// forward.
    Spyglass,
    /// Playing a goat horn: head up and torso leaning back.
    TootHorn,
    /// Brushing: leaning forward, head down, a slow scrubbing rhythm.
    Brush,
    /// No use animation (or a bundle/unknown one): a light generic
    /// "concentrating on an item" layer.
    Generic,
}

/// The family an item's use animation belongs to.
pub fn use_family(animation: UseAnimation) -> UseFamily {
    match animation {
        UseAnimation::Eat => UseFamily::Eat,
        UseAnimation::Drink => UseFamily::Drink,
        UseAnimation::Block => UseFamily::Block,
        UseAnimation::Bow
        | UseAnimation::Crossbow
        | UseAnimation::Trident
        | UseAnimation::Spear => UseFamily::Aim,
        UseAnimation::Spyglass => UseFamily::Spyglass,
        UseAnimation::TootHorn => UseFamily::TootHorn,
        UseAnimation::Brush => UseFamily::Brush,
        UseAnimation::None | UseAnimation::Bundle => UseFamily::Generic,
    }
}

/// Which side the arm using the item is on: `+1` for the right arm, `-1` for
/// the left one. `use_hand` is the hand holding the item; when no hand is
/// known the main arm is assumed.
pub fn use_arm_side(main_arm_left: bool, use_hand: Option<Hand>) -> f32 {
    let use_right = match use_hand {
        Some(Hand::Off) => main_arm_left,
        Some(Hand::Main) | None => !main_arm_left,
    };
    if use_right { 1.0 } else { -1.0 }
}

/// Whether the arm that is *not* holding the used item is the right arm.
pub fn free_arm_is_right(main_arm_left: bool, use_hand: Option<Hand>) -> bool {
    use_arm_side(main_arm_left, use_hand) < 0.0
}

/// Weights of the item-use layer: `(upper, lower)`. `upper` scales the head,
/// torso, root pitch and free-arm compensation; `lower` scales the legs and
/// root stance. The layer eases in over the first two ticks of a use and gives
/// way to the states that own the body: riding and climbing for the legs,
/// being airborne for both, and low health and hurt recoil for the upper body.
#[allow(clippy::too_many_arguments)]
pub fn use_weights(
    using_item: bool,
    item_use: bool,
    use_ticks: i32,
    ride: f32,
    climb: f32,
    airborne: f32,
    low: f32,
    hurt: f32,
) -> (f32, f32) {
    if !using_item || !item_use {
        return (0.0, 0.0);
    }
    let ride = ride.clamp(0.0, 1.0);
    let climb = climb.clamp(0.0, 1.0);
    let airborne = airborne.clamp(0.0, 1.0);
    let low = low.clamp(0.0, 1.0);
    let hurt = hurt.clamp(0.0, 1.0);
    let ramp = smoothstep(0.0, 2.0, use_ticks as f32);
    let lower = ramp * (1.0 - 0.85 * ride) * (1.0 - 0.70 * climb) * (1.0 - 0.45 * airborne);
    let upper = ramp * (1.0 - 0.35 * airborne) * (1.0 - 0.45 * low) * (1.0 - 0.40 * hurt);
    (upper, lower)
}

/// Weights of the swing follow-through: `(upper, lower)`. A swing is a short
/// action, so it stays at full strength while it runs; it is skipped while an
/// item is in use (the item-use layer owns the pose then) and is damped where
/// the body is owned by riding, climbing, being airborne, low health or hurt.
#[allow(clippy::too_many_arguments)]
pub fn swing_weights(
    swinging: bool,
    attack: bool,
    using_item: bool,
    ride: f32,
    climb: f32,
    airborne: f32,
    low: f32,
    hurt: f32,
) -> (f32, f32) {
    if !swinging || !attack || using_item {
        return (0.0, 0.0);
    }
    let ride = ride.clamp(0.0, 1.0);
    let climb = climb.clamp(0.0, 1.0);
    let airborne = airborne.clamp(0.0, 1.0);
    let low = low.clamp(0.0, 1.0);
    let hurt = hurt.clamp(0.0, 1.0);
    let lower = (1.0 - 0.85 * ride) * (1.0 - 0.70 * climb) * (1.0 - 0.35 * airborne);
    let upper = lower * (1.0 - 0.40 * low) * (1.0 - 0.40 * hurt);
    (upper, lower)
}

/// Deltas of one item-use or swing layer on top of the vanilla pose, in
/// radians and texels (`+y` is down, `+x_rot` pitches a trunk/head forward and
/// swings a hanging limb backward).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct UsePose {
    head_pitch: f32,
    head_yaw: f32,
    head_roll: f32,
    head_drop: f32,
    body_pitch: f32,
    body_yaw: f32,
    body_roll: f32,
    body_drop: f32,
    right_leg_pitch: f32,
    left_leg_pitch: f32,
    right_leg_roll: f32,
    left_leg_roll: f32,
    root_pitch: f32,
    root_roll: f32,
    root_shift: f32,
    free_arm_pitch: f32,
    free_arm_out: f32,
}

/// The item-use layer's deltas for a family at model age `t` (ticks), with
/// `side` `+1` when the arm holding the item is the right arm and `-1` when it
/// is the left one. Every rhythm is a sine of the age, so the layer is
/// deterministic frame to frame. The two-handed uses (`Aim`, `Block`) leave the
/// free arm alone; the one-handed ones only give it a very light out-and-back
/// balance.
fn use_pose(family: UseFamily, t: f32, side: f32) -> UsePose {
    let mut d = UsePose::default();
    match family {
        UseFamily::Eat => {
            let chew = (t * 0.50).sin();
            // Head down towards the hand, with a small chewing nod; a slight
            // turn towards the hand and a relaxed, slightly lowered stance.
            d.head_pitch = 0.16 + 0.035 * chew;
            d.head_yaw = 0.05 * side;
            d.head_roll = 0.035 * side;
            d.head_drop = 0.20 + 0.10 * chew;
            d.body_pitch = 0.055;
            d.body_yaw = 0.02 * side;
            d.body_drop = 0.22 + 0.06 * chew;
            d.right_leg_pitch = 0.045 * side;
            d.left_leg_pitch = -0.045 * side;
            d.right_leg_roll = 0.035;
            d.left_leg_roll = -0.035;
            d.root_shift = -0.03 * side;
            d.free_arm_out = 0.06;
            d.free_arm_pitch = 0.02;
        }
        UseFamily::Drink => {
            let gulp = (t * 0.42).sin();
            let sway = (t * 0.16 + 0.3).sin();
            // Head and chest back, a slow sway back and forth, weight on the
            // back foot.
            d.head_pitch = -0.16 - 0.03 * gulp;
            d.head_yaw = 0.04 * side;
            d.head_roll = -0.015 * sway;
            d.head_drop = -0.12 + 0.05 * gulp;
            d.body_pitch = -0.065 - 0.015 * gulp;
            d.body_yaw = 0.02 * side;
            d.body_roll = 0.018 * sway;
            d.body_drop = -0.10 + 0.04 * gulp;
            d.right_leg_pitch = 0.04 * side;
            d.left_leg_pitch = -0.04 * side;
            d.right_leg_roll = 0.035;
            d.left_leg_roll = -0.035;
            d.root_shift = 0.04 * side;
            d.root_roll = 0.012 * sway;
            d.free_arm_out = 0.07;
            d.free_arm_pitch = -0.02;
        }
        UseFamily::Block => {
            let breath = (t * 0.15 + 0.5).sin();
            // A low guard: shoulders and head sink, the torso braces slightly
            // forward and turns the shield side forward, the shield-side foot
            // steps ahead and the weight sits on the back foot.
            d.head_pitch = 0.05;
            d.head_yaw = 0.03 * side;
            d.head_drop = 0.55 + 0.04 * breath;
            d.body_pitch = 0.10 + 0.012 * breath;
            d.body_yaw = -0.04 * side;
            d.body_roll = 0.02 * side;
            d.body_drop = 0.65 + 0.05 * breath;
            d.right_leg_pitch = -0.11 * side;
            d.left_leg_pitch = 0.11 * side;
            d.right_leg_roll = 0.055;
            d.left_leg_roll = -0.055;
            d.root_shift = -0.07 * side;
            d.root_pitch = 0.01;
        }
        UseFamily::Aim => {
            let breath = (t * 0.12).sin();
            let breath2 = (t * 0.12 + 0.7).sin();
            // A braced stance: the bow-side (off) foot forward, weight on the
            // back foot, a slight lean and twist towards the using arm, the
            // head counter-tilted to stay level, and slow breathing.
            d.head_pitch = 0.012 * breath2;
            d.head_yaw = -0.02 * side;
            d.head_roll = -0.03 * side;
            d.head_drop = 0.28 + 0.03 * breath;
            d.body_pitch = 0.05 + 0.012 * breath;
            d.body_yaw = 0.035 * side;
            d.body_roll = 0.045 * side;
            d.body_drop = 0.34 + 0.04 * breath;
            d.right_leg_pitch = 0.085 * side;
            d.left_leg_pitch = -0.085 * side;
            d.right_leg_roll = 0.05;
            d.left_leg_roll = -0.05;
            d.root_shift = 0.06 * side;
            d.root_roll = 0.02 * side;
        }
        UseFamily::Spyglass => {
            let breath = (t * 0.11 + 0.4).sin();
            // The arm and the lens follow the head, so the head stays level
            // (only a breath of drift); the body leans forward into the view.
            d.head_pitch = 0.004 * breath;
            d.head_drop = 0.12 + 0.03 * breath;
            d.body_pitch = 0.07 + 0.008 * breath;
            d.body_yaw = 0.015 * side;
            d.body_drop = 0.15 + 0.04 * breath;
            d.right_leg_pitch = 0.05 * side;
            d.left_leg_pitch = -0.05 * side;
            d.right_leg_roll = 0.04;
            d.left_leg_roll = -0.04;
            d.root_shift = -0.03 * side;
            d.free_arm_out = 0.05;
            d.free_arm_pitch = -0.02;
        }
        UseFamily::TootHorn => {
            let swell = (t * 0.16 + 0.2).sin();
            let sway = (t * 0.14).sin();
            // Head up and back, chest lifted, torso leaning back with the
            // swell of the horn; weight on the back foot.
            d.head_pitch = -0.16 - 0.02 * swell;
            d.head_yaw = 0.02 * side;
            d.head_drop = -0.16 + 0.05 * swell;
            d.body_pitch = -0.07 - 0.015 * swell;
            d.body_yaw = 0.015 * side;
            d.body_roll = 0.012 * sway;
            d.body_drop = -0.16 + 0.04 * swell;
            d.right_leg_pitch = 0.04 * side;
            d.left_leg_pitch = -0.04 * side;
            d.right_leg_roll = 0.05;
            d.left_leg_roll = -0.05;
            d.root_shift = 0.05 * side;
            d.root_pitch = -0.015;
            d.root_roll = 0.008 * sway;
            d.free_arm_out = 0.06;
            d.free_arm_pitch = 0.01;
        }
        UseFamily::Brush => {
            let stroke = (t * 0.40).sin();
            // Bent over the work: torso forward, head down, and a slow
            // scrubbing stroke through the torso, head and weight.
            d.head_pitch = 0.16 + 0.025 * stroke;
            d.head_yaw = 0.03 * side * stroke;
            d.head_drop = 0.30 + 0.06 * stroke;
            d.body_pitch = 0.14 + 0.02 * stroke;
            d.body_yaw = 0.04 * side * stroke;
            d.body_roll = 0.02 * side;
            d.body_drop = 0.34 + 0.05 * stroke;
            d.right_leg_pitch = 0.06 * side;
            d.left_leg_pitch = -0.06 * side;
            d.right_leg_roll = 0.045;
            d.left_leg_roll = -0.045;
            d.root_shift = (-0.04 + 0.03 * stroke) * side;
            d.free_arm_out = 0.06;
            d.free_arm_pitch = -0.04;
        }
        UseFamily::Generic => {
            let breath = (t * 0.13 + 0.6).sin();
            // A light "using something" layer for no/unknown use animation:
            // slight forward lean and sink, a small turn towards the hand and
            // a calm breath.
            d.head_pitch = 0.035 + 0.008 * breath;
            d.head_yaw = 0.02 * side;
            d.head_drop = 0.15 + 0.04 * breath;
            d.body_pitch = 0.055 + 0.012 * breath;
            d.body_yaw = 0.015 * side;
            d.body_drop = 0.16 + 0.04 * breath;
            d.right_leg_pitch = 0.04 * side;
            d.left_leg_pitch = -0.04 * side;
            d.right_leg_roll = 0.035;
            d.left_leg_roll = -0.035;
            d.root_shift = -0.03 * side;
            d.free_arm_out = 0.05;
            d.free_arm_pitch = 0.02;
        }
    }
    d
}

/// The swing follow-through: a light torso lean and twist into the blow, the
/// head counter-turning to stay on target, the weight shifting onto the
/// swinging side's foot. Much lighter than the item-use layer on purpose; the
/// arm swing itself stays with the vanilla swing.
fn attack_pose(t: f32, side: f32) -> UsePose {
    let focus = (t * 0.75).sin();
    UsePose {
        head_pitch: -0.020 - 0.008 * focus,
        head_yaw: -0.035 * side,
        head_roll: -0.015 * side,
        head_drop: 0.08 + 0.03 * focus,
        body_pitch: 0.045 + 0.010 * focus,
        body_yaw: 0.045 * side,
        body_roll: 0.018 * side,
        body_drop: 0.10 + 0.04 * focus,
        right_leg_pitch: -0.045 * side,
        left_leg_pitch: 0.045 * side,
        right_leg_roll: 0.025,
        left_leg_roll: -0.025,
        root_shift: 0.07 * side,
        root_roll: 0.015 * side,
        ..UsePose::default()
    }
}

/// Applies a layer's deltas. `upper` scales the head, torso, root pitch and
/// free arm; `lower` scales the legs and root stance. The arm holding the item
/// (and, for two-handed uses, both arms) is never touched.
fn apply_use_pose(p: &mut Parts, d: &UsePose, upper: f32, lower: f32, free_right: bool) {
    p.head.x_rot += d.head_pitch * upper;
    p.head.y_rot += d.head_yaw * upper;
    p.head.z_rot += d.head_roll * upper;
    p.head.y += d.head_drop * upper;
    p.body.x_rot += d.body_pitch * upper;
    p.body.y_rot += d.body_yaw * upper;
    p.body.z_rot += d.body_roll * upper;
    p.body.y += d.body_drop * upper;
    p.root.x_rot += d.root_pitch * upper;
    p.right_leg.x_rot += d.right_leg_pitch * lower;
    p.left_leg.x_rot += d.left_leg_pitch * lower;
    p.right_leg.z_rot += d.right_leg_roll * lower;
    p.left_leg.z_rot += d.left_leg_roll * lower;
    p.root.z_rot += d.root_roll * lower;
    p.root.x += d.root_shift * lower;
    // The free arm never holds the used item: a very light out-and-back
    // balance only. `+z_rot` moves the right arm outward and the left arm
    // inward, so the left arm's outward compensation has the other sign.
    let free = if free_right {
        &mut p.right_arm
    } else {
        &mut p.left_arm
    };
    free.x_rot += d.free_arm_pitch * upper;
    free.z_rot += if free_right {
        d.free_arm_out * upper
    } else {
        -d.free_arm_out * upper
    };
}

/// A direct pose delta for the water and low-health variant layers: it can
/// move and tilt every part, including both arms, both legs and the root.
/// Scaled as a whole by one weight; the arm fields are skipped when an item
/// is in use (the used arm stays with vanilla's use pose).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ExtraPose {
    pub root_x: f32,
    pub root_y: f32,
    pub root_pitch: f32,
    pub root_roll: f32,
    pub body_pitch: f32,
    pub body_roll: f32,
    pub body_yaw: f32,
    pub body_y: f32,
    pub head_pitch: f32,
    pub head_roll: f32,
    pub head_yaw: f32,
    pub head_y: f32,
    /// `[right, left]` arm pitch (`+` back, `-` forward).
    pub arm_pitch: [f32; 2],
    /// `[right, left]` outward swing (the left arm's z sign is flipped when
    /// applied, so a positive value moves both arms outward).
    pub arm_out: [f32; 2],
    /// `[right, left]` arm yaw.
    pub arm_yaw: [f32; 2],
    /// `[right, left]` leg pitch (`+` back, `-` forward).
    pub leg_pitch: [f32; 2],
    /// `[right, left]` outward leg roll (left is flipped when applied).
    pub leg_roll: [f32; 2],
}

/// Applies a direct delta scaled by `w`. `arms` is false while an item is in
/// use: the legs, torso, head and root still move, the arms stay untouched.
fn apply_extra_pose(p: &mut Parts, d: &ExtraPose, w: f32, arms: bool) {
    let w = w.clamp(0.0, 1.0);
    if w <= 0.0 {
        return;
    }
    p.root.x += d.root_x * w;
    p.root.y += d.root_y * w;
    p.root.x_rot += d.root_pitch * w;
    p.root.z_rot += d.root_roll * w;
    p.body.x_rot += d.body_pitch * w;
    p.body.z_rot += d.body_roll * w;
    p.body.y_rot += d.body_yaw * w;
    p.body.y += d.body_y * w;
    p.head.x_rot += d.head_pitch * w;
    p.head.z_rot += d.head_roll * w;
    p.head.y_rot += d.head_yaw * w;
    p.head.y += d.head_y * w;
    p.right_leg.x_rot += d.leg_pitch[0] * w;
    p.left_leg.x_rot += d.leg_pitch[1] * w;
    p.right_leg.z_rot += d.leg_roll[0] * w;
    p.left_leg.z_rot -= d.leg_roll[1] * w;
    if arms {
        p.right_arm.x_rot += d.arm_pitch[0] * w;
        p.left_arm.x_rot += d.arm_pitch[1] * w;
        p.right_arm.z_rot += d.arm_out[0] * w;
        p.left_arm.z_rot -= d.arm_out[1] * w;
        p.right_arm.y_rot += d.arm_yaw[0] * w;
        p.left_arm.y_rot += d.arm_yaw[1] * w;
    }
}

/// Water-layer weights: `(wade, float)`. Wading is in water with the feet on
/// the ground; floating is in water off the ground without the swim pose
/// (`Pose::Swimming` and the elytra pose have their own branch before these).
/// Both are off when the `swim` group is off and damped by riding and
/// climbing. For other players `in_water` is `living.is_in_water` and
/// `on_ground` is the fused state from `state.rs` (synced `MobRender.on_ground`
/// plus velocity); their `on_ground` can lag by a ping.
pub fn water_weights(
    enabled: bool,
    in_water: bool,
    on_ground: bool,
    ride: f32,
    climb: f32,
) -> (f32, f32) {
    if !enabled || !in_water {
        return (0.0, 0.0);
    }
    let damp = (1.0 - 0.80 * ride.clamp(0.0, 1.0)) * (1.0 - 0.85 * climb.clamp(0.0, 1.0));
    if on_ground { (damp, 0.0) } else { (0.0, damp) }
}

/// Wading: in water with the feet on the ground (shallow water, or standing
/// on the bottom before the swim pose takes over). Original motion: a
/// heavier, slower high step with the arms held out for balance, the body
/// sunk a little and leaning forward, and a slow bob with the water. `moving`
/// is the 0..1 walking strength and `walk_pos` the limb swing position.
fn wade_pose(t: f32, walk_pos: f32, moving: f32) -> ExtraPose {
    let m = moving.clamp(0.0, 1.0);
    let c = (walk_pos * 0.6662).cos();
    let s = (walk_pos * 0.6662).sin();
    let bob = (t * 0.20).sin();
    let step = 0.42 * m;
    ExtraPose {
        // Sunk a little into the water; a slow idle bob and a small step bob.
        root_y: 0.35 + 0.16 * bob + 0.14 * (c.abs() - 0.4) * m,
        root_x: 0.10 * s * m,
        root_pitch: 0.02,
        root_roll: 0.025 * s * m,
        body_pitch: 0.10 + 0.04 * m,
        body_roll: 0.04 * s * m,
        body_yaw: 0.05 * s * m,
        body_y: 0.35 + 0.06 * (c.abs() - 0.4) * m,
        // Head kept up out of the water.
        head_pitch: -0.14 - 0.03 * m,
        head_roll: -0.02 * s * m,
        head_yaw: -0.03 * s * m,
        head_y: 0.0,
        // Arms out for balance, drifting a little against the steps.
        arm_pitch: [-0.22 + 0.12 * c * m, -0.22 - 0.12 * c * m],
        arm_out: [0.32 + 0.06 * m, 0.32 + 0.06 * m],
        arm_yaw: [-0.10, 0.10],
        // High, wide steps: each knee lifts forward in turn.
        leg_pitch: [c * step - 0.06 * m, -c * step - 0.06 * m],
        leg_roll: [0.10 + 0.03 * s * m, -0.10 + 0.03 * s * m],
    }
}

/// Floating: in water, off the ground, in the ordinary standing or crouching
/// pose (the swim pose has its own branch). Original motion: slow sculling
/// arms, treading legs and a gentle bob, the body tipped a little back with
/// the head up out of the water. It has no phase in `walk_pos`: a floating
/// player is not walking.
fn float_pose(t: f32) -> ExtraPose {
    let scull = (t * 0.20).sin();
    let scull2 = (t * 0.20 + 0.9).sin();
    let tread = (t * 0.17).sin();
    let tread2 = (t * 0.17 + 0.7).sin();
    let bob = (t * 0.11).sin();
    let sway = (t * 0.08 + 0.4).sin();
    ExtraPose {
        root_y: 0.55 + 0.20 * bob,
        root_x: 0.12 * sway,
        root_pitch: 0.02 * bob,
        root_roll: 0.035 * sway,
        body_pitch: -0.06 + 0.025 * bob,
        body_roll: 0.03 * sway,
        body_yaw: 0.03 * sway,
        body_y: 0.15,
        head_pitch: -0.16 + 0.03 * bob,
        head_roll: -0.02 * sway,
        head_yaw: 0.04 * sway,
        head_y: 0.0,
        // Sculling: both arms out and forward, sweeping in slow opposition.
        arm_pitch: [-0.28 + 0.16 * scull, -0.28 - 0.16 * scull2],
        arm_out: [0.62 + 0.10 * scull2, 0.62 + 0.10 * scull],
        arm_yaw: [-0.12 * scull, 0.12 * scull2],
        // Treading: the legs alternate, apart and slightly bent.
        leg_pitch: [0.10 + 0.20 * tread, 0.10 - 0.20 * tread2],
        leg_roll: [0.14 + 0.04 * tread, -0.14 - 0.04 * tread2],
    }
}

/// Low-health sneak: lower and curled further in than the ordinary sneak,
/// the right hand pressed against the chest and the left arm bracing, with a
/// slow tremor. Local player only (health is not readable for others).
fn low_sneak_pose(t: f32) -> ExtraPose {
    let tremor = (t * 0.07).sin();
    let shiver = (t * 1.45).sin();
    ExtraPose {
        root_y: 0.90 + 0.04 * tremor,
        root_x: 0.08 * tremor,
        root_pitch: 0.06 + 0.02 * tremor,
        root_roll: 0.035 * tremor + 0.012 * shiver,
        body_pitch: 0.22,
        body_roll: 0.03 * tremor,
        body_yaw: 0.04,
        body_y: 0.70,
        head_pitch: 0.26 + 0.03 * tremor,
        head_roll: 0.05 * tremor,
        head_yaw: -0.05,
        head_y: 0.55,
        // Right hand in to the chest, left arm bracing forward.
        arm_pitch: [-0.42, -0.28],
        arm_out: [-0.28, 0.18],
        arm_yaw: [0.24, -0.06],
        leg_pitch: [0.18, -0.14],
        leg_roll: [0.06, -0.06],
    }
}

/// Low-health crawling: slower, closer to the ground, the left arm dragging
/// under the chest instead of reaching, and a small shiver. Local player only
/// (health is not readable for others).
fn low_crawl_pose(t: f32) -> ExtraPose {
    let shiver = (t * 0.45).sin();
    let drag = (t * 0.30).sin();
    ExtraPose {
        root_y: 0.30 + 0.04 * drag,
        root_x: 0.04 * drag,
        root_pitch: 0.03,
        root_roll: 0.04 * shiver,
        body_pitch: 0.08,
        body_roll: 0.03 * shiver,
        body_yaw: 0.03 * drag,
        body_y: 0.28,
        head_pitch: 0.14 + 0.03 * drag,
        head_roll: 0.03 * shiver,
        head_yaw: 0.0,
        head_y: 0.0,
        // The left arm holds under the chest instead of reaching forward.
        arm_pitch: [0.0, 0.34 + 0.06 * drag],
        arm_out: [0.0, -0.20],
        arm_yaw: [0.0, 0.10],
        leg_pitch: [0.06 + 0.06 * drag, -0.04],
        leg_roll: [0.02, -0.03],
    }
}

/// The death layer's weights: `(death, alive)`. While a player is alive (or
/// the `death` switch is off) they are `(0, 1)` and nothing changes. Once
/// `death_time` is positive the ordinary layers fade out over the first three
/// ticks (`alive`) and the death settle pose comes in over the first eight
/// ticks (`death`), while vanilla's own tip-over runs for 20 ticks.
pub fn death_weights(enabled: bool, death_time: f32) -> (f32, f32) {
    if !enabled || death_time <= 0.0 {
        return (0.0, 1.0);
    }
    let t = death_time.max(0.0);
    let alive = 1.0 - smoothstep(0.0, 3.0, t);
    let death = smoothstep(0.5, 8.0, t);
    (death, alive)
}

/// A light dying settle pose on top of vanilla's tip-over, scaled by `death`
/// (0..1 from [`death_weights`]): the head lolls towards the main-arm side,
/// the torso curls and twists with the fall, one knee draws up, and the arms
/// loosen (the main arm falls back and out, the other folds forward). It is
/// deterministic: no age term, only the monotonic death weight.
fn apply_death_pose(p: &mut Parts, death: f32, main_arm_left: bool) {
    let d = death.clamp(0.0, 1.0);
    // The side the body settles towards: the main-arm side (+1 right, -1 left).
    let side = if main_arm_left { -1.0 } else { 1.0 };
    // Head lolls to the side and drops.
    p.head.x_rot += 0.20 * d;
    p.head.y_rot += 0.12 * side * d;
    p.head.z_rot += 0.14 * side * d;
    // Torso curls in, twists and sinks a little.
    p.body.x_rot += 0.10 * d;
    p.body.y_rot += 0.10 * side * d;
    p.body.z_rot += 0.06 * side * d;
    p.body.y += 0.30 * d;
    // One knee draws up (the main-arm side), the legs go slack and part.
    p.right_leg.x_rot += if side > 0.0 { 0.22 } else { 0.08 } * d;
    p.left_leg.x_rot += if side > 0.0 { 0.08 } else { 0.22 } * d;
    p.right_leg.z_rot += 0.08 * d;
    p.left_leg.z_rot -= 0.08 * d;
    // Arms loosen with the fall.
    let main_z = 0.18 * side * d;
    if main_arm_left {
        p.left_arm.x_rot += 0.10 * d;
        p.left_arm.z_rot += main_z;
        p.right_arm.x_rot -= 0.16 * d;
        p.right_arm.z_rot -= 0.05 * d;
    } else {
        p.right_arm.x_rot += 0.10 * d;
        p.right_arm.z_rot += main_z;
        p.left_arm.x_rot -= 0.16 * d;
        p.left_arm.z_rot += 0.05 * d;
    }
    p.root.x_rot += 0.04 * d;
}

/// Whether `layer` is a player body model this mod animates.
pub fn is_player_body(layer: &str) -> bool {
    layer == "minecraft:player#main" || layer == "minecraft:player_slim#main"
}

/// Applies the animation for one posed player model. Returns whether any part
/// was edited.
pub fn animate(model: &mut FrameModelPoseEdit, layer: &str, input: &Input, cfg: &Config) -> bool {
    if !cfg.enabled || !is_player_body(layer) {
        return false;
    }
    let Some(orig) = Parts::read(model) else {
        return false;
    };
    let mut p = orig;

    let standing = matches!(input.pose, Some(Pose::Standing) | None);
    let crouching = matches!(input.pose, Some(Pose::Crouching));
    let swimming = matches!(input.pose, Some(Pose::Swimming));
    let gliding = matches!(input.pose, Some(Pose::FallFlying));
    // Sleeping, riptide spin, long jump, dying... vanilla owns those poses.
    if !(standing || crouching || swimming || gliding) {
        return false;
    }
    let t = input.age;
    // Death: `death_time` > 0 (ticks since death, 0 alive) fades the ordinary
    // layers out over a few ticks and brings the settle pose in on top of
    // vanilla's own 20-tick tip-over.
    let (death, alive) = death_weights(cfg.death, input.death_time);

    // ---- swim / crawl / elytra: their own branch (vanilla swim pose is the
    // base; we add strokes, kicks, wing sweep) ---------------------------------
    if swimming || gliding {
        if swimming {
            let moving = smoothstep(0.05, 0.32, input.walk_speed.clamp(0.0, 1.0));
            if input.in_water {
                if cfg.swim {
                    let w = 0.55 + 0.45 * moving;
                    let ph = t * 0.38;
                    let (s, c) = (ph.sin(), ph.cos());
                    // Flutter kick and alternating arm sweep; body roll.
                    p.right_leg.x_rot += (0.30 * s + 0.10) * w;
                    p.left_leg.x_rot += (-0.30 * s + 0.10) * w;
                    if !input.using_item {
                        p.right_arm.x_rot += (-0.28 * c + 0.10) * w;
                        p.left_arm.x_rot += (0.28 * c + 0.10) * w;
                        p.right_arm.z_rot += 0.25 * w;
                        p.left_arm.z_rot -= 0.25 * w;
                    }
                    p.body.z_rot += 0.06 * s * w;
                    p.body.x_rot += 0.04 * c * w;
                    p.head.x_rot -= 0.10 * w;
                    p.head.y_rot += 0.05 * (t * 0.08).sin() * w;
                    p.root.z_rot += 0.03 * s * w;
                }
            } else if cfg.crawl {
                // Crawling on the ground with the swim pose: wriggle, reach
                // forward hand over hand, look ahead.
                // Low health slows the crawl and runs the low-crawl layer
                // below: closer to the ground, one arm dragging under the
                // chest, a small shiver (local player only).
                let low = if cfg.low_health && input.is_local {
                    smoothstep(0.35, 0.15, input.health_frac)
                } else {
                    0.0
                };
                let w = (0.55 + 0.45 * moving) * (1.0 - 0.35 * low);
                let ph = t * 0.34 + input.walk_pos * 0.15;
                let s = ph.sin();
                p.body.z_rot += 0.07 * s * w;
                p.body.x_rot += 0.05 * w;
                p.head.x_rot -= 0.20 * w;
                p.head.y_rot += 0.08 * (t * 0.07).sin() * w;
                if !input.using_item {
                    p.right_arm.x_rot += (-0.45 + 0.35 * s) * w;
                    p.left_arm.x_rot += (-0.45 - 0.35 * s) * w;
                    p.right_arm.z_rot += 0.20 * w;
                    p.left_arm.z_rot -= 0.20 * w;
                }
                p.right_leg.x_rot += 0.18 * s * w;
                p.left_leg.x_rot -= 0.18 * s * w;
                p.right_leg.z_rot += 0.10 * w;
                p.left_leg.z_rot -= 0.10 * w;
                p.root.y += 0.10 * s.abs() * w;
                if low > 0.0 {
                    apply_extra_pose(&mut p, &low_crawl_pose(t), low, !input.using_item);
                }
            }
        } else if gliding && cfg.elytra {
            // Elytra: arms swept back and out like wings, legs together, a
            // slow glide sway. The base transform already lies the body flat.
            if !input.using_item {
                p.right_arm.x_rot += 0.55;
                p.left_arm.x_rot += 0.55;
                p.right_arm.z_rot += 0.65;
                p.left_arm.z_rot -= 0.65;
            }
            p.right_leg.x_rot += 0.28;
            p.left_leg.x_rot += 0.28;
            p.right_leg.z_rot -= 0.04;
            p.left_leg.z_rot += 0.04;
            p.body.x_rot += 0.05;
            p.head.x_rot -= 0.10;
            p.root.z_rot += 0.05 * (t * 0.11).sin();
            p.root.x_rot += 0.03 * (t * 0.08 + 0.7).sin();
        }
        return finish_death(model, orig, p, cfg, death, alive, input.main_arm_left);
    }

    // ---- grounded (and airborne) standing / crouching states ------------------
    let climb = if cfg.climb && input.climbing && standing {
        1.0
    } else {
        0.0
    };
    let ride = if cfg.riding && input.riding { 1.0 } else { 0.0 };
    // Water layers: wading (in water, on the ground) and floating (in water,
    // off the ground, not in the swim pose). Computed before the other
    // weights so walk/run, idle, head, low health and landing can make room.
    let (wade, float) = water_weights(cfg.swim, input.in_water, input.on_ground, ride, climb);
    let sp = input.walk_speed.clamp(0.0, 1.0);
    let moving0 = smoothstep(0.05, 0.32, sp);
    // Sprinting is known for the local player from the host. For another
    // player we only see the limb speed, where 0.93 means sprinting.
    let sprint = if input.is_local {
        input.sprinting
    } else {
        sp > 0.93
    };
    let run = if sprint && moving0 > 0.0 { 1.0 } else { 0.0 };
    // A floating player is not walking a sneak: the float layer takes over
    // the body (and the arms while not using an item).
    let sneak = if crouching { 1.0 - 0.75 * float } else { 0.0 };
    // Low health: Silly Moves uses < 30 % health; we begin to blend at 35 %
    // and reach full low-health posture at 15 %. Only the local player's
    // health is readable.
    let low = if cfg.low_health && input.is_local {
        smoothstep(0.35, 0.15, input.health_frac)
    } else {
        0.0
    } * (1.0 - 0.8 * ride)
        * (1.0 - 0.55 * float);
    let hurt = if cfg.hurt {
        input.hurt.clamp(0.0, 1.0)
    } else {
        0.0
    };

    let air_ok = standing && !input.in_water && climb < 0.5 && ride < 0.5;
    let mut jump = 0.0f32;
    let mut fall = 0.0f32;
    if air_ok && !input.on_ground {
        jump = smoothstep(0.02, 0.30, input.velocity_y);
        fall = smoothstep(0.06, 0.65, -input.velocity_y);
    }
    let airborne = jump.max(fall);
    // The local player's on-ground flag comes from the host; other players'
    // is the fused `MobRender.on_ground` + velocity state from state.rs. A
    // state that owns the body (sneak, ride, climb, water, elytra) is always
    // grounded for walk/run/landing purposes.
    let grounded = input.on_ground || !air_ok;
    // Wading is a slower gait (the wade layer supplies its own steps) and
    // floating is not walking at all, so the walk/run layers are reduced.
    let moving = moving0
        * if grounded { 1.0 } else { 0.0 }
        * (1.0 - 0.80 * climb)
        * (1.0 - 0.90 * ride)
        * (1.0 - 0.55 * wade)
        * (1.0 - float);
    let land = if cfg.airborne && grounded && climb < 0.5 && ride < 0.5 {
        input.land.clamp(0.0, 1.0) * (1.0 - 0.55 * float) * (1.0 - 0.35 * wade)
    } else {
        0.0
    };

    // ---- item-use and swing layer weights -----------------------------------
    // The item-use layer adds head, torso and leg motion while the arm holding
    // the item keeps vanilla's use pose; a swing gets a much lighter
    // follow-through. Both are computed from the state weights above so they
    // mix with low health, hurt, airborne, locomotion, riding and climbing.
    let use_family = use_family(input.use_animation);
    let (use_upper, use_lower) = use_weights(
        input.using_item,
        cfg.item_use,
        input.use_ticks,
        ride,
        climb,
        airborne,
        low,
        hurt,
    );
    let use_side = use_arm_side(input.main_arm_left, input.use_hand);
    let free_right = free_arm_is_right(input.main_arm_left, input.use_hand);
    let (swing_upper, swing_lower) = swing_weights(
        input.swinging,
        cfg.attack,
        input.using_item,
        ride,
        climb,
        airborne,
        low,
        hurt,
    );
    let swing_side = if input.main_arm_left { -1.0 } else { 1.0 };

    // ---- idle: breathing, weight shift, arms hanging a little out ----------
    if cfg.idle {
        let iw = (1.0 - 0.65 * moving)
            * (1.0 - 0.80 * sneak)
            * (1.0 - 0.55 * low)
            * (1.0 - 0.85 * climb)
            * (1.0 - 0.45 * ride)
            * (1.0 - 0.70 * float)
            * (1.0 - 0.45 * wade);
        let breath = (t * 0.115).sin();
        let breath2 = (t * 0.115 + 0.9).sin();
        let sway = (t * 0.065).sin();
        let sway2 = (t * 0.045 + 1.7).sin();
        // Chest breathing: torso, head and arms rise and the chest expands.
        p.body.y += 0.22 * breath * iw;
        p.head.y += 0.18 * breath2 * iw;
        p.right_arm.y += 0.18 * breath * iw;
        p.left_arm.y += 0.18 * breath * iw;
        p.body.y_scale *= 1.0 + 0.012 * breath * iw;
        p.body.x_scale *= 1.0 + 0.015 * breath2 * iw;
        // Slow weight shift from side to side.
        p.root.z_rot += 0.030 * sway * iw;
        p.root.x_rot += 0.014 * sway2 * iw;
        p.root.x += 0.35 * sway * iw;
        // Arms hang slightly out and drift with the breath.
        p.right_arm.z_rot += (0.06 + 0.035 * breath) * iw;
        p.left_arm.z_rot -= (0.06 + 0.035 * breath2) * iw;
        p.right_arm.x_rot += 0.05 * (t * 0.115 + 0.7).sin() * iw;
        p.left_arm.x_rot += 0.05 * (t * 0.115 + 2.1).sin() * iw;
        p.right_leg.z_rot += 0.015 * sway * iw;
        p.left_leg.z_rot -= 0.015 * sway * iw;
    }

    // ---- head: idle look-around, small tilts; still and subtle while moving --
    if cfg.head {
        // While an item is in use the head looks around less: the item-use
        // layer owns the head, and the vanilla arm poses of the bow, spyglass
        // and horn follow the head, so a steady head keeps the hand aligned.
        let head_calm = match use_family {
            UseFamily::Spyglass => 1.0,
            UseFamily::Aim | UseFamily::Drink | UseFamily::TootHorn => 0.85,
            _ => 0.70,
        };
        let hw = (0.35 + 0.65 * (1.0 - moving0))
            * (1.0 - 0.45 * sneak)
            * (1.0 - 0.5 * low)
            * (1.0 - 0.80 * climb)
            * (1.0 - 0.5 * ride)
            * (1.0 - head_calm * use_upper)
            * (1.0 - 0.55 * float)
            * (1.0 - 0.35 * wade);
        p.head.y_rot += (0.10 * (t * 0.052).sin() + 0.035 * (t * 0.16 + 0.7).sin()) * hw;
        p.head.x_rot += (0.045 * (t * 0.075 + 0.4).sin() + 0.02 * (t * 0.19).sin()) * hw;
        p.head.z_rot += 0.05 * (t * 0.048 + 1.2).sin() * hw;
    }

    // ---- walk / run: bigger arm swing, stride, bounce, lean, torso twist ----
    let p0 = input.walk_pos * 0.6662;
    let (c, s) = (p0.cos(), p0.sin());
    if cfg.locomotion && moving > 0.001 && sneak < 0.999 {
        let lw = moving * (1.0 - 0.5 * low) * (1.0 - 0.30 * sneak);
        // Base already swings legs ±1.4·sp and arms ±1.0·sp; we amplify and
        // stylize on top of that.
        let leg_extra = (0.26 + 0.42 * run) * lw;
        let arm_extra = (0.52 + 0.86 * run) * lw;
        p.right_leg.x_rot += c * leg_extra;
        p.left_leg.x_rot -= c * leg_extra;
        p.right_leg.z_rot += (0.02 + 0.05 * run) * lw;
        p.left_leg.z_rot -= (0.02 + 0.05 * run) * lw;
        if !input.using_item {
            p.right_arm.x_rot += -c * arm_extra;
            p.left_arm.x_rot += c * arm_extra;
            p.right_arm.z_rot += (0.08 + 0.20 * run) * lw + 0.04 * c * lw;
            p.left_arm.z_rot -= (0.08 + 0.20 * run) * lw + 0.04 * c * lw;
            // Shortening the arm a little from the shoulder reads as a bent
            // elbow when the arm is also swung forward (run).
            let bend = 1.0 - 0.14 * run * lw;
            p.right_arm.y_scale *= bend;
            p.left_arm.y_scale *= bend;
        }
        // Bounce: lowest when the legs are apart (|cos| = 1), highest when
        // they pass. A whole-model lift, so feet leave the ground a little.
        let bounce = -(c.abs() - 0.45) * (1.0 + 1.0 * run) * lw;
        p.root.y += 0.62 * bounce;
        // Hip sway and weight shift.
        p.root.z_rot += (0.035 + 0.025 * run) * s * lw;
        p.root.x += (0.55 + 0.35 * run) * s * lw;
        p.body.z_rot += 0.04 * s * lw * (1.0 + 0.5 * run);
        // Shoulders twist against the legs; the head counter-turns a little.
        let twist = 0.13 * s * lw * (1.0 + 0.3 * run);
        p.body.y_rot += twist;
        p.head.y_rot -= twist * 0.55;
        // Upper-body lean into the movement.
        let lean = (0.055 + 0.075 * run) * lw;
        p.body.x_rot += lean;
        p.head.x_rot += lean * 0.6;
        if !input.using_item {
            p.right_arm.x_rot += lean * 0.6;
            p.left_arm.x_rot += lean * 0.6;
        }
        // Head follows the steps.
        p.head.y += 0.22 * (c.abs() - 0.5) * lw * (1.0 + 0.5 * run);
        p.head.x_rot += 0.05 * (2.0 * p0).cos() * lw;
        p.head.z_rot += 0.03 * s * lw;
    }

    // ---- sneak: hunched, hands forward, sneaky sway --------------------------
    if cfg.sneak && sneak > 0.0 && climb < 0.5 && ride < 0.5 {
        let sw = sneak * (1.0 - 0.5 * low);
        p.body.x_rot += 0.16 * sw;
        p.head.x_rot += 0.08 * sw;
        p.body.y += 0.35 * sw;
        p.head.y += 0.35 * sw;
        if !input.using_item {
            p.right_arm.x_rot -= 0.42 * sw * (1.0 - 0.6 * moving);
            p.left_arm.x_rot -= 0.42 * sw * (1.0 - 0.6 * moving);
            p.right_arm.z_rot += 0.16 * sw;
            p.left_arm.z_rot -= 0.16 * sw;
            p.right_arm.y_scale *= 1.0 - 0.10 * sw;
            p.left_arm.y_scale *= 1.0 - 0.10 * sw;
            if moving > 0.001 && cfg.locomotion {
                p.right_arm.x_rot += -c * 0.32 * moving * sw;
                p.left_arm.x_rot += c * 0.32 * moving * sw;
            }
        }
        p.root.z_rot += 0.022 * (t * 0.075).sin() * sw;
        p.head.y_rot += 0.07 * (t * 0.09 + 0.5).sin() * sw;
        p.head.z_rot += 0.03 * (t * 0.06 + 1.0).sin() * sw;
        p.root.y += 0.30 * (c.abs() - 0.5) * moving * sw;
    }

    // ---- low health: slouch, hand on chest, trembling -----------------------
    if low > 0.0 && cfg.low_health {
        let lo = low;
        // Torso and head sink (feet stay put); body hunches forward.
        p.body.x_rot += 0.16 * lo;
        p.body.y += 1.3 * lo;
        p.head.y += 1.5 * lo;
        p.right_arm.y += 1.2 * lo;
        p.left_arm.y += 1.2 * lo;
        p.head.x_rot += 0.20 * lo;
        p.head.z_rot += 0.10 * lo * (t * 0.07).sin();
        if !input.using_item {
            // The right hand clutches the chest; the left arm hangs limp.
            p.right_arm.x_rot -= (0.95 + 0.10 * (t * 0.11).sin()) * lo;
            p.right_arm.z_rot -= 0.55 * lo;
            p.right_arm.y_rot += 0.35 * lo;
            p.right_arm.y_scale *= 1.0 - 0.12 * lo;
            p.left_arm.x_rot += 0.22 * lo;
            p.left_arm.z_rot -= 0.08 * lo;
        }
        // Knees give a little; the stance is uneven.
        p.right_leg.x_rot += 0.14 * lo;
        p.left_leg.x_rot -= 0.10 * lo;
        p.right_leg.z_rot += 0.04 * lo;
        p.left_leg.z_rot -= 0.04 * lo;
        // Trembling and heavy breathing.
        p.root.z_rot += (0.035 * (t * 0.06).sin() + 0.012 * (t * 1.55).sin()) * lo;
        p.root.x_rot += (0.06 + 0.015 * (t * 0.09).sin()) * lo;
        p.body.y_scale *= 1.0 + 0.02 * (t * 0.16).sin() * lo;
    }

    // ---- low-health sneak: lower, curled, guarding the chest ----------------
    // Only the local player's health is readable; the ordinary sneak layer
    // already runs above, this adds the extra curl, drop, chest guard and
    // tremor on top of it (and on top of the low-health layer).
    let low_sneak = low * sneak;
    if cfg.low_health && cfg.sneak && low_sneak > 0.001 {
        apply_extra_pose(&mut p, &low_sneak_pose(t), low_sneak, !input.using_item);
    }

    // ---- climb: hands reaching up alternately, knees stepping, body bob -----
    if cfg.climb && climb > 0.0 {
        let cl = climb;
        let ph = t * 0.42;
        let s = ph.sin();
        p.body.x_rot += 0.06 * cl;
        p.body.y += 0.2 * cl;
        p.head.x_rot -= 0.18 * cl;
        p.head.y_rot += 0.06 * (t * 0.09).sin() * cl;
        if !input.using_item {
            // Arms reach up in front of the body, alternating; slightly inward.
            p.right_arm.x_rot += (-2.25 + 0.38 * s) * cl;
            p.left_arm.x_rot += (-2.25 - 0.38 * s) * cl;
            p.right_arm.z_rot -= 0.18 * cl;
            p.left_arm.z_rot += 0.18 * cl;
        }
        // Legs step alternately, knees forward.
        p.right_leg.x_rot += (-0.55 - 0.38 * s) * cl;
        p.left_leg.x_rot += (-0.55 + 0.38 * s) * cl;
        p.right_leg.z_rot += 0.05 * cl;
        p.left_leg.z_rot -= 0.05 * cl;
        p.root.y += 0.35 * s * cl;
    }

    // ---- ride: passenger posture (when the base did not apply it) and sway --
    if cfg.riding && ride > 0.0 && climb < 0.5 {
        let r = ride;
        // The local player's base already lays the legs forward for a passenger
        // (`HumanoidModel` passenger branch); tracked other players may not
        // get that pose, so add it only when the legs are still hanging.
        let base_riding = p.right_leg.x_rot < -0.9 && p.left_leg.x_rot < -0.9;
        if !base_riding {
            p.right_leg.x_rot -= 1.414 * r;
            p.left_leg.x_rot -= 1.414 * r;
            p.right_leg.y_rot += 0.314 * r;
            p.left_leg.y_rot -= 0.314 * r;
            p.right_leg.z_rot += 0.079 * r;
            p.left_leg.z_rot -= 0.079 * r;
            if !input.using_item {
                p.right_arm.x_rot -= 0.628 * r;
                p.left_arm.x_rot -= 0.628 * r;
            }
        }
        // Gentle seat sway and a little bounce with the mount.
        p.root.z_rot += 0.018 * (t * 0.14).sin() * r;
        p.root.y += 0.12 * (t * 0.18 + 0.6).sin() * r;
        p.body.x_rot += 0.03 * r;
    }

    // ---- water: wading (in water, on the ground) and floating (in water, off
    // the ground, not in the swim pose) ---------------------------------------
    // The swim pose has its own branch above. Wading: slower high steps with
    // balancing arms; floating: slow sculling arms, treading legs and a gentle
    // bob. Both are damped by riding and climbing and skipped when the `swim`
    // group is off; the arms are skipped while an item is in use (the used
    // arm stays with vanilla's use pose, the item-use layer still adds head
    // and torso motion). Other players get the same layers from their synced
    // water flag and fused ground state.
    if cfg.swim && wade > 0.0 {
        let wade_moving = moving0 * (1.0 - 0.80 * climb) * (1.0 - 0.90 * ride);
        apply_extra_pose(
            &mut p,
            &wade_pose(t, input.walk_pos, wade_moving),
            wade,
            !input.using_item,
        );
    }
    if cfg.swim && float > 0.0 {
        apply_extra_pose(&mut p, &float_pose(t), float, !input.using_item);
    }

    // ---- airborne: jump, fall, landing --------------------------------------
    if cfg.airborne {
        if jump > 0.0 {
            let j = jump;
            if !input.using_item {
                p.right_arm.x_rot -= 1.05 * j;
                p.left_arm.x_rot -= 1.05 * j;
                p.right_arm.z_rot += 0.45 * j;
                p.left_arm.z_rot -= 0.45 * j;
            }
            p.body.x_rot -= 0.10 * j;
            p.head.x_rot -= 0.12 * j;
            p.right_leg.x_rot -= 0.42 * j;
            p.left_leg.x_rot -= 0.28 * j;
            p.right_leg.z_rot += 0.06 * j;
            p.left_leg.z_rot -= 0.06 * j;
            p.root.y += 0.15 * j;
        }
        if fall > 0.0 {
            let f = fall;
            // Arms out wide, flailing a little; legs apart.
            let flail = (t * 0.55).sin();
            let flail2 = (t * 0.47 + 1.0).sin();
            if !input.using_item {
                p.right_arm.x_rot -= (0.35 + 0.20 * flail2) * f;
                p.left_arm.x_rot -= (0.35 - 0.20 * flail2) * f;
                p.right_arm.z_rot += (0.95 + 0.18 * flail) * f;
                p.left_arm.z_rot -= (0.95 - 0.18 * flail) * f;
            }
            p.body.x_rot += 0.12 * f;
            p.head.x_rot -= 0.08 * f;
            p.right_leg.x_rot += 0.30 * f;
            p.left_leg.x_rot -= 0.20 * f;
            p.right_leg.z_rot += 0.14 * f;
            p.left_leg.z_rot -= 0.14 * f;
            p.root.z_rot += 0.04 * flail2 * f;
            p.root.x_rot += 0.04 * f;
        }
        if land > 0.0 {
            let l = land;
            // Squash: torso, head and arms drop while the feet stay planted.
            p.body.y += 1.7 * l;
            p.head.y += 1.7 * l;
            p.right_arm.y += 1.5 * l;
            p.left_arm.y += 1.5 * l;
            p.body.x_rot += 0.16 * l;
            p.head.x_rot += 0.10 * l;
            if !input.using_item {
                p.right_arm.x_rot += 0.25 * l;
                p.left_arm.x_rot += 0.25 * l;
                p.right_arm.z_rot += 0.10 * l;
                p.left_arm.z_rot -= 0.10 * l;
            }
            p.right_leg.z_rot += 0.06 * l;
            p.left_leg.z_rot -= 0.06 * l;
        }
    }

    // ---- hurt: recoil, guard up, one foot back -------------------------------
    if hurt > 0.0 {
        let h = hurt;
        p.body.x_rot -= 0.16 * h;
        p.head.x_rot -= 0.14 * h;
        p.head.z_rot += 0.08 * h;
        p.root.x_rot -= 0.03 * h;
        p.root.z_rot += 0.04 * h;
        if !input.using_item {
            let guard = 1.0 - 0.6 * ride;
            p.right_arm.x_rot -= 0.32 * h * guard;
            p.left_arm.x_rot -= 0.28 * h * guard;
            p.right_arm.z_rot += 0.35 * h * guard;
            p.left_arm.z_rot -= 0.35 * h * guard;
        }
        p.right_leg.x_rot += 0.10 * h;
        p.left_leg.x_rot -= 0.08 * h;
    }

    // ---- item use: eat / drink / block / aim / spyglass / horn / brush ------
    // The arms stay with vanilla's use pose (and the item's own arm_pose
    // declaration); this layer adds the body language: head, torso, a small
    // stance on the legs and, for one-handed uses, a very light compensation
    // on the free arm.
    if use_upper > 0.0 || use_lower > 0.0 {
        let pose = use_pose(use_family, t, use_side);
        apply_use_pose(&mut p, &pose, use_upper, use_lower, free_right);
    }

    // ---- swing: light torso and head follow-through --------------------------
    // The arm swing and the base model's swing answer stay vanilla; only the
    // torso leans into the blow and the head keeps its focus.
    if swing_upper > 0.0 || swing_lower > 0.0 {
        let pose = attack_pose(t, swing_side);
        apply_use_pose(&mut p, &pose, swing_upper, swing_lower, true);
    }

    finish_death(model, orig, p, cfg, death, alive, input.main_arm_left)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zero_pose() -> PartPose {
        PartPose::offset_and_rotation(0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
    }

    fn zero_parts() -> Parts {
        Parts {
            root: zero_pose(),
            head: zero_pose(),
            body: zero_pose(),
            right_arm: zero_pose(),
            left_arm: zero_pose(),
            right_leg: zero_pose(),
            left_leg: zero_pose(),
        }
    }

    #[test]
    fn every_use_animation_has_its_family() {
        use UseAnimation::*;
        let cases = [
            (None, UseFamily::Generic),
            (Eat, UseFamily::Eat),
            (Drink, UseFamily::Drink),
            (Block, UseFamily::Block),
            (Bow, UseFamily::Aim),
            (Crossbow, UseFamily::Aim),
            (Trident, UseFamily::Aim),
            (Spear, UseFamily::Aim),
            (Spyglass, UseFamily::Spyglass),
            (TootHorn, UseFamily::TootHorn),
            (Brush, UseFamily::Brush),
            (Bundle, UseFamily::Generic),
        ];
        for (animation, family) in cases {
            assert_eq!(use_family(animation), family, "{animation:?}");
        }
    }

    #[test]
    fn the_using_arm_side_and_the_free_arm_follow_handedness() {
        // Right-handed: main arm is right, off arm is left.
        assert_eq!(use_arm_side(false, Some(Hand::Main)), 1.0);
        assert!(!free_arm_is_right(false, Some(Hand::Main)));
        assert_eq!(use_arm_side(false, Some(Hand::Off)), -1.0);
        assert!(free_arm_is_right(false, Some(Hand::Off)));
        // Unknown hand: the main arm is assumed.
        assert_eq!(use_arm_side(false, None), 1.0);
        assert!(!free_arm_is_right(false, None));
        // Left-handed: main arm is left, off arm is right.
        assert_eq!(use_arm_side(true, Some(Hand::Main)), -1.0);
        assert!(free_arm_is_right(true, Some(Hand::Main)));
        assert_eq!(use_arm_side(true, Some(Hand::Off)), 1.0);
        assert!(!free_arm_is_right(true, Some(Hand::Off)));
        assert_eq!(use_arm_side(true, None), -1.0);
        assert!(free_arm_is_right(true, None));
    }

    #[test]
    fn use_weights_ramp_in_then_mix_with_the_body_states() {
        // Off when the config switch is off, when not using or at tick zero.
        assert_eq!(
            use_weights(false, true, 5, 0.0, 0.0, 0.0, 0.0, 0.0),
            (0.0, 0.0)
        );
        assert_eq!(
            use_weights(true, false, 5, 0.0, 0.0, 0.0, 0.0, 0.0),
            (0.0, 0.0)
        );
        assert_eq!(
            use_weights(true, true, 0, 0.0, 0.0, 0.0, 0.0, 0.0),
            (0.0, 0.0)
        );
        assert_eq!(
            use_weights(true, true, -3, 0.0, 0.0, 0.0, 0.0, 0.0),
            (0.0, 0.0)
        );
        // Eases in over the first two ticks and then stays at full strength.
        let (u1, l1) = use_weights(true, true, 1, 0.0, 0.0, 0.0, 0.0, 0.0);
        assert!((u1 - 0.5).abs() < 1e-6 && (l1 - 0.5).abs() < 1e-6);
        for ticks in [2, 3, 10, 72000] {
            assert_eq!(
                use_weights(true, true, ticks, 0.0, 0.0, 0.0, 0.0, 0.0),
                (1.0, 1.0)
            );
        }
        // Riding and climbing hold the legs back, not the upper body.
        let (u, l) = use_weights(true, true, 9, 1.0, 0.0, 0.0, 0.0, 0.0);
        assert_eq!(u, 1.0);
        assert!((l - 0.15).abs() < 1e-6);
        let (u, l) = use_weights(true, true, 9, 0.0, 1.0, 0.0, 0.0, 0.0);
        assert_eq!(u, 1.0);
        assert!((l - 0.30).abs() < 1e-6);
        // Low health and hurt damp the upper body only.
        let (u, l) = use_weights(true, true, 9, 0.0, 0.0, 0.0, 1.0, 0.0);
        assert!((u - 0.55).abs() < 1e-6 && l == 1.0);
        let (u, l) = use_weights(true, true, 9, 0.0, 0.0, 0.0, 0.0, 1.0);
        assert!((u - 0.60).abs() < 1e-6 && l == 1.0);
        // Being airborne damps both, the upper body less.
        let (u, l) = use_weights(true, true, 9, 0.0, 0.0, 1.0, 0.0, 0.0);
        assert!((u - 0.65).abs() < 1e-6 && (l - 0.55).abs() < 1e-6);
        // All combined stays inside 0..1.
        let (u, l) = use_weights(true, true, 9, 0.7, 0.4, 0.5, 0.8, 0.3);
        assert!((0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&l));
        assert!(u > 0.0 && l > 0.0);
    }

    #[test]
    fn swing_weights_skip_while_using_and_mix_with_the_body_states() {
        assert_eq!(
            swing_weights(false, true, false, 0.0, 0.0, 0.0, 0.0, 0.0),
            (0.0, 0.0)
        );
        assert_eq!(
            swing_weights(true, false, false, 0.0, 0.0, 0.0, 0.0, 0.0),
            (0.0, 0.0)
        );
        // An item in use owns the pose: no swing layer on top of it.
        assert_eq!(
            swing_weights(true, true, true, 0.0, 0.0, 0.0, 0.0, 0.0),
            (0.0, 0.0)
        );
        assert_eq!(
            swing_weights(true, true, false, 0.0, 0.0, 0.0, 0.0, 0.0),
            (1.0, 1.0)
        );
        let (u, l) = swing_weights(true, true, false, 1.0, 0.0, 0.0, 0.0, 0.0);
        assert!((u - 0.15).abs() < 1e-6 && (l - 0.15).abs() < 1e-6);
        let (u, l) = swing_weights(true, true, false, 0.0, 0.0, 0.0, 1.0, 1.0);
        assert!((u - 0.36).abs() < 1e-6 && l == 1.0);
    }

    #[test]
    fn item_use_poses_are_deterministic_and_shaped_by_family() {
        use UseFamily::*;
        let families = [Eat, Drink, Block, Aim, Spyglass, TootHorn, Brush, Generic];
        for f in families {
            assert_eq!(use_pose(f, 13.7, 1.0), use_pose(f, 13.7, 1.0), "{f:?}");
            // The stance mirrors with the using arm: the two legs swap roles.
            let r = use_pose(f, 13.7, 1.0);
            let l = use_pose(f, 13.7, -1.0);
            assert!(
                (r.right_leg_pitch + l.right_leg_pitch).abs() < 1e-6,
                "{f:?}"
            );
            assert!((r.left_leg_pitch + l.left_leg_pitch).abs() < 1e-6, "{f:?}");
            assert!((r.body_yaw + l.body_yaw).abs() < 1e-6, "{f:?}");
            // Legs are spread in every stance.
            assert!(r.right_leg_roll > 0.0 && r.left_leg_roll < 0.0, "{f:?}");
        }

        // Eat: head down with a chewing rhythm that moves the head over time.
        let a = use_pose(Eat, 0.0, 1.0);
        let b = use_pose(Eat, std::f32::consts::PI, 1.0);
        assert!(a.head_pitch > 0.1 && a.body_pitch > 0.0 && a.head_drop > 0.0);
        assert!((a.head_drop - b.head_drop).abs() > 0.1);
        assert!((a.head_pitch - b.head_pitch).abs() > 0.03);
        // The chewing rhythm stays a rhythm: same age, same pose.
        assert_eq!(a, use_pose(Eat, 0.0, 1.0));

        // Drink: head and chest back, a sway that stays gentle.
        let d = use_pose(Drink, 5.0, 1.0);
        assert!(d.head_pitch < -0.1 && d.body_pitch < -0.05 && d.body_drop < 0.0);
        assert!(d.body_roll.abs() < 0.05);

        // Block: a low braced guard with the shield-side foot forward and the
        // free (weapon) arm left alone.
        let b = use_pose(Block, 7.0, 1.0);
        assert!(b.body_drop > 0.5 && b.head_drop > 0.4);
        assert!(b.right_leg_pitch < 0.0 && b.left_leg_pitch > 0.0);
        assert_eq!(b.free_arm_out, 0.0);
        assert_eq!(b.free_arm_pitch, 0.0);

        // Aim: side lean toward the using arm, head counter-tilted, the bow
        // side (off arm) foot forward, no arm compensation, slow breathing.
        let a = use_pose(Aim, 0.0, 1.0);
        let a2 = use_pose(Aim, 13.0, 1.0);
        assert!(a.body_roll > 0.0 && a.head_roll < 0.0 && a.body_yaw > 0.0);
        assert!(a.right_leg_pitch > 0.0 && a.left_leg_pitch < 0.0);
        assert_eq!(a.free_arm_out, 0.0);
        assert_eq!(a.free_arm_pitch, 0.0);
        assert!((a.body_drop - a2.body_drop).abs() > 1e-4);

        // Spyglass: the head stays level (no yaw or roll, a breath of pitch),
        // the body leans forward.
        let s = use_pose(Spyglass, 3.0, 1.0);
        assert!(s.head_yaw.abs() < 1e-6 && s.head_roll.abs() < 1e-6);
        assert!(s.head_pitch.abs() <= 0.005);
        assert!(s.body_pitch > 0.05 && s.body_drop > 0.0);
        assert!(s.free_arm_out > 0.0);

        // TootHorn: head up, chest lifted, torso leaning back.
        let h = use_pose(TootHorn, 4.0, 1.0);
        assert!(h.head_pitch < -0.1 && h.body_pitch < -0.05);
        assert!(h.body_drop < 0.0 && h.head_drop < 0.0);
        assert!(h.root_pitch < 0.0);

        // Brush: bent forward with head down and a stroke that moves the torso.
        let b = use_pose(Brush, 2.0, 1.0);
        // A quarter cycle later the stroke (sin(0.40 * t)) is at its opposite end.
        let b2 = use_pose(Brush, 3.0 * std::f32::consts::FRAC_PI_2 / 0.40, 1.0);
        assert!(b.head_pitch > 0.1 && b.body_pitch > 0.1 && b.body_drop > 0.2);
        assert!((b.body_yaw - b2.body_yaw).abs() > 0.05);
        assert!((b.root_shift - b2.root_shift).abs() > 0.04);

        // Generic: light and non-zero, never dramatic.
        let g = use_pose(Generic, 6.0, 1.0);
        assert!(g.body_pitch > 0.0 && g.body_pitch < 0.1);
        assert!(g.head_pitch > 0.0 && g.head_pitch < 0.1);
        assert!(g.body_drop > 0.0 && g.body_drop < 0.3);
        assert!(g.free_arm_out > 0.0);
    }

    #[test]
    fn the_use_layer_never_touches_the_arm_holding_the_item() {
        // Right-handed main-hand use: the free arm is the left one.
        let mut p = zero_parts();
        let pose = use_pose(UseFamily::Eat, 10.0, 1.0);
        apply_use_pose(
            &mut p,
            &pose,
            1.0,
            1.0,
            free_arm_is_right(false, Some(Hand::Main)),
        );
        assert_eq!(p.right_arm.x_rot, 0.0);
        assert_eq!(p.right_arm.y_rot, 0.0);
        assert_eq!(p.right_arm.z_rot, 0.0);
        assert_eq!(p.right_arm.x, 0.0);
        assert!(p.left_arm.x_rot != 0.0);
        assert!(p.left_arm.z_rot < 0.0);
        // The head, torso and legs did move.
        assert!(p.head.x_rot > 0.0 && p.body.x_rot > 0.0);
        assert!(p.right_leg.z_rot > 0.0 && p.left_leg.z_rot < 0.0);

        // Left-handed main-hand use: the free arm is the right one.
        let mut p = zero_parts();
        apply_use_pose(
            &mut p,
            &pose,
            1.0,
            1.0,
            free_arm_is_right(true, Some(Hand::Main)),
        );
        assert_eq!(p.left_arm.x_rot, 0.0);
        assert_eq!(p.left_arm.z_rot, 0.0);
        assert!(p.right_arm.x_rot != 0.0 && p.right_arm.z_rot > 0.0);

        // Two-handed uses (aiming, blocking) leave both arms untouched.
        for (family, hand) in [
            (UseFamily::Aim, Some(Hand::Main)),
            (UseFamily::Aim, Some(Hand::Off)),
            (UseFamily::Block, Some(Hand::Off)),
        ] {
            let mut p = zero_parts();
            let pose = use_pose(family, 8.0, use_arm_side(false, hand));
            apply_use_pose(&mut p, &pose, 1.0, 1.0, free_arm_is_right(false, hand));
            assert_eq!(p.right_arm.x_rot, 0.0, "{family:?} {hand:?}");
            assert_eq!(p.right_arm.z_rot, 0.0, "{family:?} {hand:?}");
            assert_eq!(p.left_arm.x_rot, 0.0, "{family:?} {hand:?}");
            assert_eq!(p.left_arm.z_rot, 0.0, "{family:?} {hand:?}");
        }
    }

    #[test]
    fn the_use_layer_scales_upper_and_lower_parts_separately() {
        let pose = use_pose(UseFamily::Eat, 9.0, 1.0);
        // Upper body only: legs and root stance stay at the vanilla pose.
        let mut p = zero_parts();
        apply_use_pose(&mut p, &pose, 1.0, 0.0, false);
        assert!(p.head.x_rot > 0.0 && p.body.x_rot > 0.0);
        assert_eq!(p.right_leg.x_rot, 0.0);
        assert_eq!(p.left_leg.x_rot, 0.0);
        assert_eq!(p.right_leg.z_rot, 0.0);
        assert_eq!(p.root.x, 0.0);
        // Legs only: head and torso stay at the vanilla pose.
        let mut p = zero_parts();
        apply_use_pose(&mut p, &pose, 0.0, 1.0, false);
        assert_eq!(p.head.x_rot, 0.0);
        assert_eq!(p.body.x_rot, 0.0);
        assert_eq!(p.body.y, 0.0);
        assert!(p.right_leg.z_rot > 0.0 && p.left_leg.z_rot < 0.0);
        // Half weight is exactly half the delta.
        let mut half = zero_parts();
        apply_use_pose(&mut half, &pose, 0.5, 0.5, false);
        let mut full = zero_parts();
        apply_use_pose(&mut full, &pose, 1.0, 1.0, false);
        assert!((full.head.x_rot * 0.5 - half.head.x_rot).abs() < 1e-6);
        assert!((full.right_leg.z_rot * 0.5 - half.right_leg.z_rot).abs() < 1e-6);
    }

    #[test]
    fn death_weights_fade_the_living_layers_out_and_bring_the_settle_in() {
        // Alive or switched off: nothing changes.
        assert_eq!(death_weights(true, 0.0), (0.0, 1.0));
        assert_eq!(death_weights(true, -2.0), (0.0, 1.0));
        assert_eq!(death_weights(false, 5.0), (0.0, 1.0));
        // Just died: the living layers are still mostly on, the settle pose
        // is only starting.
        let (d1, a1) = death_weights(true, 1.0);
        assert!(d1 > 0.0 && d1 < 0.2);
        assert!(a1 > 0.5 && a1 < 1.0);
        // A couple of ticks later the living layers are gone while the death
        // pose is well in; by tick 8 it is complete and stays complete.
        let (d3, a3) = death_weights(true, 3.0);
        assert!(a3 == 0.0);
        assert!(d3 > 0.0 && d3 < 1.0);
        let (d8, a8) = death_weights(true, 8.0);
        assert_eq!((d8, a8), (1.0, 0.0));
        assert_eq!(death_weights(true, 20.0), (1.0, 0.0));
        // Monotonic: the settle only comes in, the living layers only fade.
        let mut prev = (0.0, 1.0);
        for i in 1..=20 {
            let cur = death_weights(true, i as f32 * 0.5);
            assert!(cur.0 >= prev.0, "death weight must not fall at {i}");
            assert!(cur.1 <= prev.1, "alive weight must not rise at {i}");
            assert!((0.0..=1.0).contains(&cur.0) && (0.0..=1.0).contains(&cur.1));
            prev = cur;
        }
    }

    #[test]
    fn the_death_pose_settles_to_the_main_arm_side_and_is_deterministic() {
        // At weight zero nothing moves.
        let mut p = zero_parts();
        apply_death_pose(&mut p, 0.0, false);
        assert_eq!(p.list(), zero_parts().list());

        // Right-handed: the head lolls right, the right arm falls back and
        // out, the left arm folds forward, the right knee draws up more.
        let mut r = zero_parts();
        apply_death_pose(&mut r, 1.0, false);
        let mut r2 = zero_parts();
        apply_death_pose(&mut r2, 1.0, false);
        assert_eq!(r.list(), r2.list(), "deterministic in the death weight");
        assert!(r.head.x_rot > 0.0 && r.head.y_rot > 0.0 && r.head.z_rot > 0.0);
        assert!(r.body.x_rot > 0.0 && r.body.y > 0.0);
        assert!(r.right_arm.x_rot > 0.0 && r.right_arm.z_rot > 0.0);
        assert!(r.left_arm.x_rot < 0.0 && r.left_arm.z_rot > 0.0);
        assert!(r.right_leg.x_rot > r.left_leg.x_rot);
        assert!(r.right_leg.x_rot > 0.0 && r.left_leg.z_rot < 0.0);

        // Left-handed mirrors the side: head lolls left, the left arm falls
        // out, the left knee draws up more.
        let mut l = zero_parts();
        apply_death_pose(&mut l, 1.0, true);
        assert!(l.head.y_rot < 0.0 && l.head.z_rot < 0.0);
        assert!(l.left_arm.x_rot > 0.0 && l.left_arm.z_rot < 0.0);
        assert!(l.right_arm.x_rot < 0.0 && l.right_arm.z_rot < 0.0);
        assert!(l.left_leg.x_rot > l.right_leg.x_rot);

        // Half weight is half the settle.
        let mut h = zero_parts();
        apply_death_pose(&mut h, 0.5, false);
        assert!((h.head.x_rot * 2.0 - r.head.x_rot).abs() < 1e-6);
        assert!((h.right_leg.x_rot * 2.0 - r.right_leg.x_rot).abs() < 1e-6);
    }

    #[test]
    fn the_swing_layer_is_light_and_follows_the_main_arm_side() {
        let a = attack_pose(4.0, 1.0);
        assert_eq!(a, attack_pose(4.0, 1.0));
        // Much lighter than the item-use layer.
        assert!(a.body_pitch > 0.0 && a.body_pitch < 0.08);
        assert!(a.head_pitch < 0.0 && a.head_pitch > -0.05);
        assert!(a.body_drop > 0.0 && a.body_drop < 0.2);
        // Torso twists toward the swinging arm; the head counter-turns.
        assert!(a.body_yaw > 0.0 && a.head_yaw < 0.0);
        let b = attack_pose(4.0, -1.0);
        assert!((a.body_yaw + b.body_yaw).abs() < 1e-6);
        assert!((a.head_yaw + b.head_yaw).abs() < 1e-6);
        // The swinging-side foot is forward, and no arm is compensated.
        assert!(a.right_leg_pitch < 0.0 && a.left_leg_pitch > 0.0);
        assert_eq!(a.free_arm_out, 0.0);
        assert_eq!(a.free_arm_pitch, 0.0);
        // At zero weight nothing would be applied at all.
        let mut p = zero_parts();
        apply_use_pose(&mut p, &a, 0.0, 0.0, true);
        assert!(p.list().iter().all(|pose| *pose == zero_pose()));
    }

    #[test]
    fn water_weights_pick_wading_or_floating_and_are_damped() {
        // Not in water, or the swim group off: neither layer runs.
        assert_eq!(water_weights(true, false, true, 0.0, 0.0), (0.0, 0.0));
        assert_eq!(water_weights(false, true, true, 0.0, 0.0), (0.0, 0.0));
        // In water on the ground: wading only. In water off the ground (not
        // in the swim pose, which has its own branch): floating only.
        assert_eq!(water_weights(true, true, true, 0.0, 0.0), (1.0, 0.0));
        assert_eq!(water_weights(true, true, false, 0.0, 0.0), (0.0, 1.0));
        // Riding and climbing damp both.
        let (wade, float) = water_weights(true, true, true, 1.0, 0.0);
        assert!((wade - 0.20).abs() < 1e-6 && float == 0.0);
        let (wade, float) = water_weights(true, true, false, 0.0, 1.0);
        assert!(wade == 0.0 && (float - 0.15).abs() < 1e-6);
        let (wade, _) = water_weights(true, true, true, 1.0, 1.0);
        assert!((wade - 0.20 * 0.15).abs() < 1e-6);
    }

    #[test]
    fn wading_steps_and_floating_sculls_are_original_and_deterministic() {
        // Wading: deterministic; the body is sunk, leans forward and keeps
        // the head up; the arms are held out; the steps grow with movement and
        // a still player keeps only the slow water bob.
        let still = wade_pose(3.0, 0.0, 0.0);
        assert_eq!(still, wade_pose(3.0, 0.0, 0.0));
        let moving = wade_pose(3.0, 3.3, 1.0);
        assert!(moving.root_y > 0.0 && moving.body_y > 0.0);
        assert!(moving.body_pitch > 0.05 && moving.head_pitch < 0.0);
        assert!(moving.arm_out[0] > 0.2 && moving.arm_out[1] > 0.2);
        assert!(moving.leg_pitch[0].abs() > 0.2 || moving.leg_pitch[1].abs() > 0.2);
        assert!(moving.root_y != still.root_y, "steps change the bob");
        // The slow bob keeps moving even when standing in the water.
        assert!(wade_pose(1.0, 0.0, 0.0).root_y != wade_pose(9.0, 0.0, 0.0).root_y);
        // Floating: deterministic; gentle bob, body tipped back with the head
        // up, both arms sculling out, legs treading alternately.
        let f1 = float_pose(2.0);
        assert_eq!(f1, float_pose(2.0));
        assert!(f1.arm_out[0] > 0.5 && f1.arm_out[1] > 0.5);
        assert!(f1.arm_pitch[0] < 0.0 && f1.arm_pitch[1] < 0.0);
        assert!(f1.head_pitch < 0.0 && f1.body_pitch <= 0.0);
        assert!(f1.leg_roll[0] > 0.0 && f1.leg_roll[1] < 0.0);
        let samples: Vec<f32> = (0..80).map(|i| float_pose(i as f32 * 0.5).root_y).collect();
        let lo = samples.iter().cloned().fold(f32::INFINITY, f32::min);
        let hi = samples.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
        assert!(hi - lo > 0.2, "the bob should be visible");
        let kick = float_pose(1.2);
        assert!(
            kick.leg_pitch[0] != kick.leg_pitch[1],
            "legs tread in turns"
        );
    }

    #[test]
    fn low_health_sneak_and_crawl_variants_are_extra_and_deterministic() {
        // Low-health sneak: lower than the ordinary sneak, curled, right hand
        // inward to the chest, the other arm bracing; a living tremor.
        let s = low_sneak_pose(4.0);
        assert_eq!(s, low_sneak_pose(4.0));
        assert!(s.root_y > 0.5 && s.body_pitch > 0.15 && s.body_y > 0.4);
        assert!(s.head_pitch > 0.2 && s.head_y > 0.3);
        assert!(s.arm_pitch[0] < -0.3 && s.arm_out[0] < 0.0);
        assert!(s.arm_pitch[1] < 0.0 && s.arm_out[1] > 0.0);
        assert!(s.root_roll != low_sneak_pose(9.0).root_roll, "tremor");
        // Low-health crawl: closer to the ground, the left arm held under the
        // chest (pulled back against the crawl reach), a shiver.
        let c = low_crawl_pose(4.0);
        assert_eq!(c, low_crawl_pose(4.0));
        assert!(c.root_y > 0.2 && c.body_y > 0.2);
        assert!(c.head_pitch > 0.1);
        assert!(c.arm_pitch[1] > 0.25, "left arm is dragged under the chest");
        assert!(c.arm_pitch[0] == 0.0, "the reaching arm is left to crawl");
        assert!(c.root_roll != low_crawl_pose(9.0).root_roll, "shiver");
        // The crawl pacing in `animate` uses the same low ramp as the low
        // layer: blend-in at 35 %, full at 15 %.
        assert_eq!(smoothstep(0.35, 0.15, 0.35), 0.0);
        assert_eq!(smoothstep(0.35, 0.15, 0.15), 1.0);
        assert!(smoothstep(0.35, 0.15, 0.22) > 0.5);
    }

    #[test]
    fn extra_poses_leave_the_arms_alone_while_an_item_is_in_use() {
        let d = float_pose(2.0);
        // With the arms: every arm field moves.
        let mut p = zero_parts();
        apply_extra_pose(&mut p, &d, 1.0, true);
        assert!(p.right_arm.x_rot != 0.0 && p.left_arm.x_rot != 0.0);
        assert!(p.right_arm.z_rot != 0.0 && p.left_arm.z_rot != 0.0);
        assert!(p.right_arm.y_rot != 0.0 && p.left_arm.y_rot != 0.0);
        // Without the arms (item in use): the arms stay exactly where vanilla
        // put them; torso, head, legs and root still move.
        let mut q = zero_parts();
        apply_extra_pose(&mut q, &d, 1.0, false);
        assert_eq!(q.right_arm, zero_pose());
        assert_eq!(q.left_arm, zero_pose());
        assert!(q.body.x_rot != 0.0 && q.head.x_rot != 0.0);
        assert!(q.right_leg.x_rot != 0.0 && q.left_leg.x_rot != 0.0);
        assert!(q.root.y != 0.0);
        // Zero weight is a no-op, and the left arm's outward sign is flipped.
        let mut z = zero_parts();
        apply_extra_pose(&mut z, &d, 0.0, true);
        assert!(z.list().iter().all(|pose| *pose == zero_pose()));
        let mut l = zero_parts();
        let mut d2 = d;
        d2.arm_out = [0.4, 0.4];
        apply_extra_pose(&mut l, &d2, 1.0, true);
        assert!(l.right_arm.z_rot > 0.0 && l.left_arm.z_rot < 0.0);
    }
}
