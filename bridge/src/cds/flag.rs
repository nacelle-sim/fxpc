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
