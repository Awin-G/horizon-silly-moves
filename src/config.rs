//! Silly Moves configuration: `<game dir>/config/sillymoves.txt`, a small JSON
//! object. Every animation group can be switched off on its own; `strength`
//! scales all of our deltas (0 = vanilla pose, 1 = default, 2 = double);
//! `yield_to_cem` lets a loaded CEM player model (the original Silly Moves
//! pack) win for the local player when the native state bridge is active.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Config {
    /// Master switch. The `G` key toggles it and saves at once.
    pub enabled: bool,
    /// Idle breathing, weight shift and arm drift.
    pub idle: bool,
    /// Walk/run arm swing, stride, bounce, lean and torso twist.
    pub locomotion: bool,
    /// Jump, fall and landing poses.
    pub airborne: bool,
    /// Crouched (sneak) idle and walk.
    pub sneak: bool,
    /// Low-health slouch, hand on chest and trembling (local player).
    pub low_health: bool,
    /// Idle look-around and head tilts (subtle while moving).
    pub head: bool,
    /// Hurt recoil (works for other players too, from their hurt timer).
    pub hurt: bool,
    /// Item-use poses (eating, drinking, blocking, aiming, spyglass, horn,
    /// brush and a generic layer) on the head, torso and legs while an item is
    /// in use; the arms stay with the vanilla use pose. Works for other
    /// players too, from the `get_arm_pose` use state.
    pub item_use: bool,
    /// Light torso and head follow-through while an attack or use swing is
    /// running (`is_swinging`); the arms stay with the vanilla swing.
    pub attack: bool,
    /// Death settle layer: when `death_time > 0` the ordinary layers fade out
    /// and a light dying pose is added on top of vanilla's tip-over. Off
    /// leaves the living layers running on top of the vanilla death tilt.
    pub death: bool,
    /// Swimming strokes and flutter kicks in water, and the wading (in water,
    /// on the ground) and floating (in water, off the ground, not swimming)
    /// layers.
    pub swim: bool,
    /// Crawling (swim pose out of water), with a low-health crawl variant
    /// (local player).
    pub crawl: bool,
    /// Climbing ladders/vines/scaffolding (local player: host `is_climbing`).
    pub climb: bool,
    /// Elytra gliding (`FallFlying` pose).
    pub elytra: bool,
    /// Riding posture and seat sway (passenger pose; the base may already
    /// apply it for the local player).
    pub riding: bool,
    /// Overall multiplier for every delta, 0..=2.
    pub strength: f32,
    /// When a CEM player model (Silly Moves pack) is present and the native
    /// state bridge is active, leave the local player to CEM; other players
    /// still use this mod (their CEM state is not bridged).
    pub yield_to_cem: bool,
    /// Draw the local player's animated body in plain first person (off by
    /// default). When on, the ordinary world body is shown in first person
    /// with its head and head layers hidden and the world body's held items
    /// hidden (the first-person hand pass still draws the hand and item).
    /// Off leaves first person exactly as vanilla / 0.3.0.
    pub first_person_body: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            enabled: true,
            idle: true,
            locomotion: true,
            airborne: true,
            sneak: true,
            low_health: true,
            head: true,
            hurt: true,
            item_use: true,
            attack: true,
            death: true,
            swim: true,
            crawl: true,
            climb: true,
            elytra: true,
            riding: true,
            strength: 1.0,
            yield_to_cem: true,
            first_person_body: false,
        }
    }
}

fn find_value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let quoted = format!("\"{key}\"");
    let at = text.find(&quoted)?;
    let rest = &text[at + quoted.len()..];
    let colon = rest.find(':')?;
    Some(rest[colon + 1..].trim_start())
}

fn bool_field(text: &str, key: &str, default: bool) -> bool {
    match find_value(text, key) {
        Some(v) if v.starts_with("true") => true,
        Some(v) if v.starts_with("false") => false,
        _ => default,
    }
}

fn float_field(text: &str, key: &str, default: f32) -> f32 {
    let Some(v) = find_value(text, key) else {
        return default;
    };
    let end = v
        .find(|c: char| {
            !(c.is_ascii_digit() || c == '-' || c == '+' || c == '.' || c == 'e' || c == 'E')
        })
        .unwrap_or(v.len());
    v[..end].parse::<f32>().unwrap_or(default)
}

