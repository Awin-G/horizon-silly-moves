# Changelog

All notable changes to **Silly Moves** (`sillymoves`) are recorded here. The format
follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow the
mod's own `0.x` numbering.

## 0.4.0 — 2026-12-22

Adds an opt-in first-person body, wading and floating layers for standing in water, and
low-health sneak and crawl variants, and corrects the README's upstream 0.5.1 scope.
0.3.0 (`v0.3.0`) stays the released version.

### Added

- **First-person body (`first_person_body`, default `false`).** The mod now implements
  `render_first_person_body` (a plain client listen hook, no mixin): when `enabled` and
  `first_person_body` are true it sets `show = true` so the ordinary animated player body
  is drawn in plain first person too, with every existing layer (idle, walk/run, sneak,
  low health, hurt, item use, swing, wading/floating, landing, ...) applying unchanged.
  The head (and the hat with it), `Helmet`, `HeadItem`, `Ears` and `Cosmetics` layers are
  hidden so nothing clips into the camera; the world body's `HeldItems` are hidden because
  the separate first-person hand pass draws the hand and item (so a held apple, spyglass
  or shield appears once); the cape is hidden by name (it has no layer switch). The body
  is drawn 0.22 blocks behind the camera along the player's facing, so the torso does not
  plaster over the view when looking down; the arms, torso and legs stay (walk/run arm
  swing, sneak, low-health and item-use body motion; on flat ground the legs and feet are
  largely hidden by the torso, and the full body is seen in F5). F5, spectator, sleeping
  and the death screen are left to vanilla and do not ask the hook; with `enabled: false`
  or `first_person_body: false` first person is exactly as in 0.3.0.
- **Wading and floating layers (`swim` group).** Original motion for standing in water:
  - **Wading** (`in_water && on_ground`): heavier, slower high steps with the body sunk a
    little and leaning forward, the arms held out for balance, a slow water bob and sway;
    the walk/run swing is reduced and the wade layer supplies the steps. It also covers
    standing on the bottom of deep water, which the client reports as on the ground.
  - **Floating** (`in_water && !on_ground && !swimming`, i.e. not the swim pose): slow
    sculling arms, treading legs, a gentle bob and sway, the body tipped a little back
    with the head up; walking layers are off and the idle/head layers are mostly damped.
  Both are damped by riding and climbing, skip the arms while an item is in use (the
  item-use layer still adds head/torso motion), and apply to other players from their
  synced in-water flag and fused ground state. The swim pose (sprinting in water with the
  eyes submerged) keeps its own branch and stroke layer. `swim: false` turns all of them
  off.
- **Low-health sneak and crawl variants (local player only; health is unreadable for
  others).** Below 35 % health, sneaking adds a deeper curl and drop with the right hand
  pressed to the chest and the left arm bracing plus a slow tremor; crawling slows down,
  stays closer to the ground, drags the left arm under the chest instead of reaching and
  shivers. Both are extra layers on top of the ordinary sneak/crawl and low-health layers
  and follow the existing blend-in (35 %) / full (15 %) ramp.
- **Configuration key `first_person_body`** (`false`). The written file now has 19 keys;
  a 0.3.0 file without the key loads with it off, and `G` writes the 19-key form.
- **Tests.** 27 tests (up from 21): the first-person body options (off by default; enabled
  hides the head, head layers, held items and cape; disabled master or option leaves a
  fresh body untouched; offset 0.22 back along yaw 0/90/180/−90), the 18-key/19-key config
  compatibility and `first_person_body` round trip, the water weights (wading vs floating,
  off, damped), the wading and floating pose shapes and determinism, the low-health sneak
  and crawl pose shapes and determinism, and that the extra poses leave the arms alone
  while an item is in use.

### Changed

