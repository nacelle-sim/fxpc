//! A380 engine/warning display (EWD, upper ECAM), rebuilt from the A380 FCOM. No FlyByWire display code
//! is translated: FBW's EWD is built on msfs-sdk (docs/10 row 13, REIMPLEMENT; its values may be used,
//! compared with the FCOM, docs/10 §2). The engine is the FCOM's Engine Alliance GP7270 (N1, N2;
//! nacelle-sim 2026-10-20), not FBW's Trent.
//!
//! The EWD is "split horizontally": the engine display (ED) on top, the warning display (WD) below
//! (DSC-31-40-10, p2598-2599). Drawn, by FCOM section (one file each):
//! - DSC-70-90-40 engine display (header.rs): attention getting box, A.FLOOR, thrust rating mode and
//!   limit, FLEX temperature, bleed supply, IDLE, AVAIL, and the parameter labels;
//! - DSC-70-90-41 forward thrust (thrust.rs): THR gauge, gray sector, current THR, THR command, trend
//!   and transient arcs, thrust lever position, N1;
//! - DSC-70-90-42 reverse thrust (reverse.rs): REV, reverse scale, gray sector, needle, lever position;
//! - DSC-70-90-43 EGT (egt.rs): gauge, limit, red line, exceedance mark;
//! - DSC-70-90-50 degraded mode (degraded.rs): the N1 gauge in place of THR.
//!
//! - DSC-31-40-10 the warning display (wd.rs): the T.O and LDG memos, other memos on the right.
//! FBW's values used (REIMPLEMENT, docs/10 §2; reviews 016a): the reverse scale and sector, the
//! degraded N1 dial, the IDLE margin, the pulse; each cited where it is used. FBW's gauge angles run
//! clockwise from 12 o'clock; ours are maths angles (ours = 90 deg - FBW's).
//! Geometry is measured on the FCOM's EWD figure (DSC-31-40-10, p2599, 400 dpi): the DU image is the
//! area 1124 x 1497 px at (731, 626), the DU's 3:4, so device px = (figure px - origin) x 0.6836; the
//! engine display ends at figure y 1187. Section figures (p4114-p4126) are scaled to it by a shared
//! feature. Behaviour follows the FCOM text; anything it does not state is marked [inferred].
use crate::cds::colour::{dim, AMBER, CYAN, GREEN, RED, WHITE};
use crate::cds::{pulse_level, Pulse};
use crate::draw::{Canvas, Just, Pt, Rgba, Shapes};

mod degraded;
mod egt;
mod header;
mod reverse;
mod thrust;
mod wd;

pub use wd::{memo_lines, WdLine};

pub const W: f32 = 768.0;
pub const H: f32 = 1024.0;
/// Lower edge of the engine display: the warning display below ((1187 - 626) x 0.6836 from the top).
pub const ED_BOTTOM: f32 = 640.5;

/// THR gauge centres (device px) and radius, engines 1-4 left to right: arc fits on p2599 [measured].
const THR_X: [f32; 4] = [87.2, 257.9, 500.8, 671.5];
const THR_Y: f32 = 893.6;
const THR_R: f32 = 65.5;
/// EGT gauges: 7 px right of the THR gauges, radius 69.5 [measured: p2599].
const EGT_DX: f32 = 7.0;
const EGT_Y: f32 = 679.0;
const EGT_R: f32 = 69.5;
/// The column between engines 2 and 3, where the labels are (p2599: "THR", "N1", "EGT").
const MID_X: f32 = 386.0;

/// Gray of the gauges' usable sector and of the value boxes (p4119: 81 and about 88 of 255) [measured].
const SECTOR: Rgba = [81.0 / 255.0, 81.0 / 255.0, 81.0 / 255.0, 1.0];
const BOX: Rgba = [88.0 / 255.0, 88.0 / 255.0, 88.0 / 255.0, 1.0];
/// Thrust lever position circle (p4119, "blue circle"): the CDS cyan.
const LEVER: Rgba = CYAN;

