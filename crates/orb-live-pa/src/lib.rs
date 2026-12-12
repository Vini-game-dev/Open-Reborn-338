//! Live PA — live performance with two complete Reborn instances,
//! one on each side, in the Classic skin (Elton, 11/12/2026).
//! No DJ interface: no Auto Mix, cue, deck EQ, playlist or waveform.
//! The two instances play in sync (master/slave, 0.5/1/2 ratio,
//! bar-quantized entry), Controllers and MIDI keyboards act per
//! instrument through the shared `orb_player::live` core — the same
//! one the standalone uses, by the parity rule — and MIDI Learn is
//! functional and persistent.
//!
//! Modules: `performance` (the two instances, audio, sync, rig),
//! `instance` (instance model and sync math), `midi` (ports with
//! identity + versioned persistence), `catalog` (online catalog with
//! Standard fallback), `rec` (neutral recording of the mix, native).

pub mod catalog;
pub mod instance;
pub mod midi;
pub mod performance;
#[cfg(not(target_arch = "wasm32"))]
pub mod rec;
