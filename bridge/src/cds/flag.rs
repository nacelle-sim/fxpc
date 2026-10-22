//! Flashing indications.

/// A flag that "flashes for 9 s, then remains steady" (FCOM, every PFD flag).
#[derive(Default)]
pub struct Flag {
    since: Option<f64>,
}

impl Flag {
    /// Updates the flag and says whether to draw it this frame. Flash rate 1 Hz [inferred].
    pub fn visible(&mut self, on: bool, t: f64) -> bool {
        if !on {
            self.since = None;
            return false;
        }
        let t0 = *self.since.get_or_insert(t);
        let age = t - t0;
        age >= 9.0 || age.fract() < 0.5
    }

    /// For flags that flash for 9 s, "then no longer appear" (MACH).
    pub fn flashes(&mut self, on: bool, t: f64) -> bool {
        if !on {
            self.since = None;
            return false;
        }
        let age = t - *self.since.get_or_insert(t);
        age < 9.0 && age.fract() < 0.5
    }
}

/// An indication that pulses for a while after it appears, then remains steady (EWD: IDLE pulses for
/// 10 s, REV unlocked for 9 s; FCOM DSC-70-90-40/-42).
#[derive(Default)]
pub struct Pulse {
    since: Option<f64>,
}

impl Pulse {
    /// Updates the indication; the brightness to draw it at this frame, or None while it is off.
    pub fn level(&mut self, on: bool, t: f64, pulse_s: f64) -> Option<f32> {
        if !on {
            self.since = None;
            return None;
        }
        Some(pulse_level(t - *self.since.get_or_insert(t), pulse_s))
    }
}

/// FBW's pulse: a 1 s period, the first half at half brightness, for `pulse_s`; then steady
/// (`fbw-a380x/src/systems/instruments/src/EWD/style.scss:8-22`, REIMPLEMENT values, docs/10 §2).
pub fn pulse_level(age: f64, pulse_s: f64) -> f32 {
    if age < pulse_s && age.fract() < 0.5 {
        0.5
    } else {
        1.0
    }
}
