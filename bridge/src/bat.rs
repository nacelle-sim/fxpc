//! The BAT voltage display, `BAT 1 (2) (APU) (ESS) VOLTAGE INDICATION` on the maintenance panel (QTR DSC-24-20-30,
//! p1773: "The voltage of the selected battery"; KAL p1663), a small LCD beside the BAT selector. Rebuilt from
//! the FCOM with FBW's values where it gives none (`docs/10` §2; FBW's `fbw-a380x/src/systems/instruments/src/BAT/`
//! is PORTABLE, rows 14-15, read for behaviour and values only).
//! - Content: the selected battery's voltage as `dd.d` and a small `V` (p1773 shows "26.8" and a raised V);
//!   nothing at OFF (FBW `BatDisplay.tsx:78-85`, `blankWhenOff`).
//! - ANN LT test: with the switch at TEST the LCD shows 8 in every digit (QTR p3043, DSC-33-20-20: the numbers 8
//!   appear on each LCD, the BAT voltage indication among them), `88.8` and the V. FBW also needs DC 2 powered
//!   (`BatDisplay.tsx:33`); the FCOM names no supply for the indication [unverified], so FBW's rule is kept.
//! - Refresh: the digits start blank and are refreshed one at a time, 1 000 ms, then 130 ms per digit, in a
//!   1 260 ms cycle; each digit takes the value current when its turn comes, so a change shows as a mix of old
//!   and new digits (FBW `BatDisplay.tsx:8-10, 48-76`: its updater "updates one digit at a time"). FBW's timer
//!   starts at 200 ms unless the first battery is BAT 1 (`:20`); the A380X mounts its one display with the
//!   selector OFF (flight files, `common/flt/apron.FLT:407`), so 200 ms.
//! - Digits: 7 segments drawn as polygons (`cds/seg.rs`), white on black as on the figure; FBW's blue backlight
//!   (`BAT/style.scss:10-18`, opacity 0.5) is its own workaround for a shared mesh (`:16`) and is not drawn.
//!
//! Device size [measured, `fxpc.msfs_gltf.Reader` on `A380_COCKPIT_LOD00.gltf`, material `BAT`, node `DYN_SCREEN`]:
//! the screen is one quad (UV u 0-1, v 0-0.5). Its edges are 26.742 and 26.507 mm wide and 7.535 and 7.590 mm
//! high (opposite edges differ by 0.1-0.2 mm), so 26.62 x 7.56 mm: aspect 3.52. FBW draws into a 256 x 128 target
//! (`panel.cfg:118-122`) but only the top half is on the glass. The device has square pixels on the glass: 512
//! wide and 2 x 512 / 3.52 = 291 high, the visible part being its top half (canvas y from H/2 to H; the glTF's
//! v runs down and `models.py` flips it for OBJ8 [inferred: confirmed in the sim only]). Nothing is drawn below.
//!
//! Layout, from the p1773 figure at 400 dpi [measured]: the digits are 48 px tall in a window 84 px tall (0.57),
//! 15 px above the window's bottom (0.18); the V is 24 px tall and 22 px wide, its top 9 px above the digits' top
//! (0.19 digit heights), 29 px right of the last digit (0.6) and 13 px from the window's right edge (0.27).
//! The window is wider on the quad than on the figure, so the content is right aligned as FBW's is
//! (`index.tsx:23`, `text-anchor: end`). Segment proportions: `cds/seg.rs` [inferred].
use crate::cds::colour::WHITE;
use crate::cds::seg::{self, SegStyle};
use crate::draw::{Canvas, Just};

pub const W: f32 = 512.0;
pub const H: f32 = 291.0;

