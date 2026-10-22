//! Engine display in DEGRADED mode (FCOM DSC-70-90-50, p4125-4127): when the FADEC loses an air data
//! parameter it needs for THR (P0, PT or TAT; DSC-70-20-40, p4069), the N1 gauge replaces the THR gauge.
//! THR shows as amber THR XX under an amber arc, with the N1 gauge below it in the N1 line, as on the
//! p4125 figure and as FBW lays it out (`ThrustGauge.tsx:228-249`, `N1.tsx:106-251`; review 016a).
//! Drawn: current N1 (needle and value), the scale, the N1 red line and its red arc, N1 MAX, the N1
//! exceedance mark, the thrust lever position (not with the reversers selected, p4126).
//! Not drawn, for want of data: N1 command, trend and transient arcs (A/THR not ported), the degraded
//! accuracy strike (an FWS alert).
use super::thrust::{BOX_X, BOX_Y, N1_RED, THR_DIGITS};
use super::*;

/// The N1 gauge's centre height: the N1 line, high enough for its value box to clear the EGT gauge
/// [inferred: the p4125 figure's dial-to-arc spacing, in the EWD's own layout].
const N1_GAUGE_Y: f32 = 810.0;

/// The degraded N1 scale, measured on the p4126 figure (400 dpi, gauge radius 148.9 px): ticks at 20,
/// 40, 60, 80 and 100 % at 215.5, 164.2, 112.7, 61.5 and 10.5 deg, labels 2, 6 and 10, the red arc from
/// 7.7 deg to the end of the scale at 0 deg [measured]. The red line is 111 % (p4127), so 100-111 %
/// takes 10.5 to 7.7 deg and the red arc covers what lies above it [inferred: the figure's scale is
/// linear only to 100 %]. FBW: 20-111 % over 220 deg, red arc over its last 24 deg (`N1.tsx:58-62,
/// 145-150`).
pub(super) fn n1_angle(n1: f32) -> f32 {
    let n = n1.clamp(20.0, 120.0);
    if n <= 100.0 {
        215.5 - (n - 20.0) * 2.5625
    } else if n <= N1_RED {
        10.5 - (n - 100.0) * (2.8 / 11.0)
    } else {
        RED_START - (n - N1_RED) * (RED_START / 9.0)
    }
}

const RED_START: f32 = 7.7;

impl Ewd {
    pub(super) fn degraded(&mut self, cv: &mut dyn Canvas, inp: &EwdInput, i: usize) {
        let e = &inp.engines[i];
        let c = (THR_X[i], N1_GAUGE_Y);
        // THR XX under an amber arc (p4125: arc radius 97 device px from 57 to 123 deg, "THR" and "XX"
        // either side of the centre, baseline 108 px above it) [measured].
        cv.arc(AMBER, 2.5, c, 97.0, 57.0, 123.0);
        cv.text(AMBER, THR_DIGITS, c.0 - 23.0, c.1 + 108.0, "THR", Just::Center);
        cv.text(AMBER, THR_DIGITS, c.0 + 36.0, c.1 + 108.0, "XX", Just::Center);
        // Scale.
        // The red line: a thick red bar at the end of the scale (p4126: 0.94 to 1.02 radii) [measured].
        cv.arc(WHITE, 2.5, c, THR_R, RED_START, 219.0);
        cv.ring(RED, c, THR_R * 0.94, THR_R * 1.02, 0.0, RED_START);
        for k in 0..5 {
            let a = n1_angle(20.0 + 20.0 * k as f32);
            let len = if k % 2 == 0 { 9.0 } else { 7.0 };
            cv.lines(WHITE, 2.5, &[polar(c, THR_R, a), polar(c, THR_R - len, a)]);
        }
        for (n1, label) in [(20.0, "2"), (60.0, "6"), (100.0, "10")] {
            let (x, y) = polar(c, THR_R * 0.74, n1_angle(n1));
            cv.text(WHITE, 19.0, x, y - 7.0, label, Just::Center);
        }
        // N1 MAX: an amber wedge pointing at the scale (p4126-4127: 1.02 to 1.11 radii) [measured].
        if let Some(max) = e.n1_max {
            let a = n1_angle(max);
            cv.polygon(AMBER, &[polar(c, THR_R + 1.0, a), polar(c, THR_R * 1.12, a - 4.0), polar(c, THR_R * 1.12, a + 4.0)]);
        }
        // Exceedance: "a red mark appears at the highest achieved value" (p4127).
        if let Some(max) = self.engines[i].n1_over {
            let a = n1_angle(max);
            cv.lines(RED, 3.0, &[polar(c, THR_R - 4.0, a), polar(c, THR_R + 10.0, a)]);
        }
        let reversers = e.reverser.is_some_and(|r| r.selected);
        if let (Some(l), false) = (e.lever_n1, reversers) {
            cv.circle(LEVER, 2.0, polar(c, 74.6, n1_angle(l)), 5.2, 12);
        }
        // Current N1: needle and value, in the THR gauge's value box position.
        let (bx0, bx1) = (c.0 + BOX_X.0, c.0 + BOX_X.1);
        let (by0, by1) = (c.1 + BOX_Y.0 - THR_Y, c.1 + BOX_Y.1 - THR_Y);
        cv.outline(BOX, 2.0, &[(bx0, by0), (bx0, by1), (bx1, by1), (bx1, by0)]);
        match e.n1 {
            Some(n1) => {
                let colour = if n1 > N1_RED { RED } else { GREEN };
                cv.lines(colour, 4.0, &[c, polar(c, THR_R + 5.0, n1_angle(n1))]);
                tenths(cv, colour, THR_DIGITS, 0.68, bx1 - 4.0, by0 + 7.5, n1);
            }
            None => unavailable(cv, THR_DIGITS, bx1 - 4.0, by0 + 7.5),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn degraded_scale_matches_the_p4126_figure() {
        // The tick angles measured on the figure (1 deg bins, so within 0.5 deg), and the 84.7 % needle at
        // 50.4 deg (p4126).
        for (n1, deg) in [(20.0, 215.5), (40.0, 164.2), (60.0, 112.7), (80.0, 61.5), (100.0, 10.5)] {
            assert!((n1_angle(n1) - deg).abs() < 0.5, "{n1}");
        }
        assert!((n1_angle(84.7) - 50.4).abs() < 1.5);
        assert!((n1_angle(N1_RED) - RED_START).abs() < 1e-4);
        assert_eq!(n1_angle(130.0), 0.0);
    }
}
