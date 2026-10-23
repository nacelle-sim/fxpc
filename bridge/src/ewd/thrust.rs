//! Forward thrust indications (FCOM DSC-70-90-41, p4119-4121): THR gauge, gray sector, current THR,
//! THR command, trend and transient arcs, thrust lever position, N1.
use super::*;

/// The THR scale: 0 % at the lower left, 10 (100 %) on the right, linear over 221 deg (p2599: the arc
/// runs from 221 deg to 0 deg; THR 62.6 % at 82.5 deg, the formula gives 82.7) [measured].
pub(super) fn thr_angle(thr: f32) -> f32 {
    221.0 - 2.21 * thr.clamp(0.0, 100.0)
}

/// N1 red limit: 111 % (p4121, GP7200), which is also where FBW's Trent N1 dial ends (`N1.tsx:62`).
pub(super) const N1_RED: f32 = 111.0;

/// Digit sizes from the p2599 digit heights over B612's 0.759 em cap height [measured].
pub(super) const THR_DIGITS: f32 = 28.0;
const N1_DIGITS: f32 = 27.0;
const SCALE_LABELS: f32 = 19.0;
/// The THR value box (p2599, engine 1: x 80.0 to 174.3, y 840.1 to 875.0) relative to the gauge centre.
pub(super) const BOX_X: (f32, f32) = (-7.5, 86.5);
pub(super) const BOX_Y: (f32, f32) = (840.0, 875.0);
/// N1 digits' baseline (p2599: 783.4).
const N1_Y: f32 = 783.4;

impl Ewd {
    pub(super) fn thr_gauge(&mut self, cv: &mut dyn Canvas, inp: &EwdInput, i: usize) {
        let e = &inp.engines[i];
        let c = (THR_X[i], THR_Y);
        // Gray sector: idle to TOGA.
        if let Some((lo, hi)) = e.sector {
            sector(cv, c, THR_R - 1.0, thr_angle(hi), thr_angle(lo));
        }
        thr_scale(cv, c);
        // Thrust lever position: blue circle just outside the scale (p2599: 74.6 px from the centre).
        if let Some(l) = e.lever_thr {
            cv.circle(LEVER, 2.0, polar(c, 74.6, thr_angle(l)), 5.2, 12);
        }
        // THR command and transient arcs (A/THR active): green radial line at the command, and four
        // arcs between it and the current THR (p4120) [inferred geometry from the p4119 figure].
        if let (Some(cmd), Some(thr)) = (e.command_thr, e.thr) {
            let a = thr_angle(cmd);
            cv.lines(GREEN, 2.0, &[c, polar(c, THR_R - 3.0, a)]);
            if (cmd - thr).abs() > 1.0 {
                let (b0, b1) = (thr_angle(thr.max(cmd)), thr_angle(thr.min(cmd)));
                for k in 1..=4 {
                    cv.arc(GREEN, 1.5, c, THR_R * 0.2 * k as f32, b0, b1);
                }
            }
        }
        // Current THR: needle and value.
        let (bx0, bx1) = (c.0 + BOX_X.0, c.0 + BOX_X.1);
        cv.outline(BOX, 2.0, &[(bx0, BOX_Y.0), (bx0, BOX_Y.1), (bx1, BOX_Y.1), (bx1, BOX_Y.0)]);
        match e.thr {
            Some(thr) => {
                cv.lines(GREEN, 4.0, &[c, polar(c, THR_R + 5.0, thr_angle(thr))]);
                tenths(cv, GREEN, THR_DIGITS, 0.68, bx1 - 4.0, BOX_Y.0 + 7.5, thr);
            }
            None => unavailable(cv, THR_DIGITS, bx1 - 4.0, BOX_Y.0 + 7.5),
        }
    }

    pub(super) fn n1(&mut self, cv: &mut dyn Canvas, inp: &EwdInput, i: usize) {
        let x = THR_X[i] + 33.0;
        match inp.engines[i].n1 {
            Some(n1) => {
                let c = if n1 > N1_RED { RED } else { GREEN };
                tenths(cv, c, N1_DIGITS, 0.68, x, N1_Y, n1);
            }
            None => unavailable(cv, N1_DIGITS, x, N1_Y),
        }
        // After an exceedance, a red cross right of the value until an engine restart on ground (p4121)
        // [measured on the p4121 figure: about one digit right of the tenths, raised].
        if self.engines[i].n1_over.is_some() {
            let (cx, cy, a) = (x + 12.0, N1_Y + 12.0, 6.0);
            cv.lines(RED, 2.0, &[(cx - a, cy), (cx + a, cy), (cx, cy - a), (cx, cy + a)]);
        }
    }
}

/// The THR scale: white arc, inward ticks at 0, 2.5, 5, 7.5 and 10, labels 0, 5, 10 (p4119) [measured].
pub(super) fn thr_scale(cv: &mut dyn Canvas, c: Pt) {
    cv.arc(WHITE, 2.5, c, THR_R, 0.0, 221.0);
    for k in 0..5 {
        let a = thr_angle(25.0 * k as f32);
        let len = if k % 2 == 0 { 9.0 } else { 7.0 };
        cv.lines(WHITE, 2.5, &[polar(c, THR_R, a), polar(c, THR_R - len, a)]);
    }
    cv.text(WHITE, SCALE_LABELS, c.0 - 33.0, c.1 - 36.0, "0", Just::Center);
    cv.text(WHITE, SCALE_LABELS, c.0 - 13.0, c.1 + 48.0, "5", Just::Center);
    cv.text(WHITE, SCALE_LABELS, c.0 + 47.0, c.1 - 8.5, "10", Just::Center);
}

/// A gray sector between two angles, as a fan of convex slices (Panel Graphics draws convex polygons).
pub(super) fn sector(cv: &mut dyn Canvas, c: Pt, r: f32, a0: f32, a1: f32) {
    let n = ((a1 - a0).abs() / 60.0).ceil().max(1.0) as usize;
    for k in 0..n {
        let (s0, s1) = (a0 + (a1 - a0) * k as f32 / n as f32, a0 + (a1 - a0) * (k + 1) as f32 / n as f32);
        let mut pts = vec![c];
        pts.extend(crate::draw::arc_pts(c, r, s0, s1));
        cv.polygon(SECTOR, &pts);
    }
}