/// One engine, as the FADEC sends it to the CDS.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Engine {
    /// Current THR (%), N1 (%) and EGT (deg C); None: not available (amber XX) [inferred].
    pub thr: Option<f32>,
    pub n1: Option<f32>,
    pub egt: Option<f32>,
    /// The gray sector on the THR scale, idle to TOGA thrust (THR %): shown when the engine is at or
    /// above idle, in NORMAL mode and not failed (p4120).
    pub sector: Option<(f32, f32)>,
    /// Thrust lever position on the THR scale (THR %), the blue circle (p4121).
    pub lever_thr: Option<f32>,
    /// A/THR thrust command (THR %), while the A/THR is active (p4120).
    pub command_thr: Option<f32>,
    /// The EGT limit (amber line, deg C), None while it is not shown (p4124-4125).
    pub egt_limit: Option<f32>,
    /// Start or crank sequence in progress (white attention getting box until AVAIL, p4115).
    pub starting: bool,
    /// The engine runs at or above idle.
    pub running: bool,
    /// At idle (for the IDLE indication).
    pub at_idle: bool,
    /// The thrust lever is above idle (AVAIL goes, p4118).
    pub lever_above_idle: bool,
    /// The thrust reverser, on the inner engines only (p4121); None on the others.
    pub reverser: Option<Reverser>,
    /// The FADEC is in DEGRADED mode: the N1 gauge replaces THR (p4125, p4068-4069).
    pub degraded: bool,
    /// N1 with the thrust lever in the TOGA detent, the degraded gauge's N1 MAX mark (p4127).
    pub n1_max: Option<f32>,
    /// The N1 the thrust lever position commands (the degraded gauge's blue circle, p4126).
    pub lever_n1: Option<f32>,
}

/// A thrust reverser as the FADEC reports it (p4121-4123).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Reverser {
    /// The thrust reverser lever is in the reverse range.
    pub selected: bool,
    /// Unlocked: in transit or deployed.
    pub unlocked: bool,
    pub deployed: bool,
    /// The engine is at or above reverse idle (with `selected`, the gray sector's condition).
    pub at_reverse_idle: bool,
    /// Current reverse thrust, % of the maximum reverse thrust (the needle).
    pub thr: f32,
    /// Thrust reverser lever position, % of the maximum reverse thrust (the blue circle).
    pub lever: f32,
}

/// Thrust rating modes (DSC-70-90-40, p4117).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rating {
    Toga,
    GaSoft,
    Mct,
    Clb,
    /// Derated climb 1-3.
    Dclb(u8),
    Flex,
    /// Derated takeoff, D04 to D24.
    Derated(u8),
}

impl Rating {
    fn label(self) -> String {
        match self {
            Rating::Toga => "TOGA".into(),
            Rating::GaSoft => "GA SOFT".into(),
            Rating::Mct => "MCT".into(),
            Rating::Clb => "CLB".into(),
            Rating::Dclb(n) => format!("DCLB{n}"),
            Rating::Flex => "FLX".into(),
            Rating::Derated(n) => format!("D{n:02}"),
        }
    }
}

/// Bleed supply indications, each green when in use (p4118).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bleed {
    pub packs: bool,
    pub nai: bool,
    pub wai: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EwdInput {
    /// Display clock (s), for pulsing and timers.
    pub time: f64,
    pub engines: [Engine; 4],
    /// Thrust rating mode and its limit (THR %); None in DEGRADED mode or without a FADEC.
    pub rating: Option<(Rating, f32)>,
    /// FLEX temperature (deg C) when the FLEX mode is selected.
    pub flex_temp: Option<f32>,
    pub alpha_floor: bool,
    pub bleed: Bleed,
    pub on_ground: bool,
    /// Takeoff in progress (EGT red rule and limit inhibition, p4124-4125).
    pub takeoff: bool,
    /// Thrust reversers selected (EGT limit inhibited, p4125).
    pub reversers_selected: bool,
    /// Warning display, left column: the T.O or LDG memo (p2632:35-37).
    pub wd_left: Vec<WdLine>,
    /// Warning display, right column: the other memos (bench inputs until the FWS stream).
    pub wd_right: Vec<WdLine>,
}

