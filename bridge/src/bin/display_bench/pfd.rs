//! The captain PFD on the bench: its manual inputs, and the plugin's own display unit for systems mode.
use fxpc_systems::cds::Unit;
use fxpc_systems::core::Core;
use fxpc_systems::displays::PfdCapt;
use fxpc_systems::draw::{Canvas, Rgba};
use fxpc_systems::pfd::{Adr, Approach, Baro, Buss, FdOrders, FmsPhase, FmaBox, FmaCell, Line, LsKind, Marker, Pfd, PfdInput, SlatsFlaps, SpeedBugs, Speedbrake, Target,
                        VsSource, AMBER, CYAN, GREEN, H as PFD_H, MAGENTA, W as PFD_W, WHITE};

use super::{slider, toggle, Control, Screen, Values};

const PFD_CONTROLS: &[Control] = &[
    toggle("att", "IR 1 attitude valid", "Attitude (IR 1)", true),
    slider("pitch", "Pitch (deg, nose up +)", "Attitude (IR 1)", -90.0, 90.0, 0.1, 15.0),
    slider("roll", "Roll (deg, right wing down +)", "Attitude (IR 1)", -180.0, 180.0, 0.1, 40.0),
    toggle("lat", "Lateral acceleration valid", "Sideslip index", true),
    slider("lat_g", "Lateral acceleration (g)", "Sideslip index", -0.5, 0.5, 0.005, 0.25),
    toggle("other", "IR 2 attitude valid", "Other side (CHECK ATT, CHECK HDG)", true),
    slider("other_dpitch", "IR 2 pitch minus IR 1 (deg)", "Other side (CHECK ATT, CHECK HDG)", -10.0, 10.0, 0.1, 0.0),
    slider("other_droll", "IR 2 roll minus IR 1 (deg)", "Other side (CHECK ATT, CHECK HDG)", -10.0, 10.0, 0.1, 0.0),
    slider("other_dhdg", "IR 2 heading minus IR 1 (deg)", "Other side (CHECK ATT, CHECK HDG)", -10.0, 10.0, 0.1, 0.0),
    toggle("adr", "ADR 1 valid (off: failure warning)", "Airspeed (ADR 1)", true),
    Control { default: 160.0, ..slider("cas", "Computed airspeed (kt; under 30: no computed data)", "Airspeed (ADR 1)",
                                       0.0, 400.0, 0.1, 20.0) },
    slider("trend", "Speed trend (kt in 10 s)", "Airspeed (ADR 1)", -40.0, 40.0, 0.1, 10.0),
    Control { default: 0.24, ..slider("mach", "Mach (under 0.1: no computed data)", "Airspeed (ADR 1)", 0.0, 1.0, 0.001,
                                      0.1) },
    toggle("hdg_ok", "IR 1 heading valid", "Heading (IR 1)", true),
    Control { default: 87.0, ..slider("hdg", "Heading (deg)", "Heading (IR 1)", 0.0, 360.0, 0.1, 30.0) },
    toggle("trk_ok", "Track valid (FBW's IR: ground speed 50 kt or more)", "Heading (IR 1)", true),
    slider("drift", "Track minus heading (deg)", "Heading (IR 1)", -40.0, 40.0, 0.1, 10.0),
    toggle("vs_ir", "IR 1 vertical speed valid", "Vertical speed", true),
    toggle("vs_adr", "ADR 1 vertical speed valid (backup)", "Vertical speed", true),
    Control { default: -900.0, ..slider("vs", "Vertical speed (ft/min)", "Vertical speed", -8000.0, 8000.0, 10.0, 2500.0) },
    toggle("ra_ok", "Radio altitude valid (in range)", "Radio altitude", false),
    toggle("ra_fail", "All three radio altimeters failed", "Radio altitude", false),
    Control { default: 1500.0, ..slider("ra", "Radio altitude (ft)", "Radio altitude", -10.0, 3000.0, 1.0, 40.0) },
    toggle("min_set", "Minimum entered (FMS)", "Radio altitude", false),
    Control { default: 200.0, ..slider("minimum", "Minimum DH/MDH (ft)", "Radio altitude", 0.0, 1000.0, 1.0, 0.0) },
    toggle("sf_ok", "SFCC valid", "Slats/flaps, gear, speedbrakes", true),
    Control { default: 5.0, ..slider("conf", "Selected configuration (0, 1, 1+F, 2, 2S, 3, FULL)", "Slats/flaps, gear, speedbrakes",
                                     0.0, 6.0, 1.0, 0.0) },
    Control { default: 327.39, ..slider("slat", "Slat FPPU angle (deg; 286.48 / 327.39)", "Slats/flaps, gear, speedbrakes",
                                        0.0, 330.0, 0.1, 0.0) },
    Control { default: 297.59, ..slider("flap", "Flap FPPU angle (deg; 215.68 / 259.28 / 297.59 / 338.99)",
                                        "Slats/flaps, gear, speedbrakes", 0.0, 340.0, 0.1, 0.0) },
    toggle("alock", "Alpha/speed lock", "Slats/flaps, gear, speedbrakes", false),
    toggle("gear", "All gear downlocked", "Slats/flaps, gear, speedbrakes", true),
    slider("sb", "Speedbrake command (0-1)", "Slats/flaps, gear, speedbrakes", 0.0, 1.0, 0.01, 0.5),
    toggle("sb_armed", "Ground spoilers armed", "Slats/flaps, gear, speedbrakes", false),
    toggle("ground", "On ground", "Ground, trims, MEMO", true),
    slider("gs", "Ground speed (kt)", "Ground, trims, MEMO", 0.0, 200.0, 1.0, 0.0),
    slider("rud", "Rudder trim (deg, right +)", "Ground, trims, MEMO", -20.0, 20.0, 0.1, 5.0),
    Control { default: 3.6, ..slider("trim", "Pitch trim (deg, nose up +)", "Ground, trims, MEMO", -2.0, 10.0, 0.1, 2.0) },
    Control { default: 36.5, ..slider("gwcg", "Gross weight CG (% MAC)", "Ground, trims, MEMO", 25.0, 45.0, 0.1, 0.0) },
    toggle("memo", "Sample MEMO / limitation lines", "Ground, trims, MEMO", false),
    toggle("eng", "An engine running (sidestick order on ground)", "Ground, trims, MEMO", false),
    slider("ss_pitch", "Sidestick order pitch (aft +)", "Ground, trims, MEMO", -1.0, 1.0, 0.01, 1.0),
    slider("ss_roll", "Sidestick order roll (right +)", "Ground, trims, MEMO", -1.0, 1.0, 0.01, 1.0),
    toggle("rwy_ahead", "RWY AHEAD (OANS runway advisory)", "Ground, trims, MEMO", false),
    slider("fma", "FMA scene (0 none, 1 T/O, 2 CLB, 3 CRZ, 4 V/S, 5 ILS, 6 LAND, 7 A.FLOOR, 8 warnings)", "FMA, FD, FPV",
           0.0, 8.0, 1.0, 0.0),
    toggle("fd", "FDs engaged", "FMA, FD, FPV", false),
    slider("fd_pitch", "FD pitch order (deg)", "FMA, FD, FPV", -10.0, 10.0, 0.1, 3.0),
    slider("fd_roll", "FD roll order (deg)", "FMA, FD, FPV", -10.0, 10.0, 0.1, 5.0),
    toggle("fd_yaw", "Yaw bar (RWY, FLARE, ROLL OUT)", "FMA, FD, FPV", false),
    toggle("fpv", "FPV / VV selected", "FMA, FD, FPV", false),
    Control { default: -3.0, ..slider("fpa", "Flight path angle (deg)", "FMA, FD, FPV", -10.0, 10.0, 0.1, 2.0) },
    slider("drift", "Drift (deg)", "FMA, FD, FPV", -10.0, 10.0, 0.1, 3.0),
    toggle("spd_t", "Speed target", "Targets", false),
    Control { default: 132.0, ..slider("spd_tv", "Speed target (kt)", "Targets", 100.0, 350.0, 1.0, 20.0) },
    toggle("spd_m", "Speed target managed (magenta)", "Targets", true),
    toggle("alt_t", "Altitude target", "Targets", false),
    Control { default: 3000.0, ..slider("alt_tv", "Altitude target (ft)", "Targets", 0.0, 40000.0, 100.0, 0.0) },
    toggle("alt_m", "Altitude constraint (magenta)", "Targets", false),
    toggle("ls_pb", "LS pb pressed", "Approach (LS)", false),
    slider("ls_kind", "Approach (0 ILS, 1 FLS, 2 LOC + F-G/S, 3 LOC B/C + F-G/S)", "Approach (LS)", 0.0, 3.0, 1.0, 0.0),
    toggle("ls_lat", "Lateral signal valid", "Approach (LS)", true),
    Control { default: 0.4, ..slider("ls_latv", "Lateral: beam right of the aircraft (dots)", "Approach (LS)", -3.0, 3.0, 0.01, 2.5) },
    toggle("ls_vert", "Vertical signal valid", "Approach (LS)", true),
    Control { default: -0.6, ..slider("ls_vertv", "Vertical: beam above the aircraft (dots)", "Approach (LS)", -3.0, 3.0, 0.01, 2.5) },
    toggle("ls_latf", "Lateral receiver failed", "Approach (LS)", false),
    toggle("ls_vertf", "Vertical receiver failed", "Approach (LS)", false),
    toggle("ls_info", "Ident and frequency / beam slope", "Approach (LS)", true),
    Control { default: 8.0, ..slider("ls_dist", "Distance (nm; 0: not available)", "Approach (LS)", 0.0, 30.0, 0.1, 0.0) },
    toggle("ls_dme", "The ILS has a DME", "Approach (LS)", true),
    Control { default: 92.0, ..slider("ls_crs", "LS course (deg)", "Approach (LS)", 0.0, 360.0, 1.0, 30.0) },
    toggle("ls_prec", "Precision approach (course pointer)", "Approach (LS)", true),
    slider("ls_marker", "Marker (0 none, 1 OM, 2 MM, 3 IM)", "Approach (LS)", 0.0, 3.0, 1.0, 0.0),
    toggle("ls_armed", "Approach mode armed", "Approach (LS)", false),
    toggle("ls_bad", "MMR inconsistent (LS flag)", "Approach (LS)", false),
    toggle("ap", "AP engaged (no altitude alert)", "Targets", false),
    toggle("gs_cap", "Glideslope captured (no altitude alert)", "Targets", false),
    slider("bugs", "Speed scale scene (0 none, 1 takeoff, 2 climb CONF 2, 3 clean, 4 descent, 5 approach, 6 alt law)",
           "Speeds on the scale", 0.0, 6.0, 1.0, 0.0),
    toggle("hdg_t", "Selected heading", "Targets", false),
    Control { default: 95.0, ..slider("hdg_tv", "Selected heading (deg)", "Targets", 0.0, 360.0, 1.0, 20.0) },
    toggle("alt_ok", "ADR 1 altitude valid", "Altitude (ADR 1)", true),
    Control { default: 1320.0, ..slider("alt", "Altitude (ft)", "Altitude (ADR 1)", -1000.0, 45000.0, 1.0, 300.0) },
    toggle("std", "STD (else QNH)", "Altitude (ADR 1)", false),
    Control { default: 1013.0, ..slider("qnh", "QNH (hPa)", "Altitude (ADR 1)", 940.0, 1060.0, 1.0, 0.0) },
    slider("other_dalt", "Other PFD altitude minus this one (ft)", "Altitude (ADR 1)", -1000.0, 1000.0, 1.0, 0.0),
    slider("phase", "FMS phase (0 other, 1 climb, 2 descent, 3 approach)", "Altitude: FMS, AFS CP", 0.0, 3.0, 1.0, 0.0),
    Control { default: 5000.0, ..slider("ta", "Transition altitude (ft; 0: none, 2 500 ft RA)", "Altitude: FMS, AFS CP", 0.0, 18000.0, 100.0, 0.0) },
    Control { default: 6000.0, ..slider("tl", "Transition level (ft; 0: none, 2 500 ft RA)", "Altitude: FMS, AFS CP", 0.0, 18000.0, 100.0, 0.0) },
    toggle("vdev_on", "V/DEV (from T/D, descent, approach)", "Altitude: FMS, AFS CP", false),
    Control { default: 200.0, ..slider("vdev", "V/DEV: profile above the aircraft (ft)", "Altitude: FMS, AFS CP", -800.0, 800.0, 10.0, 600.0) },
    toggle("mda_on", "MDA entered", "Altitude: FMS, AFS CP", false),
    Control { default: 1100.0, ..slider("mda", "MDA (ft)", "Altitude: FMS, AFS CP", 0.0, 5000.0, 10.0, 0.0) },
    toggle("npa", "Non-precision approach", "Altitude: FMS, AFS CP", false),
    toggle("lelev_on", "Landing elevation (destination)", "Altitude: FMS, AFS CP", false),
    Control { default: 1000.0, ..slider("lelev", "Landing elevation (ft)", "Altitude: FMS, AFS CP", -1000.0, 14000.0, 10.0, 0.0) },
    toggle("meter", "METER pb", "Altitude: FMS, AFS CP", false),
    toggle("alt_sel", "ALT SEL (selected altitude not displayable)", "Altitude: FMS, AFS CP", false),
    toggle("adrs_off", "All ADRs off (backup scales in flight)", "Backup scales", false),
    Control { default: 6.0, ..slider("aoa", "AoA (deg)", "Backup scales", -2.0, 16.0, 0.1, 3.0) },
    Control { default: 6.2, ..slider("aoa_t", "AoA target (deg)", "Backup scales", -2.0, 16.0, 0.1, 0.0) },
    Control { default: 5.2, ..slider("g_fast", "Green band, fast end (deg)", "Backup scales", -2.0, 16.0, 0.1, 0.0) },
    Control { default: 7.2, ..slider("g_slow", "Green band, slow end (deg)", "Backup scales", -2.0, 16.0, 0.1, 0.0) },
    Control { default: 3.8, ..slider("a_fast", "Amber, fast end (deg)", "Backup scales", -2.0, 16.0, 0.1, 0.0) },
    Control { default: 8.6, ..slider("a_slow", "Amber, slow end (deg)", "Backup scales", -2.0, 16.0, 0.1, 0.0) },
    Control { default: 2210.0, ..slider("gps_alt", "GPS altitude (ft)", "Backup scales", -1000.0, 45000.0, 10.0, 300.0) },
];

