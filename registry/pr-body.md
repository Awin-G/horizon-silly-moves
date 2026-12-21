**Project:** `sillymoves` (new native mod)

**File:** https://github.com/Awin-G/horizon-silly-moves/releases/download/v0.2.0/sillymoves-0.2.0.hmod

New project entry `mods/sillymoves.toml` and icon `icons/sillymoves.png`.

- [x] I made it, or I am allowed to publish it, under the licence the entry names.
- [ ] If it ports or translates another mod, the original's licence allows it (or its authors agreed), and my page credits and links the original.
- [x] It has no code, assets or data from Minecraft, Mojang or Microsoft, and nothing that harms players.
- [x] I read and accept the [mod policy](https://github.com/horizon-rust/horizon-mods/blob/main/MOD-POLICY.md): I am this project's author or publisher and responsible for it; the Horizon project is not.
- [x] The `source` link has the code this file was built from.
- [x] I ran `cargo horizon-mod check <file>` and it passed.

### Why the second box is not checked: clean-room rewrite of an All-Rights-Reserved mod

This is **not a port or a translation**. It is a rewrite of Silly Moves (Craftandoof,
All Rights Reserved) that copies nothing of the original — "new code only, and no source,
textures, models, sounds, icons or language text", the rewrite case promise 2 of the mod
policy describes. It therefore needs no permission from the original's authors, and the
second box (which is about ports and translations) does not apply.

- New Rust code written for Horizon's `living_model_posed` pose hook; the animation math
  is original to this project.
- No code, models, textures, animation files (`.jem` or otherwise), sounds, icons or
  language text from the original Silly Moves resource pack is included, copied, adapted
  or redistributed.
- Upstream [Silly Moves](https://modrinth.com/mod/silly-moves) by Craftandoof is
  credited and linked on the page, in `NOTICE` and here, as the inspiration and namesake.
  The original is an All-Rights-Reserved Java resource pack that relies on EMF/ETF,
  targets 1.21.2–1.21.11 and does not run on Horizon 26.3; it is not bundled, loaded or
  required at runtime.
- The name is kept as a tribute. This project is not affiliated with, sponsored or
  endorsed by Craftandoof or the Silly Moves authors.

### Details

- **Release asset:** `sillymoves-0.2.0.hmod`, 106898 bytes, SHA-256 `449ee735614b34047b37a8347c5cd42cb0a3ae41a999455662e737ae26f72ef2`, attached
  to tag `v0.2.0`: https://github.com/Awin-G/horizon-silly-moves/releases/download/v0.2.0/sillymoves-0.2.0.hmod
- **0.2.0 supersedes the earlier 0.1.1 and 0.1.0 versions** (both remain published on the
  mod repository for history; neither was published to the registry). 0.2.0 adds:
  - **Configuration reload on world entry.** `config/sillymoves.txt` is now read when a
    world is entered; edit it, leave to the title screen and enter a world again (or
    restart) and the new values apply. In-world edits are still not live and are
    overwritten by the `G` toggle, which keeps saving immediately. Files written by
    older versions (without `item_use`/`attack`) load with both new keys on; `G` writes
    the 17-key file.
  - **Item-use pose layer** for the local player and other visible players, chosen from
    the vanilla use animation: eat, drink, block (shield), aim (bow, crossbow, trident,
    spear), spyglass, goat horn, brush and generic/bundle. It poses the head, torso and
    legs and leaves the arms to vanilla's own use pose and the item's `arm_pose`.
  - **Light attack/use swing follow-through** on torso and head while `get_arm_pose`
    reports a swing (`is_swinging`; non-empty hand only); the arm swing remains vanilla.
  - Other players' use and swing state is observed through the `get_arm_pose` hook
    (`HumanoidRenderState`: use hand, ticks, use animation, swing flag, handedness),
    which is asked only for a non-empty hand; the hook never replaces the arm pose.
- **Format:** `native-1/c666da0ce8ba97d5542e9d321d40f9df10455e29/e59da9094f0c2fdda6c627fe9eff22dec6a906f0`,
  portable. No mixins or modules are compiled in; `e59da909` is the list-backed mixins
  pin in `[native]`.
- **Built and checked with `cargo-horizon-mod` at Horizon `c666da0` (Nightly
  2026-12-20):** `cargo horizon-mod build` builds
  `target/horizon-mod/sillymoves.hmod`; `cargo horizon-mod check` on the release asset
  passes and reports it as `portable`, unsigned. Checker output:

  ```text
    sillymoves 0.2.0 (native-mod, format native-1/c666da0ce8ba97d5542e9d321d40f9df10455e29/e59da9094f0c2fdda6c627fe9eff22dec6a906f0, for 26.3)
    106898 bytes, SHA-256 449ee735614b34047b37a8347c5cd42cb0a3ae41a999455662e737ae26f72ef2, unsigned
    native source: unsandboxed; not executed by the registry check. Compile and test against the exact pinned Horizon and Mixins revisions before review.
  Nightly compatibility: portable. Carries forward automatically across Nightlies while the API items it uses stay unchanged. No daily rebuild needed.
  ```

- **Official launcher 0.2.111 (Nightly `c666da0`):** the 0.2.0 package was installed
  into an isolated official launcher home and built by the launcher
  (`native-c666da0-420909b44295`, `route: prebuilt-api`, `left_out: []`, API-only path),
  then run in a world. The release asset is byte-identical to the built package. A full
  independent QA pass covered four config-reload scenarios (title-screen edit → enter;
  in-world edit not live; `G` writes the 17-key file; old 15-key file loads new keys on),
  eight item-use types in QA (plus a bundle capture in the development run) with an
  `item_use: false` control, swing, and idle / walk / run /
  jump / fall / landing / sneak / hurt / low-health regressions. `add-github` was rate-
  limited during development; the release asset was downloaded and matches the package
  SHA-256 above.
- **Source:** <https://github.com/Awin-G/horizon-silly-moves> (MIT; `LICENSE`, `NOTICE`).
  No Minecraft/Mojang code, assets or data; no third-party code.
- **Licence and attribution:** code and animation math by Awin-G, MIT. Inspired by Silly
  Moves by Craftandoof (All Rights Reserved); credited and linked, nothing copied; not a
  port or translation. The entry description states the same, and `NOTICE` repeats the
  attribution and clean-room statement in the repository.
- **Client-side only:** no server component, no packets, no gameplay changes; it needs no
  server opt-in. The 0.1.0 LAN session used the local development build (Horizon
  `7da7e25c`); 0.2.0 adds the remote item-use/swing observation path but was **not**
  re-run over LAN (see Known limits).
- **Local checks:** `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test` (**14 tests**: config round-trip/defaults/malformed JSON/`item_use`/
  `attack`, landing timer, state reset on leaving a world, local/remote use merging and
  stale-observation clearing, use-family mapping, arm side/free arm, weights, per-family
  poses, swing poses, upper/lower-body separation) and the official build/check, as
  configured in the repository's `.github/workflows/ci.yml` (Actions CI #7 on `main`
  passed).
- **CI:** the official-style workflow installs `cargo-horizon-mod` from the pinned
  `c666da0` commit, runs fmt/clippy/tests, builds the `.hmod` and checks it with
  `cargo horizon-mod check`.

### Known limits (not blockers; for reviewers)

- Not a full recreation of upstream: no random/biome/water-walking/hop-running/dive
  variants, no facial expressions (`head2`), and no tool/sword/punch animation
  categories. The 0.2.0 item-use layer covers eat, drink, block, aim (bow, crossbow,
  trident, spear), spyglass, goat horn, brush and generic/bundle; it poses head, torso
  and legs (arms stay vanilla), and the attack layer is a light torso/head follow-
  through.
- **Other players:** item use and swing now come through `get_arm_pose` (for a non-empty
  hand only; an empty-hand swing has no hook and is not seen). Remote item-use/swing
  observation and poses are implemented and unit-tested, but **were not run in a LAN
  session in 0.2.0**; the 0.1.0 LAN session covered idle, walk, run, jump, fall, sneak,
  hurt, riding and crawling, while remote swim was not reached and remote elytra was
  confirmed at the data level only. Other players still get no low-health or climbing
  poses, jump/fall/landing are still inferred from vertical velocity (`MobRender.on_ground`
  is available but not used yet), and the remote falling latch can add one spurious
  landing squash when a player leaves and re-enters view.
- **CEM:** the original Silly Moves resource pack loads in Horizon's CEM runtime but its
  state machine stays at its defaults in this API-only build; the development build's
  `[[native.mixin]]` bridge is not included so the mod installs and builds on the
  official launcher 0.2.111
  ([horizon-rust/horizon#25626](https://github.com/horizon-rust/horizon/issues/25626)).
  `yield_to_cem` is accepted in the config but has no effect here.
- **Configuration:** read when a world is entered (and by the `G` toggle, which saves
  immediately); it is not live while staying in the world, and an in-world file edit is
  overwritten by `G`. A malformed or truncated file falls back to defaults; a
  diagnostic is written to standard error when the launcher makes it available.
- **First person is not touched**; only root parts can be posed (no elbow/knee joints);
  cape, ears and elytra do not follow body bob; sleeping, death and riptide poses are
  left to vanilla. Not tested with Body Motion or other third-person animation mods;
  both drive the same pose hook, so effects may layer or override each other.
- **Not tested in 0.2.0:** LAN/other-player item use and swing, dedicated servers,
  spear and brush in game (their layers are unit-tested; the bundle's Generic layer was
  captured in the development run, not in QA), the attack layer with `attack: false`,
  first-person body,
  the CEM pack, sleeping/death/riptide poses, and other animation mods. The 0.1.x
  screenshots remain from 0.1.0/0.1.1; 0.2.0 evidence is in the repository's review
  records.

### Status update (2026-12-21T16:48Z)

0.2.0 is published: `main` moved to `087f3ff`, tag and release `v0.2.0` carry
`sillymoves-0.2.0.hmod` (106,898 bytes, SHA-256 `449ee735…`). This PR body and the entry
`mods/sillymoves.toml` now describe 0.2.0. Editing the body triggers the `stage` workflow;
the `staging` release has room (about 623/900 files), so the new asset should be staged
automatically. `check` must be approved by a maintainer after `stage` succeeds; its
"Download its files" step reads the package from the project's release (`<id>-<version>`,
i.e. the registry's own release after publishing) or from `staging` — for an unpublished
entry that means the staged copy. Please approve the new `check` run once staging
completes. 0.1.1/0.1.0 tags and releases remain for history and are not part of the
entry.
