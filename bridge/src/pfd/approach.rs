//! Approach guidance, FCOM DSC-31-20-20-110 (p2333-2343): LOC/G/S and FLS deviation scales, their
//! flags, LS information, marker beacons and LS reminders. The LS course pointer on the heading scale
//! (DSC-31-20-20-90) is drawn in heading.rs. The MMR, DME, FMS and EFIS CP are not ported: bench inputs.
//!
//! Geometry from the section's figures at 400 dpi (p2334 ILS, p2338 FLS, p2342 LOC with F-G/S, p2343
//! LOC B/C), scaled to the device by the aircraft symbol's wings (0.612 device px per figure px, as
//! p2284). Below the sphere these figures are not to p2281's scale (their heading scale sits 5 px low),
//! so heights there are placed between the sphere's bottom and the heading scale's top line, which the
//! figures and the device share [measured unless noted].
use super::*;

const K: f32 = 0.612;
/// One dot of deviation: 119 figure px on both scales (p2334, p2338, p2342).
pub const DOT: f32 = 119.0 * K;
/// G/S scale: a column of dots 329.5 figure px right of the aircraft symbol, centred on its level.
const GS_X: f32 = CX + 329.5 * K;
/// LOC scale: a row of dots under the sphere, centred on the heading scale (p2334: 31 % of the way from
/// the sphere's bottom, y 1270, to the heading scale's top line, y 1470, at y 1332.5).
const LOC_Y: f32 = 444.3 - 0.3125 * (444.3 - 330.0);
/// Scale dots: circles 16 figure px across, light grey-white.
const DOT_R: f32 = 4.9;
/// Yellow centre marks: LOC a bar 12 x 47 figure px, G/S a bar 63 x 9.
const LOC_BAR: (f32, f32) = (6.0 * K, 23.5 * K);
const GS_BAR: (f32, f32) = (31.5 * K, 4.5 * K);
/// Deviation diamonds, magenta outlines (half sizes at the stroke, along and across the scale): ILS
/// LOC 28.25 x 12.5 and G/S 28 x 13.5 figure px; FLS double diamond outer 42.25 x 29 (F-LOC) and
/// 42 x 24.5 (F-G/S), the inner one parallel to it, 28.5 along.
const ILS_DIAMOND: (f32, f32) = (17.2, 8.0);
const FLS_OUTER: (f32, f32) = (25.8, 16.4);
const FLS_INNER: (f32, f32) = (17.4, 11.1);
/// LS information, left-aligned with the speed scale (x 527 figure px = device 18): ident, frequency
/// (FLS: beam slope) and distance on baselines 1440, 1488 and 1538 figure px; B612 Mono 29.5 (capitals
/// 36.5 figure px), the distance's decimals 23.5 (29 px), "NM" cyan 21 at x 645.
const INFO_X: f32 = 18.0;
const INFO_Y: [f32; 3] = [350.0, 320.3, 289.7];
const INFO_SIZE: f32 = 29.5;
const INFO_SMALL: f32 = 23.5;
const NM_X: f32 = CX + (645.0 - 1046.5) * K;
/// LS reminder (and the LS flags, same place [inferred]): B612 Mono 35 from x 1282 figure px, baseline
/// 43.5 figure px above the LOC scale (p2334 "ILS", p2338 "FLS").
const REMINDER_X: f32 = CX + (1282.0 - 1046.5) * K;
const REMINDER_Y: f32 = LOC_Y + 43.5 * 0.5715;
const REMINDER_SIZE: f32 = 35.0;
/// Marker beacon: B612 Mono 33 from x 1327 figure px, baseline 17.5 figure px under the LOC scale.
const MARKER_X: f32 = CX + (1327.0 - 1046.5) * K;
const MARKER_Y: f32 = LOC_Y - 17.5 * 0.5715;
/// Scale labels when the two scales come from different sources (p2342, p2343): "LOC" or "B/C" from the
/// LOC scale's outer left dot, baseline 33 figure px above the scale; "F-G/S" right-aligned at the G/S
/// column, baseline 34.5 figure px above its top dot; B612 Mono 22.5 (capitals 27-29 figure px).
const LABEL_SIZE: f32 = 22.5;

/// What the LS scales show.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LsKind {
    /// ILS approach: LOC and G/S deviations.
    #[default]
    Ils,
    /// VOR, VOR/DME or RNAV approach flown with the FLS function: F-LOC and F-G/S.
    Fls,
    /// LOC only or ILS G/S out, flown with FLS: LOC and F-G/S.
    LocFls,
    /// LOC back course, flown with FLS: LOC B/C and F-G/S.
    LocBc,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Marker {
    Outer,
    Middle,
    Inner,
}

