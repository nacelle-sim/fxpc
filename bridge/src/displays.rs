//! Wiring between FBW's systems and the native displays: which systems variables each display reads
//! and how they are decoded. No X-Plane dependency, so the plugin (`plugin.rs`) and the display bench
//! (`bin/display_bench.rs`) feed the displays through the same code.
use systems::shared::arinc429::{Arinc429Word, SignStatus};

use crate::core::Core;
use crate::pfd::{Adr, Approach, Baro, FmsPhase, PfdInput, SlatsFlaps, SpeedBugs, Speedbrake, VsSource};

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
fn raw(core: &Core, i: Option<usize>) -> Option<f64> {
    core.registry.lvars.get(i?).map(|l| l.value)
}

/// X-Plane datarefs the lower area reads while FBW's flight controls (THS, rudder trim, spoilers) are
/// not ported: X-Plane's flight model moves those surfaces (overlays/systems.toml `display_refs`).
const XP_SPEEDBRAKE: &str = "sim/flightmodel/controls/sbrkrqst"; // -0.5 armed, 0 off, 1 max (commanded)
const XP_ELEV_TRIM: &str = "sim/flightmodel/controls/elv_trim"; // -1 max nose down .. 1 max nose up
const XP_RUD_TRIM: &str = "sim/flightmodel/controls/rud_trim"; // -1 max left .. 1 max right
const XP_RUD: [&str; 4] = ["sim/aircraft/controls/acf_max_trim_rudd", "sim/aircraft/controls/acf_rudd_rr",
                           "sim/aircraft/controls/acf_min_trim_rudd", "sim/aircraft/controls/acf_rudd_lr"];

/// The sidestick order (FCDC) while FBW's flight controls are not ported: X-Plane's cockpit yoke ratios,
/// captain and F/O; pitch "-1.0 is full down, and 1.0 is full up", roll "-1.0 is full left, and 1.0 is
/// full right" (DataRefs.txt:4112-4116) [sourced].
const XP_STICK_PITCH: [&str; 2] = ["sim/cockpit2/controls/yoke_pitch_ratio", "sim/cockpit2/controls/yoke_pitch_ratio_copilot"];
const XP_STICK_ROLL: [&str; 2] = ["sim/cockpit2/controls/yoke_roll_ratio", "sim/cockpit2/controls/yoke_roll_ratio_copilot"];
/// GPS altitude for the backup altitude scale (MMR/IRs, not ported): X-Plane's "elevation above MSL of
/// the aircraft" in metres.
const XP_ELEVATION: &str = "sim/flightmodel/position/elevation";
/// Engines running while FBW's engines are not ported (X-Plane's, "Engine on and using fuel").
const XP_ENG_RUNNING: [&str; 4] = ["sim/flightmodel/engine/ENGN_running[0]", "sim/flightmodel/engine/ENGN_running[1]",
                                   "sim/flightmodel/engine/ENGN_running[2]", "sim/flightmodel/engine/ENGN_running[3]"];

fn sim(core: &Core, dataref: &str) -> Option<f64> {
    core.sim.get(dataref).copied()
}

/// "The total combination of the captain's and first officer's sidestick orders" (FCOM p2284): their sum,
/// limited to full deflection [inferred].
fn sidestick(core: &Core) -> Option<(f32, f32)> {
    let sum = |refs: &[&str; 2]| Some((sim(core, refs[0])? + sim(core, refs[1]).unwrap_or(0.0)).clamp(-1.0, 1.0) as f32);
    Some((sum(&XP_STICK_PITCH)?, sum(&XP_STICK_ROLL)?))
}

