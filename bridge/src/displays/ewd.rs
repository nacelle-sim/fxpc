//! The EWD's inputs. FBW's FADEC (C++) is not ported, so the engine parameters are X-Plane's (the test
//! shell's two engines: FBW's engines 1-2 read X-Plane's engine 0, 3-4 its engine 1, as the A:var
//! mapping in overlays/systems.toml does); the thrust limits and idle N1 are FBW's FADEC tables
//! (`engines::limits`) on the FADEC's air data; THR is computed from N1 (`engines::thr_percent`).
//! Air data: "the three ADIRUs and the engine sensors provide air data parameters to the FADEC; in
//! normal operation the FADEC uses the ADIRUs'" (DSC-70-20-40, p4069:32-34). ADR 1, 2 or 3, else the
//! engine sensors, which X-Plane's ambient values stand in for; DEGRADED only when both are lost.
use super::{adr, arinc, raw, sim};
use crate::cds::Unit;
use crate::core::Core;
use crate::draw::Canvas;
use crate::engines::limits::{thrust_limits, Conditions, ThrustLimits};
use crate::engines::thr_percent;
use crate::ewd::{Bleed, Engine, Ewd, EwdInput, Rating, Reverser, H, W};

/// X-Plane engine read by each of FBW's four engines (the A330 test shell has two).
const XP_ENGINE: [usize; 4] = [0, 0, 1, 1];

/// X-Plane datarefs (overlays/systems.toml `display_refs`, element per X-Plane engine).
const XP_N1: [&str; 2] = ["sim/flightmodel/engine/ENGN_N1_[0]", "sim/flightmodel/engine/ENGN_N1_[1]"];
const XP_EGT: [&str; 2] = ["sim/flightmodel2/engines/EGT_deg_cel[0]", "sim/flightmodel2/engines/EGT_deg_cel[1]"];
const XP_RUNNING: [&str; 2] = ["sim/flightmodel/engine/ENGN_running[0]", "sim/flightmodel/engine/ENGN_running[1]"];
const XP_STARTER: [&str; 2] = ["sim/flightmodel2/engines/starter_is_running[0]", "sim/flightmodel2/engines/starter_is_running[1]"];
/// "-1 = full reverse, 0 = idle, 1 = max" (DataRefs.txt:4275).
const XP_LEVER: [&str; 2] = ["sim/cockpit2/engine/actuators/throttle_jet_rev_ratio[0]",
                             "sim/cockpit2/engine/actuators/throttle_jet_rev_ratio[1]"];
/// Nacelle and wing anti-ice switches (DataRefs.txt:4506, 4529): FBW's A380 anti-ice is not in its Rust
/// systems.
const XP_NAI: [&str; 2] = ["sim/cockpit2/ice/ice_inlet_heat_on_per_engine[0]", "sim/cockpit2/ice/ice_inlet_heat_on_per_engine[1]"];
const XP_WAI: &str = "sim/cockpit2/ice/ice_surface_hot_bleed_air_on";
/// Reverser travel, 0 stowed to 1 deployed (DataRefs.txt:5486).
const XP_REV: [&str; 2] = ["sim/flightmodel2/engines/thrust_reverser_deploy_ratio[0]",
                           "sim/flightmodel2/engines/thrust_reverser_deploy_ratio[1]"];
/// The engine sensors' stand-in: X-Plane's ambient pressure (Pa) and temperature, pressure altitude and
/// Mach (DataRefs.txt:3766, 3782, 5638, 1650).
const XP_AIR: [&str; 4] = ["sim/flightmodel2/position/pressure_altitude", "sim/weather/aircraft/temperature_ambient_deg_c",
                           "sim/weather/aircraft/barometer_current_pas", "sim/flightmodel/misc/machno"];
