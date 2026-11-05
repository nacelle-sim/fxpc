//! The EFIS CPs' two LCD windows (QTR DSC-31-20-50, p2538-2545; KAL p2397-2398): the barometric reference window
//! and the ND data legends. FBW's `FCU/Components/` (`EisDisplay.tsx`, `BaroRefDisplay.tsx`, `NdDataDisplay.tsx`,
//! REIMPLEMENT row 13) is read for the states and values only; its LCD artwork (`html_ui/Images/fbw-a380x/fcu/`) is
//! unclassified and was never opened: the legends are B612 text and the symbols drawn from the p2538 figure.
//!
//! Baro window [measured on the p2538 figure at 400 dpi, window 230 x 141 px, and the p2539 figure]: `QNH` small at
//! the top left while QNH is the reference (cap height 0.142 of the window height, 0.124 from the left edge), the
//! value in 7-segment digits at the bottom right (51 px, 0.363 of the height, baseline 0.099 above the bottom edge,
//! 0.106 from the right edge; segment pitch 0.78 digit heights, a bar 0.11), and at the top right the preset in
//! small text (0.089 from the right edge, the QNH baseline) when it is visible: in STD the preset QNH (p2539, p2540:
//! the knob turned in STD presets a QNH), and the p2538 figure shows the setting there in QNH too (FBW's text is
//! the same value as the big one, `BaroRefDisplay.tsx:62-77`; the flag is FBW's `baro_preset_visible`). The wider quad (aspect 1.94 against the figure's 1.63) keeps these
//! distances to the edges they sit by, as FBW does (`BaroRefDisplay.tsx:107-138`: QNH `x` 6 %, preset `x` 97 %
//! `text-anchor: end`, value `y` 95 %; its baselines 23 % and 30 % from the top agree with the figure's 22 %).
//! The digits are upright on the figure, so `slant_deg` is 0; `1` is drawn on the right of its cell, as the
//! figure does (the figure's glyph is 7-segment). Unlit segments are not drawn. STD reads `Std` in 7-segment
//! letters (p2539 figure). hPa is a 4 digit integer, inHg two decimals (p2539; FBW `:42-46`), from 745 hPa
//! (22.00 inHg) to 1 100 hPa (32.48 inHg).
//!
//! ND data window [measured on the p2538 figure]: two rows of five legends; the top row `CSTR WPT VORD NDB ARPT`, the
//! bottom row the navaid 1 indication, `WX`, `TERR`, `TRAF` and the navaid 2 indication (p2543-2545: the legends
//! belong to the pushbuttons above and below; the figure draws them all lit). The navaid indications are `VOR1` /
//! `VOR2` (p2545) when the selector is on VOR, `ADF1` / `ADF2` for ADF [inferred from FBW's `ADF1.png` names
//! `NdDataDisplay.tsx:20-26`; the FCOM page of the ADF selector was not found], and with the selector off a pointer
//! symbol (a line through an outlined triangle; navaid 2 two lines merging into one), as the figure draws them.
//! Text is `cap height 0.214` of the window height, in columns at 0.0875 / 0.2875 / 0.491 / 0.696 / 0.9025 of
//! its width. The pushbuttons' lamp state (`*_LIGHT_ON`) does not change the legends.
//!
//! ANN LT test (QTR p3043: the numbers 8 on each LCD, the barometric reference among them): the baro window
//! lights every segment, the point included, and the `QNH` label and the preset (`8.8.8.8`, FBW `:39`). The
//! ND data legends read `TEST` in all ten cells (FBW `NdDataDisplay.tsx:88-100`); the FCOM lists no ND data LCD,
//! so that is FBW's value alone.
use super::Rect;
use crate::cds::colour::WHITE;
use crate::cds::seg::{self, SegStyle};
use crate::draw::{Canvas, Just};

/// B612 Mono's cap height is 0.76 em (`sd/mod.rs`).
const CAP: f32 = 0.76;
/// hPa per inHg (the unit the PFD's baro source uses: `overlays/systems.toml [arinc_from_sim]`).
pub const HPA_PER_INHG: f32 = 33.8639;
/// The settings' range (QTR p2539): 745 hPa (22.00 inHg) to 1 100 hPa (32.48 inHg).
pub const RANGE_HPA: (f32, f32) = (745.0, 1100.0);

/// A navaid selector's position (FBW `NavAidMode`, `fbw-common/.../NavigationDisplay.ts:193-197`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Navaid {
    #[default]
    Off,
    Adf,
    Vor,
}

