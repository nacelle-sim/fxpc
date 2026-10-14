//! A380 primary flight display, rebuilt clean-room from the A380 FCOM (DSC-31-20-20, "EFIS - PFD").
//! No FlyByWire display code is used: FBW's PFD is built on msfs-sdk (docs/10 row 13, REIMPLEMENT).
//! Its data comes from FBW's Rust systems (PORTABLE), e.g. the IR's ARINC 429 attitude words.
//!
//! Done so far:
//! - attitude, FCOM DSC-31-20-20-30 (PDF pages 2287-2290). Not drawn yet, for want of data: bank and
//!   pitch protection marks and the laws they show (FCDC: FBW's flight controls, M6), tail strike pitch
//!   limit and beta target (PRIMs), sideslip in flight (IR lateral acceleration is used throughout),
//!   ATT HDG source switching (IR 3);
//! - airspeed, DSC-31-20-20-40 general indications (p2291-2294): scale, speed reference line, speed
//!   trend arrow, Mach number, SPD and MACH flags. Not drawn yet, for want of data: speed targets (PRIM,
//!   FCU backup, FMS), takeoff and characteristic speeds, speed protections and VMAX (PRIM), and the
//!   SPD LIM flag. The trend comes from the PRIMs on the aircraft; here `displays.rs` derives it from
//!   the ADR's airspeed [inferred stand-in];
//! - heading, DSC-31-20-20-90 (p2323-2326): scale, reference line, current track, HDG and CHECK HDG
//!   flags. Not drawn yet: selected heading/track and the horizon heading bar (PRIM, FCU backup), LS
//!   course pointer (MMR), TRUE indication (AFS CP TRUE/MAG pb), the horizon line's heading marks;
//! - vertical speed, DSC-31-20-20-80 (p2319-2322): scale, pointer, digits, amber alerts (with the
//!   radio altitude), ADR backup box, V/S flag. Not drawn yet: TCAS indications (DSC-34);
//! - altitude, DSC-31-20-20-50 (p2305-2311): scale, current altitude window with its 20 ft drum, NEG,
//!   ALT and CHECK ALT flags, barometric reference (QNH/STD), ground reference ribbon. The baro setting
//!   and STD come from X-Plane's pilot side until the FCU/EFIS panel is ported (nacelle-sim,
//!   2026-10-13). Not drawn yet: altitude target, alerts, V-DEV, MDA, landing elevation, metric, GPS
//!   backup, the reference's transition flashing (PRIM, FMS, AFS CP).
//! Geometry and colours are measured from the FCOM's PFD overview figure (DSC-31-20-20-10, p2281,
//! rendered at 400 dpi: screen 1205 x 1567 px, sphere and tick positions as fractions of it) and its
//! attitude figures (p2287-2289). Behaviour follows the FCOM text; anything the FCOM does not state is
//! marked [inferred].
use crate::draw::{Canvas, Just, Pt, Rgba};

pub const W: f32 = 768.0;
pub const H: f32 = 1024.0;

// Colours: bright core of each hue on the p2281 figure [measured].
pub const SKY: Rgba = [60.0 / 255.0, 91.0 / 255.0, 148.0 / 255.0, 1.0];
pub const GROUND: Rgba = [85.0 / 255.0, 53.0 / 255.0, 4.0 / 255.0, 1.0];
pub const WHITE: Rgba = [1.0, 1.0, 1.0, 1.0];
pub const YELLOW: Rgba = [252.0 / 255.0, 252.0 / 255.0, 13.0 / 255.0, 1.0];
pub const AMBER: Rgba = [229.0 / 255.0, 152.0 / 255.0, 27.0 / 255.0, 1.0];
pub const GREEN: Rgba = [26.0 / 255.0, 236.0 / 255.0, 26.0 / 255.0, 1.0];
pub const RED: Rgba = [249.0 / 255.0, 0.0, 6.0 / 255.0, 1.0];
/// Bright core of the baro setting and the altitude target on p2281.
pub const CYAN: Rgba = [48.0 / 255.0, 212.0 / 255.0, 204.0 / 255.0, 1.0];
pub const BLACK: Rgba = [0.0, 0.0, 0.0, 1.0];
/// Airspeed scale background [measured: p2281, uniform 64/64/64].
pub const TAPE: Rgba = [64.0 / 255.0, 64.0 / 255.0, 64.0 / 255.0, 1.0];

// Attitude geometry on the 768 x 1024 device [measured on p2281 unless noted].
/// Aircraft symbol centre (screen fractions 0.441, 0.361 from the top).
pub const CX: f32 = 338.0;
pub const CY: f32 = 654.0;
/// The sphere is a circle cut by two vertical sides: circle centre 0.353 from the top, radius 0.259 of
/// the screen width; sides at 0.219 and 0.663 of the width.
const SPHERE_CY: f32 = 662.0;
const SPHERE_R: f32 = 201.0;
const SPHERE_X0: f32 = 168.0;
const SPHERE_X1: f32 = 509.0;
/// Pitch scale: on p2281 (scaled to this device) the -10 and -20 deg marks are 85 and 153 px below the
/// horizon; the figure is not exactly linear (p2287 neither), so the mean over 20 deg is used.
pub const PX_PER_DEG: f32 = 7.8;
/// Roll scale ticks sit on an arc about the aircraft symbol, just outside the sphere's top
/// (p2287 at 400 dpi: ticks at 10.3, 19.8, 30.1, 44.6 deg from vertical, symmetric about the fixed
/// yellow triangle, so the scale is fixed to the screen).
const ROLL_R: f32 = 212.0;
/// Sideslip index: 1 cm per 0.2 g, stop at 0.3 g (1.5 cm) [FCOM p2289]. The DU is 159 mm wide for
/// 768 px (FBW's screen quad, docs/60 §4) -> 48.3 px per cm.
const PX_PER_CM: f32 = 768.0 / 15.9;

