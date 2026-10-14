//! Wiring between FBW's systems and the native displays: which systems variables each display reads
//! and how they are decoded. No X-Plane dependency, so the plugin (`plugin.rs`) and the display bench
//! (`bin/display_bench.rs`) feed the displays through the same code.
use systems::shared::arinc429::Arinc429Word;

use crate::core::Core;
use crate::pfd::PfdInput;

/// An ARINC 429 word from FBW's systems (f64 carrying the f32 value and the sign status), if its
/// status is normal operation.
pub fn arinc(core: &Core, i: Option<usize>) -> Option<f32> {
    let v = core.registry.lvars.get(i?)?.value;
    let w = Arinc429Word::<f64>::from(v);
    w.is_normal_operation().then(|| w.value() as f32)
}

/// What the captain PFD reads: IR 1, and IR 2 for CHECK ATT.
pub struct PfdSource {
    /// IR 1 pitch, roll, lateral acceleration; IR 2 pitch, roll (indices into the L:var registry).
    ir: [Option<usize>; 5],
}

impl PfdSource {
    pub fn new(core: &Core) -> Self {
        let ix = |n: &str| core.registry.lvar_index(n);
        Self {
            ir: [ix("A32NX_ADIRS_IR_1_PITCH"), ix("A32NX_ADIRS_IR_1_ROLL"), ix("A32NX_ADIRS_IR_1_BODY_LATERAL_ACC"),
                 ix("A32NX_ADIRS_IR_2_PITCH"), ix("A32NX_ADIRS_IR_2_ROLL")],
        }
    }

    pub fn read(&self, core: &Core, time: f64) -> PfdInput {
        let att = |p, r| Some((arinc(core, p)?, arinc(core, r)?));
        PfdInput {
            time,
            attitude: att(self.ir[0], self.ir[1]),
            other_attitude: att(self.ir[3], self.ir[4]),
            lat_acc_g: arinc(core, self.ir[2]),
        }
    }
}
