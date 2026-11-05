//! A380 system display (SD, lower ECAM), rebuilt from the Airbus documents (QTR FCOM, then KAL FCOM, then
//! the Briefing for Pilots, BRIEF) with FBW's values where they give none (`docs/10` §2). FBW's React SD
//! (`instruments/src/SD/`, PORTABLE, `docs/10` row 14) and its msfs-sdk SDv2 (REIMPLEMENT, row 13) are
//! read for values only; no FBW display code is translated.
//!
//! The SD is "divided into three sections" (BRIEF p206; QTR DSC-31-40-10, p2592 figure): the main zone on
//! top (a system page, the STATUS page or a MORE page), the permanent data zone (perm.rs: temperatures,
//! time and G load, weights and fuel) and the ATC mailbox at the bottom (not drawn: the datalink is not
//! ported). Drawn, one file per page:
//! - ENG (eng.rs): DSC-70-90-60 with FBW's Trent 900 (nacelle-sim, 2026-10-22), laid out as BRIEF p294's
//!   Trent page (N2, N3, FF, oil, vibrations N1/N2/N3, nacelle temperature).
//! - APU (apu.rs): DSC-49-20-40 with FBW's PW980 (generators, bleed, APU FU, N, EGT, memos).
//! - ELEC AC (elec_ac.rs): DSC-24-20 with FBW's electrical system (busbars, TRs, generators, EXT, RAT, ties).
//! Which page shows is the ECAM core's (`ecam::sd_page`).
//!
//! Geometry is measured on the FCOM's whole-SD figure (p2592, 400 dpi): the DU image is the black area
//! 1 094 x 1 459 px at (735, 627), the DU's 3:4, so device px = (figure px - origin) x 0.7020. Page figures
//! are scaled to the same device px by their own DU edges (each page file says how).
use crate::cds::colour::{AMBER, WHITE};
use crate::draw::{Canvas, Just, Pt, Rgba};

mod apu;
mod elec_ac;
mod eng;
mod perm;

pub use apu::{ApuBleed, ApuGen, ApuPage};
pub use elec_ac::{ElecAcPage, EngGen, ExtState, ExtUnit, Galley, Rat, StatInv, Ties};
pub use eng::{EngColumn, EngPage, Ignition, StartValve};
pub use perm::{isa_deviation, GLoadMonitor, Line, Permanent, TimeSource, Utc, Word};

pub const W: f32 = 768.0;
pub const H: f32 = 1024.0;
/// Lower edge of the main zone: the permanent data zone's upper line (p2592: 667.5 px from the top).
pub const MAIN_BOTTOM: f32 = H - 667.5;

/// The page title: white, underlined, top left (p2592 "CRUISE": cap height 26 px, left edge 7, baseline
/// 29 px and underline 34.5 px from the top) [measured].
const TITLE_SIZE: f32 = 34.0;
const TITLE_X: f32 = 7.0;
const TITLE_Y: f32 = H - 29.0;
const TITLE_LINE_Y: f32 = H - 34.5;
/// B612 Mono's advance, 0.65 em for every glyph (cap height 0.76 em) [measured: X-Plane's
/// `Resources/fonts/B612Mono-Regular.ttf`, the face the plugin loads, through FreeType at 1 000 px].
const ADVANCE_EM: f32 = 0.65;

/// SD pages, numbered as FBW's (`fbw-a380x/src/systems/shared/src/EcamSystemPages.ts:10-29`, review 016b),
/// which the ECP keys' L:var uses (`A32NX_ECAM_SD_CURRENT_PAGE_INDEX`, behaviour `ecam-cp.xml`). The list
/// is the ECP's (QTR p2663-2667; BRIEF p207).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Eng,
    Apu,
    Bleed,
    Cond,
    Press,
    Door,
    ElecAc,
    ElecDc,
    Fuel,
    Wheel,
    Hyd,
    Fctl,
    Cb,
    Crz,
    Status,
    Video,
}

impl Page {
    pub const ALL: [Page; 16] = [Page::Eng, Page::Apu, Page::Bleed, Page::Cond, Page::Press, Page::Door, Page::ElecAc,
                                 Page::ElecDc, Page::Fuel, Page::Wheel, Page::Hyd, Page::Fctl, Page::Cb, Page::Crz,
                                 Page::Status, Page::Video];

