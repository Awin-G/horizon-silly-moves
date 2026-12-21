# Silly Moves

Third-person player animations for [Horizon](https://github.com/horizon-rust/horizon) 26.3:
hand-written motion for standing, walking, sprinting, jumping, falling, landing, sneaking,
low health, hurt, swimming, crawling, climbing, elytra gliding and riding — for your own
character and for the other players you can see.

<p align="center"><img src="icon.png" width="128" alt="Silly Moves icon"></p>

| | |
|---|---|
| Mod id | `sillymoves` |
| Version | `0.1.1` |
| Horizon | 26.3, native API 0.2; pinned to `c666da0ce8ba97d5542e9d321d40f9df10455e29` (Mixins pin `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`) |
| Side | client only |
| Licence | MIT (original code and animation math) |
| Source | <https://github.com/Awin-G/horizon-silly-moves> |

> 中文简介：Silly Moves 是 Horizon 26.3 的客户端第三人称玩家动画模组：待机呼吸/重心摇摆、
> 走跑摆臂与起伏、跳跃/下落/落地、潜行、低血量、受击、游泳、爬行、攀爬、鞘翅、骑乘与头部
> 小动作，本地玩家与可见的其他玩家都会驱动。全部代码与动画数学为本项目原创（clean-room），
> **不包含**上游 Silly Moves 资源包的任何代码、模型、动画、贴图、声音、图标或语言文本；上游
> 由 Craftandoof 制作、All Rights Reserved，本项目与它无隶属或背书关系。官方版为 API-only
> 原生模组（不含 mixin），在官方启动器 0.2.111 上可直接安装、原生构建并运行。

Silly Moves is a **clean-room rewrite**, not a port or a translation. The original
[Silly Moves](https://modrinth.com/mod/silly-moves) by Craftandoof is an
All-Rights-Reserved Java resource pack; nothing from it is copied or shipped here. See
[Differences from upstream Silly Moves](#differences-from-upstream-silly-moves) and
[Licence and credits](#licence-and-credits).

## What it does

The mod adjusts the vanilla player pose through Horizon's `living_model_posed` hook. It
is purely visual: it does not add items or blocks, does not change movement, hitboxes,
reach, attack speed or any gameplay value, and sends nothing to servers.

| State | Local player | Other players | What you see on top of the vanilla pose |
|---|---|---|---|
| Idle | yes | yes | Chest breathing (torso, head and arms rise, chest expands slightly), slow weight shift, arms hanging a little out and drifting, small leg sway. |
| Walk | yes | yes | Larger arm swing and stride, torso twist with the head counter-rotating, forward lean, a small bounce and hip sway. |
| Run | yes | yes | Bigger swing, arms angled like bent elbows (via arm length scale), deeper lean, stronger bounce and side-to-side sway, legs slightly apart. |
| Jump / fall / landing | yes | yes (inferred from velocity) | Rising: arms up and forward, knees tucked, torso tilted back. Falling: arms spread wide and flapping, legs apart, slight body roll. Landing: a short (~7 tick) squash of torso, head and arms with a forward lean. Other players have no ground flag on the client, so jump, fall and the landing squash are inferred from their vertical velocity. |
| Sneak | yes | yes | Hunched back, arms held out and forward, lower slow sway, small steps while sneaking. |
| Low health | yes | no (client cannot read other players' health) | Blends in below 35% health and is at full strength at 15%: slouch, head down, right hand across the chest, left arm hanging, trembling and heavy breathing; idle/walk/run deltas are reduced so the pose reads clearly. |
| Hurt | yes | yes | Short recoil over the hurt timer (up to 4 ticks): torso and head back, arms up, a step apart; the arms stay out of the way while an item is in use. |
| Swim | yes | yes, when the swimming pose is active | Alternating arm strokes and flutter kicks, body roll and pitch, head up; arms stay put while an item is in use. |
| Crawl | yes | yes, when the swimming pose is active out of water | Wriggling crawl, arms reaching hand over hand, legs alternating, head up. |
| Climb | yes | no (the climbing flag is local only) | On ladders, vines and scaffolding: body close to the wall, arms reaching high one after the other, knees bent alternately, gentle rise and fall. |
| Elytra | yes | yes, when the gliding pose is active | Arms swept back and out like wings, legs together and back, slight body pitch, slow banking. |
| Riding | yes | yes | Adds a light seat sway and, when the vanilla pose has not already lifted the legs (other players), raises the legs forward. On a horse the local base pose usually already puts the legs forward, so only the sway is added. |
| Head | yes | yes | Idle look-around and small head tilts; weaker while moving, and further reduced while sneaking, low on health, climbing or riding. |

Every group above has its own switch in the configuration file; `head`, `swim`, `crawl`,
`climb`, `elytra`, `riding`, `hurt` and `low_health` did not exist in the first local
prototype and are all on by default. `strength` scales every added motion from 0 (plain
vanilla) through 1 (default) to 2 (double). `enabled` is the master switch, also bound to
the `G` key.

### Other players and LAN

Other players are animated from what a client can actually read about them: their
rendered pose, limb speed, hurt timer, passenger state and velocity; a client receives no
sprint flag, ground flag, health, item-use state or climbing flag for other players. That
is why the table above marks low health, item use and climbing as local-only, and why
jump/fall/landing for others are inferred from vertical velocity and a sprint is
recognised from the motion itself.

Verified over a LAN session with a host and a guest client (`lan open 0 commands`,
guest `connect localhost:<port>`):

- idle, walk, run, jump, fall, sneak, hurt and riding on the guest, seen from the host;
- crawling in a one-block-high barrier tunnel, two frames showing the alternating reach and
  leg phase;
- elytra: the host's `lan status` reported `fall_flying: true` and the guest glided, but
  the capture taken from the host was too far/dark to read the pose, so elytra is verified
  at the data level only;
- swimming for another player was **not** reached in the LAN session: the guest only
  waded upright and the follow-up attempt ended in drowning. The code path is the same
  `pose` branch that crawling uses, but remote swim has no captured evidence yet.

## Resource packs and the original Silly Moves pack

Horizon 26.3 has a built-in CEM (Custom Entity Models) runtime that can load EMF-style
player `.jem` models, including the two files in the original Silly Moves resource pack.
**This release does not drive that CEM state machine.** It is an API-only build: it
contains no mixins, and Horizon's synthetic local-player model is not given the
`on_ground`, `health`, `is_sprinting` and `is_climbing` values the CEM expressions read.
The original pack therefore still loads and its model geometry is used, but its
state machine stays at its default states, and this mod's own animations drive the player.

The earlier development build of this mod (for Horizon `7da7e25c`) carried a single
`[[native.mixin]]` state bridge that copied those four values onto the player model at
the end of `Game::tick_player_model`. With it, the original pack's falling (arms spread)
and low-health (bent over, hand on chest) states were confirmed to trigger in a test
world, and run/idle/walk showed motion; the jump apex difference was not clearly visible
and was never fully confirmed. That bridge is **not** part of this release because the
official Horizon launcher 0.2.111 cannot native-build a mod that contains mixins
(upstream issue [horizon-rust/horizon#25626](https://github.com/horizon-rust/horizon/issues/25626)).
Keeping the mod API-only is what lets it install and build directly on the official
launcher today. The full build with the bridge is kept in local development; it can
return once the official tooling builds mixin mods again.

The `yield_to_cem` configuration key is kept so existing configuration files stay valid,
but it has no effect in this build: without the state bridge no CEM model is considered to
be shaping the local player, so the mod's animations always run.

Even with the bridge, a few inputs of the CEM expression language are always zero in
Horizon (`nbt(...)`, `fluid_depth_up`, `height_above_ground`, `is_first_person_hand`) and
the `head2` part used by the back-port's expression packs does not exist, so the original
pack cannot be fully complete without changes in Horizon itself.

## Install

### Horizon launcher, from GitHub

1. Open the Horizon launcher → **Mods** → **Add from GitHub**.
2. Enter `https://github.com/Awin-G/horizon-silly-moves`.
3. Approve native code when the launcher asks: native mods are compiled on your machine
   against the exact SDK of their pinned Horizon build and run with the same access to
   your computer as the game.
4. The launcher resolves the latest release `.hmod` (or the source archive), checks it
   against the pinned build and native-builds it for your instance.

This is the same path any native mod installed from GitHub takes; it is separate from
registry review. The release is built for Horizon 26.3 Nightly **`c666da0`**
(`c666da0ce8ba97d5542e9d321d40f9df10455e29`). Native mods are rebuilt when the Horizon
build changes; if a newer Nightly changes the API this mod uses, the pin has to be
updated and the mod rebuilt.

### Registry

Once the registry submission (`horizon-rust/horizon-mods`) is merged, the mod is available
from the launcher's mod browser and [playhorizon.dev/mods](https://playhorizon.dev/mods)
as `sillymoves`. The kit for that submission lives in this repository's `registry/`
directory.

### Notes

- **Client-side only.** Nothing is installed on the server and nothing is sent to it. In
  singleplayer, and on servers with the mod installed locally, your own character is
  animated; other players see animations for their own character only if they also have
  the mod installed. The mod does not change any gameplay, so it needs no server opt-in
  and no other player's consent beyond what the server allows for client mods.
- No other mod is required or declared as a dependency.
- No settings screen is included; the configuration file below is the only place for
  the per-group switches.

## Configuration

File: `<game dir>/config/sillymoves.txt` (JSON). The mod name is the file name on
purpose: Horizon only lets a mod read its own configuration files. Missing files, missing
keys, unreadable text and malformed JSON fall back to defaults the first time you enter a
world; the mod writes a diagnostic to standard error when one is available. The file is
read once per game process, so edit it and then restart the game — leaving the world and
rejoining does not reload it. Pressing `G` toggles `enabled` and writes the file
immediately.

```json
{
  "enabled": true,
  "idle": true,
  "locomotion": true,
  "airborne": true,
  "sneak": true,
  "low_health": true,
  "head": true,
  "hurt": true,
  "swim": true,
  "crawl": true,
  "climb": true,
  "elytra": true,
  "riding": true,
  "strength": 1.00,
  "yield_to_cem": true
}
```

| Key | Default | Effect |
|---|---|---|
| `enabled` | `true` | Master switch; `G` toggles it, saves, and shows `Silly Moves: animations ON/OFF` in chat. |
| `idle` | `true` | Idle breathing, weight shift and arm drift. |
| `locomotion` | `true` | Walk and run arm swing, stride, bounce, lean and torso twist. |
| `airborne` | `true` | Jump, fall and landing poses. |
| `sneak` | `true` | Crouched idle and sneak-walk. |
| `low_health` | `true` | Low-health slouch, hand on chest and trembling (local player). |
| `head` | `true` | Idle look-around and head tilts. |
| `hurt` | `true` | Hurt recoil (local and other players, from the hurt timer). |
| `swim` | `true` | Swimming strokes and flutter kicks in water. |
| `crawl` | `true` | Crawling in the swimming pose out of water. |
| `climb` | `true` | Climbing ladders, vines and scaffolding (local player). |
| `elytra` | `true` | Elytra gliding pose. |
| `riding` | `true` | Passenger posture and seat sway. |
| `strength` | `1.00` | Multiplier for every added motion; clamped to 0–2 (0 = vanilla pose, 2 = double amplitude). |
| `yield_to_cem` | `true` | Accepted for compatibility with the development build; **no effect in this API-only release** (see above). |

Controls: `G` toggles the master switch (key label "Silly Moves: toggle animations",
category "Silly Moves"). There are no chat or server commands.

## Differences from upstream Silly Moves

- **Clean-room rewrite, not a port.** The upstream Silly Moves by Craftandoof is an
  All-Rights-Reserved **resource pack** for Java Edition that relies on the EMF and ETF
  mods (both LGPL-3.0) and its CEM expression files. It targets Minecraft 1.21.2–1.21.11
  and does not support 26.3. None of its code, models, textures, animation files, sounds,
  icons or language text is used, copied, adapted or shipped here. All motion in this
  mod is original math written for Horizon's pose hook.
- **Different mechanism.** Upstream drives skeleton animations through CEM expressions;
  this mod edits the poses of the vanilla player model bones (`root`, `head`, `body`,
  arms, legs) from hand-written weights, with no `.jem` files and no resource pack of its
  own.
- **Different scope.** This mod covers idle, walk/run, jump/fall/land, sneak, low health,
  hurt, swim, crawl, climb, elytra, riding and head motion. It does **not** attempt the
  full upstream repertoire: no random idle variations, no biome-specific idles, no
  hop-running, dive or water-walking variants, no item-specific animations (eating,
  drinking, bows/crossbows, shields, tools/swords, punch categories), no facial
  expressions (`head2`), and no elytra flight path animations.
- **Name and credit.** The name is kept as a tribute to the mod that inspired it. This
  project is not affiliated with, sponsored or endorsed by Craftandoof or the Silly Moves
  authors. The original is credited and linked on this page and in the registry entry.

## Limitations

- **Not a full recreation of the upstream pack.** The original is a hand-animated pack
  with 96 animation blocks and over a thousand expressions; here each state is a small
  set of tuned offsets. Expect a readable, stylised motion rather than frame-perfect
  parity, and smaller idle amplitudes than upstream.
- **No facial expressions.** Horizon's player model has only a `head` box (plus the hat
  layer); there are no eye or eyebrow bones to pose. Just Expressions (CC-BY-NC-SA-4.0)
  is not copied, and the upstream pack's All-Rights-Reserved files are not either.
- **No item-specific actions.** The mod does not read item types. While the local player
  is using an item (`using_item`), the arms are left to the vanilla use pose, and attacks
  are not separately recognised: the vanilla swing runs with this mod's arm and body
  motion layered on it. Eating, drawing a bow, raising a shield or swinging a tool have no
  dedicated animation.
- **Other players are limited by the client API.** A client cannot read another player's
  health, item use, climbing flag, sprint flag or exact ground state, and Horizon does
  not sync them. Other players therefore get idle, walk/run, jump/fall/landing, sneak,
  hurt, riding, and swim/crawl/elytra when their synced pose says so; they do not get
  low-health, item-use or climbing poses.
- **LAN evidence gaps.** Other-player swim was not reached in the LAN test; remote elytra
  is confirmed only at the data level (no readable pose screenshot); remote riding was
  seen but the leg position is hidden by the horse. Other-player states were checked
  without a proper side-on capture in some cases.
- **Cape, ears and elytra do not follow body bob.** They are separate layers and are not
  part of the `player#main`/`player_slim#main` pose. With a cape the motion amplitude is
  small; vanilla capes are not shown by default.
- **Geometry limits.** Only the seven root parts can be rotated, moved and scaled; there
  are no elbow or knee joints. Bent arms during a run are approximated by shortening the
  arms, the low-health hand-on-chest is a whole-arm rotation, and the landing squash moves
  the upper body down instead of bending the knees. Extreme angles could clip slightly.
- **First person is not touched.** Hand and held-item motion in first person is left to
  vanilla or to a dedicated first-person mod (such as Holdfast). The world body rendered
  in first person does receive the poses.
- **No CEM state bridge in this release.** The original Silly Moves pack loads in
  Horizon's CEM runtime but its state machine stays at its defaults; `yield_to_cem` has no
  effect. See the section above.
- **Configuration is file-only.** There is no settings screen; only the master switch
  has a key. Per-group switches require editing the file and restarting the game.
- **Untested areas.** Sleeping, death and riptide-spin poses are intentionally left to
  vanilla and were not captured; dedicated servers, non-player models and other
  animation mods were not tested; screenshots come from isolated test worlds on the
  local development build and the official 0.2.111 build.

## Verification (0.1.1)

**Version note.** 0.1.1 is the registry-submitted build. Compared with the 0.1.0
pre-release it fixes the landing squash staying active while standing on the ground (the
timer was reset every grounded frame; it now starts only when arriving from the air and
decays over about 7 ticks), makes a truncated or otherwise malformed config file fall
back to defaults instead of being partly applied, corrects the copyright holder in
`LICENSE` to Awin-G (removing an early internal project name), tidies source comments
and fixes the config wording (`restart`, not `rejoin`). The package size and SHA-256
differ from 0.1.0 because `LICENSE` and the sources are embedded in the `.hmod`.
`screenshots/01`–`12` were captured on the 0.1.0/development builds before this landing
fix and are kept as state captures; the landing behaviour was re-checked on the 0.1.1
release asset (standing no longer shows the squash; it starts on landing and decays).

- **Package and checker.** `cargo horizon-mod build` builds
  `target/horizon-mod/sillymoves.hmod`; the official `cargo-horizon-mod` at Horizon
  `c666da0` accepts it as
  `native-1/c666da0ce8ba97d5542e9d321d40f9df10455e29/e59da9094f0c2fdda6c627fe9eff22dec6a906f0`,
  portable, with no mixins or modules. `cargo horizon-mod check` on the package passes.
  The size and SHA-256 of the release asset are on the release page and in the registry
  entry.
- **Official launcher 0.2.111, Nightly `c666da0`.** Staged into an isolated launcher
  home, validated and native-built by the launcher from the source package (API-only
  prebuilt-API path, so no mixin support is involved), and run in a test world.
  `screenshots/01`–`07` come from that build (idle, walk, run, jump, sneak, hurt, and the
  `G` toggle returning to the vanilla pose). The capture predates the public release
  repository; installing the published 0.1.0 release with `mods add-github` uses the
  same official launcher path and package. The 0.1.1 release asset was installed the
  same way (SHA-256 matched; `native-build` produced `native-c666da0-221beafd1d37`,
  `left_out: []`) and run in a world.
- **Development-build evidence.** Low health, swim, crawl, climb, elytra, riding, the
  toggle/config behaviour and the LAN tests were captured on the local development build
  at Horizon `7da7e25c`; the animation code is the same as in this release (the only
  difference is the removed mixin state bridge). `screenshots/08`–`12` are from that
  evidence set; the CEM bridge results from that build are described above and are not
  claimed for this release.
- **Local checks.** `cargo test` runs two tests: the configuration reader
  (round-trip/defaults and rejection of malformed JSON) and the landing-timer
  transitions; CI is set up to run `cargo fmt -- --check`,
  `cargo clippy --all-targets -- -D warnings`, `cargo test`, the official build and the
  package check (see
  `.github/workflows/ci.yml`); the Actions result for the release commit is the record of
  the last run. Raw counts and the release package's size/SHA-256 are in the release notes
  (`CHANGELOG.md`).

## Building

Requirements: Rust (the pinned Horizon SDK toolchain is picked up by
`cargo-horizon-mod`), `cargo-horizon-mod` installed from the exact Horizon commit pinned
in `horizon-mod.toml`, and a network connection for the first SDK fetch.

```sh
cargo install --locked --git https://github.com/horizon-rust/horizon \
  --rev c666da0ce8ba97d5542e9d321d40f9df10455e29 cargo-horizon-mod

cargo horizon-mod build
cargo horizon-mod check target/horizon-mod/sillymoves.hmod
```

`horizon-mod.toml` pins `game = "26.3"`, `horizon = "c666da0..."` and
`mixins = "e59da909..."`. The mod uses no mixins or modules; it pins the list-backed
`e59da909` mixins revision because the currently released tool list does not pin the
`4b21053b491513f3991272cca1898e39889de06c` revision that the built-in mixins tool reports. `Cargo.toml` depends on
`horizon-mod-api` under `.horizon/sdk/` (fetched by `cargo-horizon-mod`, gitignored).
`cargo horizon-mod update` moves the pin when a newer Nightly is adopted.

To see the mod without installing it, the launcher workflow is the supported route:
`cargo horizon-mod build`, then the launcher's native build of that `.hmod`, or
`Add from GitHub` on a release. The launcher rebuilds native mods when Horizon changes.

## Repository layout

| Path | Contents |
|---|---|
| `horizon-mod.toml` | Mod identity, API, capabilities, pinned Horizon/Mixins revisions |
| `Cargo.toml`, `Cargo.lock`, `src/` | Native module (`lib.rs` hooks, `state.rs` per-player snapshots, `anim.rs` animation math, `config.rs` config, `cem_state.rs` compatibility flag) |
| `icon.png` | Original icon (256×256) |
| `screenshots/` | In-game captures listed below |
| `CHANGELOG.md` | Release history |
| `registry/` | Registry entry, icon, PR description and submission instructions |
| `.github/workflows/ci.yml` | Format, clippy, tests, official build and package check |
| `LICENSE`, `NOTICE` | MIT licence and the clean-room/upstream statement |

Detailed development notes and the upstream research are kept in the local workspace
and are not part of the public repository or package.

## Screenshots

All captures are real in-game screenshots taken with `horizon-ctl screenshot` in isolated
test worlds. They show the vanilla game world, which is normal for mod screenshots;
no Silly Moves pack assets are shown and none are included in this repository.

| File | Shows |
|---|---|
| `screenshots/01-idle.png` | Idle, third-person back view (official 0.2.111 build). |
| `screenshots/02-walk.png` | Walking forward. |
| `screenshots/03-run.png` | Sprinting: bent-arm look, deeper lean, big steps. |
| `screenshots/04-jump.png` | Jump: arms forward/up, knees tucked. |
| `screenshots/05-sneak.png` | Sneaking: hunched, arms held forward. |
| `screenshots/06-hurt.png` | Hurt recoil during a damage tick. |
| `screenshots/07-toggle-off.png` | `G` toggled off: the vanilla pose for comparison. |
| `screenshots/08-low-health.png` | Low health (3/20): bent over, right hand on the chest. |
| `screenshots/09-climb.png` | Climbing a ladder: alternating high hand and bent knee. |
| `screenshots/10-elytra.png` | Elytra gliding: arms swept back, legs together. |
| `screenshots/11-other-idle.png` | Another player seen over LAN, idle. |
| `screenshots/12-other-crawl.png` | Another player crawling in a one-block-high tunnel (LAN). |

<p align="center">
  <img src="screenshots/01-idle.png" width="380" alt="Idle">
  <img src="screenshots/03-run.png" width="380" alt="Run">
  <img src="screenshots/08-low-health.png" width="380" alt="Low health">
  <img src="screenshots/09-climb.png" width="380" alt="Climb">
</p>

## Licence and credits

- **Code and animation math:** written for this project by Awin-G, **MIT**; see
  `LICENSE`. There is no third-party code in the mod.
- **Inspiration:** [Silly Moves](https://modrinth.com/mod/silly-moves) by Craftandoof —
  All Rights Reserved. The original is credited here as the inspiration and namesake;
  no code, models, textures, animation files, sounds, icons or language text from it is
  copied, adapted or redistributed. This project is an independent clean-room rewrite
  and is not affiliated with, sponsored or endorsed by Craftandoof or the Silly Moves
  authors.
- **No Mojang assets:** no Minecraft code, textures, models, sounds, language files or
  data tables are included. Minecraft is a trademark of Mojang Synergies AB / Microsoft.
- **Horizon:** [Horizon](https://github.com/horizon-rust/horizon) is an independent
  project; this mod is an add-on for it and is not affiliated with its maintainers. The
  engine hook points and build tooling belong to Horizon / horizon-rust and are used
  unmodified.
- **Screenshots** show the vanilla game world rendered by the player's own copy of the
  game. The original icons and the `generate.py` source in the development kit are
  original artwork, MIT, created for this project.

## Related mods

- **Body Motion** (`bodymotion` in the registry) is another client-side third-person
  animation mod for Horizon and covers some of the same ground (eating, climbing, riding,
  swimming, falling, crawling, elytra). This mod was not tested together with Body
  Motion; both animate the player model through the same `living_model_posed` pose hook,
  so their motions may layer on top of each other or override each other, and there is no
  code or asset shared between them. Use one if you want predictable results.
- **Holdfast** (first-person arm/hand body) is complementary: Silly Moves does not touch
  first-person hands, so a first-person mod can run alongside it.
- Any mod that drives the same pose hook (for example a CEM-focused mod) is untested and
  may layer on top of these poses.
