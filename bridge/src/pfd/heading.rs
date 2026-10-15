//! Heading/track, FCOM DSC-31-20-20-90.
use super::*;

// Heading scale, Y up [measured on p2281 at 400 dpi]: centred under the sphere (x 336.3), as on p2323.
const HDG_X: f32 = CX;
/// Grey scale 360.4 px wide between two white end lines, white top line at y 330, bottom at 278.6.
const HDG_HALF_W: f32 = 180.2;
const HDG_TOP: f32 = 330.0;
const HDG_BOT: f32 = 278.6;
/// 10 degree marks 74.56 px apart (mean of 4 intervals).
pub const HDG_PX_PER_DEG: f32 = 7.456;
/// Marks hang from the top line: 20.75 px every 10 degrees, 11.35 px at the 5s.
const HDG_LONG: f32 = 20.75;
const HDG_SHORT: f32 = 11.35;
/// Labels (tens of degrees, "0" for north) top-aligned 26 px under the top line; multiples of 30
/// degrees larger (p2281: "9" 21.4 px tall, "8" 18 px): B612 Mono 26.5 and 22.5.
const HDG_LABEL_TOP: f32 = HDG_TOP - 26.0;
/// Reference line: yellow bar 4.7 px wide from the scale up to y 360.7.
const HDG_REF_TOP: f32 = 360.7;