/// Sample FMAs from the FCOM's mode tables (DSC-22-FG-80-80, p623-634), in their colours.
fn fma_scene(n: u8) -> Vec<FmaCell> {
    use FmaBox::{FlashingAmber as Fa, None as No, White as Wb};
    let (g, c, w, m, a) = (GREEN, CYAN, WHITE, MAGENTA, AMBER);
    let cell = |col, line, parts: &[(&str, Rgba)], b| FmaCell::new(col, line, parts, b);
    let status = |ap: &str, athr: Rgba| vec![cell(5, 1, &[(ap, w)], No), cell(5, 2, &[("1FD2", w)], No), cell(5, 3, &[("A/THR", athr)], No)];
    let mut v = match n {
        1 => vec![cell(1, 1, &[("MAN", w)], Wb), cell(1, 2, &[("TOGA", w)], Wb), cell(2, 1, &[("SRS", g)], No),
                  cell(2, 2, &[("CLB", c)], No), cell(3, 1, &[("RWY", g)], No), cell(3, 2, &[("NAV", c)], No)],
        2 => vec![cell(1, 1, &[("THR CLB", g)], No), cell(2, 1, &[("CLB", g)], No), cell(2, 2, &[("ALT", m)], No),
                  cell(3, 1, &[("NAV", g)], No)],
        3 => vec![cell(1, 1, &[("MACH", g)], No), cell(2, 1, &[("ALT CRZ", g)], No), cell(3, 1, &[("NAV", g)], No)],
        4 => vec![cell(1, 1, &[("SPEED", g)], No), cell(2, 1, &[("V/S", g), ("-1500", c)], No), cell(3, 1, &[("HDG", g)], No),
                  cell(23, 3, &[("SET HOLD SPD", w)], No)],
        5 => vec![cell(1, 1, &[("SPEED", g)], No), cell(2, 1, &[("G/S", g)], No), cell(3, 1, &[("LOC", g)], No),
                  cell(4, 1, &[("CAT3", w)], No), cell(4, 2, &[("DUAL", w)], No), cell(4, 3, &[("RADIO", w), ("50", c)], No)],
        6 => vec![cell(1, 1, &[("SPEED", g)], No), cell(23, 1, &[("LAND", g)], No), cell(4, 1, &[("CAT3", w)], No),
                  cell(4, 2, &[("DUAL", w)], No), cell(4, 3, &[("RADIO", w), ("50", c)], No)],
        7 => vec![cell(1, 1, &[("A.FLOOR", g)], Fa), cell(2, 1, &[("OP CLB", g)], No), cell(3, 1, &[("HDG", g)], No)],
        8 => vec![cell(1, 3, &[("LVR ASYM", a)], No), cell(1, 1, &[("SPEED", g)], No), cell(2, 1, &[("ALT", g)], No),
                  cell(3, 1, &[("LOC", g)], No), cell(23, 3, &[("DISCONNECT AP FOR LDG", a)], No)],
        _ => return vec![],
    };
    v.extend(match n {
        1 => vec![cell(5, 2, &[("1FD2", w)], No), cell(5, 3, &[("A/THR", c)], No)],
        2 | 4 | 7 => status("AP1", w),
        _ => status("AP1+2", w),
    });
    v
}

