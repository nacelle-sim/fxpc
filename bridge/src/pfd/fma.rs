//! Flight mode annunciator, FCOM DSC-31-20-20-120 (p2345) and DSC-22-FG-80-80 (p623-634): five columns
//! (A/THR, vertical, lateral, approach capability, engagement status) of three lines, and the message
//! line under them. Texts and colours come from the flight guidance (PRIMs, not ported: bench inputs);
//! the FCOM's mode tables give each one's colour (green engaged, cyan armed or a target, white status,
//! magenta constraint, amber warnings [measured: the PDF's text colours, pdftohtml]).
//! Geometry on p2281 [measured]: separators at x 174, 331, 502.5, 650 from y 1021 to 923; B612 Mono 30
//! (cap height 23.3 px) on baselines 32.4, 67.5, 101.5 px from the top; the message line at 136.3.
use super::*;

const SEPS: [f32; 4] = [174.0, 331.0, 502.5, 650.0];
/// Column edges (column 1 starts at the screen edge, 5 ends at it) and text centres (p2281).
const COL_X: [(f32, f32, f32); 5] = [(0.0, 174.0, 81.0), (174.0, 331.0, 251.0), (331.0, 502.5, 416.5),
                                     (502.5, 650.0, 577.0), (650.0, 768.0, 710.0)];
const LINE_Y: [f32; 3] = [H - 32.4, H - 67.5, H - 101.5];
const SIZE: f32 = 30.0;
const MESSAGE_Y: f32 = H - 136.3;

/// One annunciation: its column (1-5; 23 spans columns 2 and 3, as LAND, FLARE, ROLL OUT and the line 3
/// messages do), line (1-3), coloured parts, and a box.
#[derive(Clone, Debug, PartialEq)]
pub struct FmaCell {
    pub col: u8,
    pub line: u8,
    pub parts: Vec<(String, Rgba)>,
    pub boxed: FmaBox,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FmaBox {
    #[default]
    None,
    /// "These messages appear with a permanent white box" (MAN TOGA, MAN FLX, ...).
    White,
    /// A.FLOOR, TOGA LK: "with a flashing amber box"; V/S or FPA not held.
    FlashingAmber,
}

impl FmaCell {
    pub fn new(col: u8, line: u8, parts: &[(&str, Rgba)], boxed: FmaBox) -> Self {
        Self { col, line, parts: parts.iter().map(|(t, c)| (t.to_string(), *c)).collect(), boxed }
    }

    fn text(&self) -> String {
        self.parts.iter().map(|(t, _)| t.as_str()).collect::<Vec<_>>().join(" ")
    }

    fn span(&self) -> (f32, f32, f32) {
        match self.col {
            23 => (COL_X[1].0, COL_X[2].1, (COL_X[1].0 + COL_X[2].1) / 2.0),
            c => COL_X[(c.clamp(1, 5) - 1) as usize],
        }
    }

