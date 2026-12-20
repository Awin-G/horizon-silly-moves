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
    /// Swimming strokes and flutter kicks in water.
    pub swim: bool,
    /// Crawling (swim pose out of water).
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
            swim: true,
            crawl: true,
            climb: true,
            elytra: true,
            riding: true,
            strength: 1.0,
            yield_to_cem: true,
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

impl Config {
    /// Reads a JSON object. Missing fields keep their defaults; a value that is
    /// not an object is refused (the caller then falls back to defaults).
    pub fn from_json(text: &str) -> Result<Self, String> {
        let trimmed = text.trim();
        if !trimmed.starts_with('{') {
            return Err("expected a JSON object".into());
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
            swim: bool_field(trimmed, "swim", d.swim),
            crawl: bool_field(trimmed, "crawl", d.crawl),
            climb: bool_field(trimmed, "climb", d.climb),
            elytra: bool_field(trimmed, "elytra", d.elytra),
            riding: bool_field(trimmed, "riding", d.riding),
            strength: float_field(trimmed, "strength", d.strength).clamp(0.0, 2.0),
            yield_to_cem: bool_field(trimmed, "yield_to_cem", d.yield_to_cem),
        };
        Ok(cfg)
    }

    pub fn to_json(self) -> String {
        format!(
            "{{\n  \"enabled\": {},\n  \"idle\": {},\n  \"locomotion\": {},\n  \"airborne\": {},\n  \"sneak\": {},\n  \"low_health\": {},\n  \"head\": {},\n  \"hurt\": {},\n  \"swim\": {},\n  \"crawl\": {},\n  \"climb\": {},\n  \"elytra\": {},\n  \"riding\": {},\n  \"strength\": {:.2},\n  \"yield_to_cem\": {}\n}}\n",
            self.enabled,
            self.idle,
            self.locomotion,
            self.airborne,
            self.sneak,
            self.low_health,
            self.head,
            self.hurt,
            self.swim,
            self.crawl,
            self.climb,
            self.elytra,
            self.riding,
            self.strength,
            self.yield_to_cem,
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
            yield_to_cem: false,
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
        assert!(old.yield_to_cem);
        assert!(Config::from_json("not json").is_err());
    }
}
