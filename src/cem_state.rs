//! CEM state bridge status.
//!
//! The full CEM bridge copies the local player's `on_ground`/`sprinting`/`health`/
//! `climbing` onto the synthetic player model at the end of
//! `Game::tick_player_model`; that needs a `[[native.mixin]]`, which the official
//! launcher 0.2.111 cannot build for any mod right now (the released list does not
//! pin the mixins tool revision; horizon-rust/horizon#25626). This official
//! API-only build therefore always reports "no CEM model shaping the local
//! player": the self-designed animations always drive the player, and the
//! `yield_to_cem` setting is kept for configuration compatibility but has no
//! effect. The development-only bridge is not part of this release; see `README.md`.

/// Always false in the API-only build: the CEM state bridge is not compiled in.
pub fn player_model_present() -> bool {
    false
}