    pub fn code(self) -> u8 {
        Page::ALL.iter().position(|&p| p == self).unwrap_or(0) as u8
    }

    pub fn from_code(code: f64) -> Option<Page> {
        let k = code.round();
        (0.0..16.0).contains(&k).then(|| Page::ALL[k as usize])
    }

    /// The title as displayed (BRIEF p207's list; QTR figures: "ENGINE" p4128, "CRUISE" p2592).
    pub fn title(self) -> &'static str {
        match self {
            Page::Eng => "ENGINE",
            Page::Apu => "APU",
            Page::Bleed => "BLEED",
            Page::Cond => "COND",
            Page::Press => "CAB PRESS",
            Page::Door => "DOOR/OXY",
            Page::ElecAc => "ELEC AC",
            Page::ElecDc => "ELEC DC",
            Page::Fuel => "FUEL",
            Page::Wheel => "WHEEL",
            Page::Hyd => "HYD",
            Page::Fctl => "F/CTL",
            Page::Cb => "C/B",
            Page::Crz => "CRUISE",
            Page::Status => "STATUS",
            Page::Video => "VIDEO",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SdInput {
    /// Display clock (s), for pulsing and timers.
    pub time: f64,
    /// The page shown in the main zone; None: an empty main zone.
    pub page: Option<Page>,
    pub perm: Permanent,
    pub eng: EngPage,
    pub apu: ApuPage,
    pub elec_ac: ElecAcPage,
}

#[derive(Default)]
pub struct Sd {
    eng: eng::EngState,
    apu: apu::ApuState,
    elec_ac: elec_ac::ElecAcState,
}

impl Sd {
    pub fn draw(&mut self, cv: &mut dyn Canvas, inp: &SdInput) {
        match inp.page {
            Some(Page::Eng) => self.eng_page(cv, inp),
            Some(Page::Apu) => self.apu_page(cv, inp),
            Some(Page::ElecAc) => self.elec_ac_page(cv, inp),
            Some(p) => title(cv, p.title()),
            None => {}
        }
        perm::draw(cv, &inp.perm);
    }
}

/// Device y for a measure from the top (the figures are measured top down; the canvas is Y up).
fn y(top: f32) -> f32 {
    H - top
}

fn polar((x, y): Pt, r: f32, deg: f32) -> Pt {
    let a = deg.to_radians();
    (x + r * a.cos(), y + r * a.sin())
}

/// A radial stroke on a dial between two radii.
fn radial(cv: &mut dyn Canvas, c: Rgba, width: f32, centre: Pt, r0: f32, r1: f32, deg: f32) {
    cv.lines(c, width, &[polar(centre, r0, deg), polar(centre, r1, deg)]);
}

/// A page title, underlined over its width.
fn title(cv: &mut dyn Canvas, s: &str) {
    cv.text(WHITE, TITLE_SIZE, TITLE_X, TITLE_Y, s, Just::Left);
    let w = TITLE_SIZE * ADVANCE_EM * s.chars().count() as f32;
    cv.lines(WHITE, 2.0, &[(TITLE_X + 1.0, TITLE_LINE_Y), (TITLE_X + w, TITLE_LINE_Y)]);
}

/// A value with its last digits smaller, right-aligned at `x` ("93.8", "13:28.00"): `big` in `size`, then
/// `small` in `size x ratio`.
fn big_small(cv: &mut dyn Canvas, c: Rgba, size: f32, ratio: f32, x: f32, y: f32, big: &str, small: &str) {
    let s = size * ratio;
    cv.text(c, s, x, y, small, Just::Right);
    let xs = x - s * ADVANCE_EM * small.chars().count() as f32;
    cv.text(c, size, xs, y, big, Just::Right);
}

/// Amber XX in place of a value that is not available (DSC-31-40-20, p2670:22-27).
fn xx(cv: &mut dyn Canvas, size: f32, x: f32, y: f32, just: Just) {
    cv.text(AMBER, size, x, y, "XX", just);
}