/// Engines with a thrust reverser: the inner ones, 2 and 3 (p4121).
const HAS_REVERSER: [bool; 4] = [false, true, true, false];
/// The maximum reverse N1 as a fraction of the TOGA N1 limit: FBW's `THRUST_LIMIT_REVERSE_PERCENTAGE_TOGA`
/// default (`fbw-a380x/src/wasm/fbw_a380/src/FlyByWireInterface.cpp:225, 2920`; the A380X's files set no
/// other value).
const REV_OF_TOGA: f64 = 0.813;

/// FBW's thrust lever angles (deg) at the detents (`fbw-common/src/wasm/fbw_common/src/ThrottleAxisMapping.h:168-173`).
const TLA_CLB: f32 = 25.0;
const TLA_FLX_MCT: f32 = 35.0;
const TLA_TOGA: f32 = 45.0;
const TLA_REV: f32 = -20.0;

/// Thrust lever angle from X-Plane's lever ratio, linear from idle to TOGA and from idle to full reverse
/// [inferred: the test shell's throttle has no A380 detents].
fn tla(ratio: f32) -> f32 {
    if ratio >= 0.0 { ratio * TLA_TOGA } else { -ratio * TLA_REV }
}

pub struct EwdSource {
    /// ADR 1-3: pressure altitude, static air temperature, corrected average static pressure, Mach.
    air: [[Option<usize>; 4]; 3],
    /// The last limits computed in NORMAL mode: in DEGRADED mode the FADEC keeps the thrust it had
    /// until the thrust lever moves (p4069) [inferred: the lever and N1 MAX marks keep these limits].
    last_limits: Option<ThrustLimits>,
    /// Pack flow valves (packs 1-2, valves 1-2).
    packs: [Option<usize>; 4],
    /// LGCIU 1 nose, left, right gear compressed.
    ground: [Option<usize>; 3],
}

impl EwdSource {
    pub fn new(core: &Core) -> Self {
        let ix = |n: &str| core.registry.lvar_index(n);
        Self {
            air: std::array::from_fn(|k| {
                let n = |what: &str| ix(&format!("A32NX_ADIRS_ADR_{}_{what}", k + 1));
                [n("ALTITUDE"), n("STATIC_AIR_TEMPERATURE"), n("CORRECTED_AVERAGE_STATIC_PRESSURE"), n("MACH")]
            }),
            last_limits: None,
            packs: [ix("A32NX_COND_PACK_1_FLOW_VALVE_1_IS_OPEN"), ix("A32NX_COND_PACK_1_FLOW_VALVE_2_IS_OPEN"),
                    ix("A32NX_COND_PACK_2_FLOW_VALVE_1_IS_OPEN"), ix("A32NX_COND_PACK_2_FLOW_VALVE_2_IS_OPEN")],
            ground: [ix("A32NX_LGCIU_1_NOSE_GEAR_COMPRESSED"), ix("A32NX_LGCIU_1_LEFT_GEAR_COMPRESSED"),
                     ix("A32NX_LGCIU_1_RIGHT_GEAR_COMPRESSED")],
        }
    }

    /// The FADEC's air data and bleed demands: the first ADR with valid data, else the engine sensors;
    /// None when both are lost (DEGRADED mode, which has no rating limits, p4069).
    fn conditions(&self, core: &Core, bleed: Bleed) -> Option<Conditions> {
        let from_adr = |a: &[Option<usize>; 4]| {
            // FBW's ADR sends no computed Mach below 0.1 (adirs.rs).
            Some((adr(core, a[0]).normal()? as f64, arinc(core, a[1])? as f64, arinc(core, a[2])? as f64,
                  arinc(core, a[3]).unwrap_or(0.0) as f64))
        };
        let from_engine = || {
            let v = |d| sim(core, d);
            Some((v(XP_AIR[0])?, v(XP_AIR[1])?, v(XP_AIR[2])? / 100.0, v(XP_AIR[3])?))
        };
        let (alt, temp, pressure, mach) = self.air.iter().find_map(from_adr).or_else(from_engine)?;
        Some(Conditions {
            pressure_altitude_ft: alt,
            ambient_temp_c: temp,
            ambient_pressure_hpa: pressure,
            mach,
            packs: bleed.packs,
            nacelle_anti_ice: bleed.nai,
            wing_anti_ice: bleed.wai,
        })
    }

