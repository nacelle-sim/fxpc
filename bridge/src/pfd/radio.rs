//! Radio altitude, FCOM DSC-31-20-20-70 (p2317-2318).
use super::*;

/// Readout: centred under the sphere, baseline at y 450.3. The figures give digits 29.3-30 px tall (p2281
/// "980", p2318 "29", p2329 "60": B612 Mono 38), which looked too big in nacelle-sim's review (2026-10-14):
/// B612 Mono 34, digits 26.4 px.
const RA_Y: f32 = 450.3;
const RA_SIZE: f32 = 34.0;
/// Rising ground: a white line under the aircraft symbol, closer as the radio altitude decreases. The
/// FCOM gives no scale; p2318 shows it 11.5 deg of pitch scale (88 px) below the symbol at 29 ft, so
/// 3.04 px per ft, and it enters the sphere's bottom at about 65 ft [inferred: linear, aircraft frame].
const RISING_PX_PER_FT: f32 = 3.04;

impl Pfd {
    pub(super) fn radio_altitude(&mut self, cv: &mut dyn Canvas, inp: &PfdInput) {
        let t = inp.time;
        // RA: "The three radio altimeters (RA A, RA B, and RA C) are failed" and "The aircraft is below the
        // transition altitude". Red (p2317). Without a transition altitude from the FMS it shows whenever
        // all three have failed [inferred].
        let below_transition = match (inp.transition_alt_ft, inp.altitude.normal()) {
            (Some(ta), Some(a)) => a < ta,
            _ => true,
        };
        if self.ra_flag.visible(inp.ra_failed && below_transition, t) {
            cv.text(RED, 30.5, CX, RA_Y, "RA", Just::Center); // place [inferred: the readout's]
        }
        // "The radio altitude value appears on the PFD, when the aircraft is below 2 500 ft."
        let Some(ra) = inp.radio_alt_ft.filter(|&h| h < 2500.0) else {
            self.dh_flag.visible(false, t);
            return;
        };
        // Green above the minimum + 100 ft (400 ft without a minimum), amber below (p2317).
        let threshold = inp.minimum_ft.map_or(400.0, |m| m + 100.0);
        let col = if ra < threshold { AMBER } else { GREEN };
        // 1 ft steps under 50 ft, 10 ft above [inferred from the figures: "29", "300", "800", "980"].
        let shown = if ra < 50.0 { ra.round() } else { (ra / 10.0).round() * 10.0 } as i32;
        cv.text(col, RA_SIZE, CX, RA_Y, &shown.to_string(), Just::Center);
        // DH "appears above the RA indication, when the aircraft is below the minimum". Amber (p2317).
        let below_min = inp.minimum_ft.is_some_and(|m| ra < m);
        if self.dh_flag.visible(below_min, t) {
            cv.text(AMBER, 30.5, CX, RA_Y + RA_SIZE, "DH", Just::Center); // place [inferred]
        }
        // Rising ground (p2318), clipped to the sphere, turning with the roll.
        let off = ra * RISING_PX_PER_FT;
        if inp.attitude.is_some() && off < 230.0 {
            let roll = inp.attitude.map_or(0.0, |a| a.1);
            cv.mask_begin();
            cv.polygon(WHITE, &attitude::sphere_outline());
            cv.mask_end();
            cv.mask_use(true);
            cv.push();
            cv.rotate(CX, CY, roll);
            cv.lines(WHITE, 2.5, &[(CX - 260.0, CY - off.max(0.0)), (CX + 260.0, CY - off.max(0.0))]);
            cv.pop();
            cv.mask_use(false);
        }
    }
}
