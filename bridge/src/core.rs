//! The systems core: FlyByWire's A380 Rust systems (`a380_systems`, GPLv3) driven outside MSFS.
//!
//! FBW's MSFS bridge (`a380_systems_wasm/src/lib.rs`, NOT NEEDED class in docs/10) is the map for
//! this file, not its source: it tells which names are MSFS aircraft variables (A:vars) and in which
//! units the systems expect them. Everything else the systems register is a named variable (an L:var,
//! prefixed `A32NX_` like FBW's bridge does) that this core stores and the plugin publishes as
//! `fxpc/lvar/<name>` (the mapping spec in tools/fxpc/glue.py).
//!
//! The core has no X-Plane dependency: the plugin (`plugin.rs`) and the probe binary used by the
//! static gate (`bin/probe.rs`) run the same code.
use std::collections::HashMap;
use std::time::Duration;

use a380_systems::A380;

use crate::ecam::Ecam;
use crate::engines::oil::EngineOil;
use systems::shared::arinc429::{Arinc429Word, SignStatus};
use serde::Deserialize;
use systems::simulation::{
    Simulation, SimulatorReaderWriter, StartState, VariableIdentifier, VariableRegistry,
};

const AVAR: usize = 0;
const LVAR: usize = 1;

/// One A:var as the bridge provides it (overlays/systems.toml `[avars]`).
#[derive(Clone, Debug, Deserialize)]
pub struct AvarSource {
    /// X-Plane dataref; absent means a constant stand-in (`value`).
    #[serde(rename = "ref")]
    pub dataref: Option<String>,
    /// Array index into `ref`.
    pub index: Option<usize>,
    #[serde(default = "one")]
    pub scale: f64,
    #[serde(default)]
    pub offset: f64,
    /// Constant value when there is no dataref.
    #[serde(default)]
    pub value: f64,
    /// Round the converted value to the nearest integer (lever detents such as FLAPS_HANDLE_INDEX).
    #[serde(default)]
    pub round: bool,
}

fn one() -> f64 {
    1.0
}