/// Sample speed-scale states around the current CAS (values illustrative, not performance data).
fn speed_scene(n: u8, cas: f32) -> SpeedBugs {
    let c = cas;
    match n {
        1 => SpeedBugs { v1: Some(c + 15.0), vr: Some(c + 20.0), v2: Some(c + 27.0), ..Default::default() },
        2 => SpeedBugs { f: Some(c + 8.0), short_term: Some(c + 4.0), vls: Some(c - 22.0), vmax: Some(c + 35.0),
                         high_prot: Some((c + 40.0, true)), vfe_next: Some(c + 25.0), ..Default::default() },
        3 => SpeedBugs { green_dot: Some(c - 5.0), vls: Some(c - 30.0), v_alpha_prot: Some(c - 36.0), v_alpha_max: Some(c - 41.0),
                         vmax: Some(c + 30.0), high_prot: Some((c + 35.0, true)), ..Default::default() },
        4 => SpeedBugs { margins: Some((c - 12.0, c + 18.0)), vmax: Some(c + 38.0), high_prot: Some((c + 42.0, true)),
                         vls: Some(c - 35.0), ..Default::default() },
        5 => SpeedBugs { s: Some(c + 10.0), vfe_next: Some(c + 30.0), vls: Some(c - 12.0), v_alpha_prot: Some(c - 20.0),
                         v_alpha_max: Some(c - 28.0), vmax: Some(c + 40.0), ..Default::default() },
        6 => SpeedBugs { vmax: Some(c + 20.0), high_prot: Some((c + 26.0, false)), vls: Some(c - 18.0), decel: true,
                         spd_lim: true, ..Default::default() },
        _ => SpeedBugs::default(),
    }
}

