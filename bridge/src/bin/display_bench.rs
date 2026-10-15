//! fxpc_display_bench: the native cockpit displays outside X-Plane (`./fxpc bench`).
//!
//!   fxpc_display_bench serve  [--config C] [--port N] [--font TTF] [--refs DIR] [--notes DIR]
//!       A local web page (http://127.0.0.1:N/) drawing each display live with the plugin's own code,
//!       through the SVG backend (draw.rs) instead of Panel Graphics. Two sources of data:
//!       - manual: every display input on a control;
//!       - systems: FBW's A380 systems running natively (core.rs) on stand-in datarefs, decoded for the
//!         display by displays.rs exactly as in the plugin. Presets: bridge/bench/bench.toml.
//!       A click on the display saves a note (position, inputs, the frame as SVG) to the notes folder.
//!   fxpc_display_bench render DISPLAY OUT.svg [--config C] [--set K=V]... [--time S]
//!                             [--systems [--state S] (--action NAME | --run S | --sim REF=V | --lvar NAME=V)...]
//!       One frame to SVG. Systems steps run in order; the page's "copy command" prints the same steps.
//!
//! What the bench shows as X-Plane does: geometry, colours, text size (XPLMFontDrawString's size is the
//! em size, as in SVG: a pitch label measures 26 x 18 px in both [measured, sim shot 2026-10-13]),
//! clipping, and the display logic. What only the sim shows: line and font rasterisation, the screen's
//! brightness and glass in the cockpit.
use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use fxpc_systems::core::{start_state_from_name, Config, Core, PARKED};
use fxpc_systems::displays::PfdSource;
use fxpc_systems::draw::{Canvas, Null, Rgba, Svg};
use fxpc_systems::json::{json_num, json_str};
use fxpc_systems::pfd::{Adr, Approach, Baro, Buss, FdOrders, FmsPhase, FmaBox, FmaCell, Line, LsKind, Marker, Pfd, PfdInput, SlatsFlaps, SpeedBugs, Speedbrake, Target,
                        VsSource, AMBER, CYAN, GREEN, H as PFD_H, MAGENTA, W as PFD_W, WHITE};
use serde::Deserialize;
use systems::shared::arinc429::{Arinc429Word, SignStatus};
use systems::simulation::StartState;

const PAGE: &str = include_str!("../../bench/index.html");
const PRESETS: &str = include_str!("../../bench/bench.toml");
/// Longest systems step (the plugin hands over one frame's delta, at most `max_delta_s`).
const STEP_S: f64 = 0.05;
const STATES: [&str; 8] = ["Hangar", "Apron", "Taxi", "Runway", "Climb", "Cruise", "Approach", "Final"];
/// Font family in the served page: X-Plane's own B612 Mono file, loaded by the page as `XPB612`.
const PAGE_FONT: &str = "XPB612, B612 Mono, monospace";

// ---- presets ---------------------------------------------------------------------------------------

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Presets {
    start_state: String,
    sim: Vec<SimSlider>,
    action: Vec<Action>,
    #[serde(default)]
    watch: Vec<String>,
    #[serde(default)]
    arinc: Vec<String>,
    #[serde(default)]
    reference: Vec<RefPreset>,
}

/// Where a reference figure lands on the device (see bench.toml).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RefPreset {
    file: String,
    x: f64,
    y: f64,
    sx: f64,
    sy: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SimSlider {
    label: String,
    refs: Vec<String>,
    min: f64,
    max: f64,
    step: f64,
    #[serde(default)]
    toggle: bool,
    /// Datarefs that take the ISA static pressure (Pa) for the slider value in feet: FBW's ADRs compute
    /// altitude from static pressure.
    #[serde(default)]
    isa_pressure: Vec<String>,
}

