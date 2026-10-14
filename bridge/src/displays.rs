//! Wiring between FBW's systems and the native displays: which systems variables each display reads
//! and how they are decoded. No X-Plane dependency, so the plugin (`plugin.rs`) and the display bench
//! (`bin/display_bench.rs`) feed the displays through the same code.
use systems::shared::arinc429::{Arinc429Word, SignStatus};

use crate::core::Core;
use crate::pfd::{Adr, Baro, PfdInput, VsSource};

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

/// EFIS STD selections (captain, F/O): X-Plane's until FBW's FCU/EFIS panel is ported (overlays/
/// systems.toml `display_refs`, nacelle-sim 2026-10-13).
const STD_REFS: [&str; 2] = ["sim/cockpit2/gauges/actuators/barometer_setting_is_std_pilot",
                             "sim/cockpit2/gauges/actuators/barometer_setting_is_std_copilot"];

/// A side's barometric reference: STD from the EFIS selection, else QNH with the FCU's setting word.
fn efis_baro(core: &Core, std_ref: &str, setting: Option<usize>) -> Option<Baro> {
    if core.sim.get(std_ref).is_some_and(|&v| v > 0.5) {
        return Some(Baro::Std);
    }
    arinc(core, setting).map(Baro::Qnh)
}

/// The PFD shows "the median value of the three RAs", or the one left (FCOM DSC-31-20-20-70, p2317);
/// with two, their mean [inferred].
fn median(mut v: Vec<f32>) -> Option<f32> {
    v.sort_by(f32::total_cmp);
    match v.len() {
        0 => None,
        2 => Some((v[0] + v[1]) / 2.0),
        n => Some(v[n / 2]),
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
    /// IR 1 baro-inertial and ADR 1 barometric vertical speed.
    vs: [Option<usize>; 2],
    /// Radio altimeters 1-3.
    ra: [Option<usize>; 3],
    /// Captain's and F/O's baro settings (FCU words), ADR 1 baro-corrected altitude 1 and pressure
    /// altitude, ADR 2 baro-corrected altitude 2 and pressure altitude.
    alt: [Option<usize>; 6],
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
            vs: [ix("A32NX_ADIRS_IR_1_VERTICAL_SPEED"), ix("A32NX_ADIRS_ADR_1_BAROMETRIC_VERTICAL_SPEED")],
            ra: [ix("A32NX_RA_1_RADIO_ALTITUDE"), ix("A32NX_RA_2_RADIO_ALTITUDE"), ix("A32NX_RA_3_RADIO_ALTITUDE")],
            alt: [ix("A32NX_FCU_LEFT_EIS_BARO_HPA"), ix("A32NX_FCU_RIGHT_EIS_BARO_HPA"),
                  ix("A32NX_ADIRS_ADR_1_BARO_CORRECTED_ALTITUDE_1"), ix("A32NX_ADIRS_ADR_1_ALTITUDE"),
                  ix("A32NX_ADIRS_ADR_2_BARO_CORRECTED_ALTITUDE_2"), ix("A32NX_ADIRS_ADR_2_ALTITUDE")],
            trend: Trend::default(),
        }
    }

    /// `time` is the display clock (flags); the trend follows the systems' own sim time.
    pub fn read(&mut self, core: &Core, time: f64) -> PfdInput {
        let att = |p, r| Some((arinc(core, p)?, arinc(core, r)?));
        let cas = adr(core, self.adr[0]);
        let (baro, other_baro) = (efis_baro(core, STD_REFS[0], self.alt[0]), efis_baro(core, STD_REFS[1], self.alt[1]));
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
            vs: arinc(core, self.vs[0]).map(|v| (v, VsSource::Ir))
                .or_else(|| arinc(core, self.vs[1]).map(|v| (v, VsSource::Adr))),
            radio_alt_ft: median(self.ra.iter().filter_map(|&i| arinc(core, i)).collect()),
            ra_failed: self.ra.iter().all(|&i| adr(core, i) == Adr::Fail),
            minimum_ft: None,
            transition_alt_ft: None,
            altitude: if baro == Some(Baro::Std) { adr(core, self.alt[3]) } else { adr(core, self.alt[2]) },
            baro,
            other_altitude: (baro.is_some() && baro == other_baro).then(|| {
                if baro == Some(Baro::Std) { arinc(core, self.alt[5]) } else { arinc(core, self.alt[4]) }
            }).flatten(),
        }
    }
}
