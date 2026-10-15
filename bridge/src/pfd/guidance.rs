//! Guidance, FCOM DSC-31-20-20-100 (p2327-2331): FD bars and the flight path vector / velocity vector.
//! The FD orders come from the PRIMs and the flying reference from the AFS CP (neither ported: bench
//! inputs); the FPV's flight path angle and drift from FBW's IR.
use super::*;

/// FD bars on p2281: green, 3.4 px wide; the pitch bar 92 px and the roll bar 93.5 px either side of
/// the aircraft symbol [measured]. The orders move them by the pitch scale's px per degree [inferred].
const FD_HALF: f32 = 93.0;

impl Pfd {
    pub(super) fn guidance(&mut self, cv: &mut dyn Canvas, inp: &PfdInput) {
        let t = inp.time;
        let Some((pitch, roll)) = inp.attitude else {
            self.fd_flag.visible(false, t);
            self.fpv_flag.visible(false, t);
            return;
        };
        // "The FD bars no longer appear, if the pitch attitude exceeds 13 deg down or 25 deg up, or the
        // bank angle exceeds 45 deg."
        let declutter = !(-13.0..=25.0).contains(&pitch) || roll.abs() > 45.0;
        if let Some(fd) = inp.fd.filter(|_| !declutter) {
            let any_invalid = fd.pitch.is_none() && fd.pitch_shown || fd.roll.is_none() && fd.roll_shown
                || fd.yaw.is_none() && fd.yaw_shown;
            if self.fd_flag.visible(any_invalid, t) {
                cv.text(RED, 30.0, CX - 120.0, CY + 30.0, "FD", Just::Center); // colour, place [inferred]
            }
            if let (true, Some(p)) = (fd.pitch_shown, fd.pitch) {
                let y = CY + (p * attitude::PX_PER_DEG).clamp(-150.0, 150.0);
                cv.lines(GREEN, 3.4, &[(CX - FD_HALF, y), (CX + FD_HALF, y)]);
            }
            if let (true, Some(r)) = (fd.roll_shown, fd.roll) {
                let x = CX + (r * attitude::PX_PER_DEG).clamp(-150.0, 150.0);
                cv.lines(GREEN, 3.4, &[(x, CY - FD_HALF), (x, CY + FD_HALF)]);
            }
            // Yaw bar: "in RWY, FLARE, and ROLL OUT", a green outlined bar with a pointed top hanging from
            // the aircraft symbol's centre (p2329 at 600 dpi, scaled by the symbol's wings, 0.452 device px
            // per figure px: point at the centre, 5.7 px tall, sides 8.8 px apart at the stroke, 72.6 px
            // long; p2284 agrees on the length, 75 px) [measured]. It moves along the horizon's heading
            // marks: "The yaw scale has markers every 10 deg" (p2285) [scale inferred].
            if let (true, Some(y)) = (fd.yaw_shown, fd.yaw) {
                let x = CX + (y * heading::HDG_PX_PER_DEG).clamp(-120.0, 120.0);
                let (hw, tip, len) = (4.4, 5.7, 72.6);
                cv.outline(GREEN, 2.0, &[(x, CY), (x + hw, CY - tip), (x + hw, CY - len), (x - hw, CY - len), (x - hw, CY - tip)]);
            }
        } else {
            self.fd_flag.visible(false, t);
        }

        // FPV/VV: shown with TRK-FPA, or with HDG-V/S and the VV pb; larger with the FDs off (p2330).
        if !inp.fpv_selected {
            self.fpv_flag.visible(false, t);
            return;
        }
        let Some((fpa, drift)) = inp.fpv else {
            if self.fpv_flag.visible(true, t) {
                cv.text(RED, 30.0, CX + 120.0, CY + 30.0, "FPV", Just::Center); // colour, place [inferred]
            }
            return;
        };
        self.fpv_flag.visible(false, t);
        // The bird sits at the flight path angle on the pitch scale and the drift on the heading scale,
        // in the earth frame (it turns with the horizon) [inferred: as on the p2331 figure].
        let k = if inp.fd.is_some() { 1.0 } else { 1.4 }; // "the size of the symbol increases" [factor inferred]
        cv.push();
        cv.rotate(CX, CY, roll);
        let (x, y) = (CX + drift * heading::HDG_PX_PER_DEG, CY + (fpa - pitch) * attitude::PX_PER_DEG);
        let r = 7.0 * k;
        let ring: Vec<Pt> = (0..16).map(|i| {
            let a = i as f32 * std::f32::consts::TAU / 16.0;
            (x + r * a.cos(), y + r * a.sin())
        }).collect();
        cv.outline(GREEN, 2.5, &ring);
        cv.lines(GREEN, 2.5, &[(x - r, y), (x - r - 13.0 * k, y), (x + r, y), (x + r + 13.0 * k, y), (x, y + r), (x, y + r + 9.0 * k)]);
        cv.pop();
    }
}
