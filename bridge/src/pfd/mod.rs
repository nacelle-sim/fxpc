//! A380 primary flight display, rebuilt from the A380 FCOM (DSC-31-20-20, "EFIS - PFD").
//! No FlyByWire display code is translated: FBW's PFD is built on msfs-sdk (docs/10 row 13, REIMPLEMENT;
//! since 2026-10-20 its values may be used, compared with the FCOM, docs/10 §2).
//! Its data comes from FBW's Rust systems (PORTABLE), e.g. the IR's ARINC 429 attitude words.
//!
//! Drawn, by FCOM section (one file each; data from FBW's systems where they are ported, otherwise from
//! X-Plane as noted in `displays.rs`, or bench inputs that stay hidden in the sim until their source exists):
//! - -20 on ground (ground.rs): sidestick order and maximum deflection, RWY AHEAD; the FD yaw bar is drawn
//!   with the FD bars;
//! - -30 attitude (attitude.rs): sphere, pitch and roll scales, sideslip, chevrons, ATT and CHECK ATT;
//! - -40 airspeed (speed.rs): scale, trend (an ADR-derived stand-in for the PRIMs'), Mach, targets,
//!   takeoff, characteristic and protection speeds, VMAX (the ADR's VMO/MMO in the sim), DECEL, SPD LIM;
//! - -50/-60 altitude (altitude.rs): scale, window and drum, target, ground ribbon, NEG, ALT, CHECK ALT,
//!   QNH/STD (X-Plane's baro setting until the FCU/EFIS panel is ported), altitude alert;
//! - -70 radio altitude (radio.rs), -80 vertical speed (vs.rs), -90 heading/track with the selected
//!   heading (heading.rs), -100 FD bars and FPV (guidance.rs), -120 FMA (fma.rs), -140 to -160 the
//!   lower area (lower.rs).
//! - -110 approach guidance (approach.rs): LOC/G/S and FLS scales, flags, LS information, markers, LS
//!   reminders; the LS course pointer with the heading scale.
//! - -50 also: V/DEV, MDA, amber digits below the MDA on an NPA, landing elevation, metres (METER pb),
//!   ALT SEL, the baro reference's transition flashing.
//! - -130 backup scales (backup.rs): BUSS from AoA bands given as inputs, GPS altitude.
//! Not drawn yet: the NPA-without-FLS VOR information;
//! within the others, for want of data: bank and pitch protection marks (FCDC), tail strike limit and
//! beta target (PRIMs), TCAS (DSC-34), the TRUE reference.
//! One file per FCOM section. Geometry and colours are measured from the FCOM's PFD overview figure (DSC-31-20-20-10, p2281,
//! rendered at 400 dpi with `pdftoppm`): the DU image is the black area 1150 x 1533 px at (754, 1016)
//! inside a 21 px bevel, exactly the DU's 3:4, so device px = (figure px - origin) x 0.6679 on both
//! axes. (Until 2026-10-13 the bevel was counted as screen: everything was 2-5 % small and shifted.)
//! Section figures (p2287-2356) are scaled to it by a shared feature, e.g. a scale's spacing. Behaviour follows the FCOM text; anything the FCOM does not state is
//! marked [inferred].
use std::collections::HashMap;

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
/// Managed targets and constraints (p2281's managed speed target, bright core).
pub const MAGENTA: Rgba = [230.0 / 255.0, 40.0 / 255.0, 230.0 / 255.0, 1.0];
/// Airspeed scale background [measured: p2281, uniform 64/64/64].
pub const TAPE: Rgba = [64.0 / 255.0, 64.0 / 255.0, 64.0 / 255.0, 1.0];

/// Aircraft symbol centre. p2281: sphere sides, heading reference and radio altitude centred on x 336.3,
/// the aircraft symbol and roll scale on 333.3, symbol centre at y 648.75 [measured]; one centre here.
pub const CX: f32 = 336.0;
pub const CY: f32 = 648.3;
/// The speed reference line, the altitude window and V/S zero share the aircraft symbol's level
/// (p2281: 647.9-648.75).
const REF_Y: f32 = CY;

mod altitude;
mod approach;
mod attitude;
mod backup;
mod fma;
mod ground;
mod guidance;
mod heading;
mod lower;
mod radio;
mod speed;
mod vs;