// Airspeed scale on the 768 x 1024 device, Y up [measured on p2281 at 400 dpi unless noted].
/// Speed reference line (yellow); 1.5 px above the aircraft symbol centre on the figure.
const SPD_REF_Y: f32 = 656.0;
/// Grey scale between x 28 and 108, 201 px above and below the reference line (white lines close it).
const SPD_X0: f32 = 28.0;
const SPD_X1: f32 = 108.0;
const SPD_HALF: f32 = 201.0;
/// 10 kt marks 47.4 px apart (mean of 7 intervals between 200 and 120 kt).
pub const SPD_PX_PER_KT: f32 = 4.74;
/// Marks from x 94 to the scale's right edge (109); the closing lines reach x 133.
const SPD_TICK_X0: f32 = 94.0;
const SPD_TICK_X1: f32 = 109.0;
const SPD_LINE_X1: f32 = 133.0;
/// Labels every 20 kt, right edge at x 80, digits 19.6 px tall: B612 Mono 24 (digit height 0.77 em).
const SPD_LABEL_X: f32 = 80.0;
const SPD_LABEL_SIZE: f32 = 24.0;
/// "The airspeed scale ... starts at 30 kt" (FCOM p2292); FBW's ADR sends no computed data below
/// 30 kt (adirs.rs MINIMUM_CAS), so the scale then holds at 30 kt [inferred].
const SPD_MIN: f32 = 30.0;
/// Mach: B612 Mono 30, centred under the scale, baseline 68 px below its bottom line [measured roughly:
/// p2292's figure scaled to p2281 by its 10 kt spacing].
const MACH_X: f32 = 72.0;
const MACH_Y: f32 = SPD_REF_Y - SPD_HALF - 68.0;

// Heading scale, Y up [measured on p2281 at 400 dpi]. p2281 draws the scales under the sphere 6 px left
// of the aircraft symbol, p2323 under it: centred on the aircraft symbol here.
const HDG_X: f32 = CX;
/// Grey scale 344 px wide between two white end lines, white top line at y 345, bottom at 294.7.
const HDG_HALF_W: f32 = 172.0;
const HDG_TOP: f32 = 345.0;
const HDG_BOT: f32 = 294.7;
/// 10 degree marks 71.15 px apart (mean of 4 intervals).
pub const HDG_PX_PER_DEG: f32 = 7.115;
/// Marks hang from the top line: 20.3 px every 10 degrees, 11.1 px at the 5s.
const HDG_LONG: f32 = 20.3;
const HDG_SHORT: f32 = 11.1;
/// Labels (tens of degrees, "0" for north) top-aligned 24.5 px under the top line; multiples of 30
/// degrees larger (p2281: "9" 20.9 px tall, "8" 17.6 px): B612 Mono 26 and 22.
const HDG_LABEL_TOP: f32 = HDG_TOP - 25.5;
/// Reference line: yellow bar 4.5 px wide from the scale up to y 375.
const HDG_REF_TOP: f32 = 375.0;

// Vertical speed scale, Y up [measured on p2281 at 400 dpi; zero mark on p2320].
/// Zero level (y 655.7 on the figure, level with the speed reference line).
const VS_ZERO_Y: f32 = SPD_REF_Y;
/// Grey background: left edge x 684.5; right edge x 730 within 170.4 px of zero, slanting in to x 710 at
/// the ends, 243.6 px from zero.
const VS_X0: f32 = 684.5;
const VS_X1: f32 = 730.0;
const VS_X1_END: f32 = 710.0;
const VS_HALF: f32 = 243.6;
const VS_SLANT: f32 = 170.4;
/// Marks: 9 x 6 px boxes at 1000, 2000, 6000 ft/min (labels "1", "2", "6" right-aligned at x 697, B612
/// Mono 22), 1.5 px dashes at 500, 1500, 4000, from x 702 to the boxes' right edge (709.5).
const VS_MARK_X0: f32 = 700.5;
const VS_MARK_X1: f32 = 709.5;
/// The pointer lies on the line from a pivot at (771.3, zero) through the value on the scale, drawn
/// between x 710 and 740 (p2281: needle at -900 ft/min from (710, -110) to (740, -58) about zero).
const VS_PIVOT_X: f32 = 771.3;
const VS_PTR_X0: f32 = 710.0;
const VS_PTR_X1: f32 = 740.0;

// Altitude scale, Y up [measured on p2281 at 400 dpi unless noted].
const ALT_REF_Y: f32 = SPD_REF_Y;
/// Grey scale x 561-622.5, white closing lines 203 px above and below the reference out to x 652.
const ALT_X0: f32 = 561.0;
const ALT_X1: f32 = 622.5;
const ALT_HALF: f32 = 203.0;
const ALT_LINE_X1: f32 = 652.0;
/// 100 ft marks 36.07 px apart (1500 and 1000 ft labels 180.35 px apart), from x 611.5 to the edge.
pub const ALT_PX_PER_FT: f32 = 0.3607;
const ALT_TICK_X0: f32 = 611.5;
/// Labels every 500 ft in hundreds (">015"): a white chevron, then B612 Mono 24 right-aligned at x 604.
const ALT_LABEL_X: f32 = 604.0;
/// Current altitude window (yellow, black inside): a band 21.1 px above and below the reference across
/// the scale, open on the left, and a drum box x 621.4-662.5, 33 px above and below.
const ALT_BAND: f32 = 21.1;
const ALT_BOX_X0: f32 = 621.4;
const ALT_BOX_X1: f32 = 662.5;
const ALT_BOX: f32 = 33.0;
/// Thousands and hundreds: B612 Mono 29 right-aligned at x 628.4, baseline 10.4 px under the reference;
/// the tens drum: B612 Mono 23 right-aligned at x 661.6, rows 21.8 px apart per 20 ft.
const ALT_DRUM_PX_PER_FT: f32 = 21.8 / 20.0;