- **README.** New first-person body section and table rows for wading/floating; low-health
  row and limitations updated; other-players matrix adds the in-water flag and says that
  wading/floating for others use the synced water flag and fused ground state; `swim`,
  `crawl`, `low_health` key descriptions updated; configuration sample/table add
  `first_person_body` (19 keys, older files load with it off). "Differences from upstream"
  now follows the 0.5.1 files: no fishing-rod action (`isHoldingFishingRod*` are defined
  but never referenced), no `minecraft:potion` drinks (honey bottle and milk bucket only),
  0.5.1 is the final version and the project is set to be archived; the wading/floating
  layers are original motion for the same situations. Verification replaced with 0.4.0
  plus condensed 0.3.0/0.2.0/0.1.1 history; screenshots provenance notes 0.2.0–0.4.0
  captures live with the round evidence.
- **Version** `0.4.0` in `Cargo.toml`, `Cargo.lock`, `horizon-mod.toml` and the README.
  `screenshots/01`–`12` were not retaken.

### Verified

- `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`
  (27 passed), `cargo horizon-mod build` and `cargo horizon-mod check` pass; the package
  now lists `hook:render_first_person_body` (plus its fields) and keeps `hook:get_arm_pose`
  at contract v2 (hash matching the pinned SDK).
- Official launcher **0.2.111** (Nightly `c666da0`, isolated launcher home and game
  folder; prebuilt game / API-only path): the dev smoke package (120,845 B, sha256
  `62053a2d…`) built as `native-c666da0-34a7263fe814`; an 18-key config loaded with
  `first_person_body` off and `G` wrote the 19-key file with `"first_person_body": false`.
  With `first_person_body: true` the captures show: eye level with no head/helmet
  clipping, HUD normal and only the vanilla hand and apple; looking down (HUD hidden) at
  55° only the ground, at 65° the arms and shoulders/chest edge at the bottom, at 72° the
  torso top and both arms, at 85° the torso top, arms and ground — the legs and feet are
  hidden by the torso on flat ground, and walking/sprinting (`sprinting: true`) at pitch
  70 mainly shows the arm swing (the full body is seen in F5); sneaking, low health, item
  use with the apple (`using {slot:0, ticks:19}`), spyglass and shield (one item each; no
  second world-body item), F5 both views, spectator, the death screen and sleeping in a
  bed (no duplicate body, no panic); the `first_person_body: false` control matched the
  0.3.0 first person. Water: wading in a 1-deep pool (slower walk with high steps, arms
  out), floating at the surface after rising in a 3-deep pool (`on_ground: false`),
  sprint-swimming at the bottom (existing swim pose), and a dry-shore control. Low health:
  low sneak vs normal sneak, and low crawl vs normal crawl in a one-block-high tunnel.
- **QA, round 9 (independent).** QA built the committed 123,718 B package (`b7150dc`,
  sha256 `87c27d88…`) from a fresh clone in a fresh 0.2.111 environment and got
  `native-c666da0-b3236231c210`; all QA real-game results come from that package. QA
  re-ran the acceptance list (18-key config/`G`, reload and cold restart, first-person eye
  level and 55/65/72/85°, walk/run/sneak/low health, item single copies, a diamond helmet
  hidden in first person and normal in F5, F5 both ways, spectator, sleeping, death and
  respawn, the false control, water and the low-health variants) with no P0–P2. Two P4
  wording issues were fixed in the documentation commit: the first-person "legs/whole
  body" description (now: torso top and arms at 72–85°, legs hidden, full body in F5) and
  the native build id source (the smoke package built `34a7263fe814`, the committed
  package built `b3236231c210`; a native id is derived from the package, so the release
  package builds its own id, recorded in the round-9 QA report and release notes). One
  single unreproduced spyglass observation (O-1) is recorded below.
- **LAN verification (post-release, same code as this package)** — a two-client LAN
  session (raw offline host/guest clients, official 0.2.111, `native-c666da0-a9980f8ba378`)
  observed from the host: remote wading (1-deep pool and deep bottom: balance arms, sunk
  and leaning, high steps, slower), remote floating (deep pool off the bottom: sculling
  arms, treading legs, tipped back, bob), remote swimming (sprint + eyes submerged,
  horizontal — existing swim branch), a jump with one landing squash, remote item use
  (golden apple) and wading while using; no panic. P3: at the bob apex of treading water
  the feet can briefly clear the water top → `in_water: false` → the floating layer drops
  to idle for an instant (same locally and remotely; not changed in 0.4.0). Not exercised
  in 0.4.0: remote low-health variants, remote bow/spyglass/goat horn/spear, the 600-frame
  TTL, remote death/swing/out-of-view (shared 0.3.0 paths). (The v0.4.0 tag README and
  CHANGELOG predate this run; the results are recorded in the round-10 LAN report and the
  registry entry.)
