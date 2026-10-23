//! The permanent data zone (QTR DSC-31-40-10, p2655-2659; BRIEF p206): three columns between two gray
//! lines under the main zone.
//! - Left: TAT, SAT and the ISA deviation in °C, signs always shown (p2656-2657). The ADIRS gives TAT and
//!   SAT; the CDS computes the ISA deviation from the SAT (p2656). The FCOM states no condition for the ISA
//!   line; FBW shows it while STD is selected on either EFIS (`SDv2/StatusArea.tsx:65-76`, review 017a).
//! - Middle: the G LOAD line (amber, in flight, outside 0.7-1.4 g for more than 2 s, kept 5 s after it
//!   returns, p2657-2658) above the UTC ("HH :MM .SS", then the clock's mode, p2657).
//! - Right: GW, GWCG and FOB from the FQMS (p2658-2659), GW and FOB rounded to the nearest hundred.
//!   States from the p2659 figure: cyan dashes when the crew has not entered the ZFW/ZFWCG in the FMS,
//!   amber XX when the data is not valid.
//! Not drawn: DISPLAY SYSTEM VERSIONS DISAGREE (maintenance only, p2658), the degraded-accuracy crossed
//! digits and the red/amber GWCG and FOB marks, which follow FWS alerts (a later FWS stream).
//! Geometry measured on p2592 scaled to device px (sd/mod.rs): gray lines 4.5 px wide at 667.5 and 762 px
//! from the top, x 9-763, column lines at x 259.5 and 514.5; text baselines 694, 723 and 752 px from the
//! top; labels 18 px cap height (24 px B612), values 19 px (25 px), "KG" and "%" 13 px (17 px) [measured].
use super::{big_small, xx};
use crate::cds::colour::{AMBER, CYAN, GREEN, WHITE};
use crate::draw::{Canvas, Just, Rgba};

/// Gray of the zone's lines (p2592: 81 of 255) [measured].
const LINE: Rgba = [81.0 / 255.0, 81.0 / 255.0, 81.0 / 255.0, 1.0];
const LINE_W: f32 = 4.5;
const TOP: f32 = super::MAIN_BOTTOM;
const BOTTOM: f32 = super::H - 762.0;
const COL_X: [f32; 2] = [259.5, 514.5];
const ROW_Y: [f32; 3] = [super::H - 694.0, super::H - 723.0, super::H - 752.0];
const LABEL: f32 = 24.0;
const VALUE: f32 = 25.0;
const UNIT: f32 = 17.0;
/// Left column: label left edge, value right edge, unit left edge (p2592) [measured].
const L_LABEL: f32 = 42.0;
const L_VALUE: f32 = 151.0;
const L_UNIT: f32 = 191.0;
/// Right column, the same (p2592) [measured].
const R_LABEL: f32 = 536.0;
const R_VALUE: f32 = 705.0;
const R_UNIT: f32 = 716.0;
/// Middle column: the time's right edge and the clock mode's left edge. The figure's time spans x 306-408
/// in its proportional font and "GPS" starts at 432 (p2592) [measured]; B612 Mono's "13:28" (25 px) and
/// ".00" (18 px) are 116 px wide, centred on the figure's span they end at 415.
const TIME_RIGHT: f32 = 415.0;
const MODE_X: f32 = 432.0;
/// The G LOAD line (p2658 figure, scaled by its clock to p2592's: 0.4435 device px per figure px): label
/// left edge 302.5, cap height 18.6 px (24 px); value cap height 16.9 px (22 px), right edge 469 [measured].
const G_LABEL_X: f32 = 302.5;
const G_VALUE_RIGHT: f32 = 469.0;
const G_VALUE: f32 = 22.0;

/// A value as its source sends it (an ARINC 429 word's sign status, reduced).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Word {
    Normal(f32),
    /// No computed data: for GW and GWCG, the ZFW/ZFWCG not entered in the FMS (cyan dashes).
    NoData,
    /// Failed or not available (amber XX).
    #[default]
    Fail,
}