/// The part of the device the quad shows (UV v 0-0.5): its top half.
const VIS_BOTTOM: f32 = H / 2.0;
const VIS_H: f32 = H / 2.0;
const DIGIT_H: f32 = 0.57 * VIS_H;
const BASE_Y: f32 = VIS_BOTTOM + 0.18 * VIS_H;
/// The V's right edge, cap height and baseline; B612 Mono's cap height is 0.76 em (sd/mod.rs).
const V_RIGHT: f32 = W - 0.27 * DIGIT_H;
const V_CAP: f32 = 0.5 * DIGIT_H;
const V_SIZE: f32 = V_CAP / 0.76;
const V_BASE: f32 = BASE_Y + DIGIT_H + 0.19 * DIGIT_H - V_CAP;
/// The last digit's right edge: the V's width (0.46) and the space before it (0.6).
const DIGITS_RIGHT: f32 = V_RIGHT - (0.46 + 0.6) * DIGIT_H;

/// FBW's refresh timing in ms (`BatDisplay.tsx:8-10`).
const BASE_DELAY_MS: f64 = 1_000.0;
const DIGIT_REFRESH_MS: f64 = 130.0;
const CYCLE_MS: f64 = BASE_DELAY_MS + 2.0 * DIGIT_REFRESH_MS;
/// The timer at start (`BatDisplay.tsx:20`).
const START_MS: f64 = 200.0;

/// The battery the BAT selector picks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Selected {
    Off,
    Bat1,
    Bat2,
    Ess,
    Apu,
}

impl Selected {
    /// FBW's knob values: 0 ESS, 1 APU, 2 OFF, 3 BAT 1, 4 BAT 2 (`BAT/index.tsx:18-19`); a value outside 0-4 is
    /// OFF (`:13-16`). FBW also writes 2 back to the knob's L:var, which the display does not.
    pub fn from_knob(v: f64) -> Self {
        if !(0.0..=4.0).contains(&v) {
            return Selected::Off;
        }
        match v.round() as u8 {
            0 => Selected::Ess,
            1 => Selected::Apu,
            3 => Selected::Bat1,
            4 => Selected::Bat2,
            _ => Selected::Off,
        }
    }

    /// The battery's number in FBW's variables, `A32NX_ELEC_BAT_n_POTENTIAL` (BAT 1 = 1, BAT 2 = 2, ESS = 3,
    /// APU = 4: `a380_systems/src/electrical/direct_current.rs:78, 81, 83, 85`).
    pub fn number(self) -> Option<usize> {
        match self {
            Selected::Off => None,
            Selected::Bat1 => Some(1),
            Selected::Bat2 => Some(2),
            Selected::Ess => Some(3),
            Selected::Apu => Some(4),
        }
    }
}