/// Per engine display memory: AVAIL, exceedances.
#[derive(Default)]
struct EngineState {
    was_starting: bool,
    /// When the start ended (AVAIL), and whether it was in flight.
    avail_since: Option<(f64, bool)>,
    /// The highest EGT above the red line since the last ground start (the red mark, p4125).
    egt_over: Option<f32>,
    /// EGT at or above 1 002 deg C during takeoff since (the 20 s rule, p4124).
    egt_hot_since: Option<f64>,
    /// The highest N1 above the red line since the last ground start (the red cross, p4121; the
    /// degraded gauge's red mark, p4127).
    n1_over: Option<f32>,
    /// Selected, unlocked and at or above reverse idle since (the gray sector's 1 s, p4122).
    rev_sector_since: Option<f64>,
    /// REV unlocked in flight: pulses for 9 s, then steady (p4123).
    rev_pulse: Pulse,
}

#[derive(Default)]
pub struct Ewd {
    engines: [EngineState; 4],
    idle: Pulse,
}

impl Ewd {
    pub fn draw(&mut self, cv: &mut dyn Canvas, inp: &EwdInput) {
        self.update(inp);
        self.labels(cv, inp);
        for i in 0..4 {
            if inp.engines[i].degraded {
                self.degraded(cv, inp, i);
            } else {
                if self.reverse_shown(inp, i) {
                    self.reverse_gauge(cv, inp, i);
                } else {
                    self.thr_gauge(cv, inp, i);
                }
                self.n1(cv, inp, i);
            }
            self.egt_gauge(cv, inp, i);
        }
        self.header(cv, inp);
        self.warning_display(cv, inp);
    }

    /// Display memory: AVAIL after a start, the EGT exceedance mark (cleared by a ground start).
    fn update(&mut self, inp: &EwdInput) {
        for (s, e) in self.engines.iter_mut().zip(&inp.engines) {
            if e.starting && inp.on_ground {
                s.egt_over = None;
                s.n1_over = None;
            }
            if let Some(n1) = e.n1.filter(|&n| n > thrust::N1_RED) {
                s.n1_over = Some(s.n1_over.map_or(n1, |m| m.max(n1)));
            }
            let sector = e.reverser.is_some_and(|r| r.selected && r.unlocked && r.at_reverse_idle);
            s.rev_sector_since = match (sector && inp.on_ground && e.running, s.rev_sector_since) {
                (true, since) => Some(since.unwrap_or(inp.time)),
                (false, _) => None,
            };
            if s.was_starting && !e.starting && e.running {
                s.avail_since = Some((inp.time, !inp.on_ground));
            }
            if e.starting {
                s.avail_since = None;
            }
            s.was_starting = e.starting;
            if let Some(egt) = e.egt.filter(|&t| t > egt::RED_LINE) {
                s.egt_over = Some(s.egt_over.map_or(egt, |m| m.max(egt)));
            }
            s.egt_hot_since = match (inp.takeoff, e.egt) {
                (true, Some(t)) if t >= egt::RED_LINE => Some(s.egt_hot_since.unwrap_or(inp.time)),
                _ => None,
            };
        }
    }
}

/// A value with its tenths in smaller digits, right-aligned at `x` ("62.6"); `ratio` is the tenth's size
/// over the units' (p2599: about 0.68 in the gauges' values, 0.83 in the thrust limit) [measured].
fn tenths(cv: &mut dyn Canvas, c: Rgba, size: f32, ratio: f32, x: f32, y: f32, v: f32) {
    let t = (v * 10.0).round() as i32;
    let small = size * ratio;
    cv.text(c, small, x, y, &format!("{}", t.rem_euclid(10)), Just::Right);
    let xd = x - small * 0.65;
    cv.text(c, small, xd + small * 0.12, y, ".", Just::Right);
    cv.text(c, size, xd - small * 0.18, y, &format!("{}", t.div_euclid(10)), Just::Right);
}

/// A point at `deg` on a circle.
fn polar((x, y): Pt, r: f32, deg: f32) -> Pt {
    let a = deg.to_radians();
    (x + r * a.cos(), y + r * a.sin())
}

/// Amber XX in place of a value that is not available [inferred: SD rule p2670, the EWD's own figure
/// for it not seen yet].
fn unavailable(cv: &mut dyn Canvas, size: f32, x: f32, y: f32) {
    cv.text(AMBER, size, x, y, "XX", Just::Right);
}