/// The clock's time reference (p2657).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TimeSource {
    /// No mode shown ("normal UTC display").
    #[default]
    Normal,
    Int,
    Gps,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Utc {
    /// Seconds since 00:00 UTC.
    pub seconds: f64,
    pub source: TimeSource,
}

/// A line shown only in some conditions (ISA, G LOAD): hidden, or shown with a value or amber XX.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Line {
    #[default]
    Hidden,
    Shown(Option<f32>),
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Permanent {
    /// °C; None: not available (XX).
    pub tat: Option<f32>,
    pub sat: Option<f32>,
    /// ISA deviation (°C), computed by the CDS from the SAT and the pressure altitude (`isa_deviation`).
    pub isa: Line,
    /// None: every time source invalid (amber XX, p2657).
    pub utc: Option<Utc>,
    /// Whether the G LOAD line shows is the display's memory (`GLoadMonitor`).
    pub g_load: Line,
    /// kg, kg, % MAC.
    pub gw: Word,
    pub gwcg: Word,
    pub fob: Word,
}

pub(super) fn draw(cv: &mut dyn Canvas, p: &Permanent) {
    cv.lines(LINE, LINE_W, &[(9.0, TOP), (763.0, TOP), (9.0, BOTTOM), (763.0, BOTTOM)]);
    for x in COL_X {
        cv.lines(LINE, LINE_W, &[(x, TOP), (x, BOTTOM)]);
    }
    // Left column.
    let isa = match p.isa {
        Line::Hidden => None,
        Line::Shown(v) => Some(("ISA", v)),
    };
    for (row, y) in [Some(("TAT", p.tat)), Some(("SAT", p.sat)), isa].into_iter().zip(ROW_Y) {
        let Some((label, v)) = row else { continue };
        cv.text(WHITE, LABEL, L_LABEL, y, label, Just::Left);
        match v {
            Some(t) => cv.text(GREEN, VALUE, L_VALUE, y, &signed(t), Just::Right),
            None => xx(cv, VALUE, L_VALUE, y, Just::Right),
        }
        cv.text(CYAN, LABEL, L_UNIT, y, "°C", Just::Left);
    }
    // Middle column.
    if let Line::Shown(g) = p.g_load {
        cv.text(AMBER, LABEL, G_LABEL_X, ROW_Y[0], "G LOAD", Just::Left);
        let v = g.map_or("XX".to_owned(), |g| format!("{g:+.1}"));
        cv.text(AMBER, G_VALUE, G_VALUE_RIGHT, ROW_Y[0], &v, Just::Right);
    }
    match p.utc {
        Some(u) => {
            let s = u.seconds.rem_euclid(86_400.0) as u32;
            let (h, m, sec) = (s / 3600, s / 60 % 60, s % 60);
            big_small(cv, GREEN, VALUE, 0.72, TIME_RIGHT, ROW_Y[1], &format!("{h:02}:{m:02}"), &format!(".{sec:02}"));
            let mode = match u.source {
                TimeSource::Normal => None,
                TimeSource::Int => Some("INT"),
                TimeSource::Gps => Some("GPS"),
            };
            if let Some(mode) = mode {
                cv.text(GREEN, 20.0, MODE_X, ROW_Y[1], mode, Just::Left);
            }
        }
        None => xx(cv, VALUE, (COL_X[0] + COL_X[1]) / 2.0, ROW_Y[1], Just::Center),
    }
    // Right column.
    let rows = [("GW", p.gw, "KG", 0), ("GWCG", p.gwcg, "%", 1), ("FOB", p.fob, "KG", 0)];
    for ((label, w, unit, decimals), y) in rows.into_iter().zip(ROW_Y) {
        cv.text(WHITE, LABEL, R_LABEL, y, label, Just::Left);
        match w {
            Word::Normal(v) if decimals == 0 => {
                cv.text(GREEN, VALUE, R_VALUE, y, &format!("{}", ((v / 100.0).round() * 100.0) as i64), Just::Right)
            }
            Word::Normal(v) => cv.text(GREEN, VALUE, R_VALUE, y, &format!("{v:.1}"), Just::Right),
            Word::NoData => cv.text(CYAN, VALUE, R_VALUE, y, "--", Just::Right),
            Word::Fail => xx(cv, VALUE, R_VALUE, y, Just::Right),
        }
        cv.text(CYAN, UNIT, R_UNIT, y, unit, Just::Left);
    }
}

