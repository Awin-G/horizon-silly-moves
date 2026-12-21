# Registry submission kit — Silly Moves

This folder holds the materials for submitting **Silly Moves** (`sillymoves`) to
[`horizon-rust/horizon-mods`](https://github.com/horizon-rust/horizon-mods).
The `.toml` is stored as `.toml.txt` because the pinned `c666da0` packer refuses any
extra `.toml` file under the project root.

| File | Use |
|---|---|
| `mods/sillymoves.toml.txt` | Copy to `mods/sillymoves.toml` in the registry pull request |
| `icons/sillymoves.png` | Copy to `icons/sillymoves.png` in the registry pull request (256×256, original art) |
| `pr-body.md` | Pull request description; it links the release asset so the `stage` workflow can fetch and stage it |

The release asset is attached to tag `v0.1.1`:
<https://github.com/Awin-G/horizon-silly-moves/releases/download/v0.1.1/sillymoves-0.1.1.hmod>.
The `v0.1.0` pre-release asset remains for history; the registry entry lists 0.1.1 only.

The mod is an unofficial clean-room rewrite; it is not a port or translation of the
All-Rights-Reserved original resource pack. See `../NOTICE` and the README for details.
