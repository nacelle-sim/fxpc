//! 7-segment digits drawn as polygons, for the CDS's LCD indications (BAT voltage; later the clock, RTPI, FCU
//! windows and RMPs). FBW's 7-segment fonts are EXCLUDED (`docs/10` rows 18-19) and Panel Graphics draws convex
//! polygons only, so every lit segment is one convex hexagon (a horizontal or vertical bar with pointed ends).
//! No font, no texture. Unlit segments are not drawn: the LCD is black behind them.
//!
//! A cell is `width` wide and `height` tall at the baseline; the digit is sheared about the baseline by
//! `slant_deg` (the top moves right). Segments are `thickness` wide; each end retreats from the junction so
//! that neighbouring segments stay `gap` apart. The proportions are [inferred]: the FCOM's figures of an LCD
//! (QTR p1773, p3043) draw it in a proportional typeface, which gives no segment geometry; `SegStyle::new` holds
//! the defaults.
//!
//! Text: `0-9`, `-`, the letters `S`, `t` and `d` (the FCU's `Std`) and blank (any other character) take one cell
//! each. `.` takes no cell: it is a square on the baseline in the gap to the right of the cell before it, as on
//! LCDs (a leading `.` gets a blank cell). Text is right aligned.
use crate::draw::{Canvas, Pt, Rgba};

/// The size and proportions of the digits, in device px.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SegStyle {
    pub height: f32,
    pub width: f32,
    pub thickness: f32,
    /// Clear distance between neighbouring segments.
    pub gap: f32,
    /// Shear about the baseline, degrees: the top of the digit moves right.
    pub slant_deg: f32,
}

impl SegStyle {
    /// Digits of `height` with the default proportions [inferred]: width 0.55 h, thickness 0.12 h, gap 0.02 h,
    /// slant 6 degrees.
    pub fn new(height: f32) -> Self {
        Self { height, width: 0.55 * height, thickness: 0.12 * height, gap: 0.02 * height, slant_deg: 6.0 }
    }

    /// Distance from one cell's left edge to the next: the cell, then room for the decimal point (two
    /// thicknesses, so the point fits between the cells with a half thickness clear on each side).
    pub fn pitch(&self) -> f32 {
        self.width + 2.0 * self.thickness
    }

    /// How far the top of a digit lies right of its bottom.
    pub fn overhang(&self) -> f32 {
        self.height * self.slant_deg.to_radians().tan()
    }

    /// Width of `cells` cells, slant included.
    pub fn extent(&self, cells: usize) -> f32 {
        match cells {
            0 => 0.0,
            n => self.width + self.overhang() + (n - 1) as f32 * self.pitch(),
        }
    }
}

const A: u8 = 1;
const B: u8 = 2;
const C: u8 = 4;
const D: u8 = 8;
const E: u8 = 16;
const F: u8 = 32;
const G: u8 = 64;

/// The lit segments of a character (bit mask: a top, b upper right, c lower right, d bottom, e lower left,
/// f upper left, g middle); 0 for a blank.
pub fn lit(ch: char) -> u8 {
    match ch {
        '0' => A | B | C | D | E | F,
        '1' => B | C,
        '2' => A | B | G | E | D,
        '3' => A | B | G | C | D,
        '4' => F | G | B | C,
        '5' => A | F | G | C | D,
        '6' => A | F | G | E | C | D,
        '7' => A | B | C,
        '8' => A | B | C | D | E | F | G,
        '9' => A | B | C | D | F | G,
        '-' => G,
        'S' => A | F | G | C | D,
        't' => F | G | E | D,
        'd' => B | C | D | E | G,
        _ => 0,
    }
}

/// A horizontal segment: a hexagon with pointed ends on the centre line `yc`, from `x0` to `x1` (tips).
fn bar_h(x0: f32, x1: f32, yc: f32, t: f32) -> Vec<Pt> {
    let h = t / 2.0;
    vec![(x0, yc), (x0 + h, yc + h), (x1 - h, yc + h), (x1, yc), (x1 - h, yc - h), (x0 + h, yc - h)]
}

