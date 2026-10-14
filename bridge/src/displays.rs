//! Wiring between FBW's systems and the native displays: which systems variables each display reads
//! and how they are decoded. No X-Plane dependency, so the plugin (`plugin.rs`) and the display bench
//! (`bin/display_bench.rs`) feed the displays through the same code.
use systems::shared::arinc429::{Arinc429Word, SignStatus};

use crate::core::Core;
use crate::pfd::{Adr, PfdInput};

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

/// Speed trend stand-in: on the aircraft the PRIMs provide it (FCOM DSC-31-20-20-40, p2293), and FBW's
/// A380 PRIMs are not part of the Rust systems. Here: the ADR airspeed's rate of change over sim time,
/// low-passed with a 1 s time constant, times 10 s [inferred].
#[derive(Default)]
struct Trend {
    last: Option<(f64, f32)>,
    rate: f32,
}

impl Trend {
    const TAU_S: f32 = 1.0;

    fn update(&mut self, t: f64, cas: Option<f32>) -> Option<f32> {
        let Some(v) = cas else {
            *self = Self::default();
            return None;
        };
        match self.last {
            Some((t0, _)) if t <= t0 => return Some(self.rate * 10.0),
            Some((t0, v0)) => {
                let dt = (t - t0) as f32;
                let k = 1.0 - (-dt / Self::TAU_S).exp();
                self.rate += ((v - v0) / dt - self.rate) * k;
            }
            None => {}
        }
        self.last = Some((t, v));
        Some(self.rate * 10.0)
    }
}

/// What the captain PFD reads: IR 1 and ADR 1 (ADIRU 1), and IR 2 for CHECK ATT and CHECK HDG.
pub struct PfdSource {
    /// IR 1 pitch, roll, lateral acceleration; IR 2 pitch, roll (indices into the L:var registry).
    ir: [Option<usize>; 5],
    /// ADR 1 computed airspeed, Mach.
    adr: [Option<usize>; 2],
    /// IR 1 heading, track; IR 2 heading.
    hdg: [Option<usize>; 3],
    trend: Trend,
}

impl PfdSource {
    pub fn new(core: &Core) -> Self {
        let ix = |n: &str| core.registry.lvar_index(n);
        Self {
            ir: [ix("A32NX_ADIRS_IR_1_PITCH"), ix("A32NX_ADIRS_IR_1_ROLL"), ix("A32NX_ADIRS_IR_1_BODY_LATERAL_ACC"),
                 ix("A32NX_ADIRS_IR_2_PITCH"), ix("A32NX_ADIRS_IR_2_ROLL")],
            adr: [ix("A32NX_ADIRS_ADR_1_COMPUTED_AIRSPEED"), ix("A32NX_ADIRS_ADR_1_MACH")],
            hdg: [ix("A32NX_ADIRS_IR_1_HEADING"), ix("A32NX_ADIRS_IR_1_TRACK"), ix("A32NX_ADIRS_IR_2_HEADING")],
            trend: Trend::default(),
        }
    }

    /// `time` is the display clock (flags); the trend follows the systems' own sim time.
    pub fn read(&mut self, core: &Core, time: f64) -> PfdInput {
        let att = |p, r| Some((arinc(core, p)?, arinc(core, r)?));
        let cas = adr(core, self.adr[0]);
        PfdInput {
            time,
            attitude: att(self.ir[0], self.ir[1]),
            other_attitude: att(self.ir[3], self.ir[4]),
            lat_acc_g: arinc(core, self.ir[2]),
            cas,
            mach: adr(core, self.adr[1]),
            speed_trend_kt: self.trend.update(core.sim_time, cas.normal()),
            heading: arinc(core, self.hdg[0]),
            track: arinc(core, self.hdg[1]),
            other_heading: arinc(core, self.hdg[2]),
        }
    }
}