/// Pixels from zero for a vertical speed: linear to 1000 ft/min (126.9 px), then 49.7 px per 1000 to
/// 2000, then 12.7 px per 1000 to 6000 [measured: marks at 500, 1500 and 4000 fall on this].
pub fn vs_px(fpm: f32) -> f32 {
    let a = fpm.abs().min(6000.0);
    let px = if a <= 1000.0 {
        a * 0.1269
    } else if a <= 2000.0 {
        126.9 + (a - 1000.0) * 0.0497
    } else {
        176.6 + (a - 2000.0) * 0.012725
    };
    px.copysign(fpm)
}

/// What the PFD needs, already decoded from the systems.
#[derive(Clone, Debug, Default)]
pub struct PfdInput {
    /// Monotonic time in seconds (for flashing).
    pub time: f64,
    /// Pitch (nose up +) and roll (right wing down +) in degrees from this side's IR; None when its
    /// ARINC 429 status is not normal operation.
    pub attitude: Option<(f32, f32)>,
    /// The other PFD's attitude, for CHECK ATT.
    pub other_attitude: Option<(f32, f32)>,
    /// Body lateral acceleration in g (sideslip index on ground; in flight until sideslip is available).
    pub lat_acc_g: Option<f32>,
    /// Computed airspeed (kt) and Mach from this side's ADR.
    pub cas: Adr,
    pub mach: Adr,
    /// Speed change over the next 10 s at the current acceleration, kt (the PRIMs' speed trend).
    pub speed_trend_kt: Option<f32>,
    /// Heading and track (degrees) from this side's IR, and the other PFD's heading for CHECK HDG.
    pub heading: Option<f32>,
    pub track: Option<f32>,
    pub other_heading: Option<f32>,
    /// Vertical speed in ft/min and where it comes from; None: neither the IRs nor the ADRs have it.
    pub vs: Option<(f32, VsSource)>,
    /// Radio altitude in ft (median of the valid radio altimeters), for the V/S alerts.
    pub radio_alt_ft: Option<f32>,
    /// Altitude in ft with the selected reference (baro-corrected for QNH, pressure altitude for STD)
    /// from this side's ADR, the reference, and the other PFD's altitude when both use the same
    /// reference (CHECK ALT).
    pub altitude: Adr,
    pub baro: Option<Baro>,
    pub other_altitude: Option<f32>,
}

/// The barometric reference selected on this side's EFIS control panel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Baro {
    Std,
    /// Setting in hPa.
    Qnh(f32),
}

/// "The vertical speed indicated on the PFD is based on the baro inertial vertical speed from the IRs",
/// or on "a pure barometric vertical speed, provided by the ADRs" when the IRs' is lost (FCOM p2319).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VsSource {
    Ir,
    Adr,
}

/// An ADR output as its ARINC 429 sign status gives it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Adr {
    Normal(f32),
    /// No computed data: FBW's ADR sends CAS below 30 kt and Mach below 0.1 this way (adirs.rs).
    NoData,
    /// Failure warning: the ADR is off, initialising or failed.
    #[default]
    Fail,
}

impl Adr {
    pub fn normal(self) -> Option<f32> {
        match self {
            Adr::Normal(v) => Some(v),
            _ => None,
        }
    }
}

/// A flag that "flashes for 9 s, then remains steady" (FCOM, every PFD flag).
#[derive(Default)]
struct Flag {
    since: Option<f64>,
}

impl Flag {
    /// Updates the flag and says whether to draw it this frame. Flash rate 1 Hz [inferred].
    fn visible(&mut self, on: bool, t: f64) -> bool {
        if !on {
            self.since = None;
            return false;
        }
        let t0 = *self.since.get_or_insert(t);
        let age = t - t0;
        age >= 9.0 || age.fract() < 0.5
    }

    /// For flags that flash for 9 s, "then no longer appear" (MACH).
    fn flashes(&mut self, on: bool, t: f64) -> bool {
        if !on {
            self.since = None;
            return false;
        }
        let age = t - *self.since.get_or_insert(t);
        age < 9.0 && age.fract() < 0.5
    }
}

#[derive(Default)]
pub struct Pfd {
    att_flag: Flag,
    check_att: Flag,
    chevrons: bool,
    spd_flag: Flag,
    mach_flag: Flag,
    trend_on: bool,
    mach_on: bool,
    hdg_flag: Flag,
    check_hdg: Flag,
    vs_flag: Flag,
    alt_flag: Flag,
    check_alt: Flag,
}

fn polar(r: f32, deg_from_up: f32) -> Pt {
    let a = deg_from_up.to_radians();
    (CX + r * a.sin(), CY + r * a.cos())
}

