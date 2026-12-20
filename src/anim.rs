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
//! airborne (jump, fall, landing), swim, crawl, elytra, climb, ride, and
//! layers hurt and low health over the grounded poses. Weights come from the
//! per-player state snapshot (`state.rs`): `walk_animation_speed`, on-ground,
//! sprinting, vertical velocity, health (local), hurt timer, riding and
//! climbing.

use mod_api::{FrameModelPoseEdit, PartPose, Pose};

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
    pub on_ground: bool,
    pub sprinting: bool,
    /// 0..1; 1 when full health.
    pub health_frac: f32,
    /// Vertical velocity, blocks a tick (positive up).
    pub velocity_y: f32,
    pub using_item: bool,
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
                let w = 0.55 + 0.45 * moving;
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
        return finish(model, orig, p, cfg.strength);
    }

    // ---- grounded (and airborne) standing / crouching states ------------------
    let climb = if cfg.climb && input.climbing && standing {
        1.0
    } else {
        0.0
    };
    let ride = if cfg.riding && input.riding { 1.0 } else { 0.0 };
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
    let sneak = if crouching { 1.0 } else { 0.0 };
    // Low health: Silly Moves uses < 30 % health; we begin to blend at 35 %
    // and reach full low-health posture at 15 %. Only the local player's
    // health is readable.
    let low = if cfg.low_health && input.is_local {
        smoothstep(0.35, 0.15, input.health_frac)
    } else {
        0.0
    } * (1.0 - 0.8 * ride);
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
    // Other players' on-ground flag is not synced; their vertical velocity
    // decides whether walk/run applies (see state.rs).
    let grounded = if input.is_local {
        input.on_ground || !air_ok
    } else {
        airborne < 0.05
    };
    let moving =
        moving0 * if grounded { 1.0 } else { 0.0 } * (1.0 - 0.80 * climb) * (1.0 - 0.90 * ride);
    let land = if cfg.airborne && grounded && climb < 0.5 && ride < 0.5 {
        input.land.clamp(0.0, 1.0)
    } else {
        0.0
    };

    // ---- idle: breathing, weight shift, arms hanging a little out ----------
    if cfg.idle {
        let iw = (1.0 - 0.65 * moving)
            * (1.0 - 0.80 * sneak)
            * (1.0 - 0.55 * low)
            * (1.0 - 0.85 * climb)
            * (1.0 - 0.45 * ride);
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
        let hw = (0.35 + 0.65 * (1.0 - moving0))
            * (1.0 - 0.45 * sneak)
            * (1.0 - 0.5 * low)
            * (1.0 - 0.80 * climb)
            * (1.0 - 0.5 * ride);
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

    finish(model, orig, p, cfg.strength)
}
