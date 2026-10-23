//! Which page the SD shows (QTR DSC-31-40-30, p2675-2676; priority p2643:12-17): a page the crew selects on
//! the ECP comes first (p2675 note), then the page that follows the flight phase, with the start and check
//! pages over it:
//! - DOOR before engine start and during 5 min after the last engine shutdown (phases 1 and 12);
//! - APU while the APU MASTER sw is ON, until the APU has been AVAIL for 10 s;
//! - ENG while an engine starts or cranks, and during takeoff until 1 500 ft or the thrust reduction
//!   (phases 3 to 7);
//! - WHEEL during taxi-out until takeoff thrust (phase 2), and after landing gear extension until the last
//!   engine shutdown;
//! - F/CTL during the flight control checks;
//! - CRUISE from 1 500 ft or the thrust reduction until landing gear extension (phases 8 and 9).
//! FBW's values fill what the FCOM leaves open (`FwsSystemDisplayLogic.ts`, review 016b): F/CTL for 20 s
//! after a sidestick deflection above 0.05 or a rudder deflection above 0.2, in phase 2 (`:169-183`); the
//! order of the start and check pages: ENG, APU, F/CTL (`:123-247`).
//! Not yet: alert and advisory pages (an FWS stream), the ENG START selector's IGN START position (the
//! selector is not in the generated glue: an engine start shows ENG from the starter), the ALL key's 3 s
//! cycle and STATUS.
use crate::sd::Page;

/// APU page until the APU has been AVAIL for 10 s (p2675).
const APU_AVAIL_S: f64 = 10.0;
/// F/CTL page for 20 s after the controls move, in phase 2; thresholds on the sidestick and rudder
/// deflection ratios (FBW `FwsSystemDisplayLogic.ts:9-15, 169-183`, review 016b).
const FCTL_S: f64 = 20.0;
const SIDESTICK: f64 = 0.05;
const RUDDER: f64 = 0.2;

#[derive(Clone, Copy, Debug, Default)]
pub struct SdPageInputs {
    pub phase: u8,
    /// The page selected on the ECP (the glue's `A32NX_ECAM_SD_CURRENT_PAGE_INDEX`), None: none.
    pub manual: Option<Page>,
    pub apu_master_on: bool,
    pub apu_avail: bool,
    /// An engine is in its start or crank sequence.
    pub engine_starting: bool,
    /// Largest sidestick (pitch, roll) and rudder deflection, as ratios of full travel.
    pub sidestick: f64,
    pub rudder: f64,
    /// Every landing gear downlocked.
    pub gear_down: bool,
}

#[derive(Default)]
pub struct SdPages {
    t: f64,
    apu_avail_since: Option<f64>,
    fctl_until: f64,
}

impl SdPages {
    pub fn step(&mut self, dt: f64, i: &SdPageInputs) -> Option<Page> {
        self.t += dt;
        self.apu_avail_since = match (i.apu_master_on && i.apu_avail, self.apu_avail_since) {
            (true, since) => Some(since.unwrap_or(self.t)),
            (false, _) => None,
        };
        if i.phase == 2 && (i.sidestick > SIDESTICK || i.rudder > RUDDER) {
            self.fctl_until = self.t + FCTL_S;
        } else if i.phase != 2 {
            self.fctl_until = 0.0;
        }
        if i.phase == 0 {
            return None;
        }
        if let Some(p) = i.manual {
            return Some(p);
        }
        let apu = i.apu_master_on && self.apu_avail_since.is_none_or(|s| self.t - s < APU_AVAIL_S);
        if i.engine_starting {
            Some(Page::Eng)
        } else if apu {
            Some(Page::Apu)
        } else if self.t < self.fctl_until {
            Some(Page::Fctl)
        } else {
            Some(phase_page(i.phase, i.gear_down))
        }
    }
}

/// The page for a flight phase (p2675-2676).
fn phase_page(phase: u8, gear_down: bool) -> Page {
    match phase {
        2 => Page::Wheel,
        3..=7 => Page::Eng,
        8 | 9 if gear_down => Page::Wheel,
        8 | 9 => Page::Crz,
        10 | 11 => Page::Wheel,
        _ => Page::Door,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(phase: u8) -> SdPageInputs {
        SdPageInputs { phase, gear_down: true, ..Default::default() }
    }

    #[test]
    fn flight_phase_pages() {
        let mut s = SdPages::default();
        assert_eq!(s.step(1.0, &at(0)), None, "unpowered");
        assert_eq!(s.step(1.0, &at(1)), Some(Page::Door));
        assert_eq!(s.step(1.0, &at(2)), Some(Page::Wheel));
        for p in 3..=7 {
            assert_eq!(s.step(1.0, &at(p)), Some(Page::Eng));
        }
        assert_eq!(s.step(1.0, &SdPageInputs { gear_down: false, ..at(8) }), Some(Page::Crz));
        assert_eq!(s.step(1.0, &at(9)), Some(Page::Wheel), "gear extended in approach");
        assert_eq!(s.step(1.0, &at(11)), Some(Page::Wheel));
        assert_eq!(s.step(1.0, &at(12)), Some(Page::Door));
    }

    #[test]
    fn manual_first_then_start_apu_and_checks() {
        let mut s = SdPages::default();
        let apu = SdPageInputs { apu_master_on: true, ..at(1) };
        assert_eq!(s.step(1.0, &apu), Some(Page::Apu));
        assert_eq!(s.step(1.0, &SdPageInputs { apu_avail: true, ..apu }), Some(Page::Apu));
        assert_eq!(s.step(9.0, &SdPageInputs { apu_avail: true, ..apu }), Some(Page::Apu));
        assert_eq!(s.step(1.0, &SdPageInputs { apu_avail: true, ..apu }), Some(Page::Door), "AVAIL for 10 s");
        assert_eq!(s.step(1.0, &SdPageInputs { engine_starting: true, ..at(1) }), Some(Page::Eng));
        assert_eq!(s.step(1.0, &SdPageInputs { manual: Some(Page::Hyd), engine_starting: true, ..at(1) }),
                   Some(Page::Hyd));
        assert_eq!(s.step(1.0, &SdPageInputs { sidestick: 0.5, ..at(2) }), Some(Page::Fctl));
        assert_eq!(s.step(19.0, &at(2)), Some(Page::Fctl));
        assert_eq!(s.step(1.0, &at(2)), Some(Page::Wheel), "20 s after the last movement");
    }
}