/// The sphere outline as one convex polygon: the circle between the two vertical sides.
fn sphere_outline() -> Vec<Pt> {
    let mut pts = vec![];
    let half = |x: f32| (SPHERE_R * SPHERE_R - (x - CX).powi(2)).max(0.0).sqrt();
    let n = 48;
    for i in 0..=n {
        // top arc, left to right
        let x = SPHERE_X0 + (SPHERE_X1 - SPHERE_X0) * i as f32 / n as f32;
        pts.push((x, SPHERE_CY + half(x)));
    }
    for i in 0..=n {
        // bottom arc, right to left
        let x = SPHERE_X1 - (SPHERE_X1 - SPHERE_X0) * i as f32 / n as f32;
        pts.push((x, SPHERE_CY - half(x)));
    }
    pts
}

impl Pfd {
    pub fn draw(&mut self, cv: &mut dyn Canvas, inp: &PfdInput) {
        self.attitude(cv, inp);
        self.airspeed(cv, inp);
        self.heading(cv, inp);
        self.vertical_speed(cv, inp);
        self.altitude(cv, inp);
    }

    /// FCOM DSC-31-20-20-50 (p2305-2311).
    fn altitude(&mut self, cv: &mut dyn Canvas, inp: &PfdInput) {
        let t = inp.time;
        let r = ALT_REF_Y;
        // Barometric reference under the scale (p2281: "QNH" white, setting cyan; p2305: "STD" cyan in
        // a yellow box). hPa only for now [inferred: the inHg choice is the EFIS CP's].
        match inp.baro {
            Some(Baro::Qnh(hpa)) => {
                cv.text(WHITE, 22.0, 563.4, 384.2, "QNH", Just::Left);
                cv.text(CYAN, 22.0, 671.8, 384.2, &format!("{}", hpa.round() as i32), Just::Right);
            }
            Some(Baro::Std) => {
                let xc = (ALT_X0 + ALT_LINE_X1) / 2.0;
                cv.outline(YELLOW, 2.0, &[(xc - 26.0, 378.0), (xc - 26.0, 407.0), (xc + 26.0, 407.0), (xc + 26.0, 378.0)]);
                cv.text(CYAN, 22.0, xc, 384.2, "STD", Just::Center); // box size [measured roughly: p2305]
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
            cv.text(RED, 30.0, (ALT_X0 + ALT_X1) / 2.0, r - 11.5, "ALT", Just::Center);
        }
        let Some(a) = alt else {
            self.check_alt.visible(false, t);
            return;
        };

        let (top, bot) = (r + ALT_HALF, r - ALT_HALF);
        cv.rect(TAPE, ALT_X0, bot, ALT_X1, top);
        cv.mask_begin();
        cv.rect(WHITE, ALT_X0 - 14.0, bot, ALT_X1 + 1.0, top);
        cv.mask_end();
        cv.mask_use(true);
        let span = ALT_HALF / ALT_PX_PER_FT + 300.0;
        let mut marks = vec![];
        let mut h = ((a - span) / 100.0).ceil() as i32 * 100;
        while (h as f32) <= a + span {
            let y = r + (h as f32 - a) * ALT_PX_PER_FT;
            marks.extend([(ALT_TICK_X0, y), (ALT_X1, y)]);
            if h % 500 == 0 {
                cv.text(WHITE, 24.0, ALT_LABEL_X, y - 24.0 * 0.385, &format!("{:03}", (h / 100).abs()), Just::Right);
                cv.strip(WHITE, 2.0, &[(549.5, y + 5.5), (555.5, y), (549.5, y - 5.5)]); // the ">" (p2281)
            }
            h += 100;
        }
        cv.lines(WHITE, 2.5, &marks);
        cv.mask_use(false);
        cv.lines(WHITE, 2.5, &[(ALT_X0, top), (ALT_LINE_X1, top), (ALT_X0, bot), (ALT_LINE_X1, bot)]);

        // Ground reference: a red ribbon right of the scale from the ground (altitude minus radio
        // altitude) down, below 570 ft radio altitude (p2310; place and width [measured roughly: p2305]).
        if let Some(ra) = inp.radio_alt_ft.filter(|&h| h < 570.0) {
            let ground = (r - ra * ALT_PX_PER_FT).max(bot);
            if ground > bot {
                cv.rect(RED, ALT_X1 + 1.0, bot, ALT_X1 + 14.0, ground);
            }
        }

        // Current altitude window and digits.
        cv.rect(BLACK, ALT_X0, r - ALT_BAND, ALT_BOX_X0, r + ALT_BAND);
        cv.rect(BLACK, ALT_BOX_X0, r - ALT_BOX, ALT_BOX_X1, r + ALT_BOX);
        cv.strip(YELLOW, 2.5, &[(ALT_X0, r + ALT_BAND), (ALT_BOX_X0, r + ALT_BAND), (ALT_BOX_X0, r + ALT_BOX),
                                (ALT_BOX_X1, r + ALT_BOX), (ALT_BOX_X1, r - ALT_BOX), (ALT_BOX_X0, r - ALT_BOX),
                                (ALT_BOX_X0, r - ALT_BAND), (ALT_X0, r - ALT_BAND)]);
        let hundreds = (a.abs() / 100.0).floor() as i32;
        cv.text(GREEN, 29.0, 628.4, r - 10.4, &hundreds.to_string(), Just::Right);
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
            cv.text(GREEN, 23.0, 661.6, y - 23.0 * 0.385, &format!("{:02}", v.abs() % 100), Just::Right);
        }
        cv.mask_use(false);
        // "The current altitude is negative": NEG in white letters down the window's left (p2307)
        // [place measured roughly].
        if a < 0.0 {
            for (i, ch) in ["N", "E", "G"].iter().enumerate() {
                cv.text(WHITE, 24.0, 572.0, r + 24.0 - 24.0 * i as f32 - 9.2, ch, Just::Center);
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
                let x = if i < 5 { ALT_X1 + 14.0 } else { ALT_X1 + 30.0 };
                cv.text(AMBER, 24.0, x, r + 196.0 - 21.0 * i as f32 - 9.2, &ch.to_string(), Just::Center);
            }
        }
    }

