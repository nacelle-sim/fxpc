//! The EWD's inputs. FBW's FADEC (C++) is not ported, so the engine parameters are X-Plane's (the test
//! shell's two engines: FBW's engines 1-2 read X-Plane's engine 0, 3-4 its engine 1, as the A:var
//! mapping in overlays/systems.toml does); the thrust limits and idle N1 are FBW's FADEC tables
//! (`engines::limits`) on FBW's ADR 1 air data; THR is computed from N1 (`engines::thr_percent`).
use super::{adr, arinc, raw, sim};
use crate::cds::Unit;
use crate::core::Core;
use crate::draw::Canvas;
use crate::engines::limits::{thrust_limits, Conditions, ThrustLimits};
use crate::engines::thr_percent;
use crate::ewd::{Bleed, Engine, Ewd, EwdInput, Rating, H, W};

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
    /// ADR 1 pressure altitude, static air temperature, corrected average static pressure, Mach.
    air: [Option<usize>; 4],
    /// Pack flow valves (packs 1-2, valves 1-2).
    packs: [Option<usize>; 4],
    /// LGCIU 1 nose, left, right gear compressed.
    ground: [Option<usize>; 3],
}

impl EwdSource {
    pub fn new(core: &Core) -> Self {
        let ix = |n: &str| core.registry.lvar_index(n);
        Self {
            air: [ix("A32NX_ADIRS_ADR_1_ALTITUDE"), ix("A32NX_ADIRS_ADR_1_STATIC_AIR_TEMPERATURE"),
                  ix("A32NX_ADIRS_ADR_1_CORRECTED_AVERAGE_STATIC_PRESSURE"), ix("A32NX_ADIRS_ADR_1_MACH")],
            packs: [ix("A32NX_COND_PACK_1_FLOW_VALVE_1_IS_OPEN"), ix("A32NX_COND_PACK_1_FLOW_VALVE_2_IS_OPEN"),
                    ix("A32NX_COND_PACK_2_FLOW_VALVE_1_IS_OPEN"), ix("A32NX_COND_PACK_2_FLOW_VALVE_2_IS_OPEN")],
            ground: [ix("A32NX_LGCIU_1_NOSE_GEAR_COMPRESSED"), ix("A32NX_LGCIU_1_LEFT_GEAR_COMPRESSED"),
                     ix("A32NX_LGCIU_1_RIGHT_GEAR_COMPRESSED")],
        }
    }

    /// The FADEC's air data and bleed demands; None without ADR 1 data (the FADEC's DEGRADED mode,
    /// p4069, has no rating limits).
    fn conditions(&self, core: &Core, bleed: Bleed) -> Option<Conditions> {
        Some(Conditions {
            pressure_altitude_ft: adr(core, self.air[0]).normal()? as f64,
            ambient_temp_c: arinc(core, self.air[1])? as f64,
            ambient_pressure_hpa: arinc(core, self.air[2])? as f64,
            // FBW's ADR sends no computed Mach below 0.1 (adirs.rs).
            mach: arinc(core, self.air[3]).unwrap_or(0.0) as f64,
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
        let tlas: Vec<f32> = XP_ENGINE.iter().map(|&x| tla(sim(core, XP_LEVER[x]).unwrap_or(0.0) as f32)).collect();
        let engines = std::array::from_fn(|i| engine(core, XP_ENGINE[i], tlas[i], limits.as_ref(), bleed.packs));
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
            reversers_selected: tlas.iter().any(|&t| t < -1.0),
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
    // The thrust the lever commands, piecewise linear in lever angle between the detents' limits
    // [inferred: FBW's own lever-to-N1 law is in its generated A/THR model].
    let lever_n1 = if tla <= 0.0 {
        l.idle
    } else if tla <= TLA_CLB {
        l.idle + (l.clb - l.idle) * (tla / TLA_CLB) as f64
    } else if tla <= TLA_FLX_MCT {
        l.clb + (l.mct - l.clb) * ((tla - TLA_CLB) / (TLA_FLX_MCT - TLA_CLB)) as f64
    } else {
        l.mct + (l.toga - l.mct) * ((tla - TLA_FLX_MCT) / (TLA_TOGA - TLA_FLX_MCT)) as f64
    };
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
        at_idle: running && n1.is_some_and(|n| (n as f64 - l.idle).abs() < 2.0) && tla <= 1.0,
        lever_above_idle: tla > 1.0,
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
