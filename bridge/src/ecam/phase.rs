//! The ECAM's 12 flight phases (FCOM DSC-31-40-10, p2596-2597), in the order and with the bounds of the
//! p2596 figure: 1 ELEC PWR, 2 first engine started, 3 second engine at takeoff power, 4 80 kt, 5 V1,
//! 6 liftoff, 7 400 ft or 15 s after liftoff, 8 1 500 ft or 2 min after liftoff, 9 800 ft, 10 touchdown,
//! 11 80 kt, 12 last engine shutdown, back to 1 after 5 min.
//! FBW's thresholds fill in what the figure gives only by name (REIMPLEMENT values, docs/10 §2; review
//! 016b), from `fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts`.
//! The FCOM wins where they differ: in phase 7 a thrust reduction goes to 9, then 9 to 8 crossing
//! 1 500 ft (p2597:10-12), whatever the height; FBW also requires RA 800 ft or less.

/// What the phases follow, each step.
#[derive(Clone, Copy, Debug, Default)]
pub struct PhaseInputs {
    /// Main gear compressed (LGCIU).
    pub on_ground: bool,
    /// Computed airspeed (kt), None without valid air data.
    pub cas: Option<f64>,
    /// V1 (kt) from the FMS; None while the FMS is not ported (phase 5 is then not reached).
    pub v1: Option<f64>,
    /// Radio height (ft): None when every radio altimeter has failed, infinite above their range.
    pub ra: Option<f64>,
    /// Engines running: N1 above 15 % (`FwsFlightPhases.ts:183-188`).
    pub engines_running: usize,
    /// Engines whose thrust lever is at takeoff power (`FwsFlightPhases.ts:217-220`).
    pub engines_to_power: usize,
}

/// The 80 kt bound, with hysteresis: set above 83 kt, reset below 77 kt (`FwsFlightPhases.ts:201`).
const KT80: (f64, f64) = (83.0, 77.0);
/// V1 with 3 kt either side (`FwsFlightPhases.ts:206`).
const V1_MARGIN: f64 = 3.0;
/// Ground confirmed after 1 s, airborne after 2 s (`FwsFlightPhases.ts:116, 137`).
const GROUND_S: f64 = 1.0;
const AIRBORNE_S: f64 = 2.0;
/// Phase 6 ends at 400 ft or 15 s after liftoff, phase 7 at 1 500 ft or 2 min (p2596; FBW
/// `FwsFlightPhases.ts:138-139`); phase 12 lasts 5 min (p2596; FBW `:129`).
const PHASE6: (f64, f64) = (400.0, 15.0);
const PHASE7: (f64, f64) = (1500.0, 120.0);
const APPROACH_FT: f64 = 800.0;
const PHASE12_S: f64 = 300.0;

#[derive(Default)]
pub struct FlightPhases {
    /// 0 until the first step.
    phase: u8,
    t: f64,
    /// Ground or airborne, confirmed, and since when the raw state differs.
    ground: bool,
    differs_since: Option<f64>,
    above_80: bool,
    above_v1: bool,
    liftoff_at: f64,
    shutdown_at: f64,
}

impl FlightPhases {
    pub fn phase(&self) -> u8 {
        self.phase
    }

    pub fn step(&mut self, dt: f64, i: &PhaseInputs) -> u8 {
        self.t += dt;
        self.confirm_ground(i.on_ground);
        let cas = i.cas.unwrap_or(0.0);
        self.above_80 = hysteresis(self.above_80, cas, KT80.0, KT80.1);
        self.above_v1 = i.v1.is_some_and(|v1| hysteresis(self.above_v1, cas, v1 + V1_MARGIN, v1 - V1_MARGIN));
        let running = i.engines_running > 0;
        let to_power = i.engines_to_power >= 2;
        // Radio height: a failed set counts as "not below" any bound.
        let ra = i.ra.unwrap_or(f64::INFINITY);
        let since_liftoff = self.t - self.liftoff_at;
        let next = match self.phase {
            0 => self.initial(i, to_power, ra),
            1 => if running { 2 } else { 1 },
            2 if !running => 1,
            2 if to_power => 3,
            3..=5 if !self.ground => 6,
            // A rejected takeoff: above 80 kt to phase 10, below it to phase 11 (`FwsFlightPhases.ts:264, 284`).
            3..=5 if !to_power => if self.above_80 { 10 } else { 11 },
            3..=5 => if !self.above_80 { 3 } else if self.above_v1 { 5 } else { 4 },
            6 | 7 if !to_power => 9,
            6 if ra > PHASE6.0 || since_liftoff > PHASE6.1 => 7,
            7 if ra > PHASE7.0 || since_liftoff > PHASE7.1 => 8,
            8 | 9 if i.on_ground => 10,
            8 if ra < APPROACH_FT && !to_power => 9,
            // A go-around from phase 9 restarts the takeoff phases.
            9 if to_power => if ra <= PHASE6.0 { 6 } else { 7 },
            9 if ra > PHASE7.0 => 8,
            10 if !self.above_80 => 11,
            10 if to_power => 4,
            11 if !running => 12,
            11 if to_power => 3,
            12 if running => 2,
            12 if self.t - self.shutdown_at > PHASE12_S => 1,
            p => p,
        };
        if next != self.phase {
            match next {
                6 => self.liftoff_at = self.t,
                // The go-around timers run from the go-around.
                7 if self.phase == 9 => self.liftoff_at = self.t,
                12 => self.shutdown_at = self.t,
                _ => {}
            }
            self.phase = next;
        }
        self.phase
    }