    /// FCOM DSC-31-20-20-80 (p2319-2322).
    fn vertical_speed(&mut self, cv: &mut dyn Canvas, inp: &PfdInput) {
        let z = VS_ZERO_Y;
        let (top, bot) = (z + VS_HALF, z - VS_HALF);
        cv.polygon(TAPE, &[(VS_X0, top), (VS_X1_END, top), (VS_X1, z + VS_SLANT), (VS_X1, z - VS_SLANT),
                           (VS_X1_END, bot), (VS_X0, bot)]);
        let mut dashes = vec![];
        for (fpm, label) in [(500.0, ""), (1000.0, "1"), (1500.0, ""), (2000.0, "2"), (4000.0, ""), (6000.0, "6")] {
            for sign in [1.0f32, -1.0] {
                let y = z + vs_px(sign * fpm);
                if label.is_empty() {
                    dashes.extend([(702.0, y), (VS_MARK_X1, y)]);
                } else {
                    cv.rect(WHITE, VS_MARK_X0, y - 3.0, VS_MARK_X1, y + 3.0);
                    cv.text(WHITE, 22.0, 697.0, y - 22.0 * 0.385, label, Just::Right);
                }
            }
        }
        cv.lines(WHITE, 1.5, &dashes);
        // Zero: a yellow bar from the scale's left edge to the marks (p2320: 26 x 6.5 px).
        cv.rect(YELLOW, VS_X0, z - 3.25, VS_MARK_X1 + 0.5, z + 3.25);

        // V/S: "The vertical speed information is not available, neither from the IRs, nor from the ADRs."
        // Red (p2322); place and size [inferred]; the scale stays [inferred: the FCOM does not say
        // "instead of the scale" here, as it does for SPD, ALT and HDG].
        let Some((fpm, source)) = inp.vs else {
            if self.vs_flag.visible(true, inp.time) {
                cv.text(RED, 26.0, (VS_X0 + VS_X1) / 2.0, z + 40.0, "V/S", Just::Center);
            }
            return;
        };
        self.vs_flag.visible(false, inp.time);
        // Amber "if the vertical speed is: above 6 000 ft/min (below -6 000 ft/min), or below -2 000 ft/min,
        // and the aircraft radio altitude is between 1 000 ft and 2 500 ft, or below -1 200 ft/min, and the
        // aircraft radio altitude is below 1 000 ft" (p2320-2321).
        let ra = inp.radio_alt_ft;
        let amber = fpm.abs() > 6000.0
            || (fpm < -2000.0 && ra.is_some_and(|h| (1000.0..=2500.0).contains(&h)))
            || (fpm < -1200.0 && ra.is_some_and(|h| h < 1000.0));
        let col = if amber { AMBER } else { GREEN };
        let tip = (VS_PTR_X0, z + vs_px(fpm));
        let k = (VS_PTR_X1 - VS_PTR_X0) / (VS_PIVOT_X - VS_PTR_X0);
        cv.lines(col, 3.5, &[tip, (VS_PTR_X1, tip.1 + (z - tip.1) * k)]); // 3.9 px across on p2281
        // Digits in hundreds of ft/min ("09", "20", "70"), "only ... above 200 ft/min, or below -200 ft/min",
        // in a black box beside the pointer's tip: under it in descent, over it in climb (p2281, p2320);
        // its frame is amber when the ADRs provide the vertical speed (p2322).
        if fpm.abs() > 200.0 {
            let (h, gap) = (26.5, 4.5);
            let (b0, b1) = if fpm < 0.0 { (tip.1 - gap - h, tip.1 - gap) } else { (tip.1 + gap, tip.1 + gap + h) };
            cv.rect(BLACK, 710.0, b0, 741.0, b1);
            if source == VsSource::Adr {
                cv.outline(AMBER, 2.0, &[(710.0, b0), (710.0, b1), (741.0, b1), (741.0, b0)]);
            }
            let hundreds = ((fpm.abs() / 100.0).round() as i32).min(99);
            cv.text(col, 22.0, 712.0, b0 + 6.3, &format!("{hundreds:02}"), Just::Left);
        }
    }

