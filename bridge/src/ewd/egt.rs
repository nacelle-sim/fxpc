//! EGT indications (FCOM DSC-70-90-43, p4123-4125): gauge, current EGT, EGT limit, red line, exceedance.
use super::*;

/// EGT red line (p4125: 1 002 deg C) and the takeoff red threshold (p4124: at or above 1 022 deg C, or
/// at or above 1 002 deg C for more than 20 s).
pub(super) const RED_LINE: f32 = 1002.0;
const TAKEOFF_RED: f32 = 1022.0;
const TAKEOFF_RED_S: f64 = 20.0;

/// The EGT scale. The FCOM gives no range; its figures place 621 deg C at 68 deg (p2599), 751 at 45,
/// 870 at 28 and the red arc's start (1 002) at 17 deg (p4124). One line fits all four within 3.5 deg:
/// 148.7 - 0.1346 deg per deg C [measured: least squares]. FBW's scale is 0-1 000 over 180 deg
/// (`fbw-a380x/src/systems/instruments/src/EWD/elements/EGT.tsx:36-39`), which puts the GP7270's red line
/// off the scale; the FCOM wins.
pub(super) fn egt_angle(t: f32) -> f32 {
    (148.7 - 0.1346 * t).clamp(0.0, 180.0)
}

const DIGITS: f32 = 22.0;
/// The EGT value box (p2599, engine 1: x 53.3 to 134.7, y 665 to 695.5) relative to the gauge centre.
const BOX_X: (f32, f32) = (-41.0, 40.4);
const BOX_Y: (f32, f32) = (665.0, 695.5);

impl Ewd {
    pub(super) fn egt_gauge(&mut self, cv: &mut dyn Canvas, inp: &EwdInput, i: usize) {
        let e = &inp.engines[i];
        let c = (THR_X[i] + EGT_DX, EGT_Y);
        let red = egt_angle(RED_LINE);
        // Scale: white arc to the red line, "a red arc appears above the EGT red line" (p4125).
        cv.arc(WHITE, 2.5, c, EGT_R, red, 180.0);
        cv.arc(RED, 4.0, c, EGT_R, 0.0, red);
        cv.lines(RED, 2.5, &[polar(c, EGT_R, red), polar(c, EGT_R - 10.0, red)]);
        // Limit: the amber line "indicates the maximum EGT" (p4124) [inferred: a short radial tick].
        if let Some(lim) = e.egt_limit {
            let a = egt_angle(lim);
            cv.lines(AMBER, 3.0, &[polar(c, EGT_R - 2.0, a), polar(c, EGT_R + 9.0, a)]);
        }
        // Exceedance: "a red mark appears at the highest achieved value" (p4125).
        if let Some(max) = self.engines[i].egt_over {
            let a = egt_angle(max);
            cv.lines(RED, 3.0, &[polar(c, EGT_R - 4.0, a), polar(c, EGT_R + 10.0, a)]);
        }
        let (bx0, bx1) = (c.0 + BOX_X.0, c.0 + BOX_X.1);
        cv.outline(BOX, 2.0, &[(bx0, BOX_Y.0), (bx0, BOX_Y.1), (bx1, BOX_Y.1), (bx1, BOX_Y.0)]);
        let Some(t) = e.egt else {
            unavailable(cv, DIGITS, bx1 - 6.0, BOX_Y.0 + 5.5);
            return;
        };
        let colour = self.egt_colour(inp, i, t);
        // Needle: a short green stroke across the scale (p2599, p4124) [measured].
        cv.lines(colour, 4.0, &[polar(c, EGT_R - 12.0, egt_angle(t)), polar(c, EGT_R + 8.0, egt_angle(t))]);
        cv.text(colour, DIGITS, bx1 - 6.0, BOX_Y.0 + 5.5, &format!("{}", t.round() as i32), Just::Right);
    }

    /// Green; amber above the EGT limit; red above the red line, during takeoff at or above 1 022 deg C
    /// or at or above 1 002 deg C for more than 20 s (p4124).
    pub(super) fn egt_colour(&self, inp: &EwdInput, i: usize, t: f32) -> Rgba {
        let hot_for = self.engines[i].egt_hot_since.map_or(0.0, |s| inp.time - s);
        let red = if inp.takeoff { t >= TAKEOFF_RED || (t >= RED_LINE && hot_for > TAKEOFF_RED_S) } else { t >= RED_LINE };
        if red {
            RED
        } else if inp.engines[i].egt_limit.is_some_and(|l| t > l) {
            AMBER
        } else {
            GREEN
        }
    }
}