    /// Whether a change of this annunciation gets the 10 s white box (p623): A/THR and AP/FD mode
    /// engagement (line 1 of columns 1-3), approach capability (column 4 lines 1-2), engagement status
    /// (column 5).
    fn boxes_on_change(&self) -> bool {
        match self.col {
            1 | 2 | 3 | 23 => self.line == 1,
            4 => self.line <= 2,
            5 => true,
            _ => false,
        }
    }
}

/// B612 Mono's advance is 0.65 em.
fn width(s: &str, size: f32) -> f32 {
    0.65 * size * s.chars().count() as f32
}

impl Pfd {
    pub(super) fn fma(&mut self, cv: &mut dyn Canvas, inp: &PfdInput) {
        let t = inp.time;
        let white_line: Rgba = [0.85, 0.85, 0.85, 1.0];
        // The column 2/3 separator breaks where an annunciation spans both columns: it goes with LAND, FLARE
        // and ROLL OUT (line 1; columns 2 and 3 show nothing else then), and stops above a line 3 message
        // [inferred: p2281 has the separators through all three lines, no FCOM figure shows a common mode].
        let mut gaps: Vec<(f32, f32)> = inp.fma.iter().filter(|c| c.col == 23).map(|c| match c.line {
            1 => (0.0, H),
            l => { let y = LINE_Y[(l.clamp(1, 3) - 1) as usize]; (y - 7.0, y + 28.0) }
        }).collect();
        gaps.sort_by(|a, b| b.1.total_cmp(&a.1));
        let mut seps: Vec<Pt> = SEPS.iter().filter(|&&x| x != SEPS[1]).flat_map(|&x| [(x, H - 3.0), (x, H - 101.0)]).collect();
        let mut top = H - 3.0;
        for (lo, hi) in gaps {
            if hi < top { seps.extend([(SEPS[1], top), (SEPS[1], hi)]); }
            top = top.min(lo);
        }
        if top > H - 101.0 { seps.extend([(SEPS[1], top), (SEPS[1], H - 101.0)]); }
        cv.lines(white_line, 2.5, &seps);
        // 10 s white box after a change (p623): remember when each place last changed.
        for cell in &inp.fma {
            let key = (cell.col, cell.line);
            let text = cell.text();
            let changed = self.fma_seen.get(&key).is_none_or(|(old, _)| *old != text);
            if changed {
                let since = if self.fma_seen.is_empty() && t < 1.0 { f64::NEG_INFINITY } else { t };
                self.fma_seen.insert(key, (text, since));
            }
        }
        self.fma_seen.retain(|k, _| inp.fma.iter().any(|c| (c.col, c.line) == *k));
        for cell in &inp.fma {
            let (x0, x1, xc) = cell.span();
            let y = LINE_Y[(cell.line.clamp(1, 3) - 1) as usize];
            // Column 4 line 3 (BARO/RADIO minimum) is smaller on p2281 ("DH 50": 22 px); any text shrinks to
            // fit its column (B612 Mono is wider than the FCOM's font).
            let text = cell.text();
            let nominal = if cell.col == 4 && cell.line == 3 { 22.0 } else { SIZE };
            let size = nominal.min((x1 - x0 - 8.0) / (0.65 * text.chars().count().max(1) as f32));
            let total = width(&text, size);
            let mut x = xc - total / 2.0;
            for (s, c) in &cell.parts {
                cv.text(*c, size, x, y, s, Just::Left);
                x += width(s, size) + width(" ", size);
            }
            // A white box joins the cell under it when that one is boxed too (MAN over TOGA: one box, p624).
            let below = |c: &FmaCell| c.col == cell.col && c.line == cell.line + 1 && c.boxed == cell.boxed;
            let above = |c: &FmaCell| c.col == cell.col && c.line + 1 == cell.line && c.boxed == cell.boxed;
            let wide = inp.fma.iter().filter(|c| c.col == cell.col && c.boxed == cell.boxed
                                                  && (c.line == cell.line || below(c) || above(c)))
                .map(|c| width(&c.text(), size)).fold(total, f32::max);
            let (bx0, bx1) = ((xc - wide / 2.0 - 5.0).max(x0 + 3.0), (xc + wide / 2.0 + 5.0).min(x1 - 3.0));
            let top = if inp.fma.iter().any(above) { y + 28.0 + 7.0 } else { y + 28.0 };
            let bot = if inp.fma.iter().any(below) { y - 7.0 } else { y - 6.0 };
            let frame = [(bx0, bot), (bx0, top), (bx1, top), (bx1, bot)];
            let fresh = self.fma_seen.get(&(cell.col, cell.line)).is_some_and(|(_, s)| t - s < 10.0);
            let joined = inp.fma.iter().any(above) || inp.fma.iter().any(below);
            match cell.boxed {
                FmaBox::White if joined => {
                    // draw the sides and the outer edge only, so the joined boxes read as one
                    cv.lines(WHITE, 2.0, &[(bx0, bot), (bx0, top), (bx1, bot), (bx1, top)]);
                    if !inp.fma.iter().any(above) { cv.lines(WHITE, 2.0, &[(bx0, top), (bx1, top)]); }
                    if !inp.fma.iter().any(below) { cv.lines(WHITE, 2.0, &[(bx0, bot), (bx1, bot)]); }
                }
                FmaBox::White => cv.outline(WHITE, 2.0, &frame),
                // flashing 1 Hz [inferred]
                FmaBox::FlashingAmber if t.fract() < 0.5 => cv.outline(AMBER, 2.0, &frame),
                _ if fresh && cell.boxes_on_change() => cv.outline(WHITE, 2.0, &frame),
                _ => {}
            }
        }
        // The message line under the FMA (e.g. on ground "DISPLAY SYSTEM VERSIONS DISAGREE", p2283).
        if let Some(m) = &inp.fma_message {
            cv.text(m.colour, 31.0, (COL_X[0].0 + COL_X[3].1) / 2.0, MESSAGE_Y, &m.text, Just::Center);
        }
    }
}