/// A vertical segment on the centre line `xc`, from `y0` to `y1` (tips).
fn bar_v(xc: f32, y0: f32, y1: f32, t: f32) -> Vec<Pt> {
    let h = t / 2.0;
    vec![(xc, y0), (xc + h, y0 + h), (xc + h, y1 - h), (xc, y1), (xc - h, y1 - h), (xc - h, y0 + h)]
}

/// The segment polygons of one cell with its bottom left corner at (`x`, `y`), in the order a to g, sheared.
/// Each tip retreats from the junction of two segments by `gap / sqrt 2`, which leaves `gap` between the
/// edges of neighbours (their 45 degree edges are `sqrt 2` times the retreat apart).
pub fn cell(style: &SegStyle, ch: char, x: f32, y: f32) -> Vec<Vec<Pt>> {
    let SegStyle { height: h, width: w, thickness: t, gap, .. } = *style;
    let r = gap / std::f32::consts::SQRT_2;
    let k = style.slant_deg.to_radians().tan();
    let mask = lit(ch);
    // Local coordinates (origin at the cell's bottom left, Y up): the bars' centre lines meet at x = t/2 and
    // w - t/2, y = t/2, h/2 and h - t/2.
    let (xl, xr) = (t / 2.0, w - t / 2.0);
    let (yb, ym, yt) = (t / 2.0, h / 2.0, h - t / 2.0);
    let segments: [(u8, Vec<Pt>); 7] = [
        (A, bar_h(xl + r, xr - r, yt, t)),
        (B, bar_v(xr, ym + r, yt - r, t)),
        (C, bar_v(xr, yb + r, ym - r, t)),
        (D, bar_h(xl + r, xr - r, yb, t)),
        (E, bar_v(xl, yb + r, ym - r, t)),
        (F, bar_v(xl, ym + r, yt - r, t)),
        (G, bar_h(xl + r, xr - r, ym, t)),
    ];
    segments.into_iter().filter(|(bit, _)| mask & bit != 0)
        .map(|(_, pts)| pts.into_iter().map(|(px, py)| (x + px + py * k, y + py)).collect()).collect()
}

/// The decimal point of the cell at `x`: a thickness-wide square on the baseline in the gap to its right.
fn point(style: &SegStyle, x: f32, y: f32) -> Vec<Pt> {
    let t = style.thickness;
    let k = style.slant_deg.to_radians().tan();
    let cx = x + style.width + t;
    [(cx - t / 2.0, 0.0), (cx + t / 2.0, 0.0), (cx + t / 2.0, t), (cx - t / 2.0, t)]
        .into_iter().map(|(px, py)| (px + py * k, y + py)).collect()
}