fn skip_ws(b: &[u8], at: &mut usize) {
    while *at < b.len() && matches!(b[*at], b' ' | b'\t' | b'\n' | b'\r') {
        *at += 1;
    }
}

fn json_string(b: &[u8], at: &mut usize) -> bool {
    // `*at` is on the opening quote.
    *at += 1;
    while *at < b.len() {
        match b[*at] {
            b'"' => {
                *at += 1;
                return true;
            }
            b'\\' => {
                *at += 1;
                let Some(&esc) = b.get(*at) else {
                    return false;
                };
                match esc {
                    b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't' => *at += 1,
                    b'u' => {
                        if *at + 4 >= b.len() {
                            return false;
                        }
                        if !b[*at + 1..=*at + 4].iter().all(u8::is_ascii_hexdigit) {
                            return false;
                        }
                        *at += 5;
                    }
                    _ => return false,
                }
            }
            0x00..=0x1f => return false,
            _ => *at += 1,
        }
    }
    false
}

fn json_number(b: &[u8], at: &mut usize) -> bool {
    // `*at` is on `-` or a digit.
    if b[*at] == b'-' {
        *at += 1;
    }
    match b.get(*at) {
        Some(b'0') => *at += 1,
        Some(b'1'..=b'9') => {
            *at += 1;
            while matches!(b.get(*at), Some(b'0'..=b'9')) {
                *at += 1;
            }
        }
        _ => return false,
    }
    if b.get(*at) == Some(&b'.') {
        *at += 1;
        let start = *at;
        while matches!(b.get(*at), Some(b'0'..=b'9')) {
            *at += 1;
        }
        if *at == start {
            return false;
        }
    }
    if matches!(b.get(*at), Some(b'e' | b'E')) {
        *at += 1;
        if matches!(b.get(*at), Some(b'+' | b'-')) {
            *at += 1;
        }
        let start = *at;
        while matches!(b.get(*at), Some(b'0'..=b'9')) {
            *at += 1;
        }
        if *at == start {
            return false;
        }
    }
    true
}

fn json_literal(b: &[u8], at: &mut usize, literal: &[u8]) -> bool {
    if b.get(*at..).is_some_and(|rest| rest.starts_with(literal)) {
        *at += literal.len();
        true
    } else {
        false
    }
}

fn json_value(b: &[u8], at: &mut usize, depth: u8) -> bool {
    if depth > 64 {
        return false;
    }
    match b.get(*at) {
        Some(b'{') => json_object(b, at, depth),
        Some(b'[') => json_array(b, at, depth),
        Some(b'"') => json_string(b, at),
        Some(b't') => json_literal(b, at, b"true"),
        Some(b'f') => json_literal(b, at, b"false"),
        Some(b'n') => json_literal(b, at, b"null"),
        Some(b'-') | Some(b'0'..=b'9') => json_number(b, at),
        _ => false,
    }
}

fn json_object(b: &[u8], at: &mut usize, depth: u8) -> bool {
    if depth >= 64 || b.get(*at) != Some(&b'{') {
        return false;
    }
    *at += 1;
    skip_ws(b, at);
    if b.get(*at) == Some(&b'}') {
        *at += 1;
        return true;
    }
    loop {
        skip_ws(b, at);
        if b.get(*at) != Some(&b'"') || !json_string(b, at) {
            return false;
        }
        skip_ws(b, at);
        if b.get(*at) != Some(&b':') {
            return false;
        }
        *at += 1;
        skip_ws(b, at);
        if !json_value(b, at, depth + 1) {
            return false;
        }
        skip_ws(b, at);
        match b.get(*at) {
            Some(b',') => *at += 1,
            Some(b'}') => {
                *at += 1;
                return true;
            }
            _ => return false,
        }
    }
}

