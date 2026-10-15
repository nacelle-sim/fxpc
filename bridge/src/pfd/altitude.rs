//! Altitude, FCOM DSC-31-20-20-50.
use super::*;

// Altitude scale, Y up [measured on p2281 at 400 dpi unless noted].
const ALT_REF_Y: f32 = REF_Y;
/// Grey scale x 576.5-641, white closing lines 207.5 px above and below the reference out to x 672.
const ALT_X0: f32 = 576.5;
const ALT_X1: f32 = 641.0;
const ALT_HALF: f32 = 207.5;
const ALT_LINE_X1: f32 = 672.0;
/// 100 ft marks 36.87 px apart (1500 and 1000 ft labels 184.3 px apart), from x 629.5 to the edge.
pub const ALT_PX_PER_FT: f32 = 0.36866;
const ALT_TICK_X0: f32 = 629.5;
/// Labels every 500 ft in hundreds (">015"): a white chevron, then B612 Mono 24.5 right-aligned at x 621.6.
const ALT_LABEL_X: f32 = 621.6;
/// Current altitude window (yellow, black inside): a band 21.6 px above and below the reference across
/// the scale, open on the left, and a drum box x 639.8-682.9, 33.7 px above and below.
const ALT_BAND: f32 = 21.6;
const ALT_BOX_X0: f32 = 639.8;
const ALT_BOX_X1: f32 = 682.9;
const ALT_BOX: f32 = 33.7;
/// Thousands and hundreds: B612 Mono 29.5 right-aligned at x 647.2, baseline 10.6 px under the reference;
/// the tens drum: B612 Mono 23.5 right-aligned at x 682, rows 22.3 px apart per 20 ft.
const ALT_DRUM_PX_PER_FT: f32 = 22.28 / 20.0;