/// ISA static pressure in Pa at a pressure altitude in ft (troposphere, then the isothermal layer).
fn isa_pressure_pa(ft: f64) -> f64 {
    let m = ft * 0.3048;
    if m <= 11_000.0 {
        101_325.0 * (1.0 - 2.25577e-5 * m).powf(5.25588)
    } else {
        22_632.06 * (-(m - 11_000.0) / 6_341.62).exp()
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Action {
    name: String,
    #[serde(default)]
    sim: HashMap<String, f64>,
    #[serde(default)]
    lvar: HashMap<String, f64>,
}

// ---- displays --------------------------------------------------------------------------------------

/// One manual input of a display.
struct Control {
    id: &'static str,
    label: &'static str,
    group: &'static str,
    min: f64,
    max: f64,
    step: f64,
    default: f64,
    toggle: bool,
    /// Amplitude of the page's sine sweep (0: no sweep).
    sweep: f64,
}

const fn slider(id: &'static str, label: &'static str, group: &'static str, min: f64, max: f64, step: f64,
                sweep: f64) -> Control {
    Control { id, label, group, min, max, step, default: 0.0, toggle: false, sweep }
}

const fn toggle(id: &'static str, label: &'static str, group: &'static str, on: bool) -> Control {
    Control { id, label, group, min: 0.0, max: 1.0, step: 1.0, default: if on { 1.0 } else { 0.0 }, toggle: true,
              sweep: 0.0 }
}

/// Manual values: control defaults overridden by the request.
struct Values(HashMap<String, f64>);

impl Values {
    fn new(controls: &[Control], given: &[(String, String)]) -> Self {
        let mut m: HashMap<String, f64> = controls.iter().map(|c| (c.id.to_owned(), c.default)).collect();
        for (k, v) in given {
            if m.contains_key(k) {
                if let Ok(x) = v.parse::<f64>() {
                    m.insert(k.clone(), x);
                }
            }
        }
        Self(m)
    }
    fn get(&self, k: &str) -> f32 {
        self.0.get(k).copied().unwrap_or(0.0) as f32
    }
    fn on(&self, k: &str) -> bool {
        self.0.get(k).copied().unwrap_or(0.0) > 0.5
    }
}

trait Screen {
    fn id(&self) -> &'static str;
    fn name(&self) -> &'static str;
    fn size(&self) -> (f32, f32);
    fn controls(&self) -> &'static [Control];
    fn draw_manual(&mut self, cv: &mut dyn Canvas, t: f64, v: &Values);
    fn draw_systems(&mut self, cv: &mut dyn Canvas, t: f64, core: &Core);
    /// A new systems run started (variable indices may differ).
    fn reset_systems(&mut self, core: &Core);
}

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
struct PfdScreen {
    manual: Pfd,
    systems: Pfd,
    src: Option<PfdSource>,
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
        let src = self.src.get_or_insert_with(|| PfdSource::new(core));
        let inp = src.read(core, t);
        self.systems.draw(cv, &inp);
    }
    fn reset_systems(&mut self, core: &Core) {
        self.src = Some(PfdSource::new(core));
        self.systems = Pfd::default();
    }
}

fn screens() -> Vec<Box<dyn Screen>> {
    vec![Box::new(PfdScreen::default())]
}

// ---- systems run -----------------------------------------------------------------------------------

struct Systems {
    core: Core,
    env: HashMap<String, f64>,
    last: Option<Instant>,
    speed: f64,
    paused: bool,
    tick_ms: f64,
    /// Arguments for `render --systems` that reproduce this run.
    replay: Vec<String>,
    replay_t: f64,
}

fn quote(s: &str) -> String {
    if s.chars().all(|c| c.is_ascii_alphanumeric() || "_-./=:[]".contains(c)) {
        s.to_owned()
    } else {
        format!("'{}'", s.replace('\'', "'\\''"))
    }
}

impl Systems {
    fn new(config: &Config, state: StartState) -> Self {
        let state_name = format!("{state:?}");
        Self {
            core: Core::new(config, state),
            env: PARKED.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
            last: None,
            speed: 1.0,
            paused: false,
            tick_ms: 0.0,
            replay: vec!["--systems".into(), "--state".into(), state_name],
            replay_t: 0.0,
        }
    }

    fn record(&mut self, args: &[&str]) {
        let dt = self.core.sim_time - self.replay_t;
        if dt > 0.0005 {
            self.replay.push("--run".into());
            self.replay.push(format!("{dt:.2}"));
        }
        self.replay_t = self.core.sim_time;
        self.replay.extend(args.iter().map(|a| quote(a)));
    }

    fn set_lvar(&mut self, name: &str, v: f64) -> bool {
        match self.core.registry.lvar_index(name) {
            Some(i) => {
                self.core.registry.lvars[i].value = v;
                true
            }
            None => false,
        }
    }

    fn step(&mut self, dt: f64) {
        let t0 = Instant::now();
        let env = &self.env;
        self.core.tick(Duration::from_secs_f64(dt), &mut |name, _| env.get(name).copied());
        self.tick_ms = t0.elapsed().as_secs_f64() * 1000.0;
    }
}

// ---- the bench -------------------------------------------------------------------------------------

struct Bench {
    screens: Vec<Box<dyn Screen>>,
    presets: Presets,
    config: Option<Config>,
    config_error: Option<String>,
    sys: Option<Systems>,
    t0: Instant,
    font: Option<PathBuf>,
    refs: Option<PathBuf>,
    notes: PathBuf,
    /// Last frame per (display, mode), saved with a note.
    last_svg: HashMap<(String, String), String>,
}

impl Bench {
    fn new(config_path: Option<&str>, font: Option<PathBuf>, refs: Option<PathBuf>, notes: PathBuf) -> Self {
        let presets: Presets = toml::from_str(PRESETS).expect("bridge/bench/bench.toml");
        let (config, config_error) = match config_path {
            None => (None, Some("no --config given".to_owned())),
            Some(p) => match std::fs::read_to_string(p).map_err(|e| e.to_string()).and_then(|t| Config::parse(&t)) {
                Ok(c) => (Some(c), None),
                Err(e) => (None, Some(format!("{p}: {e}"))),
            },
        };
        let mut b = Self { screens: screens(), presets, config, config_error, sys: None, t0: Instant::now(), font,
                           refs, notes, last_svg: HashMap::new() };
        let state = b.presets.start_state.clone();
        b.restart(&state);
        b
    }

    fn restart(&mut self, state: &str) -> bool {
        let (Some(config), Some(st)) = (&self.config, start_state_from_name(state)) else { return false };
        let sys = Systems::new(config, st);
        for s in self.screens.iter_mut() {
            s.reset_systems(&sys.core);
        }
        self.sys = Some(sys);
        true
    }

    /// Runs the systems for `seconds` of sim time, stepping each display's state as frames would.
    fn run(&mut self, seconds: f64) {
        let Some(sys) = self.sys.as_mut() else { return };
        let mut left = seconds;
        while left > 1e-9 {
            let dt = left.min(STEP_S);
            sys.step(dt);
            left -= dt;
            for s in self.screens.iter_mut() {
                s.draw_systems(&mut Null, sys.core.sim_time, &sys.core);
            }
        }
    }

    /// Advances the systems by the wall time since the last frame (scaled, paused, at most 2 s).
    fn advance(&mut self) {
        let Some(sys) = self.sys.as_mut() else { return };
        let now = Instant::now();
        let wall = sys.last.map(|l| (now - l).as_secs_f64()).unwrap_or(0.0);
        sys.last = Some(now);
        if !sys.paused {
            let dt = (wall * sys.speed).min(2.0);
            self.run(dt);
        }
    }

    fn action(&mut self, name: &str) -> bool {
        let Some(a) = self.presets.action.iter().find(|a| a.name == name) else { return false };
        let Some(sys) = self.sys.as_mut() else { return false };
        for (k, v) in &a.sim {
            sys.env.insert(k.clone(), *v);
        }
        for (k, v) in &a.lvar {
            sys.set_lvar(k, *v);
        }
        sys.record(&["--action", name]);
        true
    }

    fn set_sim(&mut self, dataref: &str, v: f64) -> bool {
        let Some(sys) = self.sys.as_mut() else { return false };
        sys.env.insert(dataref.to_owned(), v);
        for s in self.presets.sim.iter().filter(|s| s.refs.first().map(String::as_str) == Some(dataref)) {
            for p in &s.isa_pressure {
                sys.env.insert(p.clone(), isa_pressure_pa(v));
            }
        }
        sys.record(&["--sim", &format!("{dataref}={v}")]);
        true
    }

    fn set_lvar(&mut self, name: &str, v: f64) -> bool {
        let Some(sys) = self.sys.as_mut() else { return false };
        let ok = sys.set_lvar(name, v);
        if ok {
            sys.record(&["--lvar", &format!("{name}={v}")]);
        }
        ok
    }

    fn frame(&mut self, display: &str, mode: &str, query: &[(String, String)], font: &str) -> Option<String> {
        let i = self.screens.iter().position(|s| s.id() == display)?;
        if mode == "systems" {
            self.advance();
        }
        let screen = &mut self.screens[i];
        let (w, h) = screen.size();
        let mut svg = Svg::new(w, h, font);
        if mode == "systems" {
            match &self.sys {
                Some(sys) => screen.draw_systems(&mut svg, sys.core.sim_time, &sys.core),
                None => svg.text([1.0, 0.3, 0.3, 1.0], 24.0, w / 2.0, h / 2.0,
                                 "systems unavailable (see the side panel)", fxpc_systems::draw::Just::Center),
            }
        } else {
            let v = Values::new(screen.controls(), query);
            screen.draw_manual(&mut svg, self.t0.elapsed().as_secs_f64(), &v);
        }
        let out = svg.finish();
        self.last_svg.insert((display.to_owned(), mode.to_owned()), out.clone());
        Some(out)
    }

    fn info(&self) -> String {
        let mut o = String::from("{");
        let _ = write!(o, "\"systems\": {}, \"error\": {}, \"start_state\": {}, \"states\": [{}],",
                       self.sys.is_some(),
                       self.config_error.as_deref().map(json_str).unwrap_or("null".into()),
                       json_str(&self.presets.start_state),
                       STATES.iter().map(|s| json_str(s)).collect::<Vec<_>>().join(","));
        o.push_str("\"displays\": [");
        for (n, s) in self.screens.iter().enumerate() {
            let (w, h) = s.size();
            let controls: Vec<String> = s.controls().iter().map(|c| format!(
                "{{\"id\":{},\"label\":{},\"group\":{},\"min\":{},\"max\":{},\"step\":{},\"default\":{},\"toggle\":{},\"sweep\":{}}}",
                json_str(c.id), json_str(c.label), json_str(c.group), json_num(c.min), json_num(c.max),
                json_num(c.step), json_num(c.default), c.toggle, json_num(c.sweep))).collect();
            let _ = write!(o, "{}{{\"id\":{},\"name\":{},\"w\":{w},\"h\":{h},\"controls\":[{}]}}",
                           if n > 0 { "," } else { "" }, json_str(s.id()), json_str(s.name()), controls.join(","));
        }
        o.push_str("], \"sim\": [");
        let env = self.sys.as_ref().map(|s| &s.env);
        for (n, s) in self.presets.sim.iter().enumerate() {
            let value = env.and_then(|e| e.get(&s.refs[0])).copied().unwrap_or(0.0);
            let _ = write!(o, "{}{{\"label\":{},\"refs\":[{}],\"min\":{},\"max\":{},\"step\":{},\"toggle\":{},\"value\":{}}}",
                           if n > 0 { "," } else { "" }, json_str(&s.label),
                           s.refs.iter().map(|r| json_str(r)).collect::<Vec<_>>().join(","),
                           json_num(s.min), json_num(s.max), json_num(s.step), s.toggle, json_num(value));
        }
        let refs: Vec<String> = self.ref_files().iter().map(|r| {
            let (x, y, sx, sy) = self.presets.reference.iter().find(|p| &p.file == r)
                .map(|p| (p.x, p.y, p.sx, p.sy)).unwrap_or((0.0, 0.0, 1.0, 1.0));
            format!("{{\"name\":{},\"x\":{},\"y\":{},\"sx\":{},\"sy\":{}}}", json_str(r), json_num(x), json_num(y),
                    json_num(sx), json_num(sy))
        }).collect();
        let _ = write!(o, "], \"actions\": [{}], \"refs\": [{}]}}",
                       self.presets.action.iter().map(|a| json_str(&a.name)).collect::<Vec<_>>().join(","),
                       refs.join(","));
        o
    }

    fn status(&self) -> String {
        let Some(sys) = &self.sys else { return "{\"running\": false}".into() };
        let reg = &sys.core.registry;
        let get = |n: &str| reg.lvar_index(n).map(|i| reg.lvars[i].value);
        let watch: Vec<String> = self.presets.watch.iter().map(|n| format!(
            "{{\"name\":{},\"value\":{}}}", json_str(n), get(n).map(json_num).unwrap_or("null".into()))).collect();
        let arinc: Vec<String> = self.presets.arinc.iter().map(|n| match get(n) {
            None => format!("{{\"name\":{},\"value\":null,\"ssm\":\"missing\"}}", json_str(n)),
            Some(raw) => {
                let w = Arinc429Word::<f64>::from(raw);
                let ssm = match w.ssm() {
                    SignStatus::NormalOperation => "NO",
                    SignStatus::NoComputedData => "NCD",
                    SignStatus::FunctionalTest => "FT",
                    SignStatus::FailureWarning => "FW",
                };
                format!("{{\"name\":{},\"value\":{},\"ssm\":\"{ssm}\"}}", json_str(n), json_num(w.value()))
            }
        }).collect();
        let sim: Vec<String> = self.presets.sim.iter()
            .map(|s| format!("{}:{}", json_str(&s.refs[0]), json_num(sys.env.get(&s.refs[0]).copied().unwrap_or(0.0))))
            .collect();
        format!("{{\"running\": true, \"state\": {}, \"t\": {}, \"speed\": {}, \"paused\": {}, \"tick_ms\": {:.3}, \
\"watch\": [{}], \"arinc\": [{}], \"sim\": {{{}}}}}",
                json_str(&format!("{:?}", sys.core.start_state)), json_num(sys.core.sim_time), json_num(sys.speed),
                sys.paused, sys.tick_ms, watch.join(","), arinc.join(","), sim.join(","))
    }

    fn ref_files(&self) -> Vec<String> {
        let Some(dir) = &self.refs else { return vec![] };
        let mut v: Vec<String> = std::fs::read_dir(dir).into_iter().flatten().flatten()
            .filter_map(|e| e.file_name().into_string().ok())
            .filter(|n| safe_name(n) && (n.ends_with(".png") || n.ends_with(".jpg")))
            .collect();
        v.sort();
        v
    }

    fn notes_list(&self) -> String {
        let mut ids: Vec<String> = std::fs::read_dir(&self.notes).into_iter().flatten().flatten()
            .filter_map(|e| e.file_name().into_string().ok())
            .filter_map(|n| n.strip_suffix(".json").map(str::to_owned))
            .collect();
        ids.sort();
        let items: Vec<String> = ids.iter().filter_map(|id| {
            let body = std::fs::read_to_string(self.notes.join(format!("{id}.json"))).ok()?;
            Some(format!("{{\"id\":{},\"note\":{}}}", json_str(id), body.trim()))
        }).collect();
        format!("[{}]", items.join(","))
    }

    fn save_note(&self, display: &str, mode: &str, body: &[u8]) -> Result<String, String> {
        let text = std::str::from_utf8(body).map_err(|e| e.to_string())?;
        if !text.trim_start().starts_with('{') {
            return Err("a note is a JSON object".into());
        }
        let ms = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
        let id = format!("{ms}-{display}");
        std::fs::create_dir_all(&self.notes).map_err(|e| e.to_string())?;
        std::fs::write(self.notes.join(format!("{id}.json")), text).map_err(|e| e.to_string())?;
        if let Some(svg) = self.last_svg.get(&(display.to_owned(), mode.to_owned())) {
            std::fs::write(self.notes.join(format!("{id}.svg")), svg).map_err(|e| e.to_string())?;
        }
        Ok(id)
    }

    fn note_done(&self, id: &str) -> bool {
        let done = self.notes.join("done");
        if std::fs::create_dir_all(&done).is_err() {
            return false;
        }
        let mut moved = false;
        for ext in ["json", "svg"] {
            let f = format!("{id}.{ext}");
            moved |= std::fs::rename(self.notes.join(&f), done.join(&f)).is_ok();
        }
        moved
    }
}

/// File names the server hands out or writes: no path separators, no leading dot.
fn safe_name(n: &str) -> bool {
    !n.is_empty() && !n.starts_with('.') && n.chars().all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
}

// ---- HTTP (localhost only, one request per connection) --------------------------------------------

struct Request {
    method: String,
    path: String,
    query: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Request {
    fn q(&self, k: &str) -> Option<&str> {
        self.query.iter().find(|(a, _)| a == k).map(|(_, b)| b.as_str())
    }
}

fn pct_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    let hex = |c: u8| (c as char).to_digit(16).map(|d| d as u8);
    while i < b.len() {
        match b[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < b.len() => match (hex(b[i + 1]), hex(b[i + 2])) {
                (Some(h), Some(l)) => {
                    out.push(h * 16 + l);
                    i += 2;
                }
                _ => out.push(b'%'),
            },
            c => out.push(c),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn read_request(stream: &mut TcpStream) -> Option<Request> {
    stream.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
    let mut buf = Vec::new();
    let mut chunk = [0u8; 8192];
    let head_end = loop {
        let n = stream.read(&mut chunk).ok()?;
        if n == 0 {
            return None;
        }
        buf.extend_from_slice(&chunk[..n]);
        if let Some(p) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break p + 4;
        }
        if buf.len() > 65536 {
            return None;
        }
    };
    let head = String::from_utf8_lossy(&buf[..head_end]).into_owned();
    let mut lines = head.split("\r\n");
    let mut first = lines.next()?.split_whitespace();
    let method = first.next()?.to_owned();
    let target = first.next()?.to_owned();
    let len: usize = lines
        .filter_map(|l| l.split_once(':'))
        .find(|(k, _)| k.trim().eq_ignore_ascii_case("content-length"))
        .and_then(|(_, v)| v.trim().parse().ok())
        .unwrap_or(0);
    if len > 1 << 20 {
        return None;
    }
    let mut body = buf[head_end..].to_vec();
    while body.len() < len {
        let n = stream.read(&mut chunk).ok()?;
        if n == 0 {
            break;
        }
        body.extend_from_slice(&chunk[..n]);
    }
    body.truncate(len);
    let (path, qs) = target.split_once('?').unwrap_or((&target, ""));
    let query = qs.split('&').filter(|p| !p.is_empty()).map(|p| {
        let (k, v) = p.split_once('=').unwrap_or((p, ""));
        (pct_decode(k), pct_decode(v))
    }).collect();
    Some(Request { method, path: pct_decode(path), query, body })
}

struct Response {
    status: u16,
    ctype: &'static str,
    body: Vec<u8>,
}

fn ok(ctype: &'static str, body: impl Into<Vec<u8>>) -> Response {
    Response { status: 200, ctype, body: body.into() }
}

fn err(status: u16, msg: &str) -> Response {
    Response { status, ctype: "text/plain; charset=utf-8", body: msg.as_bytes().to_vec() }
}

const JSON: &str = "application/json";

fn route(b: &mut Bench, r: &Request) -> Response {
    let post = r.method == "POST";
    let num = |k: &str| r.q(k).and_then(|v| v.parse::<f64>().ok());
    match (r.path.as_str(), post) {
        ("/", false) => ok("text/html; charset=utf-8", PAGE),
        ("/font.ttf", false) => match b.font.as_ref().and_then(|p| std::fs::read(p).ok()) {
            Some(bytes) => ok("font/ttf", bytes),
            None => err(404, "no font"),
        },
        ("/api/info", false) => ok(JSON, b.info()),
        ("/api/status", false) => ok(JSON, b.status()),
        ("/api/replay", false) => match &b.sys {
            Some(sys) => {
                let mut args = sys.replay.clone();
                let dt = sys.core.sim_time - sys.replay_t;
                if dt > 0.0005 {
                    args.extend(["--run".to_owned(), format!("{dt:.2}")]);
                }
                ok("text/plain; charset=utf-8", args.join(" "))
            }
            None => err(409, "systems unavailable"),
        },
        ("/api/frame", false) => {
            let (d, m) = (r.q("d").unwrap_or("pfd_capt").to_owned(), r.q("m").unwrap_or("manual").to_owned());
            match b.frame(&d, &m, &r.query, PAGE_FONT) {
                Some(svg) => ok("image/svg+xml", svg),
                None => err(404, "unknown display"),
            }
        }
        ("/api/restart", true) => {
            if b.restart(r.q("state").unwrap_or("Apron")) { ok(JSON, "{}") } else { err(409, "cannot restart") }
        }
        ("/api/action", true) => {
            if b.action(r.q("name").unwrap_or("")) { ok(JSON, "{}") } else { err(404, "unknown action") }
        }
        ("/api/sim", true) => match (r.q("ref"), num("v")) {
            (Some(d), Some(v)) if b.set_sim(d, v) => ok(JSON, "{}"),
            _ => err(400, "need ref and v"),
        },
        ("/api/lvar", true) => match (r.q("name"), num("v")) {
            (Some(n), Some(v)) if b.set_lvar(n, v) => ok(JSON, "{}"),
            _ => err(404, "not a systems L:var (full name, e.g. A32NX_...)"),
        },
        ("/api/run", true) => {
            let s = num("s").unwrap_or(0.0).clamp(0.0, 600.0);
            b.run(s);
            if let Some(sys) = b.sys.as_mut() {
                sys.last = Some(Instant::now());
            }
            ok(JSON, "{}")
        }
        ("/api/clock", true) => match b.sys.as_mut() {
            Some(sys) => {
                if let Some(s) = num("speed") {
                    sys.speed = s.clamp(0.0, 64.0);
                }
                if let Some(p) = r.q("paused") {
                    sys.paused = p == "1" || p == "true";
                }
                ok(JSON, "{}")
            }
            None => err(409, "systems unavailable"),
        },
        ("/api/notes", false) => ok(JSON, b.notes_list()),
        ("/api/note", true) => {
            let (d, m) = (r.q("d").unwrap_or(""), r.q("m").unwrap_or("manual"));
            if !safe_name(d) {
                return err(400, "bad display id");
            }
            match b.save_note(d, m, &r.body) {
                Ok(id) => ok(JSON, format!("{{\"id\":{}}}", json_str(&id))),
                Err(e) => err(400, &e),
            }
        }
        ("/api/note_done", true) => match r.q("id") {
            Some(id) if safe_name(id) && b.note_done(id) => ok(JSON, "{}"),
            _ => err(404, "no such note"),
        },
        (p, false) if p.starts_with("/ref/") => {
            let name = &p[5..];
            let path = b.refs.as_ref().map(|d| d.join(name));
            match path.filter(|_| safe_name(name)).and_then(|p| std::fs::read(p).ok()) {
                Some(bytes) => ok(if name.ends_with(".png") { "image/png" } else { "image/jpeg" }, bytes),
                None => err(404, "no such reference"),
            }
        }
        _ => err(404, "not found"),
    }
}

fn serve(b: &mut Bench, port: u16) {
    let listener = TcpListener::bind(("127.0.0.1", port)).unwrap_or_else(|e| {
        eprintln!("bench: cannot listen on 127.0.0.1:{port}: {e}");
        std::process::exit(1)
    });
    println!("display bench: http://127.0.0.1:{port}/  (Ctrl-C to stop)");
    if let Some(e) = &b.config_error {
        println!("  systems mode off: {e}");
    }
    println!("  notes -> {}", b.notes.display());
    for stream in listener.incoming() {
        let Ok(mut stream) = stream else { continue };
        let Some(req) = read_request(&mut stream) else { continue };
        let resp = route(b, &req);
        let reason = match resp.status { 200 => "OK", 400 => "Bad Request", 404 => "Not Found", _ => "Conflict" };
        let head = format!("HTTP/1.1 {} {reason}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\n\
Connection: close\r\n\r\n", resp.status, resp.ctype, resp.body.len());
        let _ = stream.write_all(head.as_bytes()).and_then(|_| stream.write_all(&resp.body));
    }
}

// ---- render (command line) -------------------------------------------------------------------------

fn render(b: &mut Bench, display: &str, out: &str, args: &[String]) -> Result<(), String> {
    let mut i = 0;
    let mut set: Vec<(String, String)> = vec![];
    let mut time = 20.0f64;
    let mut systems = false;
    let kv = |s: &str| -> Result<(String, f64), String> {
        let (k, v) = s.rsplit_once('=').ok_or(format!("expected NAME=VALUE, got {s}"))?;
        Ok((k.to_owned(), v.parse().map_err(|_| format!("not a number: {v}"))?))
    };
    while i < args.len() {
        let a = args[i].as_str();
        let val = || args.get(i + 1).cloned().ok_or(format!("{a} needs a value"));
        match a {
            "--set" => {
                let (k, v) = kv(&val()?)?;
                set.push((k, v.to_string()));
                i += 1;
            }
            "--time" => {
                time = val()?.parse().map_err(|_| "--time needs seconds")?;
                i += 1;
            }
            "--systems" => {
                systems = true;
                if b.sys.is_none() {
                    return Err(format!("systems unavailable: {}", b.config_error.clone().unwrap_or_default()));
                }
            }
            "--state" => {
                if !b.restart(&val()?) {
                    return Err(format!("unknown start state {}", val()?));
                }
                i += 1;
            }
            "--action" => {
                if !b.action(&val()?) {
                    return Err(format!("unknown action {} (bridge/bench/bench.toml)", val()?));
                }
                i += 1;
            }
            "--run" => {
                b.run(val()?.parse().map_err(|_| "--run needs seconds")?);
                i += 1;
            }
            "--sim" => {
                let (k, v) = kv(&val()?)?;
                b.set_sim(&k, v);
                i += 1;
            }
            "--lvar" => {
                let (k, v) = kv(&val()?)?;
                if !b.set_lvar(&k, v) {
                    return Err(format!("{k} is not a systems L:var"));
                }
                i += 1;
            }
            _ => return Err(format!("unknown argument {a}")),
        }
        i += 1;
    }
    let screen = b.screens.iter_mut().find(|s| s.id() == display)
        .ok_or(format!("unknown display {display}; known: pfd_capt"))?;
    let (w, h) = screen.size();
    let mut svg = Svg::new(w, h, "B612 Mono");
    if systems {
        let sys = b.sys.as_ref().ok_or("systems unavailable")?;
        screen.draw_systems(&mut svg, sys.core.sim_time, &sys.core);
    } else {
        // Flags flash for 9 s from when they appear: draw at t=0 first, so --time 20 shows them steady.
        let v = Values::new(screen.controls(), &set);
        screen.draw_manual(&mut Null, 0.0, &v);
        screen.draw_manual(&mut svg, time, &v);
    }
    std::fs::write(out, svg.finish()).map_err(|e| format!("{out}: {e}"))
}

// ---- main ------------------------------------------------------------------------------------------

fn usage() -> ! {
    eprintln!("usage: fxpc_display_bench serve [--config C] [--port N] [--font TTF] [--refs DIR] [--notes DIR]\n\
       fxpc_display_bench render DISPLAY OUT.svg [--config C] [--set K=V]... [--time S]\n\
                          [--systems [--state S] (--action NAME | --run S | --sim REF=V | --lvar NAME=V)...]");
    std::process::exit(2)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first().cloned() else { usage() };
    // Options shared by both commands; the rest is passed on.
    let (mut config, mut port, mut font, mut refs, mut notes) = (None, 8380u16, None, None, PathBuf::from("out/bench/notes"));
    let mut rest = vec![];
    let mut i = 1;
    while i < args.len() {
        let next = args.get(i + 1).cloned();
        match args[i].as_str() {
            "--config" => { config = next; i += 1 }
            "--port" => { port = next.and_then(|p| p.parse().ok()).unwrap_or_else(|| usage()); i += 1 }
            "--font" => { font = next.map(PathBuf::from); i += 1 }
            "--refs" => { refs = next.map(PathBuf::from); i += 1 }
            "--notes" => { notes = next.map(PathBuf::from).unwrap_or_else(|| usage()); i += 1 }
            _ => rest.push(args[i].clone()),
        }
        i += 1;
    }
    let mut bench = Bench::new(config.as_deref(), font.filter(|p: &PathBuf| Path::new(p).exists()), refs, notes);
    match cmd.as_str() {
        "serve" if rest.is_empty() => serve(&mut bench, port),
        "render" if rest.len() >= 2 => {
            if let Err(e) = render(&mut bench, &rest[0], &rest[1], &rest[2..]) {
                eprintln!("render: {e}");
                std::process::exit(1);
            }
        }
        _ => usage(),
    }
}