impl Navaid {
    /// From the selector's L:var: 0 off, 1 ADF, 2 VOR; anything else is off.
    pub fn from_var(v: f64) -> Self {
        match v.round() as i64 {
            1 => Navaid::Adf,
            2 => Navaid::Vor,
            _ => Navaid::Off,
        }
    }
}

/// One EFIS CP's state as its windows show it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EfisCp {
    /// The FCU channel's bus is powered (`ChannelPower` adds the outage and the self-test).
    pub powered: bool,
    /// The ANN LT switch is at TEST.
    pub test: bool,
    /// STD selected (else QNH).
    pub std: bool,
    /// The QNH setting in hPa; `None` when no source gives one.
    pub qnh_hpa: Option<f32>,
    /// The unit selector: inHg (else hPa).
    pub inhg: bool,
    /// The small number at the top right when it is visible (FBW's `baro_preset_visible`): the preset QNH while
    /// STD is selected (p2539), the setting itself in QNH on the p2538 figure.
    pub preset_hpa: Option<f32>,
    pub navaid: [Navaid; 2],
}

impl Default for EfisCp {
    fn default() -> Self {
        Self { powered: true, test: false, std: false, qnh_hpa: Some(1013.25), inhg: false, preset_hpa: None,
               navaid: [Navaid::Off; 2] }
    }
}

/// A setting as the window writes it: hPa as 4 digits (`padStart(4, '0')`), inHg with two decimals, within the
/// FCU's range; a value that is not a number reads as the range's lower end [inferred].
pub fn format_setting(hpa: f32, inhg: bool) -> String {
    let hpa = if hpa.is_finite() { hpa.clamp(RANGE_HPA.0, RANGE_HPA.1) } else { RANGE_HPA.0 };
    if inhg { format!("{:.2}", hpa / HPA_PER_INHG) } else { format!("{:04}", hpa.round() as i32) }
}

/// The baro window in `rect`.
pub fn baro(cv: &mut dyn Canvas, rect: Rect, cp: &EfisCp) {
    let (x0, y0, x1, y1) = rect;
    let h = y1 - y0;
    let digit_h = 0.363 * h;
    let style = SegStyle { width: 0.56 * digit_h, thickness: 0.11 * digit_h, slant_deg: 0.0, ..SegStyle::new(digit_h) };
    let text_base = y1 - 0.22 * h;
    let size = 0.142 * h / CAP;

    let value = if cp.test {
        Some("8.8.8.8".to_owned())
    } else if cp.std {
        Some("Std".to_owned())
    } else {
        cp.qnh_hpa.map(|v| format_setting(v, cp.inhg))
    };
    if let Some(v) = value {
        seg::digits(cv, WHITE, &style, x1 - 0.106 * h, y0 + 0.099 * h, &v);
    }
    if cp.test || !cp.std {
        cv.text(WHITE, size, x0 + 0.124 * h, text_base, "QNH", Just::Left);
    }
    let preset = if cp.test { Some("8888".to_owned()) } else { cp.preset_hpa.map(|v| format_setting(v, cp.inhg)) };
    if let Some(p) = preset {
        cv.text(WHITE, size, x1 - 0.089 * h, text_base, &p, Just::Right);
    }
}

const COLUMNS: [f32; 5] = [0.0875, 0.2875, 0.491, 0.696, 0.9025];
const TOP: [&str; 5] = ["CSTR", "WPT", "VORD", "NDB", "ARPT"];
const ROW_CENTRES: [f32; 2] = [0.186, 0.79];
const LEGEND_CAP: f32 = 0.214;

/// The legend of a navaid selector, `None` when it is off (the pointer symbol is drawn instead).
fn navaid_text(n: Navaid, which: usize) -> Option<String> {
    match n {
        Navaid::Off => None,
        Navaid::Vor => Some(format!("VOR{}", which + 1)),
        Navaid::Adf => Some(format!("ADF{}", which + 1)),
    }
}

