//! Heading/track, FCOM DSC-31-20-20-90.
use super::*;

// Heading scale, Y up [measured on p2281 at 400 dpi]. p2281 draws the scales under the sphere 6 px left
// of the aircraft symbol, p2323 under it: centred on the aircraft symbol here.
const HDG_X: f32 = CX;
/// Grey scale 344 px wide between two white end lines, white top line at y 345, bottom at 294.7.
const HDG_HALF_W: f32 = 172.0;
const HDG_TOP: f32 = 345.0;
const HDG_BOT: f32 = 294.7;
/// 10 degree marks 71.15 px apart (mean of 4 intervals).
pub const HDG_PX_PER_DEG: f32 = 7.115;
/// Marks hang from the top line: 20.3 px every 10 degrees, 11.1 px at the 5s.
const HDG_LONG: f32 = 20.3;
const HDG_SHORT: f32 = 11.1;
/// Labels (tens of degrees, "0" for north) top-aligned 24.5 px under the top line; multiples of 30
/// degrees larger (p2281: "9" 20.9 px tall, "8" 17.6 px): B612 Mono 26 and 22.
const HDG_LABEL_TOP: f32 = HDG_TOP - 25.5;
/// Reference line: yellow bar 4.5 px wide from the scale up to y 375.
const HDG_REF_TOP: f32 = 375.0;

impl Pfd {
    /// FCOM DSC-31-20-20-90 (p2323-2326).
    pub(super) fn heading(&mut self, cv: &mut dyn Canvas, inp: &PfdInput) {
        let t = inp.time;
        let (x0, x1) = (HDG_X - HDG_HALF_W, HDG_X + HDG_HALF_W);
        // HDG "appears, instead of the heading scale, when the heading information is not available".
        if self.hdg_flag.visible(inp.heading.is_none(), t) {
            cv.text(RED, 30.0, HDG_X, (HDG_TOP + HDG_BOT) / 2.0 - 11.5, "HDG", Just::Center); // red (p2323); size [inferred]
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
                let size = if tens % 3 == 0 { 26.0 } else { 22.0 };
                cv.text(WHITE, size, x, HDG_LABEL_TOP - 0.77 * size, &tens.to_string(), Just::Center);
            }
            d += 5;
        }
        cv.lines(WHITE, 2.5, &marks);
        // Current track: a green diamond on the scale (p2281: 14 x 20 px, centre 11 px under the top line).
        if let Some(trk) = inp.track {
            let off = ((trk - hdg + 540.0).rem_euclid(360.0) - 180.0) * HDG_PX_PER_DEG;
            if off.abs() < HDG_HALF_W {
                let (x, y) = (HDG_X + off, HDG_TOP - 10.8);
                cv.outline(GREEN, 2.5, &[(x, y + 10.0), (x + 7.0, y), (x, y - 10.0), (x - 7.0, y)]);
            }
        }
        cv.mask_use(false);
        cv.lines(WHITE, 2.5, &[(x0, HDG_TOP), (x1, HDG_TOP), (x0, HDG_TOP), (x0, HDG_BOT), (x1, HDG_TOP), (x1, HDG_BOT)]);
        cv.rect(YELLOW, HDG_X - 2.25, HDG_TOP, HDG_X + 2.25, HDG_REF_TOP);

        // CHECK HDG: "Heading information on both PFDs differs by more than 5 deg." Amber (p2323).
        let disagree = inp.other_heading.is_some_and(|o| ((o - hdg + 540.0).rem_euclid(360.0) - 180.0).abs() > 5.0);
        if self.check_hdg.visible(disagree, t) {
            cv.text(AMBER, 26.0, HDG_X - 30.0, HDG_TOP + 10.0, "CHECK HDG", Just::Right); // position [inferred]
        }
    }
}