    /// FCOM DSC-31-20-20-90 (p2323-2326).
    fn heading(&mut self, cv: &mut dyn Canvas, inp: &PfdInput) {
        let t = inp.time;
        let (x0, x1) = (HDG_X - HDG_HALF_W, HDG_X + HDG_HALF_W);
        // HDG "appears, instead of the heading scale, when the heading information is not available".
        if self.hdg_flag.visible(inp.heading.is_none(), t) {
            cv.text(RED, 30.0, HDG_X, (HDG_TOP + HDG_BOT) / 2.0 - 11.5, "HDG", Just::Center); // red (p2323); size [inferred]
        }
        let Some(hdg) = inp.heading.map(|h| h.rem_euclid(360.0)) else {
            self.check_hdg.visible(false, t);
            return;
        };
        cv.rect(TAPE, x0, HDG_BOT, x1, HDG_TOP);
        cv.mask_begin();
        cv.rect(WHITE, x0, HDG_BOT, x1, HDG_TOP + 1.0);
        cv.mask_end();
        cv.mask_use(true);
        let span = HDG_HALF_W / HDG_PX_PER_DEG + 3.0;
        let mut marks = vec![];
        let mut d = ((hdg - span) / 5.0).ceil() as i32 * 5;
        while (d as f32) <= hdg + span {
            let x = HDG_X + (d as f32 - hdg) * HDG_PX_PER_DEG;
            let ten = d.rem_euclid(10) == 0;
            marks.extend([(x, HDG_TOP), (x, HDG_TOP - if ten { HDG_LONG } else { HDG_SHORT })]);
            if ten {
                let tens = d.rem_euclid(360) / 10;
                let size = if tens % 3 == 0 { 26.0 } else { 22.0 };
                cv.text(WHITE, size, x, HDG_LABEL_TOP - 0.77 * size, &tens.to_string(), Just::Center);
            }
            d += 5;
        }
        cv.lines(WHITE, 2.5, &marks);
        // Current track: a green diamond on the scale (p2281: 14 x 20 px, centre 11 px under the top line).
        if let Some(trk) = inp.track {
            let off = ((trk - hdg + 540.0).rem_euclid(360.0) - 180.0) * HDG_PX_PER_DEG;
            if off.abs() < HDG_HALF_W {
                let (x, y) = (HDG_X + off, HDG_TOP - 10.8);
                cv.outline(GREEN, 2.5, &[(x, y + 10.0), (x + 7.0, y), (x, y - 10.0), (x - 7.0, y)]);
            }
        }
        cv.mask_use(false);
        cv.lines(WHITE, 2.5, &[(x0, HDG_TOP), (x1, HDG_TOP), (x0, HDG_TOP), (x0, HDG_BOT), (x1, HDG_TOP), (x1, HDG_BOT)]);
        cv.rect(YELLOW, HDG_X - 2.25, HDG_TOP, HDG_X + 2.25, HDG_REF_TOP);

        // CHECK HDG: "Heading information on both PFDs differs by more than 5 deg." Amber (p2323).
        let disagree = inp.other_heading.is_some_and(|o| ((o - hdg + 540.0).rem_euclid(360.0) - 180.0).abs() > 5.0);
        if self.check_hdg.visible(disagree, t) {
            cv.text(AMBER, 26.0, HDG_X - 30.0, HDG_TOP + 10.0, "CHECK HDG", Just::Right); // position [inferred]
        }
    }

    /// FCOM DSC-31-20-20-40, general airspeed indications (p2291-2294).
    fn airspeed(&mut self, cv: &mut dyn Canvas, inp: &PfdInput) {
        let t = inp.time;
        let xc = (SPD_X0 + SPD_X1) / 2.0;
        // SPD "appears, instead of the airspeed scale, when no speed information is available".
        let speed = match inp.cas {
            Adr::Normal(v) => Some(v.max(SPD_MIN)),
            Adr::NoData => Some(SPD_MIN),
            Adr::Fail => None,
        };
        if self.spd_flag.visible(speed.is_none(), t) {
            cv.text(RED, 30.0, xc, SPD_REF_Y - 11.5, "SPD", Just::Center); // red as on p2292; size [inferred]
        }
        // Mach "appears ... if the aircraft speed is more than M 0.5. No longer appears, if the aircraft
        // speed is less than M 0.45"; the MACH flag "flashes for 9 s, then no longer appears".
        self.mach_on = match inp.mach.normal() {
            Some(m) => if self.mach_on { m >= 0.45 } else { m > 0.5 },
            None => false,
        };
        if self.mach_flag.flashes(inp.mach == Adr::Fail, t) {
            cv.text(RED, 30.0, MACH_X, MACH_Y, "MACH", Just::Center); // red as on p2294; place [inferred]
        }
        if let (true, Some(m)) = (self.mach_on, inp.mach.normal()) {
            let thousandths = (m * 1000.0).round().clamp(0.0, 999.0) as i32;
            cv.text(GREEN, 30.0, MACH_X, MACH_Y, &format!(".{thousandths:03}"), Just::Center); // ".626" (p2292)
        }
        let Some(v) = speed else {
            self.trend_on = false;
            return;
        };

        let (top, bot) = (SPD_REF_Y + SPD_HALF, SPD_REF_Y - SPD_HALF);
        cv.rect(TAPE, SPD_X0, bot, SPD_X1, top);
        // Marks and labels scroll under the scale's ends: clip them to it.
        cv.mask_begin();
        cv.rect(WHITE, SPD_X0, bot, SPD_X1 + 1.0, top);
        cv.mask_end();
        cv.mask_use(true);
        let span = SPD_HALF / SPD_PX_PER_KT + 5.0;
        let first = (((v - span).max(SPD_MIN) / 10.0).ceil() * 10.0) as i32;
        let mut marks = vec![];
        let mut kt = first;
        while (kt as f32) <= v + span {
            let y = SPD_REF_Y + (kt as f32 - v) * SPD_PX_PER_KT;
            marks.extend([(SPD_TICK_X0, y), (SPD_TICK_X1, y)]);
            if kt % 20 == 0 {
                cv.text(WHITE, SPD_LABEL_SIZE, SPD_LABEL_X, y - SPD_LABEL_SIZE * 0.385, &kt.to_string(), Just::Right);
            }
            kt += 10;
        }
        cv.lines(WHITE, 2.5, &marks);
        cv.mask_use(false);
        cv.lines(WHITE, 2.5, &[(SPD_X0, top), (SPD_LINE_X1, top), (SPD_X0, bot), (SPD_LINE_X1, bot)]);

        // Speed trend: "the airspeed that the aircraft will reach in 10 s ... Appears, when the speed trend
        // is more than 2 kt. No longer appears, when the speed trend is less than 1 kt." A yellow line from
        // the reference line with an open arrowhead (p2281, p2292) [measured: x 93.5, head 13 x 13 px].
        let trend = if matches!(inp.cas, Adr::Normal(_)) { inp.speed_trend_kt } else { None };
        self.trend_on = match trend {
            Some(d) => if self.trend_on { d.abs() >= 1.0 } else { d.abs() > 2.0 },
            None => false,
        };
        if let (true, Some(d)) = (self.trend_on, trend) {
            let x = 93.5;
            let tip = SPD_REF_Y + (d * SPD_PX_PER_KT).clamp(-SPD_HALF, SPD_HALF);
            let back = -13.0 * d.signum();
            cv.lines(YELLOW, 2.5, &[(x, SPD_REF_Y), (x, tip)]);
            cv.strip(YELLOW, 2.5, &[(x - 6.5, tip + back), (x, tip), (x + 6.5, tip + back)]);
        }

        // Speed reference line (p2293): a yellow line across the marks ending in a triangle pointing at
        // the scale, and a yellow dash at the scale's left edge [measured: line x 92-123, triangle to x 132,
        // 11.6 px high; dash x 22-35].
        cv.lines(YELLOW, 2.6, &[(92.0, SPD_REF_Y), (123.0, SPD_REF_Y), (21.7, SPD_REF_Y), (35.1, SPD_REF_Y)]);
        cv.polygon(YELLOW, &[(122.5, SPD_REF_Y), (132.5, SPD_REF_Y + 5.8), (132.5, SPD_REF_Y - 5.8)]);
    }