    /// The phase to start in, from the state the aircraft is in when the systems start.
    fn initial(&mut self, i: &PhaseInputs, to_power: bool, ra: f64) -> u8 {
        self.ground = i.on_ground;
        let cas = i.cas.unwrap_or(0.0);
        self.above_80 = cas > KT80.0;
        match (i.on_ground, i.engines_running > 0) {
            (true, false) => 1,
            (true, true) if to_power => if self.above_80 { 4 } else { 3 },
            (true, true) => if self.above_80 { 10 } else { 2 },
            (false, _) if to_power && ra <= PHASE7.0 => 7,
            (false, _) if ra < APPROACH_FT => 9,
            (false, _) => 8,
        }
    }

    fn confirm_ground(&mut self, raw: bool) {
        if raw == self.ground {
            self.differs_since = None;
            return;
        }
        let since = *self.differs_since.get_or_insert(self.t);
        if self.t - since >= if raw { GROUND_S } else { AIRBORNE_S } {
            self.ground = raw;
            self.differs_since = None;
        }
    }
}

fn hysteresis(state: bool, v: f64, set: f64, reset: f64) -> bool {
    if v > set {
        true
    } else if v < reset {
        false
    } else {
        state
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(p: &mut FlightPhases, s: f64, i: PhaseInputs) -> u8 {
        let mut ph = 0;
        for _ in 0..(s * 10.0).round() as usize {
            ph = p.step(0.1, &i);
        }
        ph
    }

    /// A whole flight through the p2596 figure's phases (V1 known).
    #[test]
    fn a_flight_runs_through_the_twelve_phases() {
        let mut p = FlightPhases::default();
        let gnd = PhaseInputs { on_ground: true, cas: Some(0.0), v1: Some(150.0), ra: Some(0.0), ..Default::default() };
        assert_eq!(run(&mut p, 1.0, gnd), 1);
        let running = PhaseInputs { engines_running: 4, ..gnd };
        assert_eq!(run(&mut p, 1.0, running), 2);
        let to = PhaseInputs { engines_to_power: 4, ..running };
        assert_eq!(run(&mut p, 1.0, to), 3);
        assert_eq!(run(&mut p, 1.0, PhaseInputs { cas: Some(90.0), ..to }), 4);
        assert_eq!(run(&mut p, 1.0, PhaseInputs { cas: Some(160.0), ..to }), 5);
        let air = PhaseInputs { on_ground: false, cas: Some(170.0), ra: Some(30.0), ..to };
        assert_eq!(run(&mut p, 1.0, air), 5, "airborne after 2 s only");
        assert_eq!(run(&mut p, 1.5, air), 6);
        assert_eq!(run(&mut p, 1.0, PhaseInputs { ra: Some(450.0), ..air }), 7);
        assert_eq!(run(&mut p, 1.0, PhaseInputs { ra: Some(1600.0), ..air }), 8);
        let approach = PhaseInputs { engines_to_power: 0, ra: Some(700.0), cas: Some(140.0), ..air };
        assert_eq!(run(&mut p, 1.0, approach), 9);
        let rollout = PhaseInputs { on_ground: true, ra: Some(0.0), ..approach };
        assert_eq!(run(&mut p, 0.1, rollout), 10, "touchdown is immediate");
        assert_eq!(run(&mut p, 1.0, PhaseInputs { cas: Some(60.0), ..rollout }), 11);
        let shut = PhaseInputs { cas: Some(0.0), engines_running: 0, ..rollout };
        assert_eq!(run(&mut p, 1.0, shut), 12);
        assert_eq!(run(&mut p, 299.0, shut), 12);
        assert_eq!(run(&mut p, 2.0, shut), 1, "5 min after the last engine shutdown");
    }

    #[test]
    fn phase_7_goes_to_9_on_thrust_reduction_then_8_at_1500_ft() {
        // p2597:10-12, at any height: FBW's 800 ft condition is not applied.
        let mut p = FlightPhases::default();
        let climb = PhaseInputs { on_ground: false, cas: Some(180.0), ra: Some(1000.0), engines_running: 4,
                                  engines_to_power: 4, ..Default::default() };
        assert_eq!(run(&mut p, 1.0, climb), 7);
        let reduced = PhaseInputs { engines_to_power: 0, ..climb };
        assert_eq!(run(&mut p, 1.0, reduced), 9);
        assert_eq!(run(&mut p, 1.0, PhaseInputs { ra: Some(1600.0), ..reduced }), 8);
    }

    #[test]
    fn without_v1_the_takeoff_stays_in_phase_4_and_a_rejected_takeoff_goes_to_10_then_11() {
        let mut p = FlightPhases::default();
        let to = PhaseInputs { on_ground: true, cas: Some(120.0), ra: Some(0.0), engines_running: 4,
                               engines_to_power: 4, ..Default::default() };
        assert_eq!(run(&mut p, 1.0, PhaseInputs { cas: Some(0.0), ..to }), 3);
        assert_eq!(run(&mut p, 1.0, to), 4);
        assert_eq!(run(&mut p, 1.0, PhaseInputs { cas: Some(180.0), ..to }), 4);
        let rto = PhaseInputs { engines_to_power: 0, ..to };
        assert_eq!(run(&mut p, 1.0, rto), 10);
        assert_eq!(run(&mut p, 1.0, PhaseInputs { cas: Some(40.0), ..rto }), 11);
    }

    #[test]
    fn the_80_kt_bound_has_hysteresis() {
        assert!(hysteresis(false, 84.0, 83.0, 77.0));
        assert!(hysteresis(true, 80.0, 83.0, 77.0));
        assert!(!hysteresis(false, 80.0, 83.0, 77.0));
        assert!(!hysteresis(true, 76.0, 83.0, 77.0));
    }
}
