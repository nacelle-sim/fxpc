//! EGT indications (FCOM DSC-70-90-43, p4123-4125): gauge, current EGT, EGT limit, red line, exceedance.
//! The engine is FBW's Trent 900 (nacelle-sim, 2026-10-22). Both FCOMs describe GP7200 fleets (red line
//! 1 002 deg C, limits 745/865/970 deg C, p4124-4125), so the Trent's values are FBW's
//! (`fbw-a380x/src/systems/instruments/src/EWD/elements/EGT.tsx`, review 016a); how they are shown is the
//! FCOM's (red arc above the red line, the amber limit and when it is hidden, the exceedance mark).
use super::*;

/// EGT red line: red at or above 900 deg C (`EGT.tsx:42`). FBW has no takeoff allowance (the GP7200's
/// 1 022 deg C / 20 s rule, p4124).
pub(super) const RED_LINE: f32 = 900.0;
/// The EGT limit, the amber line: 850 deg C (`EGT.tsx:45, 147`); FBW gives no separate start or relight
/// limit.
pub const LIMIT: f32 = 850.0;

/// The EGT scale: 0 to 1 000 deg C over the half circle (`EGT.tsx:36-39`: FBW's 270 to 90 deg are our 180
/// to 0). It fits the FCOM's figures: 621 deg C at 68.2 deg (p2599: 68), 751 at 44.8 (p4124: 45), the
/// red line at 18 (p4124's red arc starts at 17) [measured].
pub(super) fn egt_angle(t: f32) -> f32 {
    (180.0 - 0.18 * t).clamp(0.0, 180.0)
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
        // Limit: the amber line "indicates the maximum EGT" (p4124) [inferred: a short radial tick]. It does
        // not appear during takeoff, with the thrust reversers selected or in alpha floor (p4125:8-11).
        if let Some(lim) = e.egt_limit.filter(|_| !(inp.takeoff || inp.reversers_selected || inp.alpha_floor)) {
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

    /// Green; amber above the EGT limit where it is shown; red at or above the red line (p4124; values
    /// FBW's Trent: `EGT.tsx:41-49`).
    pub(super) fn egt_colour(&self, inp: &EwdInput, i: usize, t: f32) -> Rgba {
        let limit_shown = !(inp.takeoff || inp.reversers_selected || inp.alpha_floor);
        if t >= RED_LINE {
            RED
        } else if limit_shown && inp.engines[i].egt_limit.is_some_and(|l| t > l) {
            AMBER
        } else {
            GREEN
        }
    }
}