impl Pfd {
    /// FCOM DSC-31-20-20-90 (p2323-2326).
    pub(super) fn heading(&mut self, cv: &mut dyn Canvas, inp: &PfdInput) {
        let t = inp.time;
        let (x0, x1) = (HDG_X - HDG_HALF_W, HDG_X + HDG_HALF_W);
        // HDG "appears, instead of the heading scale, when the heading information is not available".
        if self.hdg_flag.visible(inp.heading.is_none(), t) {
            cv.text(RED, 30.5, HDG_X, (HDG_TOP + HDG_BOT) / 2.0 - 11.7, "HDG", Just::Center); // red (p2323); size [inferred]
        }
        let Some(hdg) = inp.heading.map(|h| h.rem_euclid(360.0)) else {
            self.check_hdg.visible(false, t);
            return;
        };
        cv.rect(TAPE, x0, HDG_BOT, x1, HDG_TOP);
        cv.mask_begin();
        cv.rect(WHITE, x0, HDG_BOT, x1, HDG_TOP + 1.0);
        cv.mask_end();
        cv.mask_use(true);
        let span = HDG_HALF_W / HDG_PX_PER_DEG + 3.0;
        let mut marks = vec![];
        let mut d = ((hdg - span) / 5.0).ceil() as i32 * 5;
        while (d as f32) <= hdg + span {
            let x = HDG_X + (d as f32 - hdg) * HDG_PX_PER_DEG;
            let ten = d.rem_euclid(10) == 0;
            marks.extend([(x, HDG_TOP), (x, HDG_TOP - if ten { HDG_LONG } else { HDG_SHORT })]);
            if ten {
                let tens = d.rem_euclid(360) / 10;
                let size = if tens % 3 == 0 { 26.5 } else { 22.5 };
                cv.text(WHITE, size, x, HDG_LABEL_TOP - 0.77 * size, &tens.to_string(), Just::Center);
            }
            d += 5;
        }
        cv.lines(WHITE, 2.5, &marks);
        // Current track: a green diamond on the scale (p2281: 14.6 x 20.4 px, centre 11 px under the top line).
        if let Some(trk) = inp.track {
            let off = ((trk - hdg + 540.0).rem_euclid(360.0) - 180.0) * HDG_PX_PER_DEG;
            if off.abs() < HDG_HALF_W {
                let (x, y) = (HDG_X + off, HDG_TOP - 11.0);
                cv.outline(GREEN, 2.5, &[(x, y + 10.2), (x + 7.3, y), (x, y - 10.2), (x - 7.3, y)]);
            }
        }
        // LS course pointer, "when the flight crew selects an approach on the FMS ARRIVAL page" and
        // "presses the LS pb" (p2325): magenta, from 8.5 px under the top line to 4 px above the bottom
        // with a cross bar 39 px down; one bar for a precision approach, two for an NPA [measured: p2325 at
        // 400 dpi, its scale 124 figure px tall for the device's 51.4; p2334 agrees within 3 px].
        let ls = &inp.approach;
        let course_off = ls.course.filter(|_| ls.ls_pb).map(|c| ((c - hdg + 540.0).rem_euclid(360.0) - 180.0) * HDG_PX_PER_DEG);
        if let Some(off) = course_off.filter(|o| o.abs() <= HDG_HALF_W) {
            let x = HDG_X + off;
            let (top, bar, bot) = (HDG_TOP - 8.5, HDG_TOP - 39.0, HDG_BOT + 4.0);
            if ls.precision {
                cv.lines(MAGENTA, 4.0, &[(x, top), (x, bot)]);
            } else {
                cv.lines(MAGENTA, 2.7, &[(x - 2.5, top), (x - 2.5, bot), (x + 2.5, top), (x + 2.5, bot)]);
            }
            cv.lines(MAGENTA, 3.0, &[(x - 9.2, bar), (x + 9.2, bar)]);
        }
        cv.mask_use(false);
        cv.lines(WHITE, 2.5, &[(x0, HDG_TOP), (x1, HDG_TOP), (x0, HDG_TOP), (x0, HDG_BOT), (x1, HDG_TOP), (x1, HDG_BOT)]);
        // Off the scale: "the numerical value appears instead of the symbol on the right (left) side of the
        // heading/track scale", magenta in a white-edged box over the scale's end (p2326) [size and height
        // measured roughly].
        if let Some(off) = course_off.filter(|o| o.abs() > HDG_HALF_W) {
            let xe = if off > 0.0 { x1 } else { x0 };
            let (hw, y0, y1) = (32.0, HDG_BOT + 4.0, HDG_BOT + 40.0);
            cv.rect(BLACK, xe - hw, y0, xe + hw, y1);
            cv.outline(WHITE, 2.0, &[(xe - hw, y0), (xe - hw, y1), (xe + hw, y1), (xe + hw, y0)]);
            let c = ls.course.unwrap_or(0.0).rem_euclid(360.0).round() as i32 % 360;
            cv.text(MAGENTA, 26.5, xe, (y0 + y1) / 2.0 - 26.5 * 0.38, &format!("{c:03}"), Just::Center);
        }
        // Selected heading (track): a cyan triangle on the scale; off it, the value at that side (p2324)
        // [triangle 19 x 16.5 px measured roughly on p2323; place of the value inferred].
        if let Some(sel) = inp.hdg_target {
            let off = ((sel - hdg + 540.0).rem_euclid(360.0) - 180.0) * HDG_PX_PER_DEG;
            if off.abs() <= HDG_HALF_W {
                let x = HDG_X + off;
                cv.outline(CYAN, 2.5, &[(x, HDG_TOP + 1.0), (x - 9.5, HDG_TOP + 17.5), (x + 9.5, HDG_TOP + 17.5)]);
            } else {
                let s = format!("{:03}", sel.rem_euclid(360.0).round() as i32 % 360);
                let (x, j) = if off > 0.0 { (x1 - 4.0, Just::Right) } else { (x0 + 4.0, Just::Left) };
                cv.text(CYAN, 22.5, x, HDG_TOP + 6.0, &s, j);
            }
        }
        cv.rect(YELLOW, HDG_X - 2.35, HDG_TOP, HDG_X + 2.35, HDG_REF_TOP);

        // CHECK HDG: "Heading information on both PFDs differs by more than 5 deg." Amber (p2323).
        let disagree = inp.other_heading.is_some_and(|o| ((o - hdg + 540.0).rem_euclid(360.0) - 180.0).abs() > 5.0);
        if self.check_hdg.visible(disagree, t) {
            cv.text(AMBER, 26.5, HDG_X - 31.4, HDG_TOP + 10.2, "CHECK HDG", Just::Right); // position [inferred]
        }
    }
}
