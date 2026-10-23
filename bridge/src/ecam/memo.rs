//! The T.O and LDG memos (FCOM DSC-31-40-10, p2635-2636): when each appears, its items, and whether each
//! item is done (green) or not yet (blue).
//! - T.O memo: "appears after the flight crew starts the engines; memos appear two minutes after the
//!   flight crew starts the third engine" (p2635:8-9); it goes when takeoff power is set (phase 3).
//!   FBW waits for all four engines (`FwsFlightPhases.ts:357-362`); the FCOM wins (review 016b).
//! - LDG memo: below 2 000 ft RA (p2636:7), gone during the landing roll at about 80 kt (p2636:12,
//!   phase 11). FBW resets it above 2 200 ft (review 016b); it is armed only once above that height, so
//!   it does not show while climbing after takeoff [inferred].
//! Items and texts are the p2635 and p2636 figures' (Qatar and Korean Air issues alike). The figures show
//! each item in one colour only; the other form follows their pattern: green "-ITEM VALUE", blue dotted
//! to a 19-character line [inferred]. T.O CONFIG's green "NORM" is FBW's (`EcamMessages/index.ts:47`).

/// One memo item's inputs: done (green) or not (blue).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MemoInputs {
    /// Seat belts sign ON and no smoking (no mobile) sign ON or AUTO [inferred: FBW's runway preset].
    pub signs_on: bool,
    pub cabin_ready: bool,
    pub spoilers_armed: bool,
    /// Flaps lever position (0 UP .. 4 FULL).
    pub flaps_lever: Option<u8>,
    /// Auto brake RTO armed.
    pub autobrake_rto: bool,
    /// The T.O CONFIG test passed (the T.O CONFIG pushbutton; not available yet).
    pub to_config_normal: bool,
    /// Every landing gear downlocked.
    pub gear_down: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Memo {
    To,
    Ldg,
}

/// The memo's title and its items as (blue text, green text, done).
pub fn lines(memo: Memo, i: &MemoInputs) -> (&'static str, Vec<(&'static str, &'static str, bool)>) {
    let signs = ("-SIGNS ..........ON", "-SIGNS ON", i.signs_on);
    let cabin = ("-CABIN .......READY", "-CABIN READY", i.cabin_ready);
    let spoilers = ("-SPLRs .........ARM", "-SPLRs ARM", i.spoilers_armed);
    match memo {
        Memo::To => ("T.O", vec![
            signs,
            cabin,
            spoilers,
            // T.O flaps: lever 1 (1+F on ground), 2 or 3 (FBW: `FwsCore.ts:4699`, review 016b).
            ("-FLAPS..........T.O", "-FLAPS T.O", i.flaps_lever.is_some_and(|f| (1..=3).contains(&f))),
            ("-AUTO BRAKE.... RTO", "-AUTO BRAKE RTO", i.autobrake_rto),
            ("-T.O CONFIG....TEST", "-T.O CONFIG NORM", i.to_config_normal),
        ]),
        Memo::Ldg => ("LDG", vec![
            signs,
            cabin,
            ("-LDG GEAR .....DOWN", "-LDG GEAR DOWN", i.gear_down),
            // Landing flaps: FULL (FBW: `FwsMemos.ts:645`; CONF 3 landing needs the FMS).
            ("-FLAPS .........LDG", "-FLAPS LDG", i.flaps_lever == Some(4)),
            spoilers,
        ]),
    }
}

/// Memo items appear 2 min after the third engine starts (p2635:9).
const TO_MEMO_DELAY_S: f64 = 120.0;
/// LDG memo below 2 000 ft RA (p2636:7), reset above 2 200 ft (FBW, review 016b).
const LDG_FT: (f64, f64) = (2000.0, 2200.0);

#[derive(Default)]
pub struct Memos {
    t: f64,
    three_engines_since: Option<f64>,
    /// Above 2 200 ft RA since the last landing.
    ldg_armed: bool,
    ldg: bool,
}

impl Memos {
    /// Which memo shows, after this step.
    pub fn step(&mut self, dt: f64, phase: u8, engines_running: usize, ra: Option<f64>, on_ground: bool) -> Option<Memo> {
        self.t += dt;
        self.three_engines_since = match (engines_running >= 3, self.three_engines_since) {
            (true, since) => Some(since.unwrap_or(self.t)),
            (false, _) => None,
        };
        let ra = ra.unwrap_or(f64::INFINITY);
        if on_ground && phase != 10 {
            self.ldg_armed = false;
        } else if ra > LDG_FT.1 {
            self.ldg_armed = true;
        }
        self.ldg = match phase {
            8 | 9 => self.ldg_armed && (ra < LDG_FT.0 || (self.ldg && ra <= LDG_FT.1)),
            10 => self.ldg,
            _ => false,
        };
        if self.ldg {
            return Some(Memo::Ldg);
        }
        let to = phase == 2 && self.three_engines_since.is_some_and(|s| self.t - s >= TO_MEMO_DELAY_S);
        to.then_some(Memo::To)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blue_lines_are_19_characters() {
        for memo in [Memo::To, Memo::Ldg] {
            for (blue, _, _) in lines(memo, &MemoInputs::default()).1 {
                assert_eq!(blue.chars().count(), 19, "{blue}");
            }
        }
    }

    #[test]
    fn to_memo_two_minutes_after_the_third_engine_until_takeoff_power() {
        let mut m = Memos::default();
        assert_eq!(m.step(1.0, 2, 2, Some(0.0), true), None);
        assert_eq!(m.step(1.0, 2, 3, Some(0.0), true), None);
        assert_eq!(m.step(119.0, 2, 4, Some(0.0), true), None);
        assert_eq!(m.step(1.0, 2, 4, Some(0.0), true), Some(Memo::To));
        assert_eq!(m.step(1.0, 3, 4, Some(0.0), true), None);
    }

    #[test]
    fn ldg_memo_below_2000_ft_on_approach_not_after_takeoff_and_until_80_kt() {
        let mut m = Memos::default();
        // Climbing through 2 000 ft after takeoff: not armed yet.
        assert_eq!(m.step(1.0, 8, 4, Some(1800.0), false), None);
        assert_eq!(m.step(1.0, 8, 4, Some(5000.0), false), None);
        assert_eq!(m.step(1.0, 8, 4, Some(2100.0), false), None);
        assert_eq!(m.step(1.0, 8, 4, Some(1990.0), false), Some(Memo::Ldg));
        assert_eq!(m.step(1.0, 8, 4, Some(2150.0), false), Some(Memo::Ldg), "hysteresis to 2 200 ft");
        assert_eq!(m.step(1.0, 9, 4, Some(500.0), false), Some(Memo::Ldg));
        assert_eq!(m.step(1.0, 10, 4, Some(0.0), true), Some(Memo::Ldg));
        assert_eq!(m.step(1.0, 11, 4, Some(0.0), true), None);
    }
}
