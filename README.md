# Silly Moves

Third-person player animations for [Horizon](https://github.com/horizon-rust/horizon) 26.3:
hand-written motion for standing, walking, sprinting, jumping, falling, landing, sneaking,
low health, hurt, swimming, crawling, climbing, elytra gliding, riding, item use and a light
attack-swing follow-through — for your own character and for the other players you can see.

<p align="center"><img src="icon.png" width="128" alt="Silly Moves icon"></p>

| | |
|---|---|
| Mod id | `sillymoves` |
| Version | `0.4.0` |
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
reach, attack speed or any gameplay value, and sends nothing to servers. 0.4.0 adds an
opt-in **first-person body** (`first_person_body`, off by default), **wading and floating**
layers for standing in water, and **low-health sneak and crawl** variants.

| State | Local player | Other players | What you see on top of the vanilla pose |
|---|---|---|---|
| Idle | yes | yes | Chest breathing (torso, head and arms rise, chest expands slightly), slow weight shift, arms hanging a little out and drifting, small leg sway. |
| Walk | yes | yes | Larger arm swing and stride, torso twist with the head counter-rotating, forward lean, a small bounce and hip sway. |
| Run | yes | yes | Bigger swing, arms angled like bent elbows (via arm length scale), deeper lean, stronger bounce and side-to-side sway, legs slightly apart. |
| Jump / fall / landing | yes | yes (synced ground flag fused with velocity since 0.3.0) | Rising: arms up and forward, knees tucked, torso tilted back. Falling: arms spread wide and flapping, legs apart, slight body roll. Landing: a short (~7 tick) squash of torso, head and arms with a forward lean. For other players the client's synced `MobRender.on_ground` flag decides air/ground (it covers the jump apex, where velocity alone looks grounded), fused with vertical velocity; a landing squash only starts when a continuously observed player goes from air to ground, so a player who reappears after being out of view gets none. |
| Sneak | yes | yes | Hunched back, arms held out and forward, lower slow sway, small steps while sneaking. |
| Low health | yes | no (client cannot read other players' health) | Blends in below 35% health and is at full strength at 15%: slouch, head down, right hand across the chest, left arm hanging, trembling and heavy breathing; idle/walk/run deltas are reduced so the pose reads clearly. When sneaking, a low-health variant sits lower and curls further in with the right hand pressed to the chest and the left arm bracing; when crawling, it slows down, drops closer to the ground and drags the left arm under the chest. Local player only. |
| Hurt | yes | yes | Short recoil over the hurt timer (up to 4 ticks): torso and head back, arms up, a step apart; the arms stay out of the way while an item is in use. |
| Swim | yes | yes, when the swimming pose is active | Alternating arm strokes and flutter kicks, body roll and pitch, head up; arms stay put while an item is in use. |
| Crawl | yes | yes, when the swimming pose is active out of water | Wriggling crawl, arms reaching hand over hand, legs alternating, head up. |
| Wading | yes | yes (synced in-water flag + fused ground state; observed over LAN in 0.4.0) | In water with the feet on the ground: heavier, slower high steps, the body sunk a little and leaning forward, the arms held out for balance, a slow water bob and sway. The wade layer supplies its own steps, so the ordinary walk/run swing is reduced. |
| Floating | yes | yes (synced in-water flag + fused ground state; observed over LAN in 0.4.0) | In water off the ground, not in the swim pose: slow sculling arms, treading legs, a gentle bob and sway, the body tipped a little back with the head up. Walking layers are off. |
| Climb | yes | no (the climbing flag is local only) | On ladders, vines and scaffolding: body close to the wall, arms reaching high one after the other, knees bent alternately, gentle rise and fall. |
| Elytra | yes | yes, when the gliding pose is active | Arms swept back and out like wings, legs together and back, slight body pitch, slow banking. |
| Riding | yes | yes | Adds a light seat sway and, when the vanilla pose has not already lifted the legs (other players), raises the legs forward. On a horse the local base pose usually already puts the legs forward, so only the sway is added. |
| Item use | yes | yes, from the frame's `get_arm_pose` reading (LAN: eat and shield observed on another player in 0.3.0) | While an item is in use the arms stay with vanilla's use pose and the item's own `arm_pose` declaration; the mod adds an original layer on the head, torso, legs and root, chosen by the vanilla `UseAnimation`: eating (head down towards the hand, small chewing nod, relaxed stance), drinking (head and chest back, slow sway), blocking with a shield (low braced guard, shield-side foot forward, weight back), aiming with a bow / crossbow / trident / spear (braced stance, slight side lean and twist, level head, slow breathing), spyglass (head kept level and still, body leaning forward), goat horn (head up, chest lifted, torso leaning back), brush (bent forward, head down, slow scrubbing rhythm) and a light generic layer for a bundle, no use animation or an unknown one. One-handed uses add a very light out-and-back compensation on the free arm. The layer eases in over the first two ticks and is damped by riding, climbing, being airborne, low health and hurt. |
| Attack swing | yes | yes, when `get_arm_pose` reports the swing | A light follow-through while a swing runs: the torso leans and twists into the blow, the head counter-turns to stay on target and the weight moves onto the swinging side's foot. The arm swing itself stays vanilla. Skipped while an item is in use. |
| Death | when `death_time` > 0 is reported | when `death_time` > 0 is reported (other players' synced `MobRender.death_time`; the local synthetic model reported 0 in this version) | While a death runs (`death_time` ticks since death, 0 while alive), the ordinary layers fade out over the first three ticks and a light settle pose comes in over the next few: the head lolls to the main-arm side, the torso curls and twists, one knee draws up, the arms loosen. It sits on top of vanilla's own 20-tick tip-over and red dying overlay; `death: false` leaves the ordinary layers running instead. |
| Head | yes | yes | Idle look-around and small head tilts; weaker while moving, and further reduced while sneaking, low on health, climbing or riding. |

**First-person body (`first_person_body`, off by default).** Vanilla's first person does not
draw the local player's body. With this option on, the mod opts into Horizon's
`render_first_person_body` hook (a plain listen hook, no mixin): the ordinary animated
third-person body is drawn in first person too, so every layer above is visible there
while walking, sneaking, using an item and so on. The head (and the hat with it),
helmet, head items, ears, head-mounted cosmetics and the cape are hidden so nothing clips
into the camera; the world body's held items are hidden too, because the usual
first-person hand pass still draws the hand and the item (a held spyglass or shield
therefore appears once). The arms, torso and legs stay. The body is drawn 0.22 blocks
behind the camera along the way the player faces (the camera stays at the eye), so the
torso does not fill the view when looking down. What that looks like in practice, from
real-game tests: at eye level the body is out of view; at about 55° down there is still
only the ground; from about 60° the shoulders, arms and chest enter the lower part of the
view; at 72–85° looking down you see the top of the torso (chest/shoulders), both arms
and the ground below. The legs and feet are hidden by the torso when standing on flat
ground: walking and running at those angles mainly show the arm swing (the legs are only
partly visible at the lower edge of the view), so use F5 for the full body. With the HUD
shown the hotbar overlaps the middle of the torso; hiding the HUD (`F1`) gives a clear
view (and also hides the vanilla hand). F5, spectator, sleeping and the death screen are
left to vanilla and do not ask the hook. `first_person_body: false` (the default) is
exactly the 0.3.0 first person.

Every animation group above has its own switch in the configuration file; `head`, `swim`,
`crawl`, `climb`, `elytra`, `riding`, `hurt`, `low_health`, `item_use`, `attack` and `death`
are all on by default. The wading and floating layers belong to `swim`, and the
low-health sneak/crawl variants to `low_health` with `sneak`/`crawl`. `first_person_body`
is the only switch that is **off** by default. `strength` scales every added motion from 0
(plain vanilla) through 1 (default) to 2 (double). `enabled` is the master switch, also
bound to the `G` key; with `enabled: false` the first-person body is not shown either.

### Other players and LAN

Other players are animated from what a client can actually read about them. Horizon's
client synchronises more about another player than the public mod API exposes, and the
API exposes it unevenly:

| State | Client has it? | Public mod API | This mod |
|---|---|---|---|
| Rendered pose, limb speed, hurt timer, passenger state, velocity | yes | `living_model_posed`, `render_player_pre`, entity reads | used |
| Item use and swing (`using_item`, `use_hand`, `ticks_using_item`, `use_animation`, `is_swinging`) | yes (synced, or inferred by the client from the held stack and use flags) | `get_arm_pose` (`HumanoidRenderState`), asked only for a non-empty hand | used since 0.2.0 for the item-use layer and the swing follow-through |
| On-ground flag | yes (`MobRender.on_ground`, from the server's move packets; can be a packet behind a jump) | `render_player_pre` / `render_living_pre` event | used since 0.3.0: fused with vertical velocity for jump/fall/landing (`!on_ground` stays airborne at the apex; `on_ground` + falling velocity is the landing; `on_ground` + rising velocity still counts as rising) |
| Death timer | yes (`MobRender.death_time`, from the synced death state; ticks since death) | `render_player_pre` and the pose event's `living.death_time` | used since 0.3.0 for the death settle layer and to fade the ordinary layers out |
| In-water flag | yes (`LivingRenderState.is_in_water`) | `living_model_posed` | used: the swim/crawl pose branch, and since 0.4.0 wading (`on_ground`) / floating (`!on_ground`) together with the fused ground state |
| Sprinting | yes (shared entity flags) | no read for another player | inferred from limb speed (walk animation speed above 0.93) |
| Health | yes (the health bar / death animation use it) | no read for another player (living health is local only) | not available: low health stays local-only |
| Climbing | no (the client does not simulate it for other players) | none | local-only |

So the table above marks low health (including its sneak/crawl variants) and climbing as
local-only, while a sprint is recognised from the limb speed itself. Wading and floating
are selected from another player's synced in-water flag and their fused ground state;
both were observed over LAN in 0.4.0 (see the LAN verification below).
The first-person body is local-only by nature: `render_first_person_body` is asked only
for this window's own player in plain first person. Item use and swing for others come from
`get_arm_pose` (0.2.0); the per-frame observation table is cleared at the start of every
frame, and a frame without an observation means the player is not using an item, so a
stopped use leaves no stale pose. Since 0.3.0 the other player's ground state is driven
by the synced `MobRender.on_ground` fused with vertical velocity, and a landing squash
is only started when the player was drawn in the immediately preceding frame: a player
who leaves the view and reappears starts a fresh airborne history, so a stale `falling`
latch can no longer add a spurious landing squash. Remote snapshots that have not been
drawn for 600 frames (about 5–20 s depending on the frame rate) are dropped, so a reused
entity id starts fresh too. `MobRender.hurt_time` and `death_time` are read per visible
player; the death layer fades the ordinary layers out and adds its settle pose while
`death_time` is positive.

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

0.2.0 added the remote item-use and swing observation path and 0.3.0 added the remote
ground flag, death timer and snapshot expiry; all are covered by unit tests (the fused
ground state, landing only across continuous observations, out-of-view reset, snapshot
TTL, observation-only use/swing state, the death weights and settle pose). **0.3.0 was
run in a two-client LAN session** (raw offline host/guest clients, official 0.2.111,
same code as the 0.3.0 release): the host observed the guest's remote `on_ground` jump
and landing squash, one landing from a 5-block fall, no squash after the guest jumped
and landed out of view, remote item use (eating a golden apple, blocking with a shield),
remote sword swing, the death settle over a 20-tick death, respawn, and
idle/walk/run/sneak/hurt regressions; no panic. Remote bow/spyglass/goat horn/spear, the
600-frame TTL and a vanilla-only death control were not exercised. 0.2.0 itself was not
re-run over LAN separately (its code is included in 0.3.0).

**0.4.0 was also run in a two-client LAN session** (raw offline host/guest clients,
official 0.2.111, the 124,924 B package / `native-c666da0-a9980f8ba378`): the host
observed the guest's remote **wading** (1-deep pool: arms out for balance, body sunk and
leaning, high steps, slower than dry walking; also standing on the deep-water bottom),
remote **floating** (deep pool, off the bottom: sculling arms, treading legs, body tipped
back, bob), remote **swimming** (sprint + eyes submerged: horizontal body, stroke arms,
flutter legs — the existing swim branch, not overridden by floating), remote jump and
one landing squash (head top +11–12 px, decaying in 1–2 frames), remote item use (eating
a golden apple), and wading while using an item (the balance arms give way; no clipping);
no panic. Remote low-health variants stay local-only; remote bow/spyglass/goat horn/spear,
the 600-frame TTL, and 0.4.0's remote death/swing/out-of-view cases were not re-run in
this session (the 0.3.0 LAN run covers the shared paths). One P3 observation: at the bob
apex of treading water (holding space) the feet briefly clear the water top, the engine
reports `in_water: false`, and the floating layer drops to idle for that instant; the
local and remote paths have the same semantics, and it was not changed in 0.4.0.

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
one is available. A file written by an older version (without `item_use`, `attack`,
`death` or `first_person_body`) loads with those on, except `first_person_body`, which
defaults to `false`. Pressing `G` toggles `enabled` and writes the file immediately
(now all 19 keys).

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
  "death": true,
  "swim": true,
  "crawl": true,
  "climb": true,
  "elytra": true,
  "riding": true,
  "strength": 1.00,
  "yield_to_cem": true,
  "first_person_body": false
}
```

| Key | Default | Effect |
|---|---|---|
| `enabled` | `true` | Master switch; `G` toggles it, saves, and shows `Silly Moves: animations ON/OFF` in chat. |
| `idle` | `true` | Idle breathing, weight shift and arm drift. |
| `locomotion` | `true` | Walk and run arm swing, stride, bounce, lean and torso twist. |
| `airborne` | `true` | Jump, fall and landing poses. |
| `sneak` | `true` | Crouched idle and sneak-walk. |
| `low_health` | `true` | Low-health slouch, hand on chest and trembling, plus the low-health sneak and crawl variants (local player). |
| `head` | `true` | Idle look-around and head tilts. |
| `hurt` | `true` | Hurt recoil (local and other players, from the hurt timer). |
| `item_use` | `true` | Original head/torso/leg pose layer while an item is in use, chosen by the vanilla use animation (eat, drink, block, bow/crossbow/trident/spear, spyglass, goat horn, brush, generic); local and other players (other players: code path, see below). |
| `attack` | `true` | Light torso/head follow-through while an attack or use swing is running (`is_swinging`); the arm swing stays vanilla. |
| `death` | `true` | While `death_time` is positive, fade the ordinary layers out over a few ticks and add the light death settle pose on top of vanilla's tip-over. Off leaves the ordinary layers running. |
| `swim` | `true` | Swimming strokes and flutter kicks in water; also the wading (in water, on the ground) and floating (in water, off the ground, not swimming) layers. |
| `crawl` | `true` | Crawling in the swimming pose out of water (with a slower, lower, arm-dragging low-health variant). |
| `climb` | `true` | Climbing ladders, vines and scaffolding (local player). |
| `elytra` | `true` | Elytra gliding pose. |
| `riding` | `true` | Passenger posture and seat sway. |
| `strength` | `1.00` | Multiplier for every added motion; clamped to 0–2 (0 = vanilla pose, 2 = double amplitude). |
| `yield_to_cem` | `true` | Accepted for compatibility; **no effect in this API-only build** (see above). |
| `first_person_body` | `false` | Draw the local player's animated body in plain first person. Off by default; when off, first person is exactly as before. See "First-person body" above. |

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
- **Different scope.** This mod covers idle, walk/run, jump/fall/land, sneak, low health
  (with sneak and crawl variants), hurt, swim, crawl, climb, elytra, riding, wading and
  floating in water, head motion, an original item-use layer (eating, drinking, blocking
  with a shield, aiming a bow/crossbow/trident/spear, spyglass, goat horn, brush and a
  generic fallback), a light swing follow-through, and an opt-in first-person body. The
  upstream Silly Moves 0.5.1 release packs more than that: water walking and floating,
  surface and submerged swimming variants, throwables, food plus honey-bottle and
  milk-bucket drinking, bow, shield, tools/sword swings with three sword-swing variants,
  empty-hand punches, spyglass and brush item actions, and a broader item-action set. Its
  0.5.1 files contain no crossbow, trident, mace or spear item actions; its fishing-rod
  checks (`isHoldingFishingRod*`) are defined but never referenced, so 0.5.1 has **no
  fishing-rod action**, and its drinks are honey bottle and milk bucket only (there is no
  `minecraft:potion` check). Random/biome idles, dive and hop-running are listed by its
  author as work in progress or planned, not shipped. 0.5.1 is the final upstream version
  and the project is set to be archived. This mod does **not** attempt the full upstream
  repertoire: no water walking, no separate surface/submerged swim variants, no random or
  biome-specific idles, no dive, no hop-running, no throwable actions, no sword-swing
  categories, no empty-hand punch, no facial expressions (`head2`), and no elytra flight
  path animations. Its wading and floating layers are original motion for the same
  situations (`in_water && on_ground`, `in_water && !on_ground && !swimming`), not copies
  of the upstream expressions.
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
  bundle on the local player; spear uses the aiming layer but was not captured. Over
  LAN in 0.3.0 the item-use layer on another player was observed for eating a golden
  apple and blocking with a shield; other uses were not exercised on another player.
- **Attack follow-through only.** `is_swinging` is read through `get_arm_pose`, which is
  asked for non-empty hands only, so an empty-hand swing gets no layer; the layer itself is
  deliberately small (torso lean and twist, head counter-turn, weight shift) and the arm
  swing stays vanilla. It was captured with the vanilla swing on, but not isolated with
  `attack: false`.
- **Other players are still limited by the public client API.** The client synchronises
  more than the API exposes: item use and swing come through `get_arm_pose` (for a
  non-empty hand), the ground flag and death timer through `render_player_pre` /
  `MobRender`, but health and a sprint flag have no public read for another player and
  the climbing flag is not simulated client-side for others. A sprint is inferred from
  the limb speed (walk animation speed above 0.93). Other players get idle,
  walk/run, jump/fall/landing, sneak, hurt, riding, swim/crawl/elytra when their synced
  pose says so, the death settle while `death_time` is positive, (since 0.2.0) the
  item-use and swing layers from `get_arm_pose`, and (since 0.4.0) wading and floating
  from their synced water flag and fused ground state; they do not get low-health (or its
  sneak/crawl variants) or climbing poses.
- **Other players' ground flag can lag.** `MobRender.on_ground` comes from the server's
  move packets, so it can trail a jump or landing by about a ping; the ground decision
  fuses it with vertical velocity (`on_ground: false` stays airborne even at the jump
  apex, where velocity looks grounded; `on_ground: true` with a rising velocity still
  counts as rising; `on_ground: true` with a falling velocity is the landing). The
  transition is only acted on when the player was drawn in the immediately preceding
  frame: a player who reappears after being out of view starts a fresh airborne history
  with no landing squash, and snapshots not drawn for 600 frames are expired. Landing
  detection for others was observed in the 0.3.0 two-client LAN test (jump, a 5-block
  fall, and an out-of-view gap of about a second); the 600-frame expiry itself and a
  reused entity id were unit-tested only.
- **LAN evidence gaps.** The 0.1.0 LAN evidence (development build) covers idle, walk,
  run, jump, fall, sneak, hurt, riding, crawling; other-player swim was not reached,
  remote elytra is confirmed only at the data level, and remote riding hides the legs
  behind the horse. 0.3.0 re-ran a two-client LAN session (raw offline clients, official
  0.2.111) and observed remote `on_ground` jump/landing, a 5-block fall landing, no
  squash after an out-of-view gap, remote item use (eat, shield), remote swing, the
  death settle over a 20-tick death, respawn and regressions. Not exercised over LAN:
  remote bow/spyglass/goat horn/spear, remote swim/crawl/elytra/riding, the 600-frame
  TTL, and low-health/climbing (still not readable for other players). 0.4.0 re-ran a
  two-client LAN session (raw offline clients, official 0.2.111): remote wading (shallow
  pool and deep bottom), floating (off the bottom, treading), swimming, a jump with one
  landing squash, remote item use (golden apple) and wading while using were observed.
  Not exercised in 0.4.0: remote low-health variants (local-only), bow/spyglass/goat
  horn/spear, the 600-frame TTL, and remote death/swing/out-of-view (shared 0.3.0 paths).
  See the P3 note on the floating bob apex in Limitations. The first-person body is
  local-only.
- **Cape, ears and elytra do not follow body bob.** They are separate layers and are not
  part of the `player#main`/`player_slim#main` pose. With a cape the motion amplitude is
  small; vanilla capes are not shown by default.
- **Geometry limits.** Only the seven root parts can be rotated, moved and scaled; there
  are no elbow or knee joints. Bent arms during a run are approximated by shortening the
  arms, the low-health hand-on-chest is a whole-arm rotation, and the landing squash moves
  the upper body down instead of bending the knees. Extreme angles could clip slightly.
- **The first-person body is opt-in and has rough edges.** `first_person_body` is off by
  default and only affects plain first person of this window's player; third person, F5,
  spectator, sleeping and the death screen are unchanged. The head, helmet, head items,
  ears, head-mounted cosmetics and the cape are hidden, and the world body's held items
  are hidden because the separate first-person hand pass draws the hand and item. The
  body is drawn 0.22 blocks behind the camera along the facing, so looking straight ahead
  shows only the vanilla hand. About 55° down still shows only the ground; from about 60°
  the shoulders, arms and chest enter the lower part of the view, and at 72–85° you look
  down on the torso top and both arms over the ground. The legs and feet are hidden by
  the torso when standing on flat ground (walking and running at those angles mainly show
  the arm swing, with the legs only partly at the lower edge), so use F5 for the full
  body. With the HUD shown the hotbar overlaps the middle of the torso, and hiding the HUD
  (`F1`) also hides the vanilla hand and gives a clear view. The body's arms stay because
  they carry the walk/run swing; they are the world body's arms, so they are not aligned
  with the separate first-person hand and can be seen next to it when looking down. A
  diamond helmet was checked in game (hidden in first person, normal in F5); ears, head
  items, head-mounted cosmetics and the cape have no equipment in the test environment
  and rest on the unit tests and code. It is not tested together with another
  first-person body mod; Holdfast only draws the hand (`render_hand`), so the two are
  expected to coexist, but their arm overlap was not checked in game. It does not change
  first-person hand or item motion.
- **One unreproduced spyglass observation (O-1).** In one QA session, on the first
  spyglass use with `first_person_body: true`, the player's own body arm/torso filled the
  spyglass view (at pitch 0 and 45°, parts of it at other angles; the body 0.22 blocks
  behind the camera caught by the narrow spyglass field of view — not a second spyglass;
  held items stayed hidden). It did not recur: repeated uses in the same session, after
  removing the helmet, with `first_person_body: false`, after leaving to the title and
  re-entering, after a cold restart, or in five or more replays of the same sequence; it
  was not seen in development testing either. If it can be reproduced, treat it as a P3
  visual issue (hide or move the arms while using, or skip the first-person body while
  the spyglass is up) rather than a blocker.
- **Water: wading and floating are selected from `in_water` and on-ground.** Wading is
  `in_water && on_ground`, so a player standing on the bottom of deep water also gets the
  wading layer; floating is `in_water && !on_ground && !swimming` (rising or treading at
  the surface without sprinting, or falling into water before touching the bottom). The
  swim pose (sprinting in water, eyes submerged) keeps its own branch and stroke layer.
  Wading and floating run in the standing/crouching branch, are damped by riding and
  climbing, and skip the arms while an item is in use (the item-use layer still adds
  head and torso motion). For other players the in-water flag is synced but their
  on-ground state is the fused approximation described above, so a lagging ground flag
  can briefly pick the wrong one of the two. There are no separate surface/submerged
  swim variants and no water walking.
- **Low-health sneak and crawl variants are local-only.** They need the local health
  fraction (blend-in below 35 %, full at 15 %) and sit on top of the ordinary sneak or
  crawl and low-health layers.
- **No CEM state bridge in this release.** The original Silly Moves pack loads in
  Horizon's CEM runtime but its state machine stays at its defaults; `yield_to_cem` has no
  effect. See the section above.
- **Configuration is file-only.** There is no settings screen; only the master switch
  has a key. Per-group switches require editing the file, then leaving to the title
  screen and entering a world again (or restarting the game).
- **The death layer only runs where `death_time` is reported.** Another player's synced
  `MobRender.death_time` / `living.death_time` drives it. The local player's synthetic
  model reported `death_time` as 0 while the death screen was up in 0.3.0, and vanilla's
  own 20-tick tip-over and red overlay remain the main death visual; the settle layer
  was observed on a dying other player in the 0.3.0 LAN test (without a vanilla-only
  A/B control). Sleeping and riptide-spin poses are still left to vanilla.
- **Untested areas.** Riptide-spin poses are intentionally left to vanilla and were not
  captured; sleeping, spectator, F5 and the death screen were checked only to the extent
  that the hook is not asked there (the sleeping capture carries the chat overlay; the
  bed block needed the coloured id `minecraft:red_bed`). Dedicated servers, non-player
  models (the pose layers only act on `player#main` / `player_slim#main`; `get_arm_pose`
  also fires for humanoid mobs and is ignored for them), item use on another player
  beyond eating and blocking with a shield, spear, brush and bundle captures, the attack
  layer with `attack: false`, the first-person body with Holdfast or another body mod,
  and other animation mods were not tested; on-ground-driven landing and the death settle
  were observed over LAN in 0.3.0 (see the LAN section). Screenshots come from isolated
  test worlds on the local development build and the official 0.2.111 build.

## Verification (0.4.0)

**Version note.** 0.4.0 adds the opt-in first-person body (`first_person_body`,
`render_first_person_body`: head and head layers hidden, world held items hidden, the body
drawn behind the camera), the wading and floating layers for standing in water, low-health
sneak and crawl variants, and documentation corrections for the upstream 0.5.1 scope.
0.3.0 is the released `v0.3.0`; 0.2.0 was `v0.2.0` (`087f3ff`); 0.1.1 was the
registry-submitted build. `screenshots/01`–`12` were not retaken; the 0.4.0 captures and
logs live with the round-9 review evidence in the workspace
(`docs/review-all/round9/silly-dev/`), not here.

- **Local checks.** `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test` (**27 tests**), `cargo horizon-mod build` and
  `cargo horizon-mod check target/horizon-mod/sillymoves.hmod` pass. The tests cover the
  config reader (round trip, missing keys, malformed JSON, `item_use`/`attack`/`death`/
  `first_person_body`, older files without them), the landing timer, leaving a world, the
  local/remote use-selection merge, use-animation families and arm handedness, use/swing
  weights and pose shapes, the arm-holding-item untouched, upper/lower scaling, the swing
  pose, the 0.3.0 remote ground fusion, landing and snapshot tests and death tests, and
  new in 0.4.0: the first-person body options (off by default; enabled shows the body and
  hides the head, head layers, held items and cape; a disabled master switch or option
  leaves a fresh body untouched; the offset is 0.22 back along the facing at yaw 0, 90,
  180 and -90), the water weights (wading vs floating, off outside water or with `swim`
  off, damped by riding/climbing), the wading and floating poses (deterministic, step
  bob, balancing arms, sculling arms, treading legs, visible bob), the low-health sneak
  and crawl poses (extra curl, drop, chest guard, drag, tremor; deterministic), and that
  the extra poses leave the arms alone while an item is in use and are a no-op at zero.
- **Package.** Version `0.4.0`. The package declares the same hooks as 0.3.0 plus
  `hook:render_first_person_body` (with `.body`, `.player`, `.riding`) and
  `render_player_pre`'s `hidden` field; `hook:get_arm_pose` is still contract v2 (hash
  `eb2c1a6abd4f84b72fca4b77f8191bea`, matching the pinned SDK surface) and
  `hook:use_animation` is still listed (the mod does not implement it; the default is a
  no-op). `uses.json` has 330 entries. The `.hmod` embeds this README, so its final size
  and SHA-256 for the branch head are recorded in the round-9 report rather than here.
- **Official launcher 0.2.111, Nightly `c666da0`, isolated launcher home and game
  folder.** The dev smoke package (120,845 B, sha256 `62053a2d…`; same code, older
  README text) was installed as a local `.hmod` and native-built by the launcher
  (`native-c666da0-34a7263fe814`, prebuilt game / API-only path, no mixin; listed as
  `sillymoves 0.4.0 @ WIP-dev`). QA independently built the committed 123,718 B package
  (`b7150dc`, sha256 `87c27d88…`) in a fresh 0.2.111 environment and got
  `native-c666da0-b3236231c210`; all QA real-game results come from that package. A
  native build id is derived from the package and its source: the release package (which
  differs from `b7150dc` only in README/CHANGELOG text) will build its own id, recorded
  in the round-9 QA report and the release notes rather than hard-coded here. A
  pre-existing 0.3.0-format config (18 keys, no `first_person_body`) loaded with the
  option off; pressing `G` wrote back the 19-key file with `"first_person_body": false`.
- **First-person body, real game** (1856×1044; HUD shown unless noted): at eye level
  (pitch 0, HUD on) nothing blocks the view — no head, helmet or head layers, HUD and
  crosshair normal, only the vanilla first-person hand with the golden apple; the world
  body is out of view. Looking down with the HUD hidden (`F1`): at 55° there is only the
  ground; at 65° the arms and shoulders/chest top edge enter at the bottom; at 72° the
  torso top (chest/shoulders) and both arms fill the lower part of the view; at 85° the
  torso top, both arms and the ground below. The legs and feet are hidden by the torso
  when standing on flat ground and are not seen at these angles; with the HUD shown at 72
  the hotbar crosses the middle of the torso and the body's arms appear at the lower
  corners. Walk (0.30 s, z 0.5 → −0.97) and run (`ctrl`+`w`, `sprinting: true`, z 0.5 →
  −1.41) at pitch 70 mainly show the arm swing (the run with a larger swing, one arm
  raised; the legs only partly at the lower edge of the view); the full body is seen in
  F5 third person. Sneak (pitch 85, `sneaking: true`) shows the crouched body; low health
  (3/20) shows the bent body with the hand to the chest. Item use:
  golden apple (`using {slot: 0, ticks: 19}`, then consumed), spyglass
  (`{slot: 6, ticks: 15}`) and shield (`{slot: 2, ticks: 15}`) — at eye level the vanilla
  hand pass draws the item once (spyglass overlay, shield at the right); looking down
  while eating or blocking shows the body's arm and torso with no second apple or shield
  (`HeldItems` hidden). F5 both third-person views shows the full body as before and
  returning to first person shows the body again; spectator mode draws no body; the death
  screen (`damage @s 100`, `screen: dead`, health 0) is vanilla and does not panic;
  sleeping in a bed at midnight (`sleeping: [67, 120, 0]`) draws no body (the captured
  frame has the chat overlay; waking and playing on was fine). The `first_person_body:
  false` control (from the 18-key file) shows only the vanilla hand at eye level and the
  bare ground when looking down — the 0.3.0 first person.
- **Water** (third-person side camera; a 1-deep shallow pool and a 3-deep pool on the
  stone platform). Wading (`on_ground: true` in shallow water): standing with the arms
  held out and the body leaning, and walking slowed (x 64.5 → 63.69 in 0.38 s) with high
  steps. Floating (after rising with `space`: y 121.45, `on_ground: false`, air 286):
  upright at the surface with sculling arms and treading legs. Swimming (sprint started
  on the bottom with the eyes underwater: `sprinting: true`, `on_ground: false`, x 64.5 →
  65.18, air 284): the horizontal swim pose with its stroke layer (the existing branch).
  Shore (dry stone next to the pool): ordinary idle, no water layer. Note that a player
  standing on the bottom of deep water reports `on_ground: true` and gets the wading
  layer; floating needs leaving the bottom (rising/treading without sprinting), and the
  swim pose needs the sprint flag with the eyes underwater.
- **Low-health variants** (third-person side camera, health ≈3.2–3.8/20): low-health sneak
  sits visibly lower and more curled than normal sneak with the right hand at the chest;
  low-health crawl (in a one-block-high tunnel, night vision on for visibility) is
  flatter with the left arm tucked under the chest; both differ from their normal
  counterparts at the same camera and are local-only (health is unreadable for others).
- **QA, round 9 (independent).** QA built the committed 123,718 B package (`b7150dc`)
  from a fresh clone in a fresh 0.2.111 environment (`native-c666da0-b3236231c210`) and
  re-ran the whole acceptance list: 18-key config and `G` writing 19 keys, config reload on
  world entry and a cold restart, first-person eye level and looking down 55/65/72/85°,
  walk/run/sneak/low health, item use with the apple/shield/spyglass (single copies, no
  duplicate items), a diamond helmet (hidden in first person, normal in F5), F5 both ways,
  spectator, sleeping, death and respawn, the `first_person_body: false` control, water
  (wading/floating/swimming/shore) and the low-health sneak/crawl variants. No P0–P2
  issues were found. Two P4 wording issues (the legs/feet and "whole body" description
  above, and the native build id source) were corrected in this documentation commit; one
  single unreproduced spyglass observation (O-1) is recorded under Limitations.
- **Two-client LAN (0.4.0, same code as this package).** Raw offline host/guest clients on
  official 0.2.111 (`native-c666da0-a9980f8ba378`); the host observed the guest's remote
  wading (1-deep pool: balance arms, sunk/leaning body, high steps, slower than dry;
  also standing on the deep bottom), floating (deep pool off the bottom: sculling arms,
  treading legs, tipped back, bob), swimming (sprint + eyes submerged: horizontal stroke
  — the existing swim branch), a jump with one landing squash (head top +11–12 px, 1–2
  frame decay), remote item use (golden apple) and wading while using (balance arms give
  way); no panic, clean quit. P3: at the bob apex of treading water the feet can briefly
  clear the water top → `in_water: false` → the floating layer drops to idle for an
  instant (same semantics locally and remotely; not changed in 0.4.0). Not exercised in
  0.4.0: remote low-health variants (local-only), remote bow/spyglass/goat horn/spear,
  the 600-frame TTL, remote death/swing/out-of-view (shared 0.3.0 paths). The QA/LAN runs
  used the 124,924 B package here.
- **Not run in 0.4.0.** The first-person body with Holdfast or another first-person body
  mod, spear/brush/bundle captures and the `attack: false` A/B (optional items left for a
  later round), and a clean sleeping frame without the chat overlay. Local death still keeps
  vanilla (the local synthetic model reports `death_time` 0 and the engine skips the body
  and pose paths while dead).
- **0.3.0 (released `v0.3.0`).** Remote `MobRender.on_ground` fused with velocity, landing
  only across continuous observations, snapshot expiry, the death settle layer and the
  `death` key; 21 tests; verified in a two-client LAN session (remote jump/landing, a
  5-block fall, no squash after an out-of-view gap, remote eat/shield/swing, death settle
  on a dying other player, respawn) plus local regression; local death stays vanilla.
- **0.2.0 (released `v0.2.0`, commit `087f3ff`).** Configuration reload on world entry and
  the `get_arm_pose` observation (contract v2, never replaces the arm pose) feeding the
  item-use layer and swing follow-through; 14 tests; official launcher run captured item
  use for golden apple, water bottle, shield, bow, crossbow, trident, spyglass, goat horn
  and bundle, with regression checks.
- **0.1.1 (registry-submitted build).** Fixed the landing squash while standing, rejected
  truncated/malformed config files as a whole, corrected the `LICENSE` holder and the
  config wording; installed from its release asset in the official launcher and re-checked
  in game; `screenshots/01`–`07` were taken on the official 0.2.111 build (0.1.0 sources),
  `08`–`12` on the local development build at Horizon `7da7e25c` (0.1.0-era).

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

**0.2.0–0.4.0 were not re-photographed here.** No file was added to `screenshots/` for
those versions; the 0.1.x captures below are kept as state captures. The 0.2.0–0.4.0
captures, logs and comparison montages are kept with the round review evidence in the
workspace (`docs/review-all/round6/silly-dev/evidence/`,
`docs/review-all/round7/silly-dev/evidence/`, `docs/review-all/round9/silly-dev/evidence/`),
outside this repository. `01`–`07` were
taken on the official 0.2.111 launcher build (0.1.0 sources); `08`–`12` come from the
local development build at Horizon `7da7e25c` (0.1.0-era, with the mixin CEM bridge that
0.1.1 removed).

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