/// Approach guidance inputs (MMR 1 for the captain, DME, FMS, EFIS CP).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Approach {
    /// LS pb pressed on the EFIS CP.
    pub ls_pb: bool,
    pub kind: LsKind,
    /// Where the beam is relative to the aircraft, in dots (the diamond's displacement): lateral right +,
    /// vertical up +. None: no signal (not valid).
    pub lateral: Option<f32>,
    pub vertical: Option<f32>,
    /// The receiver (FLS function) on this side failed: a flag replaces the scale.
    pub lateral_failed: bool,
    pub vertical_failed: bool,
    /// ILS ident, or the FLS anchor point ("RWY33L", "EP33L" for an end point).
    pub ident: Option<String>,
    /// ILS frequency (MHz).
    pub freq_mhz: Option<f32>,
    /// FLS beam slope (deg).
    pub slope_deg: Option<f32>,
    /// Distance to the DME or the FLS anchor point (nm); `has_dme`: the ILS has a DME.
    pub dist_nm: Option<f32>,
    pub has_dme: bool,
    /// LS course (deg) for the course pointer; `precision`: the approach selected is a precision one.
    pub course: Option<f32>,
    pub precision: bool,
    pub marker: Option<Marker>,
    /// Approach mode armed or engaged (LS reminder).
    pub armed: bool,
    /// "The MMR sends inconsistent information about the selected approach."
    pub inconsistent: bool,
}

/// A diamond outline centred at (x, y): `along` the scale, `across` it; `horizontal` for the LOC scale.
fn diamond(cv: &mut dyn Canvas, w: f32, x: f32, y: f32, (along, across): (f32, f32), horizontal: bool) {
    let (hx, hy) = if horizontal { (along, across) } else { (across, along) };
    cv.outline(MAGENTA, w, &[(x - hx, y), (x, y + hy), (x + hx, y), (x, y - hy)]);
}

/// The out-of-scale symbol: the diamond's outer half at the scale's end, pointing outwards (p2335,
/// p2339-2340: the half diamond over the outer dot).
fn half_diamond(cv: &mut dyn Canvas, w: f32, x: f32, y: f32, (along, across): (f32, f32), horizontal: bool, s: f32) {
    let pts = if horizontal {
        [(x, y + across), (x + s * along, y), (x, y - across)]
    } else {
        [(x - across, y), (x, y + s * along), (x + across, y)]
    };
    cv.strip(MAGENTA, w, &pts);
}

/// FMA text at (column, line), if any.
fn fma_at(inp: &PfdInput, col: u8, line: u8) -> Option<String> {
    inp.fma.iter().find(|c| c.col == col && c.line == line).map(|c| c.parts.iter().map(|(t, _)| t.as_str()).collect::<Vec<_>>().join(" "))
}

fn fma_starts(inp: &PfdInput, col: u8, line: u8, prefixes: &[&str]) -> bool {
    fma_at(inp, col, line).is_some_and(|t| prefixes.iter().any(|p| t.starts_with(p)))
}