/// The ND data window in `rect`.
pub fn nd_data(cv: &mut dyn Canvas, rect: Rect, cp: &EfisCp) {
    let (x0, y0, x1, y1) = rect;
    let (w, h) = (x1 - x0, y1 - y0);
    let size = LEGEND_CAP * h / CAP;
    let base = |row: usize| y1 - ROW_CENTRES[row] * h - 0.5 * LEGEND_CAP * h;
    let col = |i: usize| x0 + COLUMNS[i] * w;
    for i in 0..5 {
        for row in 0..2 {
            let legend: Option<String> = if cp.test {
                Some("TEST".to_owned())
            } else {
                match (row, i) {
                    (0, _) => Some(TOP[i].to_owned()),
                    (_, 0) => navaid_text(cp.navaid[0], 0),
                    (_, 4) => navaid_text(cp.navaid[1], 1),
                    (_, 1) => Some("WX".to_owned()),
                    (_, 2) => Some("TERR".to_owned()),
                    _ => Some("TRAF".to_owned()),
                }
            };
            match legend {
                Some(s) => cv.text(WHITE, size, col(i), base(row), &s, Just::Center),
                None => pointer(cv, col(i), y1 - ROW_CENTRES[row] * h, h, i == 4),
            }
        }
    }
}

/// The pointer symbol of a navaid selector that is off, centred on (`cx`, `cy`); `merge` for navaid 2's: two
/// lines coming together into one. 0.12 of the window's width across on the figure (95 px of 800), about 0.16
/// of its height tall [measured, p2538 at 400 dpi].
fn pointer(cv: &mut dyn Canvas, cx: f32, cy: f32, h: f32, merge: bool) {
    let (half, lw) = (0.5 * 0.12 * 5.5 * h, 0.035 * h);
    if merge {
        let d = 0.08 * h;
        let m = half * 0.2;
        for s in [1.0, -1.0] {
            cv.strip(WHITE, lw, &[(cx - half, cy + s * d), (cx - m, cy + s * d), (cx + m, cy), (cx + half, cy)]);
        }
    } else {
        let (t0, t1, d) = (cx - 0.3 * half, cx + 0.3 * half, 0.08 * h);
        cv.strip(WHITE, lw, &[(cx - half, cy), (t0, cy)]);
        cv.outline(WHITE, lw, &[(t0, cy + d), (t1, cy), (t0, cy - d)]);
        cv.strip(WHITE, lw, &[(t1, cy), (cx + half, cy)]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cds::seg::tests::Rec;
    use crate::fcu::Window;

    fn baro_frame(cp: &EfisCp) -> Rec {
        let mut rec = Rec::default();
        baro(&mut rec, Window::CaptBaro.rect(), cp);
        rec
    }

    fn texts(rec: &Rec) -> Vec<&str> {
        rec.texts.iter().map(|t| t.0.as_str()).collect()
    }

    #[test]
    fn settings_format_as_hpa_or_inhg() {
        assert_eq!(format_setting(1024.0, false), "1024");
        assert_eq!(format_setting(1013.25, false), "1013");
        assert_eq!(format_setting(745.0, false), "0745");
        assert_eq!(format_setting(1013.25, true), "29.92");
        assert_eq!(format_setting(745.0, true), "22.00");
        assert_eq!(format_setting(1100.0, true), "32.48");
        // The FCU's range, and no number.
        assert_eq!(format_setting(500.0, false), "0745");
        assert_eq!(format_setting(1500.0, false), "1100");
        assert_eq!(format_setting(f32::NAN, false), "0745");
    }

    #[test]
    fn navaid_selector_values() {
        assert_eq!([0.0, 1.0, 2.0, 3.0, -1.0, f64::NAN].map(Navaid::from_var),
                   [Navaid::Off, Navaid::Adf, Navaid::Vor, Navaid::Off, Navaid::Off, Navaid::Off]);
    }

    #[test]
    fn qnh_shows_the_label_and_the_value() {
        let cp = EfisCp { qnh_hpa: Some(1024.0), ..EfisCp::default() };
        let rec = baro_frame(&cp);
        assert_eq!(texts(&rec), ["QNH"]);
        // 1 0 2 4: 2 + 6 + 5 + 4 segments.
        assert_eq!(rec.polys.len(), 2 + 6 + 5 + 4);
    }

    #[test]
    fn std_shows_std_without_the_label_and_the_preset_only_when_visible() {
        let std = EfisCp { std: true, ..EfisCp::default() };
        let rec = baro_frame(&std);
        assert!(rec.texts.is_empty());
        // S, t, d: 5 + 4 + 5 segments.
        assert_eq!(rec.polys.len(), 14);
        let preset = EfisCp { preset_hpa: Some(1024.0), ..std };
        assert_eq!(texts(&baro_frame(&preset)), ["1024"]);
        let inhg = EfisCp { inhg: true, ..preset };
        assert_eq!(texts(&baro_frame(&inhg)), ["30.24"]);
        // In QNH the small number shows too when it is visible (the p2538 figure's 1013 above 1013).
        let qnh = EfisCp { std: false, ..preset };
        assert_eq!(texts(&baro_frame(&qnh)), ["QNH", "1024"]);
    }

    #[test]
    fn inhg_has_two_decimals_and_a_point() {
        let cp = EfisCp { inhg: true, qnh_hpa: Some(1013.25), ..EfisCp::default() };
        // 2 9 . 9 2: 5 + 6 + 6 + 5 segments and the point.
        assert_eq!(baro_frame(&cp).polys.len(), 5 + 6 + 6 + 5 + 1);
    }

    #[test]
    fn the_test_lights_every_segment_label_and_preset() {
        let cp = EfisCp { test: true, std: true, ..EfisCp::default() };
        let rec = baro_frame(&cp);
        // 8.8.8.8: four cells of 7 and three points.
        assert_eq!(rec.polys.len(), 4 * 7 + 3);
        assert_eq!(texts(&rec), ["QNH", "8888"]);
    }

    #[test]
    fn no_setting_draws_no_value() {
        let cp = EfisCp { qnh_hpa: None, ..EfisCp::default() };
        let rec = baro_frame(&cp);
        assert!(rec.polys.is_empty());
        assert_eq!(texts(&rec), ["QNH"]);
    }

    #[test]
    fn baro_content_stays_inside_its_window() {
        for w in [Window::CaptBaro, Window::FoBaro] {
            let (x0, y0, x1, y1) = w.rect();
            for cp in [EfisCp::default(), EfisCp { inhg: true, ..EfisCp::default() },
                       EfisCp { test: true, ..EfisCp::default() },
                       EfisCp { std: true, preset_hpa: Some(1013.0), ..EfisCp::default() }] {
                let mut rec = Rec::default();
                baro(&mut rec, w.rect(), &cp);
                for p in rec.polys.iter().flatten() {
                    assert!(p.0 >= x0 && p.0 <= x1 && p.1 >= y0 && p.1 <= y1, "{w:?} {p:?}");
                }
                for (s, x, y) in &rec.texts {
                    assert!(*x >= x0 && *x <= x1 && *y >= y0 && *y <= y1, "{w:?} {s} at {x}, {y}");
                }
            }
        }
    }

    fn nd_frame(cp: &EfisCp) -> Rec {
        let mut rec = Rec::default();
        nd_data(&mut rec, Window::CaptNdData.rect(), cp);
        rec
    }

    fn sorted(rec: &Rec) -> Vec<&str> {
        let mut t = texts(rec);
        t.sort_unstable();
        t
    }

    #[test]
    fn nd_data_shows_the_legends_and_a_pointer_for_each_navaid_that_is_off() {
        let rec = nd_frame(&EfisCp::default());
        assert_eq!(sorted(&rec), ["ARPT", "CSTR", "NDB", "TERR", "TRAF", "VORD", "WPT", "WX"]);
        let both = EfisCp { navaid: [Navaid::Vor, Navaid::Adf], ..EfisCp::default() };
        assert_eq!(sorted(&nd_frame(&both)), ["ADF2", "ARPT", "CSTR", "NDB", "TERR", "TRAF", "VOR1", "VORD", "WPT", "WX"]);
    }

    #[test]
    fn the_test_reads_test_in_every_cell() {
        let rec = nd_frame(&EfisCp { test: true, ..EfisCp::default() });
        assert_eq!(texts(&rec), ["TEST"; 10]);
    }

    #[test]
    fn legends_sit_in_two_rows_and_five_columns_inside_the_window() {
        let (x0, y0, x1, y1) = Window::CaptNdData.rect();
        let rec = nd_frame(&EfisCp { navaid: [Navaid::Vor, Navaid::Vor], ..EfisCp::default() });
        let mut rows: Vec<f32> = rec.texts.iter().map(|t| t.2).collect();
        rows.sort_by(f32::total_cmp);
        rows.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
        assert_eq!(rows.len(), 2);
        assert!(rows[0] > y0 && rows[1] < y1);
        let mut cols: Vec<f32> = rec.texts.iter().map(|t| t.1).collect();
        cols.sort_by(f32::total_cmp);
        cols.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
        assert_eq!(cols.len(), 5);
        assert!(cols[0] > x0 && cols[4] < x1);
    }
}
