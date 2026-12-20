**Project:** `sillymoves` (new native mod)

**File:** https://github.com/Awin-G/horizon-silly-moves/releases/download/v0.1.0/sillymoves-0.1.0.hmod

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

- **Release asset:** `sillymoves-0.1.0.hmod`, 87755 bytes, SHA-256 `7d17066dc99fcc8425ce03b62278588dbb966b63dad4755f207413e8ebf44ac3`, attached
  to tag `v0.1.0`: https://github.com/Awin-G/horizon-silly-moves/releases/download/v0.1.0/sillymoves-0.1.0.hmod
- **Format:** `native-1/c666da0ce8ba97d5542e9d321d40f9df10455e29/e59da9094f0c2fdda6c627fe9eff22dec6a906f0`,
  portable. No mixins or modules are compiled in; `e59da909` is the list-backed mixins
  pin in `[native]` (the same pin the open `tectonic_reworked` entry uses).
- **Built and checked with `cargo-horizon-mod` at Horizon `c666da0` (Nightly
  2026-12-20):** `cargo horizon-mod build` builds
  `target/horizon-mod/sillymoves.hmod`; `cargo horizon-mod check` on the package passes
  and reports it as `portable`, unsigned. Checker output:

  ```text
    sillymoves 0.1.0 (native-mod, format native-1/c666da0ce8ba97d5542e9d321d40f9df10455e29/e59da9094f0c2fdda6c627fe9eff22dec6a906f0, for 26.3)
    87755 bytes, SHA-256 7d17066dc99fcc8425ce03b62278588dbb966b63dad4755f207413e8ebf44ac3, unsigned
    native source: unsandboxed; not executed by the registry check. Compile and test against the exact pinned Horizon and Mixins revisions before review.
  Nightly compatibility: portable. Carries forward automatically across Nightlies while the API items it uses stay unchanged. No daily rebuild needed.
  ```

- **Official launcher:** staged into an isolated official Horizon launcher **0.2.111**
  home (Nightly `c666da0`), validated and native-built by the launcher from the source
  package (`native-c666da0-90ca76de0ceb`, `left_out: []`, API-only path), and run in a test
  world. Idle, walk, run, jump, sneak, hurt and the `G` toggle were captured in the
  repository's `screenshots/` (`01`–`07`). The capture used the launcher's staged-source
  path; after the release was published, `mods add-github
  https://github.com/Awin-G/horizon-silly-moves` on 0.2.111 installed the release asset
  (SHA-256 matched) and `native-build` produced `native-c666da0-b4a9b3f6c31b`
  (`left_out: []`, API-only path).
- **Source:** <https://github.com/Awin-G/horizon-silly-moves> (MIT; `LICENSE`, `NOTICE`).
  No Minecraft/Mojang code, assets or data; no third-party code.
- **Licence and attribution:** code and animation math by Awin-G, MIT. Inspired by Silly
  Moves by Craftandoof (All Rights Reserved); credited and linked, nothing copied; not a
  port or translation. The entry description states the same, and `NOTICE` repeats the
  attribution and clean-room statement in the repository.
- **Client-side only:** no server component, no packets, no gameplay changes; it needs no
  server opt-in. The other-player/LAN tests were done on the local development build
  (Horizon `7da7e25c`); the official build's animation code is the same, except that the
  development CEM state bridge (a `[[native.mixin]]`) is removed — see below.
- **Local checks:** `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test` (1 test: configuration round-trip and defaults for missing fields) and the
  official build/check, as configured in the repository's `.github/workflows/ci.yml`
  (the Actions run for the release commit is the record).
- **CI:** the official-style workflow installs `cargo-horizon-mod` from the pinned
  `c666da0` commit, runs fmt/clippy/tests, builds the `.hmod` and checks it with
  `cargo horizon-mod check`.

### Known limits (not blockers; for reviewers)

- Not a full recreation of upstream: no facial expressions (`head2`), no item-specific
  actions (eating, bows, shields, tools, sword/punch categories), no random/biome idles.
- Other players get no low-health, item-use or climbing poses (client API limits); remote
  swim was not reached in the LAN test and remote elytra was confirmed at the data level
  only.
- CEM: the original Silly Moves resource pack loads in Horizon's CEM runtime but its
  state machine stays at its defaults in this build. The development build's
  `[[native.mixin]]` bridge is omitted so the mod works on the official launcher 0.2.111,
  which cannot native-build mods with mixins
  ([horizon-rust/horizon#25626](https://github.com/horizon-rust/horizon/issues/25626)).
  The page states this; `yield_to_cem` is accepted in the config but has no effect here.
- Not tested with Body Motion or other third-person animation mods; both drive the same
  pose hook, so effects may layer or override each other. No incompatibility is declared.
