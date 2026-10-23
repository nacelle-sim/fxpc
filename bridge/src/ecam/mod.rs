//! A minimal ECAM core (nacelle-sim, 2026-10-20: decision 3): the 12 flight phases (`phase.rs`) and the
//! T.O and LDG memos (`memo.rs`), written fresh from the FCOM (DSC-31-40-10) with FBW's values where the
//! FCOM gives none (review 016b). It runs inside `Core`, so the plugin, the bench and the probe step it
//! alike, after FBW's systems. Sensed alerts, the other memos, limitations and checklists are a later FWS
//! stream; SD page selection joins it with the lower ECAM.
//!
//! Outputs, as L:vars (the plugin publishes them as `fxpc/lvar/NAME`):
//! - `FXPC_ECAM_FLIGHT_PHASE`: 1 to 12, 0 while unpowered. FBW's `A32NX_FWC_FLIGHT_PHASE` is not written: FBW's systems
//!   decode it as the A320's phases;
//! - `FXPC_ECAM_MEMO`: 0 none, 1 T.O, 2 LDG; `FXPC_ECAM_MEMO_ITEMS`: bit n set when item n is done.
use std::collections::HashMap;

use systems::shared::arinc429::{Arinc429Word, SignStatus};
use systems::simulation::VariableRegistry;

use crate::core::Registry;
use crate::engines::{tla, XP_ENGINE, XP_LEVER, XP_N1};

pub mod memo;
pub mod phase;

pub use memo::{Memo, MemoInputs};
use memo::Memos;
use phase::{FlightPhases, PhaseInputs};

const OUT: [&str; 3] = ["FXPC_ECAM_FLIGHT_PHASE", "FXPC_ECAM_MEMO", "FXPC_ECAM_MEMO_ITEMS"];

/// Cockpit switches as the generated XLua glue publishes them (overlays/systems.toml `display_refs`):
/// the seat belts and no smoking signs (0 ON, 1 AUTO, 2 OFF [inferred: FBW's runway flight file sets 0
/// and 1, its hangar file 2 and 2]) and the cabin crew's CABIN READY.
pub const SEATBELTS: &str = "fxpc/lvar/XMLVAR_SWITCH_OVHD_INTLT_SEATBELT_Position";
pub const NO_SMOKING: &str = "fxpc/lvar/XMLVAR_SWITCH_OVHD_INTLT_NOSMOKING_Position";
pub const CABIN_READY: &str = "fxpc/lvar/A32NX_CABIN_READY";
/// "Speed Brake, -0.5 = armed, 0 = off, 1 = max deployment" (DataRefs.txt:1064).
const SPEEDBRAKE: &str = "sim/flightmodel/controls/sbrkrqst";

/// Engine running: N1 above 15 % (`FwsFlightPhases.ts:183-188`).
const N1_RUNNING: f64 = 15.0;
/// Thrust lever at takeoff power: at or above 36.7 deg TLA (`FwsFlightPhases.ts:217-220`; the FLX detent
/// with a FLEX temperature also counts there, which needs the FMS).
const TLA_TO_POWER: f32 = 36.7;
/// FBW's auto brake mode for RTO (`FwsCore.ts:3101`, `FwsMemos.ts:613`).
const AUTOBRAKE_RTO: f64 = 6.0;
/// The core runs once the DC essential bus has been powered for 1 s, so that the sensors it reads (LGCIU,
/// ADR, RA) report; unpowered, there is no phase (0) and it starts afresh [inferred: the FWS computers'
/// supply is not modelled; DC ESS stands in for it].
const POWER: &str = "A32NX_ELEC_DC_ESS_BUS_IS_POWERED";
const POWER_UP_S: f64 = 1.0;

pub struct Ecam {
    phases: FlightPhases,
    memos: Memos,
    pub phase: u8,
    pub memo: Option<Memo>,
    pub items: MemoInputs,
    out: [usize; 3],
    /// LGCIU 1 nose, left, right gear compressed; downlocked.
    compressed: [Option<usize>; 3],
    downlocked: [Option<usize>; 3],
    cas: [Option<usize>; 3],
    ra: [Option<usize>; 3],
    autobrake: Option<usize>,
    flaps_lever: Option<usize>,
    power: Option<usize>,
    powered_for: f64,
}