pub use approach::{Approach, LsKind, Marker};
pub use backup::{Buss, BUSS_PX_PER_DEG};
pub use fma::{FmaBox, FmaCell};
pub use vs::vs_px;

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
    /// Radio altitude in ft (median of the valid radio altimeters, FCOM p2317); `ra_failed`: all three
    /// radio altimeters failed (failure warning, not just out of range).
    pub radio_alt_ft: Option<f32>,
    pub ra_failed: bool,
    /// From the FMS (not ported; bench inputs until then): the minimum (DH/MDH) and the transition
    /// altitude, in ft.
    pub minimum_ft: Option<f32>,
    pub transition_alt_ft: Option<f32>,
    // Lower area.
    /// FBW's SFCC 1: slat and flap FPPU angles (deg), selected configuration, alpha/speed lock; None
    /// when its words are not valid.
    pub slats_flaps: Option<SlatsFlaps>,
    /// All landing gear downlocked (LGCIU 1).
    pub gear_downlocked: bool,
    pub on_ground: bool,
    pub ground_speed_kt: Option<f32>,
    pub speedbrake: Option<Speedbrake>,
    /// Rudder trim (deg, right +) and the aircraft's maximum rudder trim (deg).
    pub rudder_trim_deg: Option<f32>,
    pub rudder_trim_max_deg: Option<f32>,
    /// Pitch trim (THS, deg, nose up +) and the gross weight CG (% MAC).
    pub pitch_trim_deg: Option<f32>,
    pub gw_cg: Option<f32>,
    /// MEMO and limitation lines from the FWS (not ported: bench inputs until then).
    pub memo: Vec<Line>,
    pub limitations: Vec<Line>,
    // Flight guidance (PRIMs, AFS CP: not ported, bench inputs until then).
    /// FMA annunciations and the message line under the FMA.
    pub fma: Vec<FmaCell>,
    pub fma_message: Option<Line>,
    /// FD orders while the FDs are engaged.
    pub fd: Option<FdOrders>,
    /// FPV/VV selected (TRK-FPA, or HDG-V/S with the VV pb), and its flight path angle and drift (deg)
    /// from the IR.
    pub fpv_selected: bool,
    pub fpv: Option<(f32, f32)>,
    /// Targets (PRIMs/FCU backup/FMS): speed (kt; managed or selected), altitude (ft; selected or an
    /// FMS constraint), selected heading/track (deg; shown in HDG/TRK or with the AP/FDs off).
    pub speed_target: Option<(f32, Target)>,
    /// Speeds marked on the airspeed scale (kt): takeoff (FMS), characteristic and protection speeds
    /// (PRIMs; with all PRIMs lost the ADRs give VMO/MMO as VMAX, FCOM p2301).
    pub speeds: SpeedBugs,
    pub alt_target: Option<(f32, Target)>,
    pub hdg_target: Option<f32>,
    /// AP engaged and glideslope captured (PRIMs, not ported: bench inputs until then); both inhibit the
    /// altitude alert (FCOM p2313-2314).
    pub ap_engaged: bool,
    pub gs_captured: bool,
    /// An engine running: on ground the sidestick order and its maximum deflection then appear (p2284).
    pub engine_running: bool,
    /// Sidestick order, both sidesticks combined (FCDC; X-Plane's joystick axes until FBW's flight
    /// controls are ported): pitch (aft +) and roll (right +), each -1 to 1 of full deflection.
    pub sidestick: Option<(f32, f32)>,
    /// OANS runway advisory, "RWY AHEAD" (not ported: bench input).
    pub rwy_ahead: bool,
    /// Approach guidance: LS scales, LS information, markers, LS course (MMR, DME, FMS, EFIS CP; not
    /// ported: bench inputs).
    pub approach: Approach,
    /// From the FMS (not ported: bench inputs): flight phase, transition level (ft), V/DEV (the vertical
    /// profile's altitude minus the aircraft's, ft; given from the T/D or in descent and approach), MDA
    /// (barometric, ft) and whether a non-precision approach is flown, the destination's landing
    /// elevation (ft).
    pub fms_phase: FmsPhase,
    pub transition_level_ft: Option<f32>,
    pub vdev_ft: Option<f32>,
    pub mda_ft: Option<f32>,
    pub npa: bool,
    pub landing_elev_ft: Option<f32>,
    /// AFS CP METER pb (PRIMs; bench input), and ALT SEL: the selected altitude or constraint cannot be
    /// displayed.
    pub meter: bool,
    pub alt_sel_lost: bool,
    /// All three ADRs off: in flight the backup scales replace speed and altitude (DSC-31-20-20-130). The
    /// BUSS's AoA and bands (IRs; bench inputs until a source exists) and the GPS altitude (ft, from the
    /// IRs; X-Plane's elevation in the sim).
    pub all_adrs_off: bool,
    pub buss: Option<Buss>,
    pub gps_alt_ft: Option<f32>,
    /// Altitude in ft with the selected reference (baro-corrected for QNH, pressure altitude for STD)
    /// from this side's ADR, the reference, and the other PFD's altitude when both use the same
    /// reference (CHECK ALT).
    pub altitude: Adr,
    pub baro: Option<Baro>,
    pub other_altitude: Option<f32>,
}