fn sample_lines(lines: &[(&str, Rgba)]) -> Vec<Line> {
    lines.iter().map(|&(t, c)| Line { text: t.to_owned(), colour: c }).collect()
}

/// As FBW's ADR sends it: failure warning when off, no computed data under its minimum (adirs.rs).
fn adr_word(valid: bool, v: f32, min: f32) -> Adr {
    match (valid, v >= min) {
        (false, _) => Adr::Fail,
        (true, true) => Adr::Normal(v),
        (true, false) => Adr::NoData,
    }
}

#[derive(Default)]
pub struct PfdScreen {
    manual: Pfd,
    /// The plugin's own display unit, fed by the systems run.
    unit: Option<PfdCapt>,
}

impl Screen for PfdScreen {
    fn id(&self) -> &'static str {
        "pfd_capt"
    }
    fn name(&self) -> &'static str {
        "Captain PFD (fxpc_pfd_capt)"
    }
    fn size(&self) -> (f32, f32) {
        (PFD_W, PFD_H)
    }
    fn controls(&self) -> &'static [Control] {
        PFD_CONTROLS
    }
    fn draw_manual(&mut self, cv: &mut dyn Canvas, t: f64, v: &Values) {
        let (p, r) = (v.get("pitch"), v.get("roll"));
        let inp = PfdInput {
            time: t,
            attitude: v.on("att").then_some((p, r)),
            other_attitude: v.on("other").then_some((p + v.get("other_dpitch"), r + v.get("other_droll"))),
            lat_acc_g: v.on("lat").then_some(v.get("lat_g")),
            cas: adr_word(v.on("adr"), v.get("cas"), 30.0),
            mach: adr_word(v.on("adr"), v.get("mach"), 0.1),
            speed_trend_kt: (v.on("adr") && v.get("cas") >= 30.0).then_some(v.get("trend")),
            heading: v.on("hdg_ok").then_some(v.get("hdg")),
            track: (v.on("hdg_ok") && v.on("trk_ok")).then_some(v.get("hdg") + v.get("drift")),
            other_heading: v.on("other").then_some(v.get("hdg") + v.get("other_dhdg")),
            vs: if v.on("vs_ir") {
                Some((v.get("vs"), VsSource::Ir))
            } else {
                v.on("vs_adr").then_some((v.get("vs"), VsSource::Adr))
            },
            radio_alt_ft: (v.on("ra_ok") && !v.on("ra_fail")).then_some(v.get("ra")),
            ra_failed: v.on("ra_fail"),
            minimum_ft: v.on("min_set").then_some(v.get("minimum")),
            transition_alt_ft: (v.get("ta") > 0.0).then_some(v.get("ta")),
            altitude: if v.on("alt_ok") { Adr::Normal(v.get("alt")) } else { Adr::Fail },
            baro: Some(if v.on("std") { Baro::Std } else { Baro::Qnh(v.get("qnh")) }),
            other_altitude: Some(v.get("alt") + v.get("other_dalt")),
            slats_flaps: v.on("sf_ok").then_some(SlatsFlaps {
                slat_deg: v.get("slat"),
                flap_deg: v.get("flap"),
                conf: v.get("conf").round() as u8,
                alpha_lock: v.on("alock"),
            }),
            gear_downlocked: v.on("gear"),
            on_ground: v.on("ground"),
            ground_speed_kt: Some(v.get("gs")),
            speedbrake: Some(Speedbrake { commanded: v.get("sb"), armed: v.on("sb_armed") }),
            rudder_trim_deg: Some(v.get("rud")),
            rudder_trim_max_deg: Some(20.0),
            pitch_trim_deg: Some(v.get("trim")),
            gw_cg: Some(v.get("gwcg")),
            memo: if v.on("memo") { sample_lines(&[("ENG A-ICE", GREEN), ("SEAT BELTS", GREEN)]) } else { vec![] },
            limitations: if v.on("memo") { sample_lines(&[("MAX SPEED : 200 KT", CYAN)]) } else { vec![] },
            fma: fma_scene(v.get("fma").round() as u8),
            fma_message: (v.get("fma").round() as u8 == 8)
                .then(|| Line { text: "DISPLAY SYSTEM VERSIONS DISAGREE".into(), colour: AMBER }),
            fd: v.on("fd").then_some(FdOrders {
                pitch: Some(v.get("fd_pitch")),
                roll: Some(v.get("fd_roll")),
                yaw: Some(v.get("fd_roll") * 0.5),
                pitch_shown: !v.on("fd_yaw"),
                roll_shown: !v.on("fd_yaw"),
                yaw_shown: v.on("fd_yaw"),
            }),
            fpv_selected: v.on("fpv"),
            fpv: Some((v.get("fpa"), v.get("drift"))),
            speed_target: v.on("spd_t").then_some((v.get("spd_tv"), if v.on("spd_m") { Target::Managed } else { Target::Selected })),
            alt_target: v.on("alt_t").then_some((v.get("alt_tv"), if v.on("alt_m") { Target::Managed } else { Target::Selected })),
            hdg_target: v.on("hdg_t").then_some(v.get("hdg_tv")),
            ap_engaged: v.on("ap"),
            gs_captured: v.on("gs_cap"),
            engine_running: v.on("eng"),
            sidestick: Some((v.get("ss_pitch"), v.get("ss_roll"))),
            rwy_ahead: v.on("rwy_ahead"),
            fms_phase: [FmsPhase::Other, FmsPhase::Climb, FmsPhase::Descent, FmsPhase::Approach][(v.get("phase").round() as usize).min(3)],
            transition_level_ft: (v.get("tl") > 0.0).then_some(v.get("tl")),
            vdev_ft: v.on("vdev_on").then_some(v.get("vdev")),
            mda_ft: v.on("mda_on").then_some(v.get("mda")),
            npa: v.on("npa"),
            landing_elev_ft: v.on("lelev_on").then_some(v.get("lelev")),
            meter: v.on("meter"),
            alt_sel_lost: v.on("alt_sel"),
            all_adrs_off: v.on("adrs_off"),
            buss: Some(Buss { aoa: v.get("aoa"), target: v.get("aoa_t"), green: (v.get("g_fast"), v.get("g_slow")),
                              amber: (v.get("a_fast"), v.get("a_slow")) }),
            gps_alt_ft: Some(v.get("gps_alt")),
            approach: {
                let kind = [LsKind::Ils, LsKind::Fls, LsKind::LocFls, LsKind::LocBc][(v.get("ls_kind").round() as usize).min(3)];
                let info = v.on("ls_info");
                Approach {
                    ls_pb: v.on("ls_pb"),
                    kind,
                    lateral: v.on("ls_lat").then_some(v.get("ls_latv")),
                    vertical: v.on("ls_vert").then_some(v.get("ls_vertv")),
                    lateral_failed: v.on("ls_latf"),
                    vertical_failed: v.on("ls_vertf"),
                    // The FCOM figures' examples (p2336, p2340).
                    ident: info.then(|| if kind == LsKind::Fls { "RWY33L" } else { "TOUL" }.to_owned()),
                    freq_mhz: info.then_some(108.70),
                    slope_deg: info.then_some(3.1),
                    dist_nm: (v.get("ls_dist") > 0.0).then_some(v.get("ls_dist")),
                    has_dme: v.on("ls_dme"),
                    course: Some(v.get("ls_crs")),
                    precision: v.on("ls_prec"),
                    marker: match v.get("ls_marker").round() as u8 {
                        1 => Some(Marker::Outer),
                        2 => Some(Marker::Middle),
                        3 => Some(Marker::Inner),
                        _ => None,
                    },
                    armed: v.on("ls_armed"),
                    inconsistent: v.on("ls_bad"),
                }
            },
            speeds: speed_scene(v.get("bugs").round() as u8, v.get("cas")),
        };
        self.manual.draw(cv, &inp);
    }
    fn draw_systems(&mut self, cv: &mut dyn Canvas, t: f64, core: &Core) {
        self.unit.get_or_insert_with(|| PfdCapt::new(core)).draw(cv, core, t);
    }
    fn reset_systems(&mut self, core: &Core) {
        self.unit = Some(PfdCapt::new(core));
    }
}