    /// FCOM DSC-31-20-20-30 (p2287-2290).
    fn attitude(&mut self, cv: &mut dyn Canvas, inp: &PfdInput) {
        let t = inp.time;
        // ATT: "No attitude data is available. The attitude and guidance indications no longer appear."
        let Some((pitch, roll)) = inp.attitude else {
            self.chevrons = false;
            self.check_att.visible(false, t);
            if self.att_flag.visible(true, t) {
                cv.text(RED, 40.0, CX, CY - 14.0, "ATT", Just::Center); // position [inferred]
            }
            return;
        };
        self.att_flag.visible(false, t);

        let outline = sphere_outline();
        cv.mask_begin();
        cv.polygon(WHITE, &outline);
        cv.mask_end();

        // Earth-referenced part: sky, ground, horizon, pitch scale, roll index and sideslip index.
        cv.mask_use(true);
        cv.push();
        cv.rotate(CX, CY, roll);
        cv.translate(0.0, -pitch * PX_PER_DEG);
        let big = 2000.0;
        cv.rect(SKY, CX - big, CY, CX + big, CY + big);
        cv.rect(GROUND, CX - big, CY - big, CX + big, CY);
        cv.lines(WHITE, 3.0, &[(CX - big, CY), (CX + big, CY)]);
        self.pitch_scale(cv, pitch, roll);
        cv.pop();
        cv.mask_use(false);

        // Roll index and sideslip index turn with the horizon but are not clipped by the sphere
        // (p2287: they sit on the sphere's top edge, under the fixed scale).
        cv.push();
        cv.rotate(CX, CY, roll);
        self.roll_index(cv, inp.lat_acc_g);
        cv.pop();

        self.roll_scale(cv);
        self.aircraft_symbol(cv);

        // CHECK ATT: "Attitude data on both PFDs differs by more than 5 deg."
        let disagree = inp.other_attitude.is_some_and(|(p2, r2)| (p2 - pitch).abs() > 5.0 || (r2 - roll).abs() > 5.0);
        if self.check_att.visible(disagree, t) {
            cv.text(AMBER, 26.0, SPHERE_X0 + 8.0, CY + 120.0, "CHECK ATT", Just::Left); // position [inferred]
        }
    }

    /// Pitch scale: 10 deg marks from -80 to +80 and 2.5 deg marks from -10 to +30 (FCOM p2288).
    /// Drawn in the rotated, pitch-shifted frame, so y = CY + deg * PX_PER_DEG.
    fn pitch_scale(&mut self, cv: &mut dyn Canvas, pitch: f32, roll: f32) {
        let mut segs: Vec<Pt> = vec![];
        let mut q = -320; // quarter steps of 2.5 deg: -80 .. +80
        while q <= 320 {
            let deg = q as f32 * 0.25;
            let y = CY + deg * PX_PER_DEG;
            q += 10;
            if deg == 0.0 {
                continue;
            }
            let ten = deg % 10.0 == 0.0;
            let fine = (-10.0..=30.0).contains(&deg);
            if !ten && !fine {
                continue;
            }
            // p2281 scaled to this device: 10 deg marks 41 px either side, numbers ending 63 px from the
            // centre; 5 deg and 2.5 deg marks medium and short (p2287) [measured roughly].
            let half = if ten { 41.0 } else if deg % 5.0 == 0.0 { 21.0 } else { 11.0 };
            segs.extend([(CX - half, y), (CX + half, y)]);
            if ten {
                let label = format!("{}", deg.abs() as i32);
                cv.text(WHITE, 22.0, CX - 63.0, y - 8.0, &label, Just::Right);
                cv.text(WHITE, 22.0, CX + 63.0, y - 8.0, &label, Just::Left);
            }
        }
        cv.lines(WHITE, 2.5, &segs);

        // Recovery chevrons: appear above 25 deg / below -13 deg pitch or above 45 deg bank, go when
        // pitch is back under 22 deg / over -10 deg and bank under 40 deg (FCOM p2288; the FCOM joins the
        // removal conditions with "or", read here as all three) [inferred]. Red chevrons pointing to the
        // horizon (p2288 figure); their places on the scale [inferred].
        let excess = pitch > 25.0 || pitch < -13.0 || roll.abs() > 45.0;
        let back = pitch < 22.0 && pitch > -10.0 && roll.abs() < 40.0;
        self.chevrons = if self.chevrons { !back } else { excess };
        if self.chevrons {
            for d in [30.0f32, 40.0, 50.0, 60.0, 70.0] {
                chevron(cv, CY + (d + 5.0) * PX_PER_DEG, -1.0);
            }
            for d in [-20.0f32, -30.0, -40.0, -50.0, -60.0] {
                chevron(cv, CY + (d - 5.0) * PX_PER_DEG, 1.0);
            }
        }
    }