fn json_array(b: &[u8], at: &mut usize, depth: u8) -> bool {
    if depth >= 64 || b.get(*at) != Some(&b'[') {
        return false;
    }
    *at += 1;
    skip_ws(b, at);
    if b.get(*at) == Some(&b']') {
        *at += 1;
        return true;
    }
    loop {
        skip_ws(b, at);
        if !json_value(b, at, depth + 1) {
            return false;
        }
        skip_ws(b, at);
        match b.get(*at) {
            Some(b',') => *at += 1,
            Some(b']') => {
                *at += 1;
                return true;
            }
            _ => return false,
        }
    }
}

/// True when `text` is one complete, syntactically valid JSON object. Unknown
/// keys and nested values are allowed; truncation, trailing commas, comments
/// and non-object roots are refused so a damaged file falls back to defaults
/// instead of being half-applied.
fn is_json_object(text: &str) -> bool {
    let b = text.as_bytes();
    let mut at = 0;
    skip_ws(b, &mut at);
    if b.get(at) != Some(&b'{') || !json_object(b, &mut at, 0) {
        return false;
    }
    skip_ws(b, &mut at);
    at == b.len()
}

impl Config {
    /// Reads a JSON object. Missing fields keep their defaults; a value that is
    /// not a syntactically valid JSON object is refused (the caller then falls
    /// back to defaults).
    pub fn from_json(text: &str) -> Result<Self, String> {
        let trimmed = text.trim();
        if !is_json_object(trimmed) {
            return Err("expected a valid JSON object".into());
        }
        let d = Self::default();
        let cfg = Self {
            enabled: bool_field(trimmed, "enabled", d.enabled),
            idle: bool_field(trimmed, "idle", d.idle),
            locomotion: bool_field(trimmed, "locomotion", d.locomotion),
            airborne: bool_field(trimmed, "airborne", d.airborne),
            sneak: bool_field(trimmed, "sneak", d.sneak),
            low_health: bool_field(trimmed, "low_health", d.low_health),
            head: bool_field(trimmed, "head", d.head),
            hurt: bool_field(trimmed, "hurt", d.hurt),
            item_use: bool_field(trimmed, "item_use", d.item_use),
            attack: bool_field(trimmed, "attack", d.attack),
            death: bool_field(trimmed, "death", d.death),
            swim: bool_field(trimmed, "swim", d.swim),
            crawl: bool_field(trimmed, "crawl", d.crawl),
            climb: bool_field(trimmed, "climb", d.climb),
            elytra: bool_field(trimmed, "elytra", d.elytra),
            riding: bool_field(trimmed, "riding", d.riding),
            strength: float_field(trimmed, "strength", d.strength).clamp(0.0, 2.0),
            yield_to_cem: bool_field(trimmed, "yield_to_cem", d.yield_to_cem),
            first_person_body: bool_field(trimmed, "first_person_body", d.first_person_body),
        };
        Ok(cfg)
    }