impl Pfd {
    pub(super) fn approach(&mut self, cv: &mut dyn Canvas, inp: &PfdInput) {
        let t = inp.time;
        let ap = &inp.approach;
        let flash = t.fract() < 0.5; // excessive deviation, 1 Hz [inferred]
        let pulse_w = if flash { 4.5 } else { 2.5 }; // "pulses" [inferred: as the altitude frame]
        let ra = inp.radio_alt_ft;
        let cat23 = fma_starts(inp, 4, 1, &["CAT2", "CAT3"]);
        let raw_only = fma_at(inp, 4, 1).is_some_and(|s| s == "RAW ONLY");
        let fls_lateral = ap.kind == LsKind::Fls;
        let fls_vertical = ap.kind != LsKind::Ils;

        // Lateral scale (LOC, LOC B/C, F-LOC).
        let lat_flag_on = ap.ls_pb && ap.lateral_failed;
        if self.loc_flag.visible(lat_flag_on, t) {
            let s = if fls_lateral { "F-LOC" } else { "LOC" }; // red (p2335, p2339); size [inferred]
            cv.text(RED, 30.5, CX, LOC_Y - 11.7, s, Just::Center);
        }
        if ap.ls_pb && !ap.lateral_failed {
            let dots: Vec<Pt> = [-2.0, -1.0, 1.0, 2.0].iter().map(|d| (CX + d * DOT, LOC_Y)).collect();
            for (x, y) in dots {
                cv.outline(WHITE, 1.5, &circle(x, y, DOT_R));
            }
            if let Some(dev) = ap.lateral {
                // LOC: "Flashes, and continues to flash if" 15-1000 ft, CAT2/CAT3 on the FMA, LOC, LAND or
                // FLARE engaged, and more than a quarter dot off (p2334). F-LOC pulses with RAW ONLY (p2339).
                let engaged = fma_starts(inp, 3, 1, &["LOC"]) || fma_starts(inp, 23, 1, &["LAND", "FLARE"]);
                let excessive = !fls_lateral && ra.is_some_and(|h| (15.0..=1000.0).contains(&h)) && cat23 && engaged
                    && dev.abs() > 0.25;
                let w = if fls_lateral && raw_only { pulse_w } else { 2.5 };
                if !excessive || flash {
                    deviation(cv, dev, true, fls_lateral, w);
                }
            }
            // The yellow centre mark goes over the symbol (p2338 at 400 dpi).
            cv.rect(YELLOW, CX - LOC_BAR.0, LOC_Y - LOC_BAR.1, CX + LOC_BAR.0, LOC_Y + LOC_BAR.1);
            if let Some(label) = match ap.kind {
                LsKind::LocFls => Some("LOC"),
                LsKind::LocBc => Some("B/C"),
                _ => None,
            } {
                cv.text(MAGENTA, LABEL_SIZE, CX - 2.0 * DOT - DOT_R, LOC_Y + 33.0 * 0.5715, label, Just::Left);
            }
        }

        // Vertical scale (G/S, F-G/S). G/S "appears, when ... the flight crew did not select a back beam
        // course": a LOC B/C approach shows F-G/S instead (p2343).
        let vert_flag_on = ap.ls_pb && ap.vertical_failed;
        if self.gs_flag.visible(vert_flag_on, t) {
            let letters: &[&str] = if fls_vertical { &["F", "-", "G", "/", "S"] } else { &["G", "/", "S"] };
            let n = letters.len() as f32;
            for (i, l) in letters.iter().enumerate() {
                let y = CY + (n - 1.0) / 2.0 * 36.0 - i as f32 * 36.0; // red, stacked (p2336, p2340); size [inferred]
                cv.text(RED, 30.5, GS_X, y - 11.7, l, Just::Center);
            }
        }
        if ap.ls_pb && !ap.vertical_failed {
            for d in [-2.0, -1.0, 1.0, 2.0] {
                cv.outline(WHITE, 1.5, &circle(GS_X, CY + d * DOT, DOT_R));
            }
            if let Some(dev) = ap.vertical {
                // G/S: flashes 100-1000 ft, CAT2/CAT3, G/S or LAND engaged, more than one dot off (p2335).
                let engaged = fma_starts(inp, 2, 1, &["G/S"]) || fma_starts(inp, 23, 1, &["LAND"]);
                let excessive = !fls_vertical && ra.is_some_and(|h| (100.0..=1000.0).contains(&h)) && cat23 && engaged
                    && dev.abs() > 1.0;
                let w = if fls_vertical && raw_only { pulse_w } else { 2.5 };
                if !excessive || flash {
                    deviation(cv, dev, false, fls_vertical, w);
                }
            }
            cv.rect(YELLOW, GS_X - GS_BAR.0, CY - GS_BAR.1, GS_X + GS_BAR.0, CY + GS_BAR.1);
            if fls_vertical && ap.kind != LsKind::Fls {
                cv.text(MAGENTA, LABEL_SIZE, GS_X - 2.8, CY + 2.0 * DOT + 34.5 * K, "F-G/S", Just::Right);
            }
        }

        // LS information (p2336, p2340): with the LS pb [inferred]. CAPT PFD: ILS 1.
        if ap.ls_pb {
            if let Some(id) = &ap.ident {
                cv.text(MAGENTA, INFO_SIZE, INFO_X, INFO_Y[0], id, Just::Left);
            }
            match ap.kind {
                LsKind::Fls => {
                    if let Some(s) = ap.slope_deg {
                        let txt = format!("{s:.1}");
                        cv.text(MAGENTA, INFO_SIZE, INFO_X, INFO_Y[1], &txt, Just::Left);
                        // "3.1  °": the degree sign two places on (p2340) [measured roughly].
                        let x = INFO_X + (txt.len() as f32 + 1.0) * 0.6 * INFO_SIZE;
                        cv.text(MAGENTA, INFO_SIZE, x, INFO_Y[1], "°", Just::Left);
                    }
                }
                _ => {
                    if let Some(f) = ap.freq_mhz {
                        cv.text(MAGENTA, INFO_SIZE, INFO_X, INFO_Y[1], &format!("{f:.2}"), Just::Left);
                    }
                }
            }
            // Distance: whole miles large, the tenth smaller (p2336 "8.0").
            let dme_lost = ap.kind != LsKind::Fls && ap.has_dme && ap.dist_nm.is_none();
            if let Some(d) = ap.dist_nm {
                let whole = format!("{}", d.trunc() as i32);
                cv.text(MAGENTA, INFO_SIZE, INFO_X, INFO_Y[2], &whole, Just::Left);
                let x = INFO_X + whole.len() as f32 * 0.6 * INFO_SIZE;
                cv.text(MAGENTA, INFO_SMALL, x, INFO_Y[2], &format!(".{}", ((d.fract() * 10.0).floor() as i32).clamp(0, 9)),
                        Just::Left);
                cv.text(CYAN, 21.0, NM_X, INFO_Y[2], "NM", Just::Left);
            }
            // DME: "The ILS has a DME" and "the distance to the DME is not available"; red, in place of
            // the distance [place inferred].
            if self.dme_flag.visible(dme_lost, t) {
                cv.text(RED, INFO_SIZE, INFO_X, INFO_Y[2], "DME", Just::Left);
            }
        } else {
            self.dme_flag.visible(false, t);
        }

        // Marker beacons (p2336-2337): OM cyan, MM amber, IM white, with the LS pb.
        if let (true, Some(m)) = (ap.ls_pb, ap.marker) {
            let (s, c) = match m {
                Marker::Outer => ("OM", CYAN),
                Marker::Middle => ("MM", AMBER),
                Marker::Inner => ("IM", WHITE),
            };
            cv.text(c, 33.0, MARKER_X, MARKER_Y, s, Just::Left);
        }

        // Flags and reminders at one place (p2336-2337, p2341); each "flashes for 9 s, then remains steady".
        let signal_lost = ap.lateral.is_none() || ap.vertical.is_none();
        let msg: Option<(&'static str, Rgba)> = if !ap.ls_pb {
            ap.armed.then_some(("LS", AMBER)) // "The approach mode is armed (engaged), and the LS pb is not pressed"
        } else if ap.inconsistent {
            Some(("LS", RED))
        } else {
            match ap.kind {
                LsKind::Ils if signal_lost && !(ap.lateral_failed || ap.vertical_failed) => Some(("ILS", RED)),
                LsKind::Fls if signal_lost || ap.dist_nm.is_none() => Some(("FLS", RED)),
                LsKind::LocFls | LsKind::LocBc if signal_lost || ap.dist_nm.is_none() => Some(("LOC/FLS", RED)),
                LsKind::Ils => Some(("ILS", MAGENTA)),
                LsKind::Fls if ap.armed => Some(("FLS", MAGENTA)),
                _ => None,
            }
        };
        if self.ls_msg_text != msg.map(|(s, _)| s) {
            self.ls_msg_text = msg.map(|(s, _)| s);
            self.ls_msg.visible(false, t);
        }
        if let (true, Some((s, c))) = (self.ls_msg.visible(msg.is_some(), t), msg) {
            cv.text(c, REMINDER_SIZE, REMINDER_X, REMINDER_Y, s, Just::Left);
        }
    }
}

/// A deviation symbol on its scale, or its half at the end when beyond two dots.
fn deviation(cv: &mut dyn Canvas, dev: f32, lateral: bool, fls: bool, w: f32) {
    let d = dev.clamp(-2.0, 2.0);
    let (x, y) = if lateral { (CX + d * DOT, LOC_Y) } else { (GS_X, CY + d * DOT) };
    let shapes: &[(f32, f32)] = if fls { &[FLS_OUTER, FLS_INNER] } else { &[ILS_DIAMOND] };
    for &sz in shapes {
        if dev.abs() > 2.0 {
            half_diamond(cv, w, x, y, sz, lateral, dev.signum());
        } else {
            diamond(cv, w, x, y, sz, lateral);
        }
    }
}

fn circle(x: f32, y: f32, r: f32) -> Vec<Pt> {
    (0..12).map(|i| {
        let a = i as f32 * std::f32::consts::TAU / 12.0;
        (x + r * a.cos(), y + r * a.sin())
    }).collect()
}