/// Rudder trim in degrees and its maximum, from X-Plane's trim ratio and the .acf's limits (trim as a
/// ratio of rudder travel, travel in degrees).
fn rudder_trim(core: &Core) -> Option<(f32, f32)> {
    let r = sim(core, XP_RUD_TRIM)?;
    let v: Vec<f64> = XP_RUD.iter().map(|d| sim(core, d)).collect::<Option<_>>()?;
    let (right, left) = (v[0] * v[1], v[2] * v[3]);
    let deg = if r >= 0.0 { r * right } else { r * left };
    Some((deg as f32, right.max(left) as f32))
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
    /// ADR 1 computed airspeed, Mach, max airspeed (VMO/MMO).
    adr: [Option<usize>; 3],
    /// IR 1 heading, track; IR 2 heading.
    hdg: [Option<usize>; 3],
    /// IR 1 baro-inertial and ADR 1 barometric vertical speed.
    vs: [Option<usize>; 2],
    /// Radio altimeters 1-3.
    ra: [Option<usize>; 3],
    /// Captain's and F/O's baro settings (FCU words), ADR 1 baro-corrected altitude 1 and pressure
    /// altitude, ADR 2 baro-corrected altitude 2 and pressure altitude.
    alt: [Option<usize>; 6],
    /// SFCC 1 slat and flap actual position words, system status word, FLAPS_CONF_INDEX.
    sfcc: [Option<usize>; 4],
    /// LGCIU 1 nose, left, right gear downlocked; compressed (on ground).
    lgciu: [Option<usize>; 6],
    /// IR 1 ground speed, FBW's gross weight CG.
    gs_cg: [Option<usize>; 2],
    /// IR 1 flight path angle and drift angle (FPV).
    fpv: [Option<usize>; 2],
    /// ADR 1-3 computed airspeed (all failed: the ADRs are off, backup scales).
    adr_cas: [Option<usize>; 3],
    trend: Trend,
}

impl PfdSource {
    pub fn new(core: &Core) -> Self {
        let ix = |n: &str| core.registry.lvar_index(n);
        Self {
            ir: [ix("A32NX_ADIRS_IR_1_PITCH"), ix("A32NX_ADIRS_IR_1_ROLL"), ix("A32NX_ADIRS_IR_1_BODY_LATERAL_ACC"),
                 ix("A32NX_ADIRS_IR_2_PITCH"), ix("A32NX_ADIRS_IR_2_ROLL")],
            adr: [ix("A32NX_ADIRS_ADR_1_COMPUTED_AIRSPEED"), ix("A32NX_ADIRS_ADR_1_MACH"), ix("A32NX_ADIRS_ADR_1_MAX_AIRSPEED")],
            hdg: [ix("A32NX_ADIRS_IR_1_HEADING"), ix("A32NX_ADIRS_IR_1_TRACK"), ix("A32NX_ADIRS_IR_2_HEADING")],
            vs: [ix("A32NX_ADIRS_IR_1_VERTICAL_SPEED"), ix("A32NX_ADIRS_ADR_1_BAROMETRIC_VERTICAL_SPEED")],
            ra: [ix("A32NX_RA_1_RADIO_ALTITUDE"), ix("A32NX_RA_2_RADIO_ALTITUDE"), ix("A32NX_RA_3_RADIO_ALTITUDE")],
            alt: [ix("A32NX_FCU_LEFT_EIS_BARO_HPA"), ix("A32NX_FCU_RIGHT_EIS_BARO_HPA"),
                  ix("A32NX_ADIRS_ADR_1_BARO_CORRECTED_ALTITUDE_1"), ix("A32NX_ADIRS_ADR_1_ALTITUDE"),
                  ix("A32NX_ADIRS_ADR_2_BARO_CORRECTED_ALTITUDE_2"), ix("A32NX_ADIRS_ADR_2_ALTITUDE")],
            sfcc: [ix("A32NX_SFCC_1_SLAT_ACTUAL_POSITION_WORD"), ix("A32NX_SFCC_1_FLAP_ACTUAL_POSITION_WORD"),
                   ix("A32NX_SFCC_1_SLAT_FLAP_SYSTEM_STATUS_WORD"), ix("A32NX_FLAPS_CONF_INDEX")],
            lgciu: [ix("A32NX_LGCIU_1_NOSE_GEAR_DOWNLOCKED"), ix("A32NX_LGCIU_1_LEFT_GEAR_DOWNLOCKED"),
                    ix("A32NX_LGCIU_1_RIGHT_GEAR_DOWNLOCKED"), ix("A32NX_LGCIU_1_NOSE_GEAR_COMPRESSED"),
                    ix("A32NX_LGCIU_1_LEFT_GEAR_COMPRESSED"), ix("A32NX_LGCIU_1_RIGHT_GEAR_COMPRESSED")],
            gs_cg: [ix("A32NX_ADIRS_IR_1_GROUND_SPEED"), ix("A32NX_AIRFRAME_GW_CG_PERCENT_MAC")],
            fpv: [ix("A32NX_ADIRS_IR_1_FLIGHT_PATH_ANGLE"), ix("A32NX_ADIRS_IR_1_DRIFT_ANGLE")],
            adr_cas: [ix("A32NX_ADIRS_ADR_1_COMPUTED_AIRSPEED"), ix("A32NX_ADIRS_ADR_2_COMPUTED_AIRSPEED"),
                      ix("A32NX_ADIRS_ADR_3_COMPUTED_AIRSPEED")],
            trend: Trend::default(),
        }
    }

