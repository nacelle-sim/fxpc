//! fxpc_systems: FlyByWire's A380 Rust systems running inside X-Plane 12 (docs/60 stage 4c, M1/M4).
//!
//! Copyright (C) 2026 FXPC. GPLv3 (it links FlyByWire's GPLv3 `systems` and `a380_systems` crates,
//! (c) FlyByWire Simulations; docs/10 rows 5-6).
pub mod bat;
pub mod cds;
pub mod core;
pub mod displays;
pub mod draw;
pub mod ecam;
pub mod engines;
pub mod ewd;
pub mod fcu;
pub mod json;
pub mod pfd;
pub mod sd;
#[cfg(feature = "plugin")]
mod plugin;
#[cfg(feature = "plugin")]
mod xplm;
#[cfg(feature = "plugin")]
mod pg;