impl Ecam {
    /// Registers the outputs and finds the inputs among FBW's variables.
    pub fn new(registry: &mut Registry) -> Self {
        let out = OUT.map(|n| registry.get_unprefixed(n.to_owned()).identifier_index());
        let ix = |n: &str| registry.lvar_index(n);
        let gear = |what: &str| ["NOSE", "LEFT", "RIGHT"].map(|g| ix(&format!("A32NX_LGCIU_1_{g}_GEAR_{what}")));
        Self {
            phases: FlightPhases::default(),
            memos: Memos::default(),
            phase: 0,
            memo: None,
            items: MemoInputs::default(),
            out,
            compressed: gear("COMPRESSED"),
            downlocked: gear("DOWNLOCKED"),
            cas: [1, 2, 3].map(|k| ix(&format!("A32NX_ADIRS_ADR_{k}_COMPUTED_AIRSPEED"))),
            ra: [1, 2, 3].map(|k| ix(&format!("A32NX_RA_{k}_RADIO_ALTITUDE"))),
            autobrake: ix("A32NX_AUTOBRAKES_ARMED_MODE"),
            flaps_lever: ix("A32NX_FLAPS_HANDLE_INDEX"),
            power: ix(POWER),
            powered_for: 0.0,
        }
    }

    pub fn step(&mut self, dt: f64, registry: &mut Registry, sim: &HashMap<String, f64>) {
        let powered = self.power.and_then(|i| registry.lvars.get(i)).is_some_and(|l| l.value > 0.5);
        self.powered_for = if powered { self.powered_for + dt } else { 0.0 };
        if self.powered_for < POWER_UP_S {
            self.phases = FlightPhases::default();
            self.memos = Memos::default();
            self.phase = 0;
            self.memo = None;
            for i in self.out {
                registry.lvars[i].value = 0.0;
            }
            return;
        }
        let raw = |i: Option<usize>| i.and_then(|i| registry.lvars.get(i)).map(|l| l.value);
        let word = |i: Option<usize>| raw(i).map(Arinc429Word::<f64>::from);
        let on_ground = self.compressed[1..].iter().any(|&i| raw(i).is_some_and(|v| v > 0.5));
        let cas = self.cas.iter().filter_map(|&i| word(i)).find(|w| w.is_normal_operation()).map(|w| w.value());
        // Radio height: the lowest normal value; no computed data is above the range; all failed is None.
        let words: Vec<_> = self.ra.iter().filter_map(|&i| word(i)).collect();
        let ra = words.iter().filter(|w| w.is_normal_operation()).map(|w| w.value()).reduce(f64::min).or_else(|| {
            words.iter().any(|w| w.ssm() == SignStatus::NoComputedData).then_some(f64::INFINITY)
        });
        let n1 = |e: usize| sim.get(XP_N1[XP_ENGINE[e]]).copied().unwrap_or(0.0);
        let lever = |e: usize| tla(sim.get(XP_LEVER[XP_ENGINE[e]]).copied().unwrap_or(0.0) as f32);
        let engines_running = (0..4).filter(|&e| n1(e) > N1_RUNNING).count();
        let inputs = PhaseInputs {
            on_ground,
            cas,
            v1: None,
            ra,
            engines_running,
            engines_to_power: (0..4).filter(|&e| lever(e) >= TLA_TO_POWER).count(),
        };
        self.phase = self.phases.step(dt, &inputs);
        self.memo = self.memos.step(dt, self.phase, engines_running, ra, on_ground);
        let pos = |d: &str| sim.get(d).map(|v| v.round());
        self.items = MemoInputs {
            signs_on: pos(SEATBELTS) == Some(0.0) && pos(NO_SMOKING).is_some_and(|p| p <= 1.0),
            cabin_ready: sim.get(CABIN_READY).is_some_and(|&v| v > 0.5),
            spoilers_armed: sim.get(SPEEDBRAKE).is_some_and(|&v| (v + 0.5).abs() < 0.1),
            flaps_lever: raw(self.flaps_lever).map(|v| v.round() as u8),
            autobrake_rto: raw(self.autobrake) == Some(AUTOBRAKE_RTO),
            to_config_normal: false,
            gear_down: self.downlocked.iter().all(|&i| raw(i).is_some_and(|v| v > 0.5)),
        };
        let done = self.memo.map_or(0, |m| {
            memo::lines(m, &self.items).1.iter().enumerate().filter(|(_, l)| l.2).fold(0u32, |b, (k, _)| b | 1 << k)
        });
        let memo = match self.memo {
            None => 0.0,
            Some(Memo::To) => 1.0,
            Some(Memo::Ldg) => 2.0,
        };
        for (i, v) in self.out.into_iter().zip([f64::from(self.phase), memo, f64::from(done)]) {
            registry.lvars[i].value = v;
        }
    }
}