    fn slats_flaps(&self, core: &Core) -> Option<SlatsFlaps> {
        let slat = Arinc429Word::<f64>::from(raw(core, self.sfcc[0])?);
        let flap = Arinc429Word::<f64>::from(raw(core, self.sfcc[1])?);
        let status = Arinc429Word::<u32>::from(raw(core, self.sfcc[2])?);
        if !(slat.is_normal_operation() && flap.is_normal_operation() && status.is_normal_operation()) {
            return None;
        }
        // FPPU angles over 340 deg are small negative positions (FBW sfcc mod.rs: retracted is -16 to 10).
        let fppu = |a: f64| if a > 345.0 { 0.0 } else { a.max(0.0) as f32 };
        Some(SlatsFlaps {
            slat_deg: fppu(slat.value()),
            flap_deg: fppu(flap.value()),
            conf: raw(core, self.sfcc[3])?.round().clamp(0.0, 6.0) as u8,
            alpha_lock: status.get_bit(24),
        })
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
            slats_flaps: self.slats_flaps(core),
            gear_downlocked: self.lgciu[..3].iter().all(|&i| raw(core, i).is_some_and(|v| v > 0.5)),
            on_ground: self.lgciu[3..].iter().any(|&i| raw(core, i).is_some_and(|v| v > 0.5)),
            ground_speed_kt: arinc(core, self.gs_cg[0]),
            speedbrake: sim(core, XP_SPEEDBRAKE).map(|r| Speedbrake { commanded: r.max(0.0) as f32, armed: r < -0.25 }),
            rudder_trim_deg: rudder_trim(core).map(|(d, _)| d),
            rudder_trim_max_deg: rudder_trim(core).map(|(_, m)| m),
            pitch_trim_deg: sim(core, XP_ELEV_TRIM).map(|r| (if r >= 0.0 { r * 10.0 } else { r * 2.0 }) as f32),
            gw_cg: raw(core, self.gs_cg[1]).map(|v| v as f32).filter(|&v| v > 0.0),
            memo: vec![],
            limitations: vec![],
            fma: vec![],
            fma_message: None,
            fd: None,
            fpv_selected: false,
            fpv: arinc(core, self.fpv[0]).zip(arinc(core, self.fpv[1])),
            speed_target: None,
            alt_target: None,
            hdg_target: None,
            ap_engaged: false,
            gs_captured: false,
            engine_running: XP_ENG_RUNNING.iter().any(|d| sim(core, d).is_some_and(|v| v > 0.5)),
            sidestick: sidestick(core),
            rwy_ahead: false,
            // MMR, DME and the EFIS CP's LS pb are not ported: no approach guidance in the sim yet.
            approach: Approach::default(),
            fms_phase: FmsPhase::Other,
            transition_level_ft: None,
            vdev_ft: None,
            mda_ft: None,
            npa: false,
            landing_elev_ft: None,
            meter: false,
            alt_sel_lost: false,
            all_adrs_off: self.adr_cas.iter().all(|&i| adr(core, i) == Adr::Fail),
            // The BUSS's AoA bands have no source yet; the GPS altitude stands in as X-Plane's elevation.
            buss: None,
            gps_alt_ft: sim(core, XP_ELEVATION).map(|m| (m / 0.3048) as f32),
            // "If all three PRIMs are lost, the ADIRS provide the VMO/MMO information" (p2301): FBW's A380
            // PRIMs are not ported, so VMAX is the ADR's VMO/MMO.
            speeds: SpeedBugs { vmax: arinc(core, self.adr[2]), ..Default::default() },
            altitude: if baro == Some(Baro::Std) { adr(core, self.alt[3]) } else { adr(core, self.alt[2]) },
            baro,
            other_altitude: (baro.is_some() && baro == other_baro).then(|| {
                if baro == Some(Baro::Std) { arinc(core, self.alt[5]) } else { arinc(core, self.alt[4]) }
            }).flatten(),
        }
    }
}