/// Whole degrees with the sign always shown (p2657: "the applicable plus and minus signs always appear").
fn signed(t: f32) -> String {
    let r = t.round() as i32;
    if r == 0 { "0".into() } else { format!("{r:+}") }
}

/// The G LOAD line's memory (p2658): shown once airborne with the load factor below 0.7 g or above 1.4 g
/// for more than 2 s; kept for 5 s after it returns within limits.
#[derive(Default)]
pub struct GLoadMonitor {
    abnormal_since: Option<f64>,
    shown: bool,
    normal_since: Option<f64>,
}

const G_RANGE: (f32, f32) = (0.7, 1.4);
const G_CONFIRM_S: f64 = 2.0;
const G_KEEP_S: f64 = 5.0;

impl GLoadMonitor {
    /// `g`: the load factor, None when not available; `airborne`: from the landing gear.
    pub fn update(&mut self, t: f64, g: Option<f32>, airborne: bool) -> Line {
        let abnormal = airborne && g.is_some_and(|g| g < G_RANGE.0 || g > G_RANGE.1);
        self.abnormal_since = if abnormal { Some(self.abnormal_since.unwrap_or(t)) } else { None };
        if self.abnormal_since.is_some_and(|s| t - s > G_CONFIRM_S) {
            self.shown = true;
            self.normal_since = None;
        } else if self.shown && !abnormal {
            let since = *self.normal_since.get_or_insert(t);
            if t - since >= G_KEEP_S || !airborne {
                self.shown = false;
                self.normal_since = None;
            }
        }
        if self.shown { Line::Shown(g) } else { Line::Hidden }
    }
}

/// The ISA temperature deviation (°C) for a SAT at a pressure altitude: ISA falls 2 °C per 1 000 ft from
/// 15 °C at sea level up to the tropopause, 36 089 ft (FBW's CDS, `SDv2/StatusArea.tsx:58`, review 017a;
/// the FCOM gives no formula).
pub fn isa_deviation(sat: f32, pressure_altitude_ft: f32) -> f32 {
    sat + pressure_altitude_ft.min(36_089.0) / 500.0 - 15.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signs_always_shown() {
        assert_eq!(signed(5.2), "+5");
        assert_eq!(signed(-33.0), "-33");
        assert_eq!(signed(0.3), "0");
    }

    #[test]
    fn isa_deviation_on_the_p2592_figure() {
        // SAT -33 °C with ISA +5: ISA -38 °C at 26 500 ft.
        assert!((isa_deviation(-33.0, 26_500.0) - 5.0).abs() < 1e-4);
        assert!((isa_deviation(-50.0, 40_000.0) - 7.178).abs() < 1e-3, "constant above the tropopause");
    }

    #[test]
    fn g_load_after_2_s_kept_5_s() {
        let mut m = GLoadMonitor::default();
        assert_eq!(m.update(0.0, Some(1.6), true), Line::Hidden);
        assert_eq!(m.update(2.0, Some(1.6), true), Line::Hidden);
        assert_eq!(m.update(2.1, Some(1.6), true), Line::Shown(Some(1.6)));
        assert_eq!(m.update(3.0, Some(1.0), true), Line::Shown(Some(1.0)));
        assert_eq!(m.update(7.9, Some(1.0), true), Line::Shown(Some(1.0)));
        assert_eq!(m.update(8.0, Some(1.0), true), Line::Hidden);
        assert_eq!(m.update(9.0, Some(0.5), false), Line::Hidden, "on ground");
    }
}
