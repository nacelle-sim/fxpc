//! Engine values the displays need while FBW's FADEC (C++) is not ported: its thrust limits and idle N1
//! (`limits.rs`) and its oil quantity and pressure (`oil.rs`), translated from FBW's PORTABLE FADEC, and THR
//! from N1.

pub mod limits;
pub mod oil;

/// X-Plane engine read by each of FBW's four engines (the A330 test shell has two; FBW's engines 1-2
/// read X-Plane's engine 0, 3-4 its engine 1, as the A:var mapping in overlays/systems.toml does).
pub const XP_ENGINE: [usize; 4] = [0, 0, 1, 1];
/// N1 per X-Plane engine (overlays/systems.toml `display_refs`; DataRefs.txt:1506).
pub const XP_N1: [&str; 2] = ["sim/flightmodel/engine/ENGN_N1_[0]", "sim/flightmodel/engine/ENGN_N1_[1]"];
/// X-Plane's high-pressure spool, the Trent's N3 (FBW: "as the sim does not have N3, we use N2",
/// `EngineControl_A380X.cpp:78`; DataRefs.txt:1488).
pub const XP_N2: [&str; 2] = ["sim/flightmodel/engine/ENGN_N2_[0]", "sim/flightmodel/engine/ENGN_N2_[1]"];
/// Engine running (overlays/systems.toml `display_refs`).
pub const XP_RUNNING: [&str; 2] = ["sim/flightmodel/engine/ENGN_running[0]", "sim/flightmodel/engine/ENGN_running[1]"];
/// Engine in its start sequence (DataRefs.txt:5492).
pub const XP_STARTER: [&str; 2] = ["sim/flightmodel2/engines/starter_is_running[0]",
                                   "sim/flightmodel2/engines/starter_is_running[1]"];
/// Thrust (N, DataRefs.txt:1535), fuel flow (kg/s, 1501), oil temperature (deg C, 1509), igniters
/// sparking (4349).
pub const XP_THRUST: [&str; 2] = ["sim/flightmodel/engine/POINT_thrust[0]", "sim/flightmodel/engine/POINT_thrust[1]"];
pub const XP_FF: [&str; 2] = ["sim/flightmodel/engine/ENGN_FF_[0]", "sim/flightmodel/engine/ENGN_FF_[1]"];
pub const XP_OIL_TEMP: [&str; 2] = ["sim/flightmodel/engine/ENGN_oil_temp_c[0]", "sim/flightmodel/engine/ENGN_oil_temp_c[1]"];
pub const XP_IGNITER: [&str; 2] = ["sim/cockpit2/engine/indicators/igniter_sparking[0]",
                                   "sim/cockpit2/engine/indicators/igniter_sparking[1]"];
/// "-1 = full reverse, 0 = idle, 1 = max" (DataRefs.txt:4275).
pub const XP_LEVER: [&str; 2] = ["sim/cockpit2/engine/actuators/throttle_jet_rev_ratio[0]",
                                 "sim/cockpit2/engine/actuators/throttle_jet_rev_ratio[1]"];
/// FBW's thrust lever angles (deg) at the detents (`fbw-common/src/wasm/fbw_common/src/ThrottleAxisMapping.h:168-173`).
pub const TLA_CLB: f32 = 25.0;
pub const TLA_FLX_MCT: f32 = 35.0;
pub const TLA_TOGA: f32 = 45.0;
pub const TLA_REV: f32 = -20.0;

/// Thrust lever angle from X-Plane's lever ratio, linear from idle to TOGA and from idle to full reverse
/// [inferred: the test shell's throttle has no A380 detents].
pub fn tla(ratio: f32) -> f32 {
    if ratio >= 0.0 { ratio * TLA_TOGA } else { -ratio * TLA_REV }
}

/// THR (%), "the current thrust supplied by the engine, as a percentage of the maximum engine thrust
/// achieved with the engine bleed off" (FCOM DSC-70-90-41, p4119), from N1 between the idle and the
/// maximum N1. FBW's values (EWD, REIMPLEMENT: values only, docs/10 §2), at upstream 0a808f0:
/// - linear in N1 from idle to the maximum, clamped to 0-100 %
///   (`fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:135-147`);
/// - a running engine at idle shows 4.2 % (`ThrustGauge.tsx:97`, offset 0.042 for engine state 1);
/// - the maximum is the TOGA limit, plus 0.6 % N1 while the packs take bleed (`ThrustGauge.tsx:90-95`),
///   the TOGA limit "with the engine bleed off" (FCOM p4119).
pub fn thr_percent(n1: f64, idle_n1: f64, toga_n1: f64, packs: bool, running: bool) -> f64 {
    let max = toga_n1 + if packs { 0.6 } else { 0.0 };
    if max <= idle_n1 {
        return 0.0;
    }
    let offset = if running { 0.042 } else { 0.0 };
    (((n1 - idle_n1) / (max - idle_n1)).max(0.0) * (1.0 - offset) + offset).min(1.0) * 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thr_runs_from_the_idle_offset_to_100_at_bleed_off_toga() {
        assert!((thr_percent(20.0, 20.0, 84.0, false, true) - 4.2).abs() < 1e-9);
        assert!((thr_percent(84.0, 20.0, 84.0, false, true) - 100.0).abs() < 1e-9);
        // With packs on, the derated TOGA limit reads just under 100 %.
        assert!(thr_percent(83.6, 20.0, 83.6, true, true) < 100.0);
        assert_eq!(thr_percent(0.0, 20.0, 84.0, false, false), 0.0);
        assert_eq!(thr_percent(120.0, 20.0, 84.0, false, true), 100.0);
    }
}