    pub fn to_json(self) -> String {
        format!(
            "{{\n  \"enabled\": {},\n  \"idle\": {},\n  \"locomotion\": {},\n  \"airborne\": {},\n  \"sneak\": {},\n  \"low_health\": {},\n  \"head\": {},\n  \"hurt\": {},\n  \"item_use\": {},\n  \"attack\": {},\n  \"death\": {},\n  \"swim\": {},\n  \"crawl\": {},\n  \"climb\": {},\n  \"elytra\": {},\n  \"riding\": {},\n  \"strength\": {:.2},\n  \"yield_to_cem\": {},\n  \"first_person_body\": {}\n}}\n",
            self.enabled,
            self.idle,
            self.locomotion,
            self.airborne,
            self.sneak,
            self.low_health,
            self.head,
            self.hurt,
            self.item_use,
            self.attack,
            self.death,
            self.swim,
            self.crawl,
            self.climb,
            self.elytra,
            self.riding,
            self.strength,
            self.yield_to_cem,
            self.first_person_body,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_and_keeps_defaults_for_missing_fields() {
        let cfg = Config {
            enabled: false,
            locomotion: false,
            strength: 1.45,
            hurt: false,
            item_use: false,
            attack: false,
            death: false,
            yield_to_cem: false,
            first_person_body: true,
            ..Config::default()
        };
        let back = Config::from_json(&cfg.to_json()).unwrap();
        assert_eq!(back, cfg);
        let partial = Config::from_json("{\"idle\": false, \"strength\": 9}").unwrap();
        assert!(!partial.idle && partial.enabled && partial.locomotion);
        assert_eq!(partial.strength, 2.0);
        // A file from the previous build (no new keys) still loads with the
        // new states on and CEM yielding on.
        let old = Config::from_json(
            "{\"enabled\": true, \"idle\": true, \"locomotion\": true, \"airborne\": true, \"sneak\": true, \"low_health\": true, \"head\": true, \"strength\": 1.00}",
        )
        .unwrap();
        assert!(old.hurt && old.swim && old.crawl && old.climb && old.elytra && old.riding);
        assert!(old.item_use && old.attack);
        assert!(old.death);
        assert!(old.yield_to_cem);
        assert!(!old.first_person_body, "first-person body is opt-in");
        assert!(Config::from_json("not json").is_err());
        assert!(Config::from_json("[]").is_err());
        assert!(Config::from_json("{\"enabled\": false,").is_err());
        assert!(Config::from_json("{\"enabled\": false,}").is_err());
        assert!(Config::from_json("{enabled: false}").is_err());
        assert!(Config::from_json("{\"enabled\": false} trailing").is_err());
        // Valid JSON with unknown keys and nested values is still accepted.
        let nested = Config::from_json(
            "{\"enabled\": false, \"extra\": [1, -2.5e-3, null, true, {\"k\": \"v\\n\"}]}",
        )
        .unwrap();
        assert!(!nested.enabled);
        assert!(Config::from_json("{\"enabled\": true}").is_ok());
        assert!(Config::from_json("{}").is_ok());
    }

    #[test]
    fn item_use_and_attack_switch_independently_and_default_on() {
        let d = Config::default();
        assert!(d.item_use && d.attack && d.death);
        // A 0.1.x file has neither key: both stay on.
        let old = Config::from_json(
            "{\"enabled\": true, \"idle\": true, \"locomotion\": true, \"airborne\": true, \"sneak\": true, \"low_health\": true, \"head\": true, \"hurt\": true, \"swim\": true, \"crawl\": true, \"climb\": true, \"elytra\": true, \"riding\": true, \"strength\": 1.00, \"yield_to_cem\": true}",
        )
        .unwrap();
        assert!(old.item_use && old.attack && old.death);
        // Each key can be switched off on its own, and unknown keys still pass.
        let item_off = Config::from_json("{\"item_use\": false, \"note\": {\"x\": 1}}").unwrap();
        assert!(!item_off.item_use && item_off.attack && item_off.death && item_off.enabled);
        let attack_off = Config::from_json("{\"attack\": false}").unwrap();
        assert!(attack_off.item_use && !attack_off.attack && attack_off.death);
        let death_off = Config::from_json("{\"death\": false}").unwrap();
        assert!(death_off.item_use && death_off.attack && !death_off.death);
        // The 0.3.0 file (18 keys, no `first_person_body`): off by default.
        let old_030 = Config::from_json(
            "{\"enabled\": true, \"idle\": true, \"locomotion\": true, \"airborne\": true, \"sneak\": true, \"low_health\": true, \"head\": true, \"hurt\": true, \"item_use\": true, \"attack\": true, \"death\": true, \"swim\": true, \"crawl\": true, \"climb\": true, \"elytra\": true, \"riding\": true, \"strength\": 1.00, \"yield_to_cem\": true}",
        )
        .unwrap();
        assert!(!old_030.first_person_body && old_030.enabled && old_030.swim);
        assert!(old_030.death && old_030.item_use && old_030.attack);
        // Full round trip keeps them, and the written file carries both keys.
        let text = Config::default().to_json();
        assert!(text.contains("\"item_use\": true"));
        assert!(text.contains("\"attack\": true"));
        assert!(text.contains("\"death\": true"));
        assert!(text.contains("\"first_person_body\": false"));
        let body_on = Config::from_json("{\"first_person_body\": true}").unwrap();
        assert!(body_on.first_person_body && body_on.enabled);
        assert!(
            Config::from_json(&body_on.to_json())
                .unwrap()
                .first_person_body
        );
        let back = Config::from_json(&text).unwrap();
        assert_eq!(back, Config::default());
    }
}