    /// The yellow roll index triangle and the sideslip trapezoid under it (FCOM p2289 figure).
    fn roll_index(&mut self, cv: &mut dyn Canvas, lat_acc_g: Option<f32>) {
        let r = ROLL_R - 9.0; // a gap under the fixed triangle, as on p2289
        let tri = [(CX, CY + r), (CX - 10.0, CY + r - 16.0), (CX + 10.0, CY + r - 16.0)];
        cv.outline(YELLOW, 2.5, &tri);
        // 1 cm per 0.2 g, stop at 0.3 g. Direction (index moves opposite to the lateral acceleration,
        // like a ball) [inferred, check in the sim].
        let Some(g) = lat_acc_g else {
            cv.text(RED, 22.0, CX, CY + r - 44.0, "SI", Just::Center); // invalid: red "SI" (p2289 figure)
            return;
        };
        let dx = (-g / 0.2 * PX_PER_CM).clamp(-1.5 * PX_PER_CM, 1.5 * PX_PER_CM);
        let (y0, y1) = (CY + r - 20.0, CY + r - 30.0);
        let trap = [(CX + dx - 15.0, y1), (CX + dx - 11.0, y0), (CX + dx + 11.0, y0), (CX + dx + 15.0, y1)];
        cv.outline(YELLOW, 2.5, &trap);
    }

    /// Fixed roll scale: marks at 0, 10, 20, 30 and 45 deg (FCOM p2288); 0 is the fixed yellow triangle.
    fn roll_scale(&mut self, cv: &mut dyn Canvas) {
        for a in [-30.0f32, -20.0, -10.0, 10.0, 20.0, 30.0] {
            // small radial boxes [measured shape, p2287 at 400 dpi]
            let (w, l) = (4.0, 14.0);
            let rad = a.to_radians();
            let (s, c) = (rad.sin(), rad.cos());
            let p = |r: f32, side: f32| (CX + r * s + side * c, CY + r * c - side * s);
            cv.outline(WHITE, 2.0, &[p(ROLL_R, -w), p(ROLL_R + l, -w), p(ROLL_R + l, w), p(ROLL_R, w)]);
        }
        let mut segs = vec![];
        for a in [-45.0f32, 45.0] {
            segs.push(polar(ROLL_R, a));
            segs.push(polar(ROLL_R + 16.0, a));
        }
        cv.lines(WHITE, 2.5, &segs);
        let tri = [(CX, CY + ROLL_R), (CX - 11.0, CY + ROLL_R + 18.0), (CX + 11.0, CY + ROLL_R + 18.0)];
        cv.polygon(BLACK, &tri);
        cv.outline(YELLOW, 2.5, &tri);
    }

    /// Fixed aircraft reference: two L-shaped wings and a centre square, black with a yellow outline
    /// and a dark edge (p2281 scaled to this device: wings 168 to 93 px from the centre, bar 17 px with
    /// its top 10 px above the centre, stub 17 px wide down to 26 px below; square 18 px) [measured].
    fn aircraft_symbol(&mut self, cv: &mut dyn Canvas) {
        let edge = |cv: &mut dyn Canvas, pts: &[Pt]| {
            cv.outline(BLACK, 7.0, pts);
            cv.outline(YELLOW, 3.0, pts);
        };
        for side in [-1.0f32, 1.0] {
            let (outer, inner) = (CX + side * 168.0, CX + side * 93.0);
            let (top, bot, stub) = (CY + 10.0, CY - 7.0, CY - 26.0);
            let x_in = inner + side * 17.0; // the stub hangs from the inner end of the bar
            cv.rect(BLACK, outer.min(inner), bot, outer.max(inner), top);
            cv.rect(BLACK, x_in.min(inner), stub, x_in.max(inner), bot);
            edge(cv, &[(outer, top), (inner, top), (inner, stub), (x_in, stub), (x_in, bot), (outer, bot)]);
        }
        let s = 9.0;
        let sq = [(CX - s, CY - s), (CX - s, CY + s), (CX + s, CY + s), (CX + s, CY - s)];
        cv.polygon(BLACK, &sq);
        edge(cv, &sq);
    }
}

/// A red chevron pointing up (dir 1) or down (dir -1) at height y, in the pitch-scale frame.
fn chevron(cv: &mut dyn Canvas, y: f32, dir: f32) {
    let (w, h, t) = (34.0, 22.0 * dir, 10.0 * dir);
    // Each arm is a parallelogram (polygons must be convex); the stroke thickens away from the apex.
    for s in [-1.0f32, 1.0] {
        cv.polygon(RED, &[(CX + s * w, y - h), (CX, y), (CX, y - t), (CX + s * w, y - h - t)]);
    }
}