/// The ANN LT switch at TEST (L:var 0; 1 BRT, 2 DIM) lights every digit of the LCD while DC 2 is powered
/// (QTR p3043; FBW `BatDisplay.tsx:33`).
pub fn lights_test(ann: f64, dc2_powered: bool) -> bool {
    ann < 0.5 && dc2_powered
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BatInput {
    pub selected: Selected,
    /// The selected battery's potential (V); 0 at OFF.
    pub volts: f32,
    pub test: bool,
}

impl Default for BatInput {
    fn default() -> Self {
        Self { selected: Selected::Off, volts: 0.0, test: false }
    }
}

/// The three digits the display is heading for: `dd.d` with a leading zero (FBW `BatDisplay.tsx:31-45`), or
/// 888 during the test. A value that is not a number reads 0 (FBW writes NaN for some electrical values
/// without power) and the LCD holds 99.9 [inferred].
pub fn display_value(volts: f32, test: bool) -> [char; 3] {
    if test {
        return ['8'; 3];
    }
    let v = if volts.is_finite() { volts.clamp(0.0, 99.9) } else { 0.0 };
    let s: Vec<char> = format!("{v:04.1}").chars().collect();
    [s[0], s[1], s[3]]
}

/// The LCD: the digits it holds and the refresh cycle's timer.
pub struct Bat {
    digits: [char; 3],
    /// ms into the refresh cycle.
    timer: f64,
    /// How many digits of this cycle are refreshed.
    updated: usize,
    last: Option<f64>,
}

impl Default for Bat {
    fn default() -> Self {
        Self { digits: [' '; 3], timer: START_MS, updated: 0, last: None }
    }
}

impl Bat {
    /// FBW's updater (`BatDisplay.tsx:51-76`): every digit takes `target` when its turn comes in the cycle.
    fn step(&mut self, dt_ms: f64, target: [char; 3]) {
        self.timer += dt_ms;
        for i in 0..3 {
            if self.timer >= BASE_DELAY_MS + i as f64 * DIGIT_REFRESH_MS && self.updated < i + 1 {
                self.digits[i] = target[i];
                self.updated = i + 1;
            }
        }
        while self.timer >= CYCLE_MS {
            self.timer -= CYCLE_MS;
            self.updated = 0;
        }
    }

    /// One frame at display time `t` (s): the refresh runs while the display is blank too (FBW's does).
    pub fn draw(&mut self, cv: &mut dyn Canvas, inp: &BatInput, t: f64) {
        let dt = self.last.map_or(0.0, |l| (t - l).max(0.0));
        self.last = Some(t);
        self.step(dt * 1000.0, display_value(inp.volts, inp.test));
        if inp.selected == Selected::Off {
            return;
        }
        let [a, b, c] = self.digits;
        seg::digits(cv, WHITE, &SegStyle::new(DIGIT_H), DIGITS_RIGHT, BASE_Y, &format!("{a}{b}.{c}"));
        cv.text(WHITE, V_SIZE, V_RIGHT, V_BASE, "V", Just::Right);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cds::seg::tests::Rec;

    #[test]
    fn voltage_formats_as_two_integer_digits_and_one_decimal() {
        assert_eq!(display_value(28.2, false), ['2', '8', '2']);
        assert_eq!(display_value(5.04, false), ['0', '5', '0']);
        assert_eq!(display_value(0.0, false), ['0', '0', '0']);
        assert_eq!(display_value(26.84, false), ['2', '6', '8']);
        assert_eq!(display_value(9.96, false), ['1', '0', '0']);
        // Not a number or out of the LCD's range.
        assert_eq!(display_value(f32::NAN, false), ['0', '0', '0']);
        assert_eq!(display_value(-3.0, false), ['0', '0', '0']);
        assert_eq!(display_value(250.0, false), ['9', '9', '9']);
    }

    #[test]
    fn the_test_shows_888_only_with_dc_2() {
        assert_eq!(display_value(28.2, true), ['8'; 3]);
        assert!(lights_test(0.0, true));
        assert!(!lights_test(0.0, false));
        assert!(!lights_test(1.0, true));
        assert!(!lights_test(2.0, true));
        assert!(!lights_test(f64::NAN, true));
    }

    #[test]
    fn knob_values_pick_the_battery() {
        let pick = |v: f64| Selected::from_knob(v).number();
        assert_eq!([pick(0.0), pick(1.0), pick(2.0), pick(3.0), pick(4.0)], [Some(3), Some(4), None, Some(1), Some(2)]);
        // Out of range, and not a number: OFF.
        assert_eq!([pick(-1.0), pick(5.0), pick(100.0), pick(f64::NAN)], [None; 4]);
        assert_eq!(Selected::from_knob(3.0), Selected::Bat1);
        assert_eq!(Selected::from_knob(2.0), Selected::Off);
    }

    #[test]
    fn digits_refresh_one_at_a_time() {
        let mut bat = Bat::default();
        let target = ['2', '8', '2'];
        bat.step(0.0, target);
        assert_eq!(bat.digits, [' '; 3]);
        // The timer starts at 200 ms: the first digit comes after 800 ms, the second 130 ms later, the third 130 later.
        bat.step(799.0, target);
        assert_eq!(bat.digits, [' '; 3]);
        bat.step(2.0, target);
        assert_eq!(bat.digits, ['2', ' ', ' ']);
        bat.step(130.0, target);
        assert_eq!(bat.digits, ['2', '8', ' ']);
        bat.step(130.0, target);
        assert_eq!(bat.digits, ['2', '8', '2']);
        // A new target shows as old and new digits mixed, from the first digit on, one cycle later.
        let new = ['5', '6', '7'];
        bat.step(500.0, new);
        assert_eq!(bat.digits, ['2', '8', '2']);
        bat.step(500.0, new);
        assert_eq!(bat.digits, ['5', '8', '2'], "timer {}", bat.timer);
        bat.step(130.0, new);
        assert_eq!(bat.digits, ['5', '6', '2']);
        bat.step(130.0, new);
        assert_eq!(bat.digits, ['5', '6', '7']);
    }

    #[test]
    fn a_long_frame_refreshes_every_digit_once_and_keeps_the_phase() {
        let mut bat = Bat::default();
        bat.step(5_000.0, ['2', '8', '2']);
        assert_eq!(bat.digits, ['2', '8', '2']);
        // 200 + 5 000 ms = four cycles of 1 260 ms and 160 ms over.
        assert!((bat.timer - 160.0).abs() < 1e-9);
        assert_eq!(bat.updated, 0);
    }

    fn frame(bat: &mut Bat, inp: &BatInput, t: f64) -> Rec {
        let mut rec = Rec::default();
        bat.draw(&mut rec, inp, t);
        rec
    }

    #[test]
    fn blank_at_off_but_the_refresh_keeps_running() {
        let mut bat = Bat::default();
        let on = BatInput { selected: Selected::Bat1, volts: 28.2, test: false };
        let off = BatInput { selected: Selected::Off, volts: 0.0, test: false };
        for k in 0..60 {
            let rec = frame(&mut bat, &off, k as f64 * 0.05);
            assert!(rec.polys.is_empty() && rec.texts.is_empty());
        }
        // Three seconds on: the digits FBW's hidden display took from the OFF position (0 V) show first.
        assert_eq!(bat.digits, ['0', '0', '0']);
        let rec = frame(&mut bat, &on, 3.0);
        assert_eq!(rec.polys.len(), 6 + 6 + 1 + 6, "00.0 and its point");
        assert_eq!(rec.texts.len(), 1);
    }

    #[test]
    fn only_the_visible_half_of_the_device_is_drawn() {
        let styles = [BatInput { selected: Selected::Bat1, volts: 28.2, test: false },
                      BatInput { selected: Selected::Ess, volts: 8.8, test: true },
                      BatInput { selected: Selected::Off, volts: 0.0, test: false }];
        for inp in styles {
            let mut bat = Bat::default();
            let rec = frame(&mut bat, &inp, 0.0);
            let rec2 = frame(&mut bat, &inp, 5.0);
            for p in rec.polys.iter().chain(&rec2.polys).flatten() {
                assert!(p.1 >= H / 2.0 && p.1 <= H && p.0 >= 0.0 && p.0 <= W, "{p:?}");
            }
            for (_, x, y) in rec.texts.iter().chain(&rec2.texts) {
                assert!(*y >= H / 2.0 && *y <= H && *x <= W, "V at {x}, {y}");
            }
        }
    }

    #[test]
    fn the_test_lights_every_segment_with_the_point_and_the_v() {
        let mut bat = Bat::default();
        let test = BatInput { selected: Selected::Bat1, volts: 28.2, test: true };
        frame(&mut bat, &test, 0.0);
        let rec = frame(&mut bat, &test, 5.0);
        assert_eq!(rec.polys.len(), 3 * 7 + 1);
        assert_eq!(rec.texts.iter().map(|t| t.0.as_str()).collect::<Vec<_>>(), ["V"]);
        // 28.2 once the display has refreshed: 5 + 7 + 5 segments and the point.
        let mut bat = Bat::default();
        let on = BatInput { selected: Selected::Bat1, volts: 28.2, test: false };
        frame(&mut bat, &on, 0.0);
        assert_eq!(frame(&mut bat, &on, 5.0).polys.len(), 5 + 7 + 5 + 1);
    }
}
