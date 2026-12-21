# Changelog

All notable changes to **Silly Moves** (`sillymoves`) are recorded here. The format
follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow the
mod's own `0.x` numbering.

## 0.1.1 — 2026-12-21

Registry-submitted build: one animation fix, config robustness and licence/reference
clean-ups.

### Fixed

- **Landing squash while standing.** The local player's landing timer was reset on every
  grounded frame, so the landing squash stayed applied during idle, walking, sneaking
  and riding. It now starts only on the first grounded frame after being airborne and
  decays over about 7 ticks, as documented and as the other-player path already did.
- **Malformed config files.** A truncated or otherwise invalid JSON object (for example
  `{"enabled": false,`) was partly applied by the key scanner. The reader now validates
  the whole JSON object first and falls back to defaults when it is invalid; unknown
  keys and nested values in a valid object are still accepted.
- **Configuration wording.** The README now says the file is read once per game process
  and needs a game restart; leaving to the title screen and rejoining does not reload
  it. Diagnostics for ignored files are described as standard error (the official
  launcher does not surface them in its logs).
- `LICENSE`: the copyright holder is now `Awin-G`; an early internal project name and
  local path were removed. `NOTICE`, the README, the package manifest and the registry
  entry all name Awin-G as the author.
- Source comments no longer point at development-only branches or files that are not in
  this repository.
- Registry material refers to the `NOTICE` file by its actual name.

The package is rebuilt because `LICENSE`, the sources and the README are embedded in the
`.hmod`; its size and SHA-256 differ from the 0.1.0 pre-release. The 0.1.0 tag and
release remain for history; 0.1.1 replaces it in the registry pull request before
publication.

## 0.1.0 — 2026-12-21

First public release: a clean-room, API-only native mod for Horizon 26.3 that animates
the player's third-person body and other visible players.

### Added

- **Original third-person animation set**, driven through Horizon's `living_model_posed`
  hook with hand-written pose math (no upstream animation data):
  idle (breathing, weight shift, arm drift), walk and run (arm swing, stride, lean,
  bounce, hip sway, torso twist), jump/fall/landing, sneak, low health (slouch, hand on
  chest, trembling), hurt recoil, swimming strokes and flutter kicks, crawling, climbing,
  elytra gliding, riding posture and seat sway, and separate idle look-around/head tilts.
- **Other players** animated from client-readable data: idle, walk/run, jump/fall/landing
  (inferred from vertical velocity), sneak, hurt (hurt timer), riding, plus
  swim/crawl/elytra when the rendered pose says so. A client cannot read other players'
  health, item use, climbing flag or a sprint/ground flag, so those are local-only.
- **Configuration** at `config/sillymoves.txt` (JSON): master switch `enabled`, one switch
  per group (`idle`, `locomotion`, `airborne`, `sneak`, `low_health`, `head`, `hurt`,
  `swim`, `crawl`, `climb`, `elytra`, `riding`), `strength` (0–2) and the compatibility key
  `yield_to_cem`. Missing files/keys fall back to defaults; unreadable files are ignored
  with a log line.
- **`G` key** toggling the master switch, saving the configuration immediately and
  reporting `Silly Moves: animations ON/OFF` in chat. No commands are added.
- **Clean-room rewriting for the All-Rights-Reserved original**: no code, models,
  textures, animation files, sounds, icons or language text from Silly Moves by
  Craftandoof are used or shipped. The upstream pack is credited and linked and the name
  is kept as a tribute; this project is not a port or a translation and is not affiliated
  with or endorsed by the original author.

### Changed

- **Built for the official Horizon toolchain**: `horizon-mod.toml` now pins
  `game = "26.3"`, `horizon = "c666da0ce8ba97d5542e9d321d40f9df10455e29"` and
  `mixins = "e59da9094f0c2fdda6c627fe9eff22dec6a906f0"`; `Cargo.toml` depends on the SDK
  `horizon-mod-api` at `.horizon/sdk/api/crates/horizon-mod-api` fetched by
  `cargo horizon-mod`. The package is portable (no mixins or modules).
- **Official launcher compatibility**: the build installs from GitHub and native-builds in
  the official Horizon launcher 0.2.111 (Nightly `c666da0`), so the mod can be installed
  and run there with no extra steps. `cargo horizon-mod build` and
  `cargo horizon-mod check <hmod>` pass with the official checker.
