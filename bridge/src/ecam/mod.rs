//! A minimal ECAM core (nacelle-sim, 2026-10-20: decision 3): the 12 flight phases (`phase.rs`), the
//! T.O and LDG memos (`memo.rs`) and the SD page (`sd_page.rs`), written fresh from the FCOM (DSC-31-40-10,
//! -30) with FBW's values where the FCOM gives none (review 016b). It runs inside `Core`, so the plugin, the
//! bench and the probe step it alike, after FBW's systems. Sensed alerts, the other memos, limitations and
//! checklists are a later FWS stream.
//!
//! Outputs, as L:vars (the plugin publishes them as `fxpc/lvar/NAME`):
//! - `FXPC_ECAM_FLIGHT_PHASE`: 1 to 12, 0 while unpowered. FBW's `A32NX_FWC_FLIGHT_PHASE` is not written: FBW's systems
//!   decode it as the A320's phases;
//! - `FXPC_ECAM_MEMO`: 0 none, 1 T.O, 2 LDG; `FXPC_ECAM_MEMO_ITEMS`: bit n set when item n is done;
//! - `FXPC_ECAM_SD_PAGE`: the SD page in FBW's numbering (`sd::Page::code`), -1 for none.
use std::collections::HashMap;

use systems::shared::arinc429::{Arinc429Word, SignStatus};
use systems::simulation::VariableRegistry;

use crate::core::Registry;
use crate::engines::{tla, XP_ENGINE, XP_LEVER, XP_N1};

pub mod memo;
pub mod phase;
pub mod sd_page;

pub use memo::{Memo, MemoInputs};
use memo::Memos;
use phase::{FlightPhases, PhaseInputs};
use sd_page::{SdPageInputs, SdPages};

use crate::sd::Page;

const OUT: [&str; 4] = ["FXPC_ECAM_FLIGHT_PHASE", "FXPC_ECAM_MEMO", "FXPC_ECAM_MEMO_ITEMS", "FXPC_ECAM_SD_PAGE"];

/// Cockpit switches as the generated XLua glue publishes them (overlays/systems.toml `display_refs`):
/// the seat belts and no smoking signs (0 ON, 1 AUTO, 2 OFF [inferred: FBW's runway flight file sets 0
/// and 1, its hangar file 2 and 2]) and the cabin crew's CABIN READY.
pub const SEATBELTS: &str = "fxpc/lvar/XMLVAR_SWITCH_OVHD_INTLT_SEATBELT_Position";
pub const NO_SMOKING: &str = "fxpc/lvar/XMLVAR_SWITCH_OVHD_INTLT_NOSMOKING_Position";
pub const CABIN_READY: &str = "fxpc/lvar/A32NX_CABIN_READY";
/// "Speed Brake, -0.5 = armed, 0 = off, 1 = max deployment" (DataRefs.txt:1064).
const SPEEDBRAKE: &str = "sim/flightmodel/controls/sbrkrqst";
/// The SD page selected on the ECP: the generated glue's L:var from the ECP keys (behaviour `ecam-cp.xml`;
/// -1 none, else FBW's page numbers).
pub const SD_PAGE_SELECTED: &str = "fxpc/lvar/A32NX_ECAM_SD_CURRENT_PAGE_INDEX";
/// Engines in their start sequence (DataRefs.txt:5492; the test shell's two engines).
const STARTERS: [&str; 2] = ["sim/flightmodel2/engines/starter_is_running[0]", "sim/flightmodel2/engines/starter_is_running[1]"];
/// Sidestick and rudder deflection ratios, captain and first officer (DataRefs.txt:4112-4117): FBW's
/// flight controls are not ported.
const SIDESTICKS: [&str; 4] = ["sim/cockpit2/controls/yoke_pitch_ratio", "sim/cockpit2/controls/yoke_roll_ratio",
                               "sim/cockpit2/controls/yoke_pitch_ratio_copilot", "sim/cockpit2/controls/yoke_roll_ratio_copilot"];
const RUDDERS: [&str; 2] = ["sim/cockpit2/controls/yoke_heading_ratio", "sim/cockpit2/controls/yoke_heading_ratio_copilot"];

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
    sd_pages: SdPages,
    pub phase: u8,
    pub memo: Option<Memo>,
    pub items: MemoInputs,
    pub sd_page: Option<Page>,
    out: [usize; 4],
    /// LGCIU 1 nose, left, right gear compressed; downlocked.
    compressed: [Option<usize>; 3],
    downlocked: [Option<usize>; 3],
    cas: [Option<usize>; 3],
    ra: [Option<usize>; 3],
    autobrake: Option<usize>,
    flaps_lever: Option<usize>,
    /// APU MASTER sw ON and APU AVAIL.
    apu: [Option<usize>; 2],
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
            sd_pages: SdPages::default(),
            phase: 0,
            memo: None,
            items: MemoInputs::default(),
            sd_page: None,
            out,
            compressed: gear("COMPRESSED"),
            downlocked: gear("DOWNLOCKED"),
            cas: [1, 2, 3].map(|k| ix(&format!("A32NX_ADIRS_ADR_{k}_COMPUTED_AIRSPEED"))),
            ra: [1, 2, 3].map(|k| ix(&format!("A32NX_RA_{k}_RADIO_ALTITUDE"))),
            autobrake: ix("A32NX_AUTOBRAKES_ARMED_MODE"),
            flaps_lever: ix("A32NX_FLAPS_HANDLE_INDEX"),
            apu: [ix("A32NX_OVHD_APU_MASTER_SW_PB_IS_ON"), ix("A32NX_OVHD_APU_START_PB_IS_AVAILABLE")],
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
            self.sd_pages = SdPages::default();
            self.phase = 0;
            self.memo = None;
            self.sd_page = None;
            for (i, v) in self.out.into_iter().zip([0.0, 0.0, 0.0, -1.0]) {
                registry.lvars[i].value = v;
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
        let on = |d: &str| sim.get(d).is_some_and(|&v| v > 0.5);
        let ratio = |ds: &[&str]| ds.iter().filter_map(|d| sim.get(*d)).fold(0.0f64, |m, v| m.max(v.abs()));
        self.sd_page = self.sd_pages.step(dt, &SdPageInputs {
            phase: self.phase,
            manual: sim.get(SD_PAGE_SELECTED).and_then(|&v| Page::from_code(v)),
            apu_master_on: raw(self.apu[0]).is_some_and(|v| v > 0.5),
            apu_avail: raw(self.apu[1]).is_some_and(|v| v > 0.5),
            engine_starting: STARTERS.iter().any(|d| on(d)),
            sidestick: ratio(&SIDESTICKS),
            rudder: ratio(&RUDDERS),
            gear_down: self.items.gear_down,
        });
        let sd_page = self.sd_page.map_or(-1.0, |p| f64::from(p.code()));
        for (i, v) in self.out.into_iter().zip([f64::from(self.phase), memo, f64::from(done), sd_page]) {
            registry.lvars[i].value = v;
        }
    }
}