    pub fn read(&mut self, core: &Core, time: f64) -> EwdInput {
        let on = |d: &str| sim(core, d).is_some_and(|v| v > 0.5);
        let bleed = Bleed {
            packs: self.packs.iter().any(|&i| raw(core, i).is_some_and(|v| v > 0.5)),
            nai: XP_NAI.iter().any(|d| on(d)),
            wai: on(XP_WAI),
        };
        let on_ground = self.ground.iter().any(|&i| raw(core, i).is_some_and(|v| v > 0.5));
        let limits = self.conditions(core, bleed).map(|c| thrust_limits(&c, 0.0));
        let degraded = limits.is_none();
        if limits.is_some() {
            self.last_limits = limits;
        }
        let held = self.last_limits;
        let tlas: Vec<f32> = XP_ENGINE.iter().map(|&x| tla(sim(core, XP_LEVER[x]).unwrap_or(0.0) as f32)).collect();
        let engines = std::array::from_fn(|i| {
            let mut e = engine(core, XP_ENGINE[i], tlas[i], limits.as_ref(), bleed.packs);
            if degraded {
                e.degraded = true;
                e.thr = None;
                e.sector = None;
                e.lever_thr = None;
                e.lever_n1 = held.as_ref().map(|l| lever_n1(l, tlas[i]) as f32).filter(|_| tlas[i] >= 0.0);
                e.n1_max = held.as_ref().map(|l| l.toga as f32);
            }
            if HAS_REVERSER[i] {
                e.reverser = Some(reverser(core, XP_ENGINE[i], tlas[i], &e, limits.as_ref().or(held.as_ref())));
            }
            e
        });
        let max_tla = tlas.iter().copied().fold(f32::MIN, f32::max);
        EwdInput {
            time,
            engines,
            rating: limits.as_ref().map(|l| rating(l, max_tla, on_ground, bleed.packs)),
            flex_temp: None,
            alpha_floor: false,
            bleed,
            on_ground,
            takeoff: on_ground && max_tla > TLA_FLX_MCT - 1.0,
            reversers_selected: (0..4).any(|i| HAS_REVERSER[i] && tlas[i] < -1.0),
        }
    }
}

/// THR (%) for an N1 (%), with the FADEC's limits.
fn thr(l: &ThrustLimits, n1: f64, packs: bool, running: bool) -> f32 {
    thr_percent(n1, l.idle, l.toga, packs, running) as f32
}

fn engine(core: &Core, x: usize, tla: f32, limits: Option<&ThrustLimits>, packs: bool) -> Engine {
    let running = sim(core, XP_RUNNING[x]).is_some_and(|v| v > 0.5);
    let n1 = sim(core, XP_N1[x]).map(|v| v as f32);
    let starting = sim(core, XP_STARTER[x]).is_some_and(|v| v > 0.5);
    let Some(l) = limits else {
        return Engine { n1, egt: sim(core, XP_EGT[x]).map(|v| v as f32), running, starting, ..Default::default() };
    };
    let at_or_above_idle = n1.is_some_and(|n| n as f64 >= l.idle - 1.0);
    let lever_n1 = lever_n1(l, tla);
    Engine {
        thr: n1.map(|n| thr(l, n as f64, packs, running)),
        n1,
        egt: sim(core, XP_EGT[x]).map(|v| v as f32),
        sector: (running && at_or_above_idle).then(|| (thr(l, l.idle, packs, true), thr(l, l.toga, packs, true))),
        lever_thr: (tla >= 0.0).then(|| thr(l, lever_n1, packs, running)),
        command_thr: None,
        // 970 deg C in all other phases; 745 in a ground start, 865 in a relight (p4124) [inferred: a
        // start on X-Plane's starter flag]. Not shown during takeoff or with reversers selected (p4125).
        egt_limit: if starting { Some(745.0) } else if tla > TLA_FLX_MCT - 1.0 || tla < -1.0 { None } else { Some(970.0) },
        starting,
        running,
        // At idle: N1 within idle + 2 % (FBW: `Idle.tsx:28`, review 016a).
        at_idle: running && n1.is_some_and(|n| n as f64 <= l.idle + 2.0) && tla <= 1.0,
        lever_above_idle: tla > 1.0,
        lever_n1: Some(lever_n1 as f32),
        n1_max: Some(l.toga as f32),
        ..Default::default()
    }
}