- Not run: the first-person body with Holdfast or another body mod, spear/brush/bundle
  captures and the `attack: false` A/B, a clean sleeping frame without the chat overlay.

### Known issues and limits

- The first-person body is opt-in; the body only enters view from about 60° down (about
  55° still shows only the ground) because it is drawn 0.22 blocks behind the camera; at
  72–85° you see the torso top and both arms over the ground, the legs and feet are hidden
  by the torso on flat ground, and with the HUD shown the hotbar overlaps the middle of the
  torso. The body's arms are the world model's arms and are not aligned with the separate
  first-person hand. It is not tested with other first-person body mods; Holdfast only
  draws the hand and is expected to coexist.
- One single, unreproduced spyglass observation (QA O-1): on one first spyglass use with
  `first_person_body: true`, the player's own arm/torso filled the spyglass view (pitch 0
  and 45°; the body 0.22 behind the camera caught by the narrow field of view, not a
  second spyglass, held items stayed hidden). Repeated uses in the same session, removing
  the helmet, the false control, leaving and re-entering, a cold restart and five or more
  replays did not reproduce it, and it was not seen in development testing. If it can be
  reproduced, treat it as a P3 visual issue (hide or move the arms while using, or skip
  the first-person body while the spyglass is up).
- Wading is `in_water && on_ground`, so standing on the bottom of deep water gets the
  wading layer; floating needs leaving the bottom without starting the sprint swim pose.
  Other players' on-ground flag can lag by a ping, which can briefly pick the wrong water
  layer. Remote wading/floating were observed over LAN in 0.4.0 (with a P3: at the bob
  apex of treading water the feet can briefly clear the water top, `in_water` turns
  false, and the floating layer drops to idle for an instant; local and remote alike).
- Low-health sneak/crawl variants need the local health fraction and stay local-only.

## 0.3.0 — 2026-12-22

Another player's ground state is now driven by the client's synced `MobRender.on_ground`
flag fused with vertical velocity, snapshots of players who leave the view are reset and
expired so a stale landing latch cannot add a spurious landing squash on reappearance,
and a light death layer fades the ordinary layers out while `death_time` is positive.
0.2.0 (`v0.2.0`) stays the released version.

### Added