#[derive(Clone, Debug, Deserialize)]
pub struct MapSpec {
    pub from: String,
    #[serde(default = "one")]
    pub scale: f64,
    #[serde(default)]
    pub offset: f64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct BridgeConfig {
    /// FBW's prefix for named variables (`a380_systems_wasm/src/lib.rs:57`).
    pub prefix: String,
    /// "auto" (from the sim at load) or a `StartState` name.
    pub start_state: String,
    /// Longest step handed to the systems, seconds (load stalls would otherwise arrive as one step).
    pub max_delta_s: f64,
    /// The systems start only once this dataref is > 0 (the sim's weather is loaded): FBW's code
    /// is not written for a zero-pressure atmosphere and panics in flight with one.
    pub ready_ref: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Config {
    pub bridge: BridgeConfig,
    pub avars: HashMap<String, AvarSource>,
    /// L:var copied into another L:var before each tick (FBW's bridge `copy` aspects).
    #[serde(default)]
    pub copies: HashMap<String, String>,
    /// L:var = from x scale + offset before each tick (FBW's bridge `map` aspects).
    #[serde(default)]
    pub maps: HashMap<String, MapSpec>,
    /// L:vars the sim drives, applied when the dataref value changes, so a cockpit write sticks
    /// until the sim changes its side (ground power, gear handle).
    #[serde(default)]
    pub lvar_from_sim: HashMap<String, AvarSource>,
    /// ARINC 429 words that unported FBW code writes (e.g. the FCU's baro settings, read by the ADRs),
    /// fed from datarefs on every tick as normal-operation words.
    #[serde(default)]
    pub arinc_from_sim: HashMap<String, AvarSource>,
    /// Datarefs the native displays read directly (`Core::sim`), sampled with the A:vars: cockpit inputs
    /// whose FBW owner is not ported yet, such as the EFIS baro STD selection. `NAME[i]` reads element i.
    #[serde(default)]
    pub display_refs: Vec<String>,
    /// Initial L:var values per start state (full names, prefix included): FBW's flight files
    /// (`common/flt/*.flt` `[LocalVars.0]`), generated into the shipped config by the factory.
    #[serde(default)]
    pub lvar_init: HashMap<String, HashMap<String, f64>>,
    /// What the plugin logs to Log.txt while it runs (sim run 5: the lamps stayed dark and the log
    /// could not say which link of click -> L:var -> FBW's buses -> glue lamp value failed).
    #[serde(default)]
    pub trace: TraceConfig,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct TraceConfig {
    /// Logged on every change: an L:var the systems own (full name), any other name containing `/` as
    /// a dataref, and any other name as the glue's `fxpc/lvar/<name>`. Not the plugin's own status
    /// datarefs: read back through XPLM while the plugin is busy, they would read 0.
    #[serde(default)]
    pub watch: Vec<String>,
    /// Logged only in the periodic summaries (continuous values such as battery potentials).
    #[serde(default)]
    pub summary: Vec<String>,
    /// Upper bound on trace lines, so a long session cannot flood Log.txt (0 = trace off).
    #[serde(default)]
    pub max_lines: usize,
}

impl Config {
    pub fn parse(text: &str) -> Result<Self, String> {
        toml::from_str(text).map_err(|e| e.to_string())
    }
}

/// A parked aircraft at sea level in ISA conditions [the probe's and the display bench's own
/// assumption, not upstream data].
pub const PARKED: &[(&str, f64)] = &[
    ("sim/weather/aircraft/barometer_current_pas", 101_325.0),
    ("sim/weather/aircraft/qnh_pas", 101_325.0),
    ("sim/weather/aircraft/temperature_ambient_deg_c", 15.0),
    ("sim/weather/aircraft/temperature_leadingedge_deg_c", 15.0),
    ("sim/weather/rho", 1.225),
    ("sim/flightmodel/failures/onground_any", 1.0),
    ("sim/flightmodel2/gear/on_ground", 1.0),
    ("sim/flightmodel2/gear/deploy_ratio", 1.0),
    ("sim/flightmodel/weight/m_total", 400_000.0),
    ("sim/flightmodel/position/latitude", 47.0),
    ("sim/cockpit2/gauges/actuators/barometer_setting_in_hg_pilot", 29.92),
    ("sim/cockpit2/gauges/actuators/barometer_setting_in_hg_copilot", 29.92),
    ("sim/flightmodel2/position/pressure_altitude", 0.0),
    ("sim/flightmodel/misc/machno", 0.0),
    // Engines cold, levers at idle, reversers stowed, anti-ice off (the EWD's display_refs).
    ("sim/flightmodel/engine/ENGN_N1_", 0.0),
    ("sim/flightmodel2/engines/EGT_deg_cel", 15.0),
    ("sim/flightmodel2/engines/starter_is_running", 0.0),
    ("sim/cockpit2/engine/actuators/throttle_jet_rev_ratio", 0.0),
    ("sim/flightmodel2/engines/thrust_reverser_deploy_ratio", 0.0),
    ("sim/cockpit2/ice/ice_inlet_heat_on_per_engine", 0.0),
    ("sim/cockpit2/ice/ice_surface_hot_bleed_air_on", 0.0),
    // BAT voltage display: the BAT selector at OFF and the ANN LT switch at BRT, as FBW's flight files start
    // (`common/flt/apron.FLT:407, 370`); the glue's L:vars (bridge/src/displays/bat.rs).
    ("fxpc/lvar/A380X_OVHD_ELEC_BAT_SELECTOR_KNOB", 2.0),
    ("fxpc/lvar/A32NX_OVHD_INTLT_ANN", 1.0),
    // FCU windows (bridge/src/displays/fcu.rs): baro unit hPa and both navaid selectors off on each EFIS CP,
    // the glue's L:vars (0 is also what an unset L:var reads in MSFS).
    ("fxpc/lvar/A32NX_FCU_EFIS_L_BARO_IS_INHG", 0.0),
    ("fxpc/lvar/A32NX_FCU_EFIS_R_BARO_IS_INHG", 0.0),
    ("fxpc/lvar/A32NX_FCU_EFIS_L_NAVAID_1_MODE", 0.0),
    ("fxpc/lvar/A32NX_FCU_EFIS_L_NAVAID_2_MODE", 0.0),
    ("fxpc/lvar/A32NX_FCU_EFIS_R_NAVAID_1_MODE", 0.0),
    ("fxpc/lvar/A32NX_FCU_EFIS_R_NAVAID_2_MODE", 0.0),
    // ENG SD page: high-pressure spool, thrust, fuel flow, oil temperature and igniters of a cold engine.
    ("sim/flightmodel/engine/ENGN_N2_", 0.0),
    ("sim/flightmodel/engine/POINT_thrust", 0.0),
    ("sim/flightmodel/engine/ENGN_FF_", 0.0),
    ("sim/flightmodel/engine/ENGN_oil_temp_c", 15.0),
    ("sim/cockpit2/engine/indicators/igniter_sparking", 0.0),
    // SD: no page selected on the ECP (the flight files' -1), the clock at the p2592 figure's 13:28:00.
    ("fxpc/lvar/A32NX_ECAM_SD_CURRENT_PAGE_INDEX", -1.0),
    ("sim/time/zulu_time_sec", 48_480.0),
];

pub fn start_state_from_name(name: &str) -> Option<StartState> {
    Some(match name {
        "Hangar" => StartState::Hangar,
        "Apron" => StartState::Apron,
        "Taxi" => StartState::Taxi,
        "Runway" => StartState::Runway,
        "Climb" => StartState::Climb,
        "Cruise" => StartState::Cruise,
        "Approach" => StartState::Approach,
        "Final" => StartState::Final,
        _ => return None,
    })
}

/// Name -> identifier for everything the systems register; values live here too.
pub struct Registry {
    prefix: String,
    avar_sources: HashMap<String, AvarSource>,
    by_name: HashMap<String, VariableIdentifier>,
    next: [VariableIdentifier; 2],
    pub avars: Vec<(String, AvarSource, f64)>,
    pub lvars: Vec<Lvar>,
}

pub struct Lvar {
    pub name: String,
    pub value: f64,
    pub reads: u64,
    pub writes: u64,
}

impl Registry {
    fn new(config: &Config) -> Self {
        Self {
            prefix: config.bridge.prefix.clone(),
            avar_sources: config.avars.clone(),
            by_name: HashMap::new(),
            next: [VariableIdentifier::new(AVAR), VariableIdentifier::new(LVAR)],
            avars: vec![],
            lvars: vec![],
        }
    }

    fn allocate(&mut self, kind: usize) -> VariableIdentifier {
        let id = self.next[kind];
        self.next[kind] = id.next();
        id
    }

    fn lookup(&mut self, name: String, prefixed: bool) -> VariableIdentifier {
        if let Some(id) = self.by_name.get(&name) {
            return *id;
        }
        let id = if let Some(src) = self.avar_sources.get(&name).cloned() {
            let id = self.allocate(AVAR);
            self.avars.push((name.clone(), src.clone(), src.value));
            id
        } else {
            let id = self.allocate(LVAR);
            let full = if prefixed { format!("{}{}", self.prefix, name) } else { name.clone() };
            self.lvars.push(Lvar { name: full, value: 0.0, reads: 0, writes: 0 });
            id
        };
        self.by_name.insert(name, id);
        id
    }

    /// Index of an L:var by its full (prefixed) name.
    pub fn lvar_index(&self, full_name: &str) -> Option<usize> {
        self.lvars.iter().position(|l| l.name == full_name)
    }
}

impl VariableRegistry for Registry {
    fn get(&mut self, name: String) -> VariableIdentifier {
        self.lookup(name, true)
    }

    fn get_unprefixed(&mut self, name: String) -> VariableIdentifier {
        self.lookup(name, false)
    }
}

impl SimulatorReaderWriter for Registry {
    fn read(&mut self, identifier: &VariableIdentifier) -> f64 {
        let i = identifier.identifier_index();
        match identifier.identifier_type() {
            AVAR => self.avars[i].2,
            _ => {
                let l = &mut self.lvars[i];
                l.reads += 1;
                l.value
            }
        }
    }

    fn write(&mut self, identifier: &VariableIdentifier, value: f64) {
        // FBW's MSFS bridge refuses writes to aircraft variables too (`systems_wasm` VariableValue::write).
        if identifier.identifier_type() == LVAR {
            let l = &mut self.lvars[identifier.identifier_index()];
            l.writes += 1;
            l.value = value;
        }
    }
}

pub struct Core {
    pub registry: Registry,
    simulation: Simulation<A380>,
    copies: Vec<(usize, usize)>,
    maps: Vec<(usize, usize, f64, f64)>,
    from_sim: Vec<(usize, AvarSource, Option<f64>)>,
    arinc_from_sim: Vec<(usize, AvarSource)>,
    display_refs: Vec<String>,
    /// The `display_refs` values from the last tick.
    pub sim: HashMap<String, f64>,
    max_delta: Duration,
    pub start_state: StartState,
    pub sim_time: f64,
    pub ticks: u64,
    /// The ECAM core, stepped after FBW's systems.
    pub ecam: Ecam,
    /// FBW's FADEC oil model (C++ not ported), stepped after the ECAM.
    pub oil: EngineOil,
}

/// `NAME[i]` -> (NAME, Some(i)); a plain name -> (name, None).
pub fn dataref_element(d: &str) -> (&str, Option<usize>) {
    match d.strip_suffix(']').and_then(|s| s.rsplit_once('[')) {
        Some((name, i)) if i.parse::<usize>().is_ok() => (name, i.parse().ok()),
        _ => (d, None),
    }
}

impl Core {
    pub fn new(config: &Config, start_state: StartState) -> Self {
        let mut registry = Registry::new(config);
        // Registered first, as FBW's bridge does (`MsfsSimulationBuilder::new`), so it exists for readers.
        let start_id = registry.get("START_STATE".to_owned());
        let simulation = Simulation::new(start_state, A380::new, &mut registry);
        registry.write(&start_id, f64::from(start_state));
        let ready = registry.get("IS_READY".to_owned());
        registry.write(&ready, 1.0);
        let mut copies = vec![];
        for (to, from) in &config.copies {
            let t = registry.get(to.clone()).identifier_index();
            let f = registry.get(from.clone()).identifier_index();
            copies.push((f, t));
        }
        let mut maps = vec![];
        for (to, m) in &config.maps {
            let t = registry.get(to.clone()).identifier_index();
            let f = registry.get(m.from.clone()).identifier_index();
            maps.push((f, t, m.scale, m.offset));
        }
        let mut from_sim = vec![];
        for (name, src) in &config.lvar_from_sim {
            from_sim.push((registry.get(name.clone()).identifier_index(), src.clone(), None));
        }
        let mut arinc_from_sim = vec![];
        for (name, src) in &config.arinc_from_sim {
            arinc_from_sim.push((registry.get(name.clone()).identifier_index(), src.clone()));
        }
        let ecam = Ecam::new(&mut registry);
        if let Some(init) = config.lvar_init.get(&format!("{start_state:?}")) {
            for (name, value) in init {
                if let Some(i) = registry.lvar_index(name) {
                    registry.lvars[i].value = *value;
                }
            }
        }
        for l in registry.lvars.iter_mut() {
            l.reads = 0;
            l.writes = 0;
        }
        Self {
            registry,
            simulation,
            copies,
            maps,
            from_sim,
            arinc_from_sim,
            display_refs: config.display_refs.clone(),
            sim: HashMap::new(),
            max_delta: Duration::from_secs_f64(config.bridge.max_delta_s),
            start_state,
            sim_time: 0.0,
            ticks: 0,
            ecam,
            oil: EngineOil::default(),
        }
    }

    /// Every (dataref, index) the core reads on a tick: the A:vars, the sim-driven L:vars and ARINC
    /// words, and the displays' datarefs.
    pub fn datarefs(&self) -> Vec<(String, Option<usize>)> {
        let avars = self.registry.avars.iter().map(|(_, s, _)| s);
        let lvars = self.from_sim.iter().map(|(_, s, _)| s);
        let words = self.arinc_from_sim.iter().map(|(_, s)| s);
        let mut v: Vec<_> = avars.chain(lvars).chain(words).filter_map(|s| s.dataref.clone().map(|d| (d, s.index))).collect();
        v.extend(self.display_refs.iter().map(|d| {
            let (name, index) = dataref_element(d);
            (name.to_owned(), index)
        }));
        v.sort();
        v.dedup();
        v
    }

    /// Sample every A:var through `read` (dataref name, index) -> value, then run one step.
    pub fn tick(&mut self, delta: Duration, read: &mut dyn FnMut(&str, Option<usize>) -> Option<f64>) {
        for (_, src, value) in self.registry.avars.iter_mut() {
            if let Some(d) = &src.dataref {
                if let Some(v) = read(d, src.index) {
                    *value = v * src.scale + src.offset;
                }
            }
        }
        for (i, src, last) in self.from_sim.iter_mut() {
            let Some(d) = &src.dataref else { continue };
            if let Some(v) = read(d, src.index) {
                if *last != Some(v) {
                    let x = v * src.scale + src.offset;
                    self.registry.lvars[*i].value = if src.round { x.round() } else { x };
                    *last = Some(v);
                }
            }
        }
        for (i, src) in &self.arinc_from_sim {
            let Some(d) = &src.dataref else { continue };
            if let Some(v) = read(d, src.index) {
                let word = Arinc429Word::new(v * src.scale + src.offset, SignStatus::NormalOperation);
                self.registry.lvars[*i].value = f64::from(word);
            }
        }
        for d in &self.display_refs {
            let (name, index) = dataref_element(d);
            if let Some(v) = read(name, index) {
                self.sim.insert(d.clone(), v);
            }
        }
        for &(from, to) in &self.copies {
            self.registry.lvars[to].value = self.registry.lvars[from].value;
        }
        for &(from, to, scale, offset) in &self.maps {
            self.registry.lvars[to].value = self.registry.lvars[from].value * scale + offset;
        }
        let delta = delta.min(self.max_delta);
        self.sim_time += delta.as_secs_f64();
        self.simulation.tick(delta, self.sim_time, &mut self.registry);
        self.ecam.step(delta.as_secs_f64(), &mut self.registry, &self.sim);
        self.oil.step(delta.as_secs_f64(), &self.sim);
        self.ticks += 1;
    }
}