/// The N1 the thrust lever commands, piecewise linear in lever angle between the detents' limits
/// [inferred: FBW's own lever-to-N1 law is in its generated A/THR model].
fn lever_n1(l: &ThrustLimits, tla: f32) -> f64 {
    if tla <= 0.0 {
        l.idle
    } else if tla <= TLA_CLB {
        l.idle + (l.clb - l.idle) * (tla / TLA_CLB) as f64
    } else if tla <= TLA_FLX_MCT {
        l.clb + (l.mct - l.clb) * ((tla - TLA_CLB) / (TLA_FLX_MCT - TLA_CLB)) as f64
    } else {
        l.mct + (l.toga - l.mct) * ((tla - TLA_FLX_MCT) / (TLA_TOGA - TLA_FLX_MCT)) as f64
    }
}

/// A thrust reverser from X-Plane's reverser travel and lever, with reverse thrust as a % of the maximum:
/// N1 from idle to the maximum reverse N1, clamped (FBW: `ThrustGauge.tsx:150-156`, review 016a). The
/// lever's % is its travel into the reverse range [inferred: the test shell has no MAX REV detent].
fn reverser(core: &Core, x: usize, tla: f32, e: &Engine, l: Option<&ThrustLimits>) -> Reverser {
    let travel = sim(core, XP_REV[x]).unwrap_or(0.0);
    let (idle, max) = l.map_or((0.0, 0.0), |l| (l.idle, l.toga * REV_OF_TOGA));
    let n1 = e.n1.unwrap_or(0.0) as f64;
    let thr = if max > idle { ((n1 - idle) / (max - idle)).clamp(0.0, 1.0) * 100.0 } else { 0.0 };
    Reverser {
        selected: tla < -1.0,
        unlocked: travel > 0.01,
        deployed: travel > 0.99,
        at_reverse_idle: e.running && n1 >= idle - 1.0,
        thr: thr as f32,
        lever: (tla / TLA_REV * 100.0).clamp(0.0, 100.0),
    }
}

/// The rating mode for the levers and its limit as THR. On ground the takeoff rating shows whatever the
/// lever position (p4066); in flight the highest lever's detent, a lever between two detents taking the
/// higher one (p4064). FLEX, derated and GA SOFT need the FMS and A/THR (not ported).
fn rating(l: &ThrustLimits, max_tla: f32, on_ground: bool, packs: bool) -> (Rating, f32) {
    let (mode, n1) = if on_ground || max_tla > TLA_FLX_MCT {
        (Rating::Toga, l.toga)
    } else if max_tla > TLA_CLB {
        (Rating::Mct, l.mct)
    } else {
        (Rating::Clb, l.clb)
    };
    (mode, thr(l, n1, packs, true))
}

/// The EWD as a cockpit device: `fxpc_ewd` on `SCREEN_DU_EWD` (overlays/models.toml).
pub struct EwdUnit {
    src: EwdSource,
    ewd: Ewd,
}

impl EwdUnit {
    pub fn new(core: &Core) -> Self {
        Self { src: EwdSource::new(core), ewd: Ewd::default() }
    }
}

impl Unit for EwdUnit {
    fn id(&self) -> &'static str {
        "fxpc_ewd"
    }
    fn name(&self) -> &'static str {
        "FXPC engine/warning display"
    }
    fn size(&self) -> (f32, f32) {
        (W, H)
    }
    fn draw(&mut self, cv: &mut dyn Canvas, core: &Core, t: f64) {
        let inp = self.src.read(core, t);
        self.ewd.draw(cv, &inp);
    }
}
