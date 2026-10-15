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
        // Backup altitude scale: "based on GPS altitude information" (p3186).
        let backup = inp.backup();
        let alt = if backup {
            inp.gps_alt_ft
        } else {
            match inp.altitude {
                Adr::Normal(a) => Some(a),
                _ => None,
            }
        };
        // Barometric reference under the scale (p2281: "QNH" white, setting cyan; p2305: "STD" cyan in
        // a yellow box). hPa only for now [inferred: the inHg choice is the EFIS CP's]. It flashes with QNH
        // in the climb phase above the transition altitude, or STD in the approach phase below the
        // transition level; without them from the FMS, "the default ... is automatically set to 2 500 ft
        // radio altitude" (p2310). 1 Hz [inferred].
        let above = |level: Option<f32>| match (level, alt, inp.radio_alt_ft) {
            (Some(l), Some(a), _) => Some(a > l),
            (None, _, Some(h)) => Some(h > 2500.0),
            (None, _, None) => Some(true), // radio altimeters out of range: above 2 500 ft
            _ => None,
        };
        let transition = match (inp.baro, inp.fms_phase) {
            (Some(Baro::Qnh(_)), FmsPhase::Climb) => above(inp.transition_alt_ft) == Some(true),
            (Some(Baro::Std), FmsPhase::Approach) => above(inp.transition_level_ft) == Some(false),
            _ => false,
        };
        let baro = if backup || transition && t.fract() >= 0.5 { None } else { inp.baro };
        if backup {
            cv.text(WHITE, 22.5, 579.0, 370.1, "GPS ALT", Just::Left); // in place of the reference (p2348)
        }
        match baro {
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
        // Landing elevation: the scale turns ground-coloured from the destination's elevation down (p2309,
        // p2311 figures), with QNH, "in final approach, or on ground, with a ground speed above 80 kt", and
        // within 570 ft.
        let final_or_roll = inp.fms_phase == FmsPhase::Approach || inp.on_ground && inp.ground_speed_kt.is_some_and(|g| g > 80.0);
        if let (Some(Baro::Qnh(_)), true, Some(elev)) = (inp.baro, final_or_roll, inp.landing_elev_ft) {
            if (elev - a).abs() < 570.0 {
                cv.rect(GROUND, ALT_X0, bot, ALT_X1, (r + (elev - a) * ALT_PX_PER_FT).min(top));
            }
        }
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
        // V/DEV: "the altitude of the theoretical vertical profile of the FMS", a green dot on the scale's
        // left edge; beyond 540 ft it "remains at the range limit" (p2309; dot 22 % of the scale's width).
        if let Some(dev) = inp.vdev_ft {
            let y = r + dev.clamp(-540.0, 540.0) * ALT_PX_PER_FT;
            let dot: Vec<Pt> = (0..12).map(|i| {
                let k = i as f32 * std::f32::consts::TAU / 12.0;
                (ALT_X0 + 7.0 * k.cos(), y + 7.0 * k.sin())
            }).collect();
            cv.polygon(GREEN, &dot);
        }
        cv.mask_use(false);
        cv.lines(WHITE, 2.5, &[(ALT_X0, top), (ALT_LINE_X1, top), (ALT_X0, bot), (ALT_LINE_X1, bot)]);
        // MDA (MDH): an amber bar from the marks out past the scale's edge, "when the difference between
        // the current aircraft altitude and the MDA (MDH) is less than 570 ft" (p2309; size measured
        // roughly on p2309 and p2311).
        if let Some(mda) = inp.mda_ft.filter(|&m| (m - a).abs() < 570.0) {
            let y = r + (mda - a) * ALT_PX_PER_FT;
            if (y - r).abs() <= ALT_HALF {
                cv.lines(AMBER, 3.5, &[(ALT_TICK_X0, y), (ALT_X1 + 13.0, y)]);
            }
        }
        // NPA at or below the MDA: the current altitude's digits turn amber (p2307), as its meter readout
        // (p2311).
        let below_mda = inp.npa && inp.mda_ft.is_some_and(|m| a <= m);
        let digits = if below_mda { AMBER } else { GREEN };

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

        // ALT SEL: "Appears, when the following information cannot be displayed": the AFS CP or FCU backup
        // selected altitude, the FMS constraint. Red (the PDF's text colour), where the target's value goes
        // above the scale [place inferred]; flashes for 9 s.
        if self.alt_sel_flag.visible(inp.alt_sel_lost, t) {
            cv.text(RED, 26.0, 614.8, top + 4.0, "ALT SEL", Just::Center);
        }
        // METER pb (p2310-2311): the selected altitude in metres, cyan, left of the target's value above the
        // scale, and the current altitude in metres, green ("M" cyan) in a yellow box under the barometric
        // reference; both to 10 m (the figure: 2 500 ft as "760 M") [places and sizes measured roughly].
        if inp.meter {
            if let Some((target, _)) = inp.alt_target {
                let m = (target * 0.3048 / 10.0).round() as i32 * 10;
                cv.text(CYAN, 24.0, 571.0, top + 4.0, &format!("{m} M"), Just::Right);
            }
            let (x0, x1, y0, y1) = (576.0, 697.0, 325.5, 356.8);
            cv.rect(BLACK, x0, y0, x1, y1);
            cv.outline(YELLOW, 2.0, &[(x0, y0), (x0, y1), (x1, y1), (x1, y0)]);
            let m = (a * 0.3048 / 10.0).round() as i32 * 10;
            cv.text(digits, 26.0, x1 - 30.0, y0 + 5.5, &m.to_string(), Just::Right);
            cv.text(CYAN, 26.0, x1 - 6.0, y0 + 5.5, "M", Just::Right);
            if backup {
                // The metres' last two digits dashed too (p2348, p2311).
                let (xa, xb, yc) = (x1 - 30.0 - 2.0 * 0.6 * 26.0, x1 - 30.0, y0 + 5.5 + 10.0);
                cv.lines(AMBER, 2.0, &[(xa, yc + 3.0), (xb, yc + 3.0), (xa, yc - 3.0), (xb, yc - 3.0)]);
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
        // GPS altitude: the window rests on whole hundreds, its tens being dashed (p2348: 22 with 20/00/80)
        // [inferred].
        let aw = if backup { (a / 100.0).round() * 100.0 } else { a };
        let hundreds = (aw.abs() / 100.0).floor() as i32;
        cv.text(digits, 29.5, 647.2, r - 10.6, &hundreds.to_string(), Just::Right);
        // The drum shows the tens in 20 ft steps, rolling with the altitude (p2281: 40/20/00 at 1320 ft;
        // p2307: 40/60/80 at a negative altitude, the drum turning the other way).
        cv.mask_begin();
        cv.rect(WHITE, ALT_BOX_X0, r - ALT_BOX + 1.5, ALT_BOX_X1, r + ALT_BOX - 1.5);
        cv.mask_end();
        cv.mask_use(true);
        let k0 = (aw / 20.0).floor() as i32;
        for k in k0 - 2..=k0 + 3 {
            let v = k * 20;
            let y = r + (v as f32 - aw) * ALT_DRUM_PX_PER_FT;
            cv.text(digits, 23.5, 682.0, y - 23.5 * 0.385, &format!("{:02}", v.abs() % 100), Just::Right);
        }
        cv.mask_use(false);
        // GPS altitude: "Due to GPS altitude imprecision the 2 last digits are dashed": two amber lines
        // through the drum's middle row, and "GPS" in white right of the window (p2348) [measured roughly].
        if backup {
            cv.lines(AMBER, 2.5, &[(ALT_BOX_X0 + 6.0, r + 3.5), (ALT_BOX_X1 - 2.0, r + 3.5),
                                   (ALT_BOX_X0 + 6.0, r - 3.5), (ALT_BOX_X1 - 2.0, r - 3.5)]);
            cv.text(WHITE, 29.0, 693.0, r - 8.0, "GPS", Just::Left);
        }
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
        let disagree = !backup && inp.other_altitude.is_some_and(|o| (o - a).abs() > limit);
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