/// Altitude alert, FCOM DSC-31-20-20-60 (p2313-2315) and the current altitude's entries in -50
/// (p2306-2307). On the aircraft the ECAM generates it (with the C chord, a sound for M7); FBW's A380 FWS
/// is not ported (msfs-sdk, docs/10 row 13), so the PFD applies the FCOM's rule itself as a stand-in.
#[derive(Default)]
pub(super) struct AltAlert {
    /// The selected altitude the state below belongs to.
    target: Option<f32>,
    /// Within 200 ft of that altitude since it was selected, so leaving it is a deviation [inferred:
    /// "when the aircraft significantly deviates from the selected altitude", p2313].
    reached: bool,
    deviating: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum AltAlertShown {
    None,
    /// "The altitude frame pulses in yellow"
    Pulse,
    /// "... or flashes in amber"
    Flash,
}

impl AltAlert {
    /// `selected`: the AFS CP's selected altitude; `vs`: vertical speed (ft/min) for whether the difference
    /// decreases or increases; `inhibit`: AP engaged ("in manual flight"), glideslope captured, gear down
    /// locked (p2314-2315; its other cases, gear selected down with the slats extended and the AP/FD TCAS
    /// mode, have no data yet).
    pub(super) fn update(&mut self, alt: f32, selected: Option<f32>, vs: Option<f32>, inhibit: bool) -> AltAlertShown {
        // "The altitude frame stops pulsing (flashing), when the flight crew selects a new altitude target."
        if selected.map(f32::round) != self.target.map(f32::round) {
            *self = Self { target: selected, ..Self::default() };
        }
        let Some(sel) = selected else { return AltAlertShown::None };
        let diff = (alt - sel).abs();
        if diff <= 200.0 {
            self.reached = true;
            self.deviating = false;
        }
        // The difference decreases while the vertical speed points at the selected altitude.
        let closing = vs.map(|v| v * (sel - alt) > 0.0);
        // Flashes when the difference "increases" and "is above 200 ft" (p2307); held until back within
        // 200 ft or a new selection [inferred], so that a level-off away from it keeps flashing.
        if self.reached && diff > 200.0 && closing == Some(false) {
            self.deviating = true;
        }
        if inhibit {
            AltAlertShown::None
        } else if self.deviating {
            AltAlertShown::Flash
        } else if closing == Some(true) && diff > 200.0 && diff <= 750.0 {
            // Pulses when the difference "decreases" and "is between 200 ft and 750 ft" (p2306).
            AltAlertShown::Pulse
        } else {
            AltAlertShown::None
        }
    }
}

impl Pfd {
    /// FCOM DSC-31-20-20-50 (p2305-2311).
    pub(super) fn altitude(&mut self, cv: &mut dyn Canvas, inp: &PfdInput) {
        let t = inp.time;
        let r = ALT_REF_Y;
        // Barometric reference under the scale (p2281: "QNH" white, setting cyan; p2305: "STD" cyan in
        // a yellow box). hPa only for now [inferred: the inHg choice is the EFIS CP's].
        match inp.baro {
            Some(Baro::Qnh(hpa)) => {
                cv.text(WHITE, 22.5, 579.0, 370.1, "QNH", Just::Left);
                cv.text(CYAN, 22.5, 692.6, 370.1, &format!("{}", hpa.round() as i32), Just::Right);
            }
            Some(Baro::Std) => {
                let xc = (ALT_X0 + ALT_LINE_X1) / 2.0;
                cv.outline(YELLOW, 2.0, &[(xc - 27.2, 363.7), (xc - 27.2, 393.4), (xc + 27.2, 393.4), (xc + 27.2, 363.7)]);
                cv.text(CYAN, 22.5, xc, 370.1, "STD", Just::Center); // box size [measured roughly: p2305]
            }
            None => {}
        }
        // ALT "appears, instead of the altitude scale, when the altitude data, with the reference selected
        // on the AFS CP, is not available". Red (p2305); size [inferred].
        let alt = match inp.altitude {
            Adr::Normal(a) => Some(a),
            _ => None,
        };
        if self.alt_flag.visible(alt.is_none(), t) {
            cv.text(RED, 30.5, (ALT_X0 + ALT_X1) / 2.0, r - 11.7, "ALT", Just::Center);
        }
        let Some(a) = alt else {
            self.check_alt.visible(false, t);
            return;
        };

        let (top, bot) = (r + ALT_HALF, r - ALT_HALF);
        cv.rect(TAPE, ALT_X0, bot, ALT_X1, top);
        cv.mask_begin();
        cv.rect(WHITE, ALT_X0 - 14.7, bot, ALT_X1 + 1.0, top);
        cv.mask_end();
        cv.mask_use(true);
        let span = ALT_HALF / ALT_PX_PER_FT + 300.0;
        let mut marks = vec![];
        let mut h = ((a - span) / 100.0).ceil() as i32 * 100;
        while (h as f32) <= a + span {
            let y = r + (h as f32 - a) * ALT_PX_PER_FT;
            marks.extend([(ALT_TICK_X0, y), (ALT_X1, y)]);
            if h % 500 == 0 {
                cv.text(WHITE, 24.5, ALT_LABEL_X, y - 24.5 * 0.385, &format!("{:03}", (h / 100).abs()), Just::Right);
                cv.strip(WHITE, 2.0, &[(564.5, y + 5.6), (570.8, y), (564.5, y - 5.6)]); // the ">" (p2281)
            }
            h += 100;
        }
        cv.lines(WHITE, 2.5, &marks);
        cv.mask_use(false);
        cv.lines(WHITE, 2.5, &[(ALT_X0, top), (ALT_LINE_X1, top), (ALT_X0, bot), (ALT_LINE_X1, bot)]);

        // Altitude target (p2307-2308): cyan when selected on the AFS CP, magenta for an FMS constraint;
        // on the scale a bracket with a notch at the scale's left edge (45 px tall), off it the value above
        // or below the scale ("FL 100" on STD) [sizes measured roughly on p2308, p2281's "3000"].
        if let Some((target, kind)) = inp.alt_target {
            let y = r + (target - a) * ALT_PX_PER_FT;
            let c = kind.colour();
            if (y - r).abs() <= ALT_HALF {
                let (x0, x1) = (ALT_X0 - 7.0, ALT_X0 + 2.0);
                cv.strip(c, 2.5, &[(x1, y + 22.5), (x0, y + 22.5), (x0, y + 6.0), (x0 + 6.0, y), (x0, y - 6.0),
                                   (x0, y - 22.5), (x1, y - 22.5)]);
            } else {
                let s = if inp.baro == Some(Baro::Std) { format!("FL {:03}", (target / 100.0).round() as i32) }
                        else { format!("{}", target.round() as i32) };
                let yy = if y > r { top + 4.0 } else { bot - 27.0 };
                cv.text(c, 28.0, 614.8, yy, &s, Just::Center);
            }
        }

        // Ground reference: a red ribbon right of the scale from the ground (altitude minus radio
        // altitude) down, below 570 ft radio altitude (p2310; place and width [measured roughly: p2305]).
        if let Some(ra) = inp.radio_alt_ft.filter(|&h| h < 570.0) {
            let ground = (r - ra * ALT_PX_PER_FT).max(bot);
            if ground > bot {
                cv.rect(RED, ALT_X1 + 1.0, bot, ALT_X1 + 14.7, ground);
            }
        }

        // Current altitude window and digits. The altitude alert (p2313 figures) pulses the yellow frame or
        // turns it amber and flashes it. Pulsing: the frame alternates between its normal and double width,
        // 1 Hz; flashing: 1 Hz, as the flags [both inferred: the FCOM gives no rate or form].
        let selected = inp.alt_target.filter(|&(_, k)| k == Target::Selected).map(|(v, _)| v);
        let inhibit = inp.ap_engaged || inp.gs_captured || inp.gear_downlocked;
        let alert = self.alt_alert.update(a, selected, inp.vs.map(|(v, _)| v), inhibit);
        let phase = t.fract() < 0.5;
        cv.rect(BLACK, ALT_X0, r - ALT_BAND, ALT_BOX_X0, r + ALT_BAND);
        cv.rect(BLACK, ALT_BOX_X0, r - ALT_BOX, ALT_BOX_X1, r + ALT_BOX);
        let frame = match alert {
            AltAlertShown::None => Some((YELLOW, 2.5)),
            AltAlertShown::Pulse => Some((YELLOW, if phase { 5.0 } else { 2.5 })),
            AltAlertShown::Flash => phase.then_some((AMBER, 2.5)),
        };
        if let Some((c, w)) = frame {
            cv.strip(c, w, &[(ALT_X0, r + ALT_BAND), (ALT_BOX_X0, r + ALT_BAND), (ALT_BOX_X0, r + ALT_BOX),
                             (ALT_BOX_X1, r + ALT_BOX), (ALT_BOX_X1, r - ALT_BOX), (ALT_BOX_X0, r - ALT_BOX),
                             (ALT_BOX_X0, r - ALT_BAND), (ALT_X0, r - ALT_BAND)]);
        }
        let hundreds = (a.abs() / 100.0).floor() as i32;
        cv.text(GREEN, 29.5, 647.2, r - 10.6, &hundreds.to_string(), Just::Right);
        // The drum shows the tens in 20 ft steps, rolling with the altitude (p2281: 40/20/00 at 1320 ft;
        // p2307: 40/60/80 at a negative altitude, the drum turning the other way).
        cv.mask_begin();
        cv.rect(WHITE, ALT_BOX_X0, r - ALT_BOX + 1.5, ALT_BOX_X1, r + ALT_BOX - 1.5);
        cv.mask_end();
        cv.mask_use(true);
        let k0 = (a / 20.0).floor() as i32;
        for k in k0 - 2..=k0 + 3 {
            let v = k * 20;
            let y = r + (v as f32 - a) * ALT_DRUM_PX_PER_FT;
            cv.text(GREEN, 23.5, 682.0, y - 23.5 * 0.385, &format!("{:02}", v.abs() % 100), Just::Right);
        }
        cv.mask_use(false);
        // "The current altitude is negative": NEG in white letters down the window's left (p2307)
        // [place measured roughly].
        if a < 0.0 {
            for (i, ch) in ["N", "E", "G"].iter().enumerate() {
                cv.text(WHITE, 24.5, 588.1, r + 24.5 - 24.5 * i as f32 - 9.4, ch, Just::Center);
            }
        }

        // CHECK ALT: "the barometric reference selected by the Captain is the same as the barometric
        // reference selected by the First Officer" (other_altitude is given only then) and the PFDs differ
        // by more than 250 ft on QNH or 500 ft on STD. Amber letters down the scale's right side (p2306)
        // [place inferred: above the window].
        let limit = if inp.baro == Some(Baro::Std) { 500.0 } else { 250.0 };
        let disagree = inp.other_altitude.is_some_and(|o| (o - a).abs() > limit);
        if self.check_alt.visible(disagree, t) {
            for (i, ch) in "CHECKALT".chars().enumerate() {
                let x = if i < 5 { ALT_X1 + 14.7 } else { ALT_X1 + 31.4 };
                cv.text(AMBER, 24.5, x, r + 200.3 - 21.5 * i as f32 - 9.4, &ch.to_string(), Just::Center);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{AltAlert, AltAlertShown::*};

    /// Climb to FL100 selected, level off, then drift away and come back (FCOM p2306-2307, p2313-2314).
    #[test]
    fn alert_follows_the_fcom() {
        let mut a = AltAlert::default();
        let sel = Some(10_000.0);
        assert_eq!(a.update(9_000.0, sel, Some(1500.0), false), None); // 1000 ft away
        assert_eq!(a.update(9_400.0, sel, Some(1500.0), false), Pulse); // 600 ft, closing
        assert_eq!(a.update(9_400.0, sel, Some(-500.0), false), None); // 600 ft, moving away before reaching it
        assert_eq!(a.update(9_850.0, sel, Some(500.0), false), None); // within 200 ft: reached
        assert_eq!(a.update(10_150.0, sel, Some(300.0), false), None); // 150 ft over
        assert_eq!(a.update(10_250.0, sel, Some(300.0), false), Flash); // deviating beyond 200 ft
        assert_eq!(a.update(10_250.0, sel, Some(0.0), false), Flash); // held while level away from it
        assert_eq!(a.update(10_220.0, sel, Some(-300.0), false), Flash); // returning, still beyond 200 ft
        assert_eq!(a.update(10_150.0, sel, Some(-300.0), false), None); // back within 200 ft
        assert_eq!(a.update(10_250.0, sel, Some(300.0), true), None); // inhibited (AP, G/S, gear)
        // A new selection stops the alert and needs reaching again before a deviation.
        assert_eq!(a.update(10_300.0, Some(12_000.0), Some(300.0), false), None);
        assert_eq!(a.update(10_300.0, Some(10_000.0), Some(300.0), false), None);
    }
}