impl PfdInput {
    /// "In flight, when all ADRs are off, the following backup scales appear" (p2347). Their data come
    /// through the IRs (p3184), so with the IRs' attitude only [inferred]; this also keeps an unpowered
    /// cockpit (LGCIU without power reads "not on ground") out of it.
    pub fn backup(&self) -> bool {
        self.all_adrs_off && !self.on_ground && self.attitude.is_some()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SlatsFlaps {
    pub slat_deg: f32,
    pub flap_deg: f32,
    /// FBW's FLAPS_CONF_INDEX: 0, 1, 1+F, 2, 2S, 3, FULL.
    pub conf: u8,
    pub alpha_lock: bool,
}

/// The speedbrakes' commanded position (0-1, half extension at 0.5) and the ground spoilers' arming.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Speedbrake {
    pub commanded: f32,
    pub armed: bool,
}

/// Speeds on the airspeed scale, FCOM DSC-31-20-20-40 (p2294-2303).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpeedBugs {
    pub v1: Option<f32>,
    pub vr: Option<f32>,
    pub v2: Option<f32>,
    pub f: Option<f32>,
    pub s: Option<f32>,
    pub green_dot: Option<f32>,
    pub short_term: Option<f32>,
    /// Descent speed range (low, high).
    pub margins: Option<(f32, f32)>,
    pub vfe_next: Option<f32>,
    pub vmax: Option<f32>,
    /// The high speed protection speed, and whether the protection is available (normal law).
    pub high_prot: Option<(f32, bool)>,
    pub vls: Option<f32>,
    pub v_alpha_prot: Option<f32>,
    pub v_alpha_max: Option<f32>,
    /// DECEL: autobrake active and decelerating (BCS).
    pub decel: bool,
    /// SPD LIM: characteristic speeds lost.
    pub spd_lim: bool,
}

/// FMS flight phase, as far as the PFD needs it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FmsPhase {
    #[default]
    Other,
    Climb,
    Descent,
    Approach,
}

/// Selected targets are cyan, managed ones (FMS) magenta (FCOM p2293-2294, p2307-2308).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Target {
    #[default]
    Selected,
    Managed,
}

impl Target {
    fn colour(self) -> Rgba {
        match self {
            Target::Selected => CYAN,
            Target::Managed => MAGENTA,
        }
    }
}

/// FD orders in degrees of attitude scale (None: not valid) and which bars the modes call for.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FdOrders {
    pub pitch: Option<f32>,
    pub roll: Option<f32>,
    pub yaw: Option<f32>,
    pub pitch_shown: bool,
    pub roll_shown: bool,
    pub yaw_shown: bool,
}

/// A text line in its colour (MEMO, limitations).
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub text: String,
    pub colour: Rgba,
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
    ra_flag: Flag,
    dh_flag: Flag,
    /// Rudder trim indication: last value and how long it stays up.
    rud_last: Option<f32>,
    rud_until: f64,
    /// Airborne since the start (the pitch trim display then waits for a landing below 30 kt).
    flown: bool,
    /// FMA texts by (column, line) and when they last changed (the 10 s white box).
    fma_seen: HashMap<(u8, u8), (String, f64)>,
    fd_flag: Flag,
    fpv_flag: Flag,
    alt_alert: altitude::AltAlert,
    loc_flag: Flag,
    gs_flag: Flag,
    dme_flag: Flag,
    /// The LS reminder or flag shown, and its 9 s flashing.
    ls_msg: Flag,
    ls_msg_text: Option<&'static str>,
    alt_sel_flag: Flag,
}

impl Pfd {
    pub fn draw(&mut self, cv: &mut dyn Canvas, inp: &PfdInput) {
        self.attitude(cv, inp);
        self.on_ground_indications(cv, inp);
        self.airspeed(cv, inp);
        self.heading(cv, inp);
        self.vertical_speed(cv, inp);
        self.altitude(cv, inp);
        self.radio_altitude(cv, inp);
        self.approach(cv, inp);
        self.lower_area(cv, inp);
        self.fma(cv, inp);
    }
}