- **Other players' lands from the synced ground flag.** `render_player_pre` now reads
  `MobRender.on_ground` (from the server's move packets) into `PlayerState.on_ground`
  through a fused rule (`state::remote_airborne`): a synced `false` is airborne even at
  the jump apex where velocity looks grounded, `true` with a rising velocity
  (`vy > 0.045`) is a ground flag a packet behind the jump and still counts as rising,
  and `true` with a falling or zero velocity is the landing frame. `anim.rs` uses
  `input.on_ground` for another player's grounded gate instead of `airborne < 0.05`, so
  walk/run and the landing squash are not applied in mid-air at the apex.
- **Remote landing only across continuous observations.** A landing squash starts only
  when the player was drawn in the immediately preceding frame (`last_seen_frame`
  within one frame); a player who was out of view starts a fresh airborne history with
  no squash across the gap. `PlayerState` drops the old `falling` latch and keeps
  `was_airborne` for the local player and for remote continuity alike. Remote snapshots
  not drawn for 600 frames (about 5–20 s depending on the frame rate) are expired each
  frame, so a replaced player or a reused entity id starts fresh.
- **Death layer (`death`, default on).** `render_player_pre` reads
  `MobRender.death_time` into `PlayerState.death_time`; `living_model_posed` uses the
  pose event's partial-tick `living.death_time` (falling back to the snapshot). When
  `death_time > 0`, `anim::death_weights` fades the ordinary layers out over the first
  three ticks and brings a light settle pose in over the first eight: the head lolls to
  the main-arm side, the torso curls and twists, one knee draws up, the arms loosen;
  this sits on top of vanilla's own 20-tick tip-over and red dying overlay. `death: false`
  leaves the ordinary layers running instead (the 0.2.0 behaviour).
- **Tests.** 21 tests (up from 14): the remote airborne fusion truth table, a remote jump
  landing once with the squash decaying over seven ticks, no landing across an
  out-of-view gap, continuity being only the preceding frame, unseen remote snapshots
  expiring at the TTL while the local one stays, the death weight fade/settle ramp, and
  the death pose (deterministic, handedness-mirrored, zero at weight zero). The config
  tests cover the new `death` key and older files loading with it on.

### Changed

- **Sprinting for other players.** Removed the unused remote `sprinting` write and
  `horizontal > 0.25` inference from `state.rs`; another player's sprint stays read from
  the limb speed (walk animation speed above 0.93) in `anim.rs`, which is the only
  signal the animation used. `PlayerState.sprinting` is now documented as local-only.
- **Snapshots.** `PlayerState.last_seen_frame` records the last frame the player was
  refreshed (local in `frame`, another player in `player_pre`); `frame` increments a
  `frame_id` counter, expires stale remote snapshots and leaves the local player alone.
- **README.** Other-players matrix now marks `MobRender.on_ground` and `death_time` as
  used since 0.3.0 (fused ground rule, continuous-observation landing, snapshot expiry,
  death layer); jump/fall/landing row, limitations, LAN evidence gaps, untested areas,
  configuration sample and keys (`death`), screenshots provenance and Verification were
  updated. 0.2.0 and 0.1.1 verification are kept as history.
- **Version** `0.3.0` in `Cargo.toml`, `Cargo.lock`, `horizon-mod.toml` and the README.
  `screenshots/01`–`12` were not retaken; 0.2.0 and 0.3.0 captures are kept with the
  round review evidence, not in this repository.

### Verified

- `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`
  (21 passed), `cargo horizon-mod build` and `cargo horizon-mod check` pass; the package
  declares the same hooks as 0.2.0, including `hook:get_arm_pose` at contract v2 (hash
  matching the pinned SDK).
- Official launcher **0.2.111** (Nightly `c666da0`, isolated launcher home and game
  folder; local `.hmod` install; QA-verified build `native-c666da0-b19cfed9de8f` on the
  112,936 B package at `7932e07` (later release adds docs only), earlier smoke build
  `native-c666da0-8b86b4fd1831`; prebuilt game / API-only path): a pre-existing 0.2.0 config (17 keys, no `death`) loaded and `G` wrote back the
  18-key file with `"death": true`; local regression captured idle, eating a golden apple
  (item-use layer and `state.using` again), walk, an 11-block fall with fall damage, low
  health, hurt and sneak. The local synthetic model reported `death_time` as 0 while the
  death screen was up, so the death layer was not captured on the local body.
- **LAN verification (post-release, same code as this package)** — a two-client LAN
  session (raw offline host/guest clients, official 0.2.111, `native-c666da0-b19cfed9de8f`)
  observed from the host: remote `on_ground` jump and landing squash with decay, one
  landing from a 5-block fall, no squash after the guest jumped and landed out of view
  and the host turned back, remote item use (eating a golden apple, blocking with a
  shield), remote sword swing, the death settle over a 20-tick death, respawn, and
  idle/walk/run/sneak/hurt regressions; no panic. Not covered: remote bow/spyglass/goat
  horn/spear, the 600-frame TTL and a reused entity id, a vanilla-only death control,
  spear, and the attack layer isolated with `attack: false`. (The v0.3.0 tag README and
  CHANGELOG predate this run; the results are recorded in the round-8 LAN report and
  the registry entry.)

### Known issues and limits

- Another player's `MobRender.on_ground` comes from move packets and can lag a jump or
  landing by about a ping; the fused rule and the continuous-observation requirement
  keep that from producing a spurious or stuck squash. Remote landing was observed in
  the 0.3.0 two-client LAN test (jump, 5-block fall, out-of-view gap); the 600-frame TTL
  and a reused entity id were unit-tested only.
- The death layer only runs where `death_time > 0` is reported (another player's synced
  state). The local synthetic model reported `death_time` as 0, so local death keeps
  vanilla's tip-over and death screen; the settle on a dying other player was observed
  over LAN (without a vanilla-only control).
- Other players still get no low-health or climbing poses, and sprinting is still
  inferred from limb speed. Over LAN in 0.3.0, remote item use was exercised for eat and
  shield, remote swing and the death settle; other uses were not.
- `hook:use_animation` remains listed in `uses.json` (the mod does not implement it; the
  default is a no-op), as in 0.2.0.

## 0.2.0 — 2026-12-21

Configuration is read again on every world entry, item use gains an original pose layer
(now for other players as well, through a new `get_arm_pose` observation), and a light
attack-swing follow-through is added. 0.1.1 stays the registry-submitted build.

### Added

- **Configuration reload on world entry.** `sillymoves.txt` is read again whenever you
  enter a world: leave to the title screen and enter a world again (or restart the game)
  after editing it. In 0.1.1 the file was read once per game process; now the state
  (including the config flag and per-player snapshots) is dropped when the local player
  disappears on the title screen/disconnect (`client_tick_pre` and `render_frame_pre`),
  so the next world entry reloads it. The file is still not watched while you stay in a
  world. Verified in game: an in-world edit is not live (`G` still reports the old
  value), leaving to the title and re-entering loads it; a title-screen edit loads on
  entry, including `item_use: false` and back.
- **`get_arm_pose` observation (contract v2).** The mod implements `get_arm_pose` for
  the local player, other players and humanoid mobs, and **never changes the arm pose**
  (it always returns `None`): it only records `use_hand`, `ticks_using_item`,
  `use_animation`, `is_swinging` and `main_arm_left` in a per-frame table. The table is
  cleared in `render_frame_pre`, filled during the frame's humanoid extraction, merged
  in `render_player_pre` (local: host `local_item_use` plus the animation/swing
  observation; remote: the observation only, so a player with no observation is not
  using anything and no stale state survives) and read in `living_model_posed`. Other
  players' use and swing state was not readable in 0.1.1; health and climbing remain
  unreadable, and the on-ground flag is still not used.
- **Original item-use pose layer (`item_use`, default on).** While an item is in use, the
  arm holding it stays with vanilla's use pose and the item's own `arm_pose`; the mod
  adds head, torso, leg and root motion chosen by the vanilla `UseAnimation`: Eat (head
  down towards the hand with a chewing nod), Drink (head and chest back, slow sway),
  Block (low braced guard, shield-side foot forward, weight back), Aim for Bow /
  Crossbow / Trident / Spear (braced stance, slight side lean and twist, level head,
  slow breathing), Spyglass (head kept level and still, body leaning forward), TootHorn
  (head up, chest lifted, torso leaning back), Brush (bent forward, head down, slow
  scrubbing rhythm) and a light Generic layer for Bundle, no use animation or an unknown
  one. One-handed uses add a very light out-and-back compensation on the free arm; the
  two-handed uses (Aim, Block) leave both arms alone. The layer eases in over the first
  two ticks of a use and mixes with low health, hurt, airborne, riding and climbing
  weights; the idle head look-around is damped while using so the spyglass and the
  head-following arm poses stay aligned. All motion is deterministic in the model age.
- **Light attack-swing follow-through (`attack`, default on).** While `is_swinging` is
  reported (non-empty hand), the torso leans and twists into the blow, the head
  counter-turns to keep focus and the weight shifts onto the swinging side's foot; the
  arm swing stays vanilla. Skipped while an item is in use and damped by riding,
  climbing, airborne, low health and hurt.
- **Configuration keys `item_use` and `attack`** (both `true`). A file from 0.1.x without
  them loads with both on; unknown keys and nested values are still accepted; malformed
  JSON still falls back to defaults.
- **Tests.** 14 unit tests: configuration round trip, defaults, malformed-JSON rejection
  and the new keys; landing timer; leaving a world drops the state and the config flag;
  local and remote use/swing merging (including stale-state clearing); use-animation
  family mapping and arm/free-arm handedness; item-use and swing weight ramps and damping;
  per-family pose shapes, determinism and arm-side mirroring; that the arm holding the
  item is never touched; that upper and lower parts scale separately; the swing pose.

### Changed

- **Other players.** Item-use and swing state for other players is now read through
  `get_arm_pose`; `PlayerState` carries `use_animation`, `use_ticks`, `use_hand` and
  `swinging`. README's "Other players and LAN" section now states which state the client
  has, which of it the public API exposes, and which parts this mod uses: item use/swing
  are used (since 0.2.0), `MobRender.on_ground` is available but not used yet, sprinting
  is inferred from limb speed, health and climbing stay local-only. The remote
  `falling` latch is still not reset when a player leaves the view (noted as a known
  limitation; a snapshot expiry and `MobRender.on_ground` are planned).
- **README accuracy.** The "Differences from upstream" list now follows the upstream
  0.5.1 pack: it does contain water walking/floating, spyglass, brush, throwables, food,
  potions, bow, shield, tools/sword swings and punches, while crossbow/trident/mace/spear
  item actions are not in 0.5.1 and random/biome idles, dive and hop-running are work in
  progress or planned; `head2` only appears in the Just Expressions merged pack. The
  first-person note now says vanilla does not draw the local body in first person and
  that a mod opting into `render_first_person_body` gets the posed body. The
  `yield_to_cem` note says the no-op is deliberate (the upstream pack's item actions read
  `nbt(...)`, which Horizon's CEM runtime always reports as zero, so no bridge would make
  them trigger) and that no CEM mixin is added.
- **Version** `0.2.0` in `Cargo.toml`, `Cargo.lock`, `horizon-mod.toml` and the README.
  `screenshots/01`–`12` were not retaken; 0.2.0 captures are kept with the round-6 review
  evidence, not in this repository.

### Verified

- `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`
  (14 passed), `cargo horizon-mod build` and `cargo horizon-mod check` pass; the package
  declares `get_arm_pose` at contract v2 (hash matching the pinned SDK) and lists
  `hook:get_arm_pose` in `uses.json`.
- Official launcher **0.2.111** (Nightly `c666da0`, `native-c666da0-495ef3107eda`, route
  `prebuilt-api`, `left_out: []`) in an isolated launcher home and game folder: the local
  player's item use was captured for golden apple (Eat), water bottle (Drink), shield
  (Block), bow (Bow), crossbow (Crossbow), trident (Trident), spyglass (Spyglass), goat
  horn (TootHorn) and bundle (Generic), each with `state.using` non-empty; the arms stayed
  vanilla. Config reload (in-world edit → title → re-enter; title edit → enter;
  `item_use: false` and back to `true`) was verified in game, and idle/walk/fall/sneak/
  hurt/low-health/swing were captured as regression checks.
- Not run: LAN/other-player captures for the new observation, spear, the attack layer
  isolated with `attack: false`, `low_health` mixed with item use, and the first-person
  body.

### Known issues and limits

- Item use is a body-language layer: the arms stay vanilla, so eating/drinking read
  through head/torso motion plus the vanilla arm motion; swim/crawl/elytra keep their own
  poses with the arms left alone while using.
- `get_arm_pose` is asked for non-empty hands only: an empty-hand attack swing gets no
  follow-through; `is_swinging` does not say which hand is swinging (the layer assumes
  the main arm).
- Remote item-use/swing observation is not LAN-tested; other players still lack
  low-health and climbing poses; remote `MobRender.on_ground`/`death_time` and the
  remote `falling`-latch expiry are not used yet.
- CEM: `yield_to_cem` remains a no-op in this API-only build; no mixin is added.
- No new screenshots were added to `screenshots/`; the 0.1.x captures are kept as state
  captures (see the README provenance note).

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
