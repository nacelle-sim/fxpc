//! Reverse thrust indications (FCOM DSC-70-90-42, p4121-4123), on the inner engines only: REV, the
//! reverse scale on the THR gauge's lower arc, the gray sector, the current reverse thrust needle and
//! the thrust reverser lever position. Geometry measured on the p4122 figure (400 dpi; gauge radius
//! 149.4 px): the reverse arc at 0.89 of the gauge radius from 222 to 318 deg, joined to the THR arc by a
//! step at each end, a tick at mid-scale, MAX at the lower right [measured]. FBW draws the same scale at
//! 58/64 of its radius over our 220 to 320 deg (`ThrustGauge.tsx:212-216`, review 016a). In reverse the
//! THR value box is not drawn (p4122 shows none).
use super::thrust::{sector, thr_scale};
use super::*;

/// The reverse scale: 0 % (reverse idle) at the lower left, 100 % (MAX) at the lower right.
pub(super) fn rev_angle(pct: f32) -> f32 {
    221.0 + 0.98 * pct.clamp(0.0, 100.0)
}

const REV_R: f32 = THR_R * 0.89;
/// The gray sector, reverse idle to maximum reverse, as % of the maximum: FBW's 2.6 and 0.04 on its
/// 0-3 scale (`ThrustGauge.tsx:441-442`); the FCOM gives its meaning, not its values (p4122).
const SECTOR_PCT: (f32, f32) = (13.3, 98.7);
/// The sector appears after the engine has been at or above reverse idle for more than 1 s (p4122).
const SECTOR_DELAY_S: f64 = 1.0;
/// REV unlocked in flight pulses for 9 s, then remains steady (p4123).
const REV_PULSE_S: f64 = 9.0;
/// The REV box, relative to the gauge centre (p4122: x -0.73 to 0.74, y 0.07 to 0.51 of the radius above
/// the centre) [measured]; FBW's text size 26 (`ThrustGauge.tsx:544-550`).
const REV_BOX: (f32, f32, f32, f32) = (-48.0, 4.6, 48.5, 33.4);
const REV_SIZE: f32 = 26.0;

impl Ewd {
    /// The reverse indications replace the forward ones while the reverser is selected or unlocked.
    pub(super) fn reverse_shown(&self, inp: &EwdInput, i: usize) -> bool {
        inp.engines[i].reverser.is_some_and(|r| r.selected || r.unlocked)
    }

    pub(super) fn reverse_gauge(&mut self, cv: &mut dyn Canvas, inp: &EwdInput, i: usize) {
        let e = &inp.engines[i];
        let Some(r) = e.reverser else { return };
        let c = (THR_X[i], THR_Y);
        let since = self.engines[i].rev_sector_since;
        if since.is_some_and(|s| inp.time - s > SECTOR_DELAY_S) {
            sector(cv, c, REV_R - 1.0, rev_angle(SECTOR_PCT.0), rev_angle(SECTOR_PCT.1));
        }
        thr_scale(cv, c);
        // The reverse arc, its end steps out to the THR arc, the mid-scale tick and MAX.
        cv.arc(WHITE, 2.5, c, REV_R, rev_angle(0.0), rev_angle(100.0));
        for a in [rev_angle(0.0), rev_angle(100.0)] {
            cv.lines(WHITE, 2.5, &[polar(c, REV_R, a), polar(c, THR_R, a)]);
        }
        cv.lines(WHITE, 2.5, &[polar(c, REV_R, rev_angle(50.0)), polar(c, REV_R + 8.0, rev_angle(50.0))]);
        cv.text(WHITE, 19.0, c.0 + 37.0, c.1 - 35.0, "MAX", Just::Center);
        // Thrust reverser lever position: blue circle outside the scale (p4122: 1.12 radii).
        if r.selected {
            cv.circle(LEVER, 2.0, polar(c, THR_R * 1.12, rev_angle(r.lever)), 5.2, 12);
        }
        if e.running {
            cv.lines(GREEN, 4.0, &[c, polar(c, REV_R + 5.0, rev_angle(r.thr))]);
        }
        self.rev_text(cv, inp, i, r, c);
    }

    /// REV n: green on ground with the reverse mode selected; amber with the lever in REV and the reverse
    /// mode not available (here: not yet deployed) [inferred], and when unlocked in flight, pulsing
    /// for 9 s (p4123). FBW: amber until deployed, green once deployed (`ThrustGauge.tsx:544-550`).
    fn rev_text(&mut self, cv: &mut dyn Canvas, inp: &EwdInput, i: usize, r: Reverser, c: Pt) {
        let in_flight_unlocked = !inp.on_ground && r.unlocked;
        let level = self.engines[i].rev_pulse.level(in_flight_unlocked, inp.time, REV_PULSE_S).unwrap_or(1.0);
        let colour = if inp.on_ground && r.selected && r.deployed { GREEN } else { dim(AMBER, level) };
        let (x0, y0, x1, y1) = REV_BOX;
        cv.outline(BOX, 2.0, &[(c.0 + x0, c.1 + y0), (c.0 + x0, c.1 + y1), (c.0 + x1, c.1 + y1), (c.0 + x1, c.1 + y0)]);
        cv.text(colour, REV_SIZE, c.0, c.1 + y0 + 6.0, &format!("REV {}", i + 1), Just::Center);
    }
}