- **CEM state bridge removed from the official build.** The earlier development build's
  single `[[native.mixin]]` (which copied `on_ground`, `health`, `is_sprinting` and
  `is_climbing` onto the synthetic local player model so the original Silly Moves pack's
  CEM state machine could switch) is not included. The official launcher 0.2.111 cannot
  native-build any mod containing mixins
  ([horizon-rust/horizon#25626](https://github.com/horizon-rust/horizon/issues/25626)),
  and removing the bridge keeps this mod on the supported API-only path. The original
  pack still loads in Horizon's CEM runtime, but its state machine stays at its defaults,
  and `yield_to_cem` has no effect in this build. The bridge and its findings remain in
  local development for a future full build.
- **Portable package, minimal configuration**: no assets, no mixins, no modules, no
  resource packs; the only generated file is the configuration above.

### Verified

- Official `cargo-horizon-mod` at `c666da0`: `cargo horizon-mod build` produces
  `target/horizon-mod/sillymoves.hmod`; `cargo horizon-mod check` accepts it as
  `native-1/c666da0ce8ba97d5542e9d321d40f9df10455e29/e59da9094f0c2fdda6c627fe9eff22dec6a906f0`
  (portable, unsigned). Release asset size and SHA-256 are recorded on the release page
  and in `registry/mods/sillymoves.toml.txt`.
- Official Horizon launcher **0.2.111** (Nightly `c666da0`): staged into an isolated
  launcher home, validated and native-built by the launcher from the source package,
  and played in a test world; idle, walk, run, jump, sneak, hurt and the `G` toggle were
  captured (`screenshots/01`–`07`).
- Development build at local Horizon `7da7e25c` (same animation code, plus the CEM bridge):
  low health, swim, crawl, climb, elytra and riding were captured for the local player,
  and a host/guest LAN session verified idle, walk, run, jump, fall, sneak, hurt, riding
  and crawling for another player; remote elytra was confirmed at the data level
  (`fall_flying: true`) without a readable pose screenshot; remote swim was not reached.
- `cargo test` covers the configuration reader's round trip and defaults for missing
  fields.

### Known issues and limits

- Not a full recreation of the upstream pack: no random/biome idles, hop-running, dive or
  water-walking variants, item-specific animations (eating, bows, shields, tools, punch
  categories) or facial expressions (`head2`).
- No facial expressions: Horizon's player model has no eye/brow bones, and Just
  Expressions is not copied.
- No item-type recognition: while the local player is using an item the arms are left to
  the vanilla pose; attacks are not separately detected; the vanilla swing runs under the
  mod's arm and body motion.
- Other players do not get low-health, item-use or climbing poses (client API limits).
- CEM: the original Silly Moves pack is not driven by this API-only release; in Horizon's
  CEM runtime `nbt()`, `fluid_depth_up`, `height_above_ground` and
  `is_first_person_hand` read as zero and `head2` is unsupported, so even a full build
  would not reproduce the whole pack without engine changes.
- Cape, ears and elytra are separate layers and do not follow body bob.
- Only root parts (no elbow/knee joints) can be posed; some poses approximate joints with
  scale and whole-limb rotation and can clip slightly at extreme angles.
- First-person hands/held items are not touched (see Holdfast or another first-person
  mod); the world body seen in first person does receive the poses.
- Configuration is file-only apart from the `G` switch; there is no settings screen.
- Not tested: sleeping/death/riptide-spin poses (left to vanilla), dedicated servers,
  non-player models, and other animation mods (Body Motion and others that use the same
  pose hook are untested and may layer or override).

### Compatibility

- Horizon 26.3 native API 0.2, client-side; works in singleplayer and on servers without
  a server component. Purely visual: no gameplay, movement, hitbox or reach changes and
  no network traffic.
- The package is tied to the `c666da0` SDK pin. A newer Nightly that changes the API this
  mod uses needs `cargo horizon-mod update` and a new release.
- No required dependencies. No declared incompatibilities; see the note on other
  animation mods above.

### Files

- Package: `horizon-mod.toml`, `Cargo.toml`, `Cargo.lock`, `src/` (`lib.rs`, `state.rs`,
  `anim.rs`, `config.rs`, `cem_state.rs`), `LICENSE`. Repository additions: `README.md`,
  `CHANGELOG.md`, `icon.png`, `NOTICE`, `screenshots/`, `registry/`,
  `.github/workflows/ci.yml`.
- Licence: MIT (code and animation math by Awin-G). No Mojang code, assets or data.
