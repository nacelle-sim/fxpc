//! Wiring between FBW's systems and the native displays: which systems variables each display reads
//! and how they are decoded. No X-Plane dependency, so the plugin (`plugin.rs`) and the display bench
//! (`bin/display_bench/`) feed the displays through the same code. One file per display; the decoding
//! helpers they share are here.
use systems::shared::arinc429::{Arinc429Word, SignStatus};

use crate::core::Core;
use crate::pfd::Adr;

mod bat;
mod ewd;
mod fcu;
mod pfd;
mod sd;

pub use bat::{BatSource, BatUnit};
pub use ewd::{EwdSource, EwdUnit};
pub use fcu::{FcuSource, FcuUnit};
pub use pfd::{PfdCapt, PfdSource};
pub use sd::{SdSource, SdUnit};

/// EFIS STD selections (captain, F/O): X-Plane's until FBW's FCU/EFIS panel is ported (overlays/
/// systems.toml `display_refs`, nacelle-sim 2026-10-13).
pub(crate) const STD_REFS: [&str; 2] = ["sim/cockpit2/gauges/actuators/barometer_setting_is_std_pilot",
                                        "sim/cockpit2/gauges/actuators/barometer_setting_is_std_copilot"];

/// An ARINC 429 word from FBW's systems (f64 carrying the f32 value and the sign status), if its
/// status is normal operation.
pub fn arinc(core: &Core, i: Option<usize>) -> Option<f32> {
    let v = core.registry.lvars.get(i?)?.value;
    let w = Arinc429Word::<f64>::from(v);
    w.is_normal_operation().then(|| w.value() as f32)
}

/// An ADR word as the display treats it (functional test values are shown as normal).
pub fn adr(core: &Core, i: Option<usize>) -> Adr {
    let Some(v) = i.and_then(|i| core.registry.lvars.get(i)).map(|l| l.value) else { return Adr::Fail };
    let w = Arinc429Word::<f64>::from(v);
    match w.ssm() {
        SignStatus::NormalOperation | SignStatus::FunctionalTest => Adr::Normal(w.value() as f32),
        SignStatus::NoComputedData => Adr::NoData,
        SignStatus::FailureWarning => Adr::Fail,
    }
}

/// A plain (non-ARINC) systems variable.
pub(crate) fn raw(core: &Core, i: Option<usize>) -> Option<f64> {
    core.registry.lvars.get(i?).map(|l| l.value)
}

/// An X-Plane dataref the displays read (overlays/systems.toml `display_refs`), by its listed name.
pub(crate) fn sim(core: &Core, dataref: &str) -> Option<f64> {
    core.sim.get(dataref).copied()
}