/// Draws `text` right aligned: the last cell's top right corner (slant included) is at `x_right`, the
/// baseline at `y_base`. A trailing `.` lies right of that edge.
pub fn digits(cv: &mut dyn Canvas, colour: Rgba, style: &SegStyle, x_right: f32, y_base: f32, text: &str) {
    // (character, decimal point after it)
    let mut cells: Vec<(char, bool)> = vec![];
    for ch in text.chars() {
        match (ch, cells.last_mut()) {
            ('.', Some(last)) => last.1 = true,
            ('.', None) => cells.push((' ', true)),
            _ => cells.push((ch, false)),
        }
    }
    let first = x_right - style.extent(cells.len());
    for (i, &(ch, dot)) in cells.iter().enumerate() {
        let x = first + i as f32 * style.pitch();
        for seg in cell(style, ch, x, y_base) {
            cv.polygon(colour, &seg);
        }
        if dot {
            cv.polygon(colour, &point(style, x, y_base));
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::draw::{Just, Rgba};

    /// A canvas that records what is drawn.
    #[derive(Default)]
    pub(crate) struct Rec {
        pub polys: Vec<Vec<Pt>>,
        pub texts: Vec<(String, f32, f32)>,
    }

    impl Canvas for Rec {
        fn polygon(&mut self, _: Rgba, pts: &[Pt]) {
            self.polys.push(pts.to_vec());
        }
        fn lines(&mut self, _: Rgba, _: f32, _: &[Pt]) {}
        fn strip(&mut self, _: Rgba, _: f32, _: &[Pt]) {}
        fn outline(&mut self, _: Rgba, _: f32, _: &[Pt]) {}
        fn text(&mut self, _: Rgba, _: f32, x: f32, y: f32, s: &str, _: Just) {
            self.texts.push((s.to_owned(), x, y));
        }
        fn push(&mut self) {}
        fn pop(&mut self) {}
        fn translate(&mut self, _: f32, _: f32) {}
        fn rotate(&mut self, _: f32, _: f32, _: f32) {}
        fn mask_begin(&mut self) {}
        fn mask_end(&mut self) {}
        fn mask_use(&mut self, _: bool) {}
    }

    fn convex(p: &[Pt]) -> bool {
        let n = p.len();
        let cross = |i: usize| {
            let (a, b, c) = (p[i], p[(i + 1) % n], p[(i + 2) % n]);
            (b.0 - a.0) * (c.1 - b.1) - (b.1 - a.1) * (c.0 - b.0)
        };
        n >= 3 && ((0..n).all(|i| cross(i) >= -1e-3) || (0..n).all(|i| cross(i) <= 1e-3))
    }

    fn drawn(style: &SegStyle, text: &str) -> Vec<Vec<Pt>> {
        let mut rec = Rec::default();
        digits(&mut rec, [1.0; 4], style, 400.0, 100.0, text);
        rec.polys
    }

    #[test]
    fn every_polygon_of_every_glyph_is_convex() {
        for slant in [0.0, 6.0, 15.0] {
            let style = SegStyle { slant_deg: slant, ..SegStyle::new(90.0) };
            for ch in "0123456789-".chars() {
                for seg in cell(&style, ch, 10.0, 20.0) {
                    assert!(convex(&seg), "{ch} slant {slant}: {seg:?}");
                }
            }
            let dot = drawn(&style, ".");
            assert!(dot.iter().all(|p| convex(p)));
        }
    }

    #[test]
    fn segment_counts() {
        let style = SegStyle::new(90.0);
        let n = |s: &str| drawn(&style, s).len();
        assert_eq!(n("8"), 7);
        assert_eq!(n("1"), 2);
        assert_eq!(n("-"), 1);
        assert_eq!(n(" "), 0);
        assert_eq!(n("0"), 6);
        assert_eq!(n("888"), 21);
        // The point is one polygon of its own.
        assert_eq!(n("8.8"), 15);
        assert_eq!(n("."), 1);
    }

    #[test]
    fn digits_light_the_segments_of_a_seven_segment_display() {
        let on = |c: char| lit(c).count_ones();
        let counts: Vec<u32> = "0123456789".chars().map(on).collect();
        assert_eq!(counts, vec![6, 2, 5, 5, 4, 5, 6, 3, 7, 6]);
        assert_eq!(lit('x'), 0);
        // The letters of Std: S is a 5, t and d use the lower left bars.
        assert_eq!(lit('S'), lit('5'));
        assert_eq!(["S", "t", "d"].map(|s| on(s.chars().next().unwrap())), [5, 4, 5]);
    }

    #[test]
    fn slant_moves_the_top_right() {
        let flat = SegStyle { slant_deg: 0.0, ..SegStyle::new(90.0) };
        let slanted = SegStyle::new(90.0);
        let (a, b) = (cell(&flat, '8', 10.0, 20.0), cell(&slanted, '8', 10.0, 20.0));
        let extreme = |segs: &[Vec<Pt>], f: fn(f32, f32) -> f32, init: f32, pick: fn(&Pt) -> f32| {
            segs.iter().flatten().map(pick).fold(init, f)
        };
        // The top segment's highest edge shifts right by about height x tan(slant); the bottom one hardly.
        let top_x = |segs: &[Vec<Pt>]| segs[0].iter().map(|p| p.0).sum::<f32>() / 6.0;
        let bottom_x = |segs: &[Vec<Pt>]| segs[3].iter().map(|p| p.0).sum::<f32>() / 6.0;
        let (shift_top, shift_bottom) = (top_x(&b) - top_x(&a), bottom_x(&b) - bottom_x(&a));
        // The segment's centre line is half a thickness (5.4 px) below the top.
        assert!((shift_top - (90.0 - 5.4) * 6.0f32.to_radians().tan()).abs() < 0.01, "{shift_top}");
        assert!(shift_bottom > 0.0 && shift_bottom < 0.1 * shift_top);
        // Heights do not change; the widest point moves right by most of the overhang.
        assert!((extreme(&b, f32::max, f32::MIN, |p| p.1) - extreme(&a, f32::max, f32::MIN, |p| p.1)).abs() < 1e-3);
        assert!(extreme(&b, f32::max, f32::MIN, |p| p.0) - extreme(&a, f32::max, f32::MIN, |p| p.0) > 0.5 * slanted.overhang());
    }

    #[test]
    fn the_point_takes_no_width() {
        let style = SegStyle::new(90.0);
        let range = |segs: &[Vec<Pt>]| {
            let xs: Vec<f32> = segs.iter().flatten().map(|p| p.0).collect();
            (xs.iter().copied().fold(f32::MAX, f32::min), xs.iter().copied().fold(f32::MIN, f32::max))
        };
        let (with, without) = (drawn(&style, "26.8"), drawn(&style, "268"));
        let (a, b) = (range(&with), range(&without));
        assert!((a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3);
        // The same three cells in both: the segments of the digits are at the same places.
        let bars: Vec<Vec<Pt>> = with.iter().filter(|p| p.len() == 6).cloned().collect();
        assert_eq!(with.len(), without.len() + 1);
        assert_eq!(bars, without);
        // The point lies between the 6 and the 8, on the baseline.
        let dot = with.iter().find(|p| p.len() == 4).expect("the point");
        let x = dot.iter().map(|p| p.0).sum::<f32>() / 4.0;
        let (six_right, eight_left) = (400.0 - style.extent(1) - style.pitch() + style.width, 400.0 - style.extent(1));
        assert!(x > six_right && x < eight_left, "{six_right} < {x} < {eight_left}");
        assert!(dot.iter().all(|p| p.1 >= 100.0 - 1e-3 && p.1 <= 100.0 + style.thickness + 1e-3));
    }

    #[test]
    fn text_is_right_aligned_and_a_blank_keeps_its_cell() {
        let style = SegStyle::new(90.0);
        let right = |text: &str| drawn(&style, text).iter().flatten().map(|p| p.0).fold(f32::MIN, f32::max);
        // A cell's right edge reaches the 'a' segment's end at the top, a little inside x_right.
        assert!(right("8") <= 400.0 && right("8") > 400.0 - style.thickness);
        assert!((right("8") - right("18")).abs() < 1e-3);
        // "1 8": the blank between keeps the 1 two cells left of the 8.
        let left = |text: &str| drawn(&style, text).iter().flatten().map(|p| p.0).fold(f32::MAX, f32::min);
        assert!((left("1 8") - (left("18") - style.pitch())).abs() < 1e-3);
        // Nothing lies below the baseline or above the cell's height.
        assert!(drawn(&style, "8").iter().flatten().all(|p| p.1 >= 100.0 - 1e-3 && p.1 <= 100.0 + 90.0 + 1e-3));
    }

    #[test]
    fn tips_retreat_from_the_junctions() {
        let style = SegStyle { slant_deg: 0.0, ..SegStyle::new(90.0) };
        let segs = cell(&style, '8', 0.0, 0.0);
        let (a, f) = (&segs[0], &segs[5]);
        // a's left tip and f's top tip retreat from the corner junction by gap / sqrt 2 along their own axes.
        let junction = (style.thickness / 2.0, style.height - style.thickness / 2.0);
        let r = style.gap / std::f32::consts::SQRT_2;
        assert!((a[0].0 - (junction.0 + r)).abs() < 1e-3 && (a[0].1 - junction.1).abs() < 1e-3);
        assert!((f[3].1 - (junction.1 - r)).abs() < 1e-3 && (f[3].0 - junction.0).abs() < 1e-3);
    }
}
