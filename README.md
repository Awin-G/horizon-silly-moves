# Silly Moves

Third-person player animations for [Horizon](https://github.com/horizon-rust/horizon) 26.3:
hand-written motion for standing, walking, sprinting, jumping, falling, landing, sneaking,
low health, hurt, swimming, crawling, climbing, elytra gliding, riding, item use and a light
attack-swing follow-through — for your own character and for the other players you can see.

<p align="center"><img src="icon.png" width="128" alt="Silly Moves icon"></p>

| | |
|---|---|
| Mod id | `sillymoves` |
| Version | `0.2.0` |
| Horizon | 26.3, native API 0.2; pinned to `c666da0ce8ba97d5542e9d321d40f9df10455e29` (Mixins pin `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`) |
| Side | client only |
| Licence | MIT (original code and animation math) |
| Source | <https://github.com/Awin-G/horizon-silly-moves> |

> 中文简介：Silly Moves 是 Horizon 26.3 的客户端第三人称玩家动画模组：待机呼吸/重心摇摆、
> 走跑摆臂与起伏、跳跃/下落/落地、潜行、低血量、受击、游泳、爬行、攀爬、鞘翅、骑乘、物品
> 使用姿态（进食/饮用/举盾/瞄准/望远镜/号角/刷子/通用层）与挥动跟随，本地玩家与可见的其他
> 玩家都会驱动。配置在进入世界时读取，改完回标题再进世界或重启即生效。全部代码与动画数学为
> 本项目原创（clean-room），**不包含**上游 Silly Moves 资源包的任何代码、模型、动画、贴图、
> 声音、图标或语言文本；上游由 Craftandoof 制作、All Rights Reserved，本项目与它无隶属或
> 背书关系。官方版为 API-only 原生模组（不含 mixin），在官方启动器 0.2.111 上可直接安装、
> 原生构建并运行。

Silly Moves is a **clean-room rewrite**, not a port or a translation. The original
[Silly Moves](https://modrinth.com/mod/silly-moves) by Craftandoof is an
All-Rights-Reserved Java resource pack; nothing from it is copied or shipped here. See
[Differences from upstream Silly Moves](#differences-from-upstream-silly-moves) and
[Licence and credits](#licence-and-credits).

## What it does

The mod adjusts the vanilla player pose through Horizon's `living_model_posed` hook and
observes item-use and swing state through `get_arm_pose` (it never replaces the arm pose).
It is purely visual: it does not add items or blocks, does not change movement, hitboxes,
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
| Item use | yes | yes, from the frame's `get_arm_pose` reading (LAN not re-tested in 0.2.0) | While an item is in use the arms stay with vanilla's use pose and the item's own `arm_pose` declaration; the mod adds an original layer on the head, torso, legs and root, chosen by the vanilla `UseAnimation`: eating (head down towards the hand, small chewing nod, relaxed stance), drinking (head and chest back, slow sway), blocking with a shield (low braced guard, shield-side foot forward, weight back), aiming with a bow / crossbow / trident / spear (braced stance, slight side lean and twist, level head, slow breathing), spyglass (head kept level and still, body leaning forward), goat horn (head up, chest lifted, torso leaning back), brush (bent forward, head down, slow scrubbing rhythm) and a light generic layer for a bundle, no use animation or an unknown one. One-handed uses add a very light out-and-back compensation on the free arm. The layer eases in over the first two ticks and is damped by riding, climbing, being airborne, low health and hurt. |
| Attack swing | yes | yes, when `get_arm_pose` reports the swing | A light follow-through while a swing runs: the torso leans and twists into the blow, the head counter-turns to stay on target and the weight moves onto the swinging side's foot. The arm swing itself stays vanilla. Skipped while an item is in use. |
| Head | yes | yes | Idle look-around and small head tilts; weaker while moving, and further reduced while sneaking, low on health, climbing or riding. |

Every group above has its own switch in the configuration file; `head`, `swim`, `crawl`,
`climb`, `elytra`, `riding`, `hurt`, `low_health`, `item_use` and `attack` are all on by
default. `strength` scales every added motion from 0 (plain vanilla) through 1 (default)
to 2 (double). `enabled` is the master switch, also bound to the `G` key.

### Other players and LAN

Other players are animated from what a client can actually read about them. Horizon's
client synchronises more about another player than the public mod API exposes, and the
API exposes it unevenly:

| State | Client has it? | Public mod API | This mod |
|---|---|---|---|
| Rendered pose, limb speed, hurt timer, passenger state, velocity | yes | `living_model_posed`, `render_player_pre`, entity reads | used |
| Item use and swing (`using_item`, `use_hand`, `ticks_using_item`, `use_animation`, `is_swinging`) | yes (synced, or inferred by the client from the held stack and use flags) | `get_arm_pose` (`HumanoidRenderState`), asked only for a non-empty hand | used since 0.2.0 for the item-use layer and the swing follow-through |
| On-ground flag | yes (`MobRender.on_ground`, from the server's move packets; can lag while standing still) | `render_player_pre` / `render_living_pre` event | **not used yet**: jump, fall and landing are still inferred from vertical velocity |
| Sprinting | yes (shared entity flags) | no read for another player | inferred from limb speed (walk animation speed above 0.93) |
| Health | yes (the health bar / death animation use it) | no read for another player (living health is local only) | not available: low health stays local-only |
| Climbing | no (the client does not simulate it for other players) | none | local-only |

So the table above marks low health and climbing as local-only, while jump/fall/landing
for others are still inferred from vertical velocity and a sprint is recognised from the
motion itself. Item use and swing for others were added in 0.2.0 through `get_arm_pose`;
the per-frame observation table is cleared at the start of every frame, and a frame
without an observation means the player is not using an item, so a stopped use leaves no
stale pose. `MobRender.on_ground` and remote `death_time` are available and are planned
for a later version, together with an expiry for remote snapshots that linger outside the
view (the current remote `falling` latch is not reset after a player leaves the view, which
can add one spurious landing squash when they reappear).

Verified in 0.1.0 over a LAN session (development build at Horizon `7da7e25c`; not repeated
in 0.2.0) with a host and a guest client (`lan open 0 commands`, guest
`connect localhost:<port>`):

- idle, walk, run, jump, fall, sneak, hurt and riding on the guest, seen from the host;
- crawling in a one-block-high barrier tunnel, two frames showing the alternating reach and
  leg phase;
- elytra: the host's `lan status` reported `fall_flying: true` and the guest glided, but
  the capture taken from the host was too far/dark to read the pose, so elytra is verified
  at the data level only;
- swimming for another player was **not** reached in the LAN session: the guest only
  waded upright and the follow-up attempt ended in drowning. The code path is the same
  `pose` branch that crawling uses, but remote swim has no captured evidence yet.

0.2.0 added the remote item-use and swing observation path and covers it with unit tests
(observation-only state, per-frame clearing, no stale state when the observation is
missing); it has **not** been run in a LAN session yet, and remote item use, remote swing
and the new item-use layer on another player remain to be captured.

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
be shaping the local player, so the mod's animations always run. That is deliberate, not
an oversight: even with the bridge, the original pack's item actions read `nbt(...)`, which
Horizon's CEM expression runtime always reports as zero, so the pack's item animations
could not trigger either; the mod does not add a mixin for CEM.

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
purpose: Horizon only lets a mod read its own configuration files. The file is read **when
you enter a world**: edit it, leave to the title screen and enter a world again (or
restart the game) and the new values apply. It is not read while you stay in the world,
and the mod does not watch the file. Missing files, missing keys, unreadable text and
malformed JSON fall back to defaults; the mod writes a diagnostic to standard error when
one is available. A file written by an older version (without `item_use` or `attack`)
loads with both of those on. Pressing `G` toggles `enabled` and writes the file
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
  "item_use": true,
  "attack": true,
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
| `item_use` | `true` | Original head/torso/leg pose layer while an item is in use, chosen by the vanilla use animation (eat, drink, block, bow/crossbow/trident/spear, spyglass, goat horn, brush, generic); local and other players (other players: code path, see below). |
| `attack` | `true` | Light torso/head follow-through while an attack or use swing is running (`is_swinging`); the arm swing stays vanilla. |
| `swim` | `true` | Swimming strokes and flutter kicks in water. |
| `crawl` | `true` | Crawling in the swimming pose out of water. |
| `climb` | `true` | Climbing ladders, vines and scaffolding (local player). |
| `elytra` | `true` | Elytra gliding pose. |
| `riding` | `true` | Passenger posture and seat sway. |
| `strength` | `1.00` | Multiplier for every added motion; clamped to 0–2 (0 = vanilla pose, 2 = double amplitude). |
| `yield_to_cem` | `true` | Accepted for compatibility; **no effect in this API-only build** (see above). |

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
  hurt, swim, crawl, climb, elytra, riding, head motion, an original item-use layer
  (eating, drinking, blocking with a shield, aiming a bow/crossbow/trident/spear, spyglass,
  goat horn, brush and a generic fallback) and a light swing follow-through. The upstream
  Silly Moves 0.5.1 release packs more than that: water walking and floating, surface and
  submerged swimming variants, fishing rod, throwables, food/potion use, bow, shield,
  tools/sword swings with three sword-swing variants, empty-hand punches, spyglass and
  brush item actions, and a full item-action set. Its 0.5.1 files contain no crossbow,
  trident, mace or spear item actions, and random/biome idles, dive and hop-running are
  listed by its author as work in progress or planned, not shipped. This mod does **not**
  attempt the full upstream repertoire: no water walking or floating, no random or
  biome-specific idles, no dive, no hop-running, no fishing-rod or throwable actions, no
  sword-swing categories, no empty-hand punch, no facial expressions (`head2`), and no
  elytra flight path animations.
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
- **Item use is a body-language layer, not an item animation system.** The arm holding the
  used item stays with vanilla's use pose and the item's own `arm_pose` declaration; the
  mod adds head, torso, leg and root motion chosen by the vanilla `UseAnimation`, plus a
  very light compensation on the free arm in one-handed uses. It does not raise the arm
  itself, so eating and drinking (whose vanilla third-person arm pose is a plain held-item
  pose) read through the head-down/back and torso motion together with the vanilla arm
  motion. The layer runs in the standing/crouching branch (including riding, damped);
  swimming, crawling and elytra keep their own poses with the arms left alone while an
  item is in use. A custom item with no use animation gets the generic layer. The 0.2.0
  layer was captured for eat, drink, block, bow, crossbow, trident, spyglass, goat horn and
  bundle on the local player; spear uses the aiming layer but was not captured, and the
  layer on another player has not been seen in a LAN session.
- **Attack follow-through only.** `is_swinging` is read through `get_arm_pose`, which is
  asked for non-empty hands only, so an empty-hand swing gets no layer; the layer itself is
  deliberately small (torso lean and twist, head counter-turn, weight shift) and the arm
  swing stays vanilla. It was captured with the vanilla swing on, but not isolated with
  `attack: false`.
- **Other players are still limited by the public client API.** The client synchronises
  more than the API exposes: item use and swing now come through `get_arm_pose` (for a
  non-empty hand), but health and a sprint flag have no public read for another player,
  the climbing flag is not simulated client-side for others, and the available
  `MobRender.on_ground` is not used yet. Jump, fall and landing for others therefore remain
  inferred from vertical velocity, and a sprint is inferred from limb speed. Other players
  get idle, walk/run, jump/fall/landing, sneak, hurt, riding, swim/crawl/elytra when their
  synced pose says so, and (since 0.2.0) the item-use and swing layers from `get_arm_pose`;
  they do not get low-health or climbing poses.
- **LAN evidence gaps.** The 0.1.0 LAN evidence covers idle, walk, run, jump, fall, sneak,
  hurt, riding and crawling; other-player swim was not reached, remote elytra is confirmed
  only at the data level, and remote riding hides the legs behind the horse. 0.2.0 did not
  re-run a LAN session: remote item-use/swing observation is implemented and unit-tested
  only. A remote `falling` latch that is still set when a player leaves and re-enters the
  view can add one spurious landing squash on reappearance; a snapshot expiry (and using
  `MobRender.on_ground`) is planned for a later version.
- **Cape, ears and elytra do not follow body bob.** They are separate layers and are not
  part of the `player#main`/`player_slim#main` pose. With a cape the motion amplitude is
  small; vanilla capes are not shown by default.
- **Geometry limits.** Only the seven root parts can be rotated, moved and scaled; there
  are no elbow or knee joints. Bent arms during a run are approximated by shortening the
  arms, the low-health hand-on-chest is a whole-arm rotation, and the landing squash moves
  the upper body down instead of bending the knees. Extreme angles could clip slightly.
- **First person is not touched.** Hand and held-item motion in first person is left to
  vanilla or to a dedicated first-person mod (such as Holdfast). Vanilla's first person
  does not draw the local body, so the local poses are seen in third person, in the
  inventory preview and on other players; a mod that opts into `render_first_person_body`
  (or a sleeping/free-camera view) still gets the posed body from this mod.
- **No CEM state bridge in this release.** The original Silly Moves pack loads in
  Horizon's CEM runtime but its state machine stays at its defaults; `yield_to_cem` has no
  effect. See the section above.
- **Configuration is file-only.** There is no settings screen; only the master switch
  has a key. Per-group switches require editing the file, then leaving to the title
  screen and entering a world again (or restarting the game).
- **Untested areas.** Sleeping, death and riptide-spin poses are intentionally left to
  vanilla and were not captured; dedicated servers, non-player models (the pose layers
  only act on `player#main` / `player_slim#main`; `get_arm_pose` also fires for humanoid
  mobs and is ignored for them), the item-use layer on another player, spear, the
  attack layer with `attack: false`, and other animation mods were not tested; screenshots
  come from isolated test worlds on the local development build and the official 0.2.111
  build.

## Verification (0.2.0)

**Version note.** 0.2.0 adds configuration reloading on world entry, the `get_arm_pose`
observation (item use and swing state for the local player and other players; the hook
never replaces the arm pose), the original item-use pose layer with a `item_use` switch,
and a light swing follow-through with an `attack` switch. 0.1.1 remains the
registry-submitted build; its fixes (landing squash, malformed-config rejection, licence
and wording) are kept. The `screenshots/01`–`12` files were not retaken for 0.2.0; the
0.2.0 captures and logs live with the round-6 review evidence in the workspace
(`docs/review-all/round6/silly-dev/`), not in this repository.

- **Local checks.** `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test` (14 tests), `cargo horizon-mod build` and
  `cargo horizon-mod check target/horizon-mod/sillymoves.hmod` pass. The tests cover the
  config reader (round trip, defaults for missing keys, malformed-JSON rejection, the new
  `item_use`/`attack` keys, old files without them), the landing timer, dropping state and
  the config flag when the world is left, merging the local/remote use state with the arm
  observation, the use-animation family mapping and arm/free-arm handedness, the item-use
  and swing weight ramps and damping, the per-family pose shapes and determinism, that the
  arm holding the item is never touched, and upper/lower layer scaling.
- **Package.** The package reports `get_arm_pose` under the pinned SDK's contract v2
  (hash `eb2c1a6abd4f84b72fca4b77f8191bea`, matching the SDK surface) and lists
  `hook:get_arm_pose` in its `uses.json`. The `.hmod` embeds this README, so its final
  size and SHA-256 for the branch head are recorded in the round-6 review report rather
  than here.
- **Official launcher 0.2.111, Nightly `c666da0`, isolated launcher home and game
  folder.** The 0.2.0 package was installed as a local `.hmod` into the isolated instance
  (`mods add-github` was not used for this run: the GitHub API rate limit was hit, and
  installing the branch URL goes through the same launcher validation and native build)
  and native-built by the launcher: `native-c666da0-495ef3107eda`, route `prebuilt-api`,
  `left_out: []`; the game process mapped `libmod_silly_moves.so` from that build. The
  launcher listed it as `sillymoves 0.2.0 (native mod, from GitHub:
  Awin-G/horizon-silly-moves @ 263a589)`.
- **Item use, local player (real game).** On a stone platform in a test world, viewed from
  a fixed side/front camera in third person, with `state.using` non-empty in every
  capture: golden apple (Eat; head down and forward, torso lean, chewing nod; the apple
  was consumed), water bottle (Drink), shield (Block; low guard, staggered stance), bow
  (Bow; arrows in the inventory), crossbow (Crossbow), trident (Trident), spyglass
  (Spyglass; head level, body forward), goat horn (TootHorn) and bundle (Generic). In
  every case the arms stayed with vanilla's use pose. Spear and a use-animation-unknown
  custom item were not captured (the layered code paths are the `Aim` / `Generic` poses,
  covered by unit tests).
- **Config reload and `item_use` off (real game).** (1) In the world, the config file was
  changed to `enabled: false`; pressing `G` showed `Silly Moves: animations OFF` (the
  in-memory value was still `true`, so the edit was not live). Leaving to the title
  screen and entering the world again, then pressing `G`, showed
  `Silly Moves: animations ON`: the title-screen exit had reloaded the file (`enabled:
  false`). (2) At the title screen the file was set to `enabled: false, item_use: false`;
  after entering the world `G` showed `animations ON` (the title-time edit was loaded) and
  the file written by `G` contained `item_use: false`. Holding right click on a golden
  apple with `item_use: false` gave `state.using` non-empty and a `UseAnimation::Eat` use
  with no item-use layer (upright head and torso, vanilla use arm); after another title
  screen edit to `item_use: true` and re-entry, the eating layer was back. The on/off
  eating frames are side by side in the round-6 evidence
  (`comparisons/cmp-eat-item_use.png`). The old-format file (15 keys, no `item_use` or
  `attack`) that the isolated world started with loaded with both on, and `G` wrote the
  17-key file.
- **Regression (real game, default config).** Captured: idle, walk (0.6 s forward,
  `on_ground` true), a fall from 11 blocks (arms spread, legs apart, landed with fall
  damage), sneak, hurt (`damage @s 3`: red flash and recoil, `hurt_time` 5), low health
  (3/20: bent over, right hand on chest) and a vanilla arm swing with `attack` on. The
  other layers were not changed by 0.2.0 except the head layer's damping while an item is
  in use (zero otherwise), and the landing/config tests still pass; the 0.1.1 QA run
  covered the remaining states (`swim`, `crawl`, `climb`, `elytra`, `riding`) on the same
  animation code.
- **Not run in 0.2.0.** LAN/other-player captures (remote item-use/swing observation and
  merging are implemented and unit-tested only), spear, the attack layer isolated with
  `attack: false`, `low_health` combined with item use, `MobRender.on_ground`-based remote
  grounding, and the first-person body.
- **0.1.1 evidence (kept for history).** 0.1.1 fixed the landing squash while standing,
  rejected truncated/malformed config files as a whole, corrected the `LICENSE`
  copyright holder and the config wording; it was installed from its release asset in the
  official launcher (`native-c666da0-221beafd1d37`), the landing sequence and the
  malformed/partial config cases were re-checked in game, `cargo test` passed its two
  tests, and `screenshots/01`–`07` were taken on the official 0.2.111 build (0.1.0
  sources), while `screenshots/08`–`12` come from the local development build at Horizon
  `7da7e25c` (0.1.0-era; the mixin state bridge is not part of this release).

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

**0.2.0 was not re-photographed here.** No file was added to `screenshots/` for 0.2.0;
the 0.1.x captures below are kept as state captures. The 0.2.0 item-use, config-reload
and regression captures, logs and comparison montages are kept with the round-6 review
evidence in the workspace (`docs/review-all/round6/silly-dev/evidence/`), outside this
repository. `01`–`07` were taken on the official 0.2.111 launcher build (0.1.0 sources);
`08`–`12` come from the local development build at Horizon `7da7e25c` (0.1.0-era, with the
mixin CEM bridge that 0.1.1 removed).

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
| `screenshots/11-other-idle.png` | Another player seen over LAN, idle (0.1.0 development build). |
| `screenshots/12-other-crawl.png` | Another player crawling in a one-block-high tunnel (LAN, 0.1.0 development build). |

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
