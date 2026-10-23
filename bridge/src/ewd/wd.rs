//! The warning display (WD), the lower part of the EWD (FCOM DSC-31-40-10, p2598-2599, p2632-2637): memos
//! in two columns, the T.O and LDG memos on the left, all others on the right (p2632:35-37).
//! Geometry measured on the T.O memo figure (p2635, 400 dpi: the DU image 1 181 x 1 574 px at (771, 1173),
//! 0.6503 device px per figure px; LDG memo p2636 alike) [measured]: the title at x 42, the items at
//! x 60.5, lines 33.9 px apart from the title's baseline 420 px below the top, a 16.5 px character pitch,
//! a grey separator at x 385 from the engine display down to the last line, the right column at x 399.
//! The ECAM's characters are evenly spaced (the blue items' dots fill to one right edge), so each is set
//! in its own cell; FBW sets them 16 px apart (`FormattedFwcText.tsx:26`, review 016a).
//! The figures show no line between the engine and warning displays (FBW draws one, `style.scss:274-276`).
//! Not drawn yet: alerts, procedures, checklists, limitations, STS and ADV, WD NOT AVAIL (an FWS stream).
use super::*;
use crate::ecam::{memo, Memo, MemoInputs};

const TITLE_X: f32 = 42.3;
const ITEM_X: f32 = 60.5;
const RIGHT_X: f32 = 398.6;
const SEPARATOR_X: f32 = 385.0;
/// The first line's baseline, from the bottom (1024 - 420.1), and the line pitch.
const FIRST_Y: f32 = 603.9;
const PITCH: f32 = 33.93;
/// Character pitch and size (p2635: 19 characters over 483 figure px; cap height 29 figure px over
/// B612's 0.759 em) [measured].
const CHAR: f32 = 16.53;
const SIZE: f32 = 25.0;
/// The separator's grey (p2635: 115 of 255) [measured].
const SEPARATOR: Rgba = [115.0 / 255.0, 115.0 / 255.0, 115.0 / 255.0, 1.0];

/// One line of the warning display.
#[derive(Clone, Debug, PartialEq)]
pub struct WdLine {
    pub text: String,
    pub colour: Rgba,
    /// A memo's title is underlined (p2635).
    pub title: bool,
}

impl Ewd {
    pub(super) fn warning_display(&mut self, cv: &mut dyn Canvas, inp: &EwdInput) {
        let lines = inp.wd_left.len().max(inp.wd_right.len());
        if lines == 0 {
            return;
        }
        let y = |k: usize| FIRST_Y - PITCH * k as f32;
        // From the engine display's lower edge to 5 px under the last line (p2635) [measured].
        cv.lines(SEPARATOR, 2.5, &[(SEPARATOR_X, ED_BOTTOM), (SEPARATOR_X, y(lines - 1) - 5.2)]);
        for (k, l) in inp.wd_left.iter().enumerate() {
            let x = if l.title { TITLE_X } else { ITEM_X };
            mono(cv, l.colour, x, y(k), &l.text);
            if l.title {
                let w = CHAR * l.text.chars().count() as f32;
                cv.lines(l.colour, 2.0, &[(x, y(k) - 4.5), (x + w, y(k) - 4.5)]);
            }
        }
        for (k, l) in inp.wd_right.iter().enumerate() {
            mono(cv, l.colour, RIGHT_X, y(k), &l.text);
        }
    }
}

/// Text with every character in its own cell, `CHAR` wide, starting at `x`.
fn mono(cv: &mut dyn Canvas, c: Rgba, x: f32, y: f32, s: &str) {
    for (i, ch) in s.chars().enumerate().filter(|(_, ch)| *ch != ' ') {
        cv.text(c, SIZE, x + CHAR * (i as f32 + 0.5), y, ch.encode_utf8(&mut [0; 4]), Just::Center);
    }
}

/// A T.O or LDG memo as warning display lines: the white title, then each item blue until done, then
/// green (p2635-2636).
pub fn memo_lines(m: Memo, items: &MemoInputs) -> Vec<WdLine> {
    let (title, lines) = memo::lines(m, items);
    let mut v = vec![WdLine { text: title.to_owned(), colour: WHITE, title: true }];
    v.extend(lines.into_iter().map(|(blue, green, done)| WdLine {
        text: (if done { green } else { blue }).to_owned(),
        colour: if done { GREEN } else { CYAN },
        title: false,
    }));
    v
}
