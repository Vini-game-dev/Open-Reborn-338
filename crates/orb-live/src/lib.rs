//! Live PA — live performance with two complete Reborn instances in
//! the Classic skin, one on each side, synced, with per-instrument
//! Live MIDI, MIDI Learn and playing along with the patterns. No DJ
//! interface. The library is `orb-live-pa`; the window lives here.
//! The web route (`/live/`) enters through `web::start_live` and
//! promises neither Web MIDI nor Rec.

pub mod app;
#[cfg(not(target_arch = "wasm32"))]
pub mod learn;

#[cfg(target_arch = "wasm32")]
pub mod web;
