//! The SD's inputs. The page is the ECAM core's (`ecam::sd_page`). Permanent data (sd/perm.rs): TAT, SAT and
//! the pressure altitude for the ISA deviation from FBW's ADRs, the load factor from its IRs, GW, GWCG and FOB
//! from its FQMS (CPIOM F, `a380_systems/src/fuel/cpiom_f/mod.rs`: ARINC words, no computed data while the
//! FMS has no ZFW, failure while unpowered or in its 30 s self test). The clock is not ported, so the UTC
//! is X-Plane's zulu time, shown as the GPS time reference [inferred stand-in].
//!
//! ENG page (sd/eng.rs), while FBW's FADEC (C++) is not ported, on the test shell's two engines (FBW's
//! engines 1-2 read X-Plane's engine 0, 3-4 its engine 1):
//! - N3 is X-Plane's high-pressure spool, N2 FBW's N3 + 0.7 % ("an arbitrary offset to get N2 from N3",
//!   `fadec_a380x/src/Fadec/EngineControl_A380X.cpp:454, 570`); fuel flow and oil temperature X-Plane's;
//!   oil quantity and pressure FBW's FADEC model (`engines::oil`); nacelle temperature FBW's fixed 240 °C
//!   (`SD/Pages/Engine/elements/EngineColumn.tsx:94`);
//! - vibrations: X-Plane has none, so XX [the bench draws them];
//! - start valve and starter inlet pressure from FBW's pneumatics (`a380_systems/src/pneumatic.rs`; the
//!   valve opens while the engine state is "starting", fed from X-Plane's starter, overlays/systems.toml
//!   `lvar_from_sim`); igniter A while X-Plane's igniters spark [inferred: X-Plane has one igniter flag];
//! - an engine's values show while its FADEC is powered: an engine runs or this one starts, and its fire
//!   pushbutton is in (FBW, `EngineColumn.tsx:31`; the ENG START selector and the FADEC pushbuttons are not
//!   in the generated glue);
//! - the oil quantity advisory is inhibited from takeoff power to 1 500 ft (phases 3-7) and with the
//!   reversers selected [inferred: the ECAM's phases for "at takeoff"; go-around and alpha floor are not
//!   ported].
use super::{adr, raw, sim, STD_REFS};
use crate::cds::Unit;
use crate::core::Core;
use crate::draw::Canvas;
use crate::engines::{tla, XP_ENGINE, XP_FF, XP_IGNITER, XP_LEVER, XP_N2, XP_OIL_TEMP, XP_RUNNING, XP_STARTER};
use crate::pfd::Adr;
use crate::sd::{isa_deviation, EngColumn, EngPage, GLoadMonitor, Ignition, Line, Permanent, Sd, SdInput, StartValve,
                TimeSource, Utc, Word, H, W};

/// FBW's stand-in nacelle temperature (`EngineColumn.tsx:94`).
const NAC_TEMP: f32 = 240.0;

/// Zulu time, seconds since midnight (DataRefs.txt:3587).
const XP_ZULU: &str = "sim/time/zulu_time_sec";

pub struct SdSource {
    /// ADR 1-3: TAT, SAT, pressure altitude.
    adr: [[Option<usize>; 3]; 3],
    /// IR 1-3 body normal acceleration (g).
    load: [Option<usize>; 3],
    /// FQMS gross weight, centre of gravity (% MAC), fuel on board.
    fqms: [Option<usize>; 3],
    /// LGCIU 1 nose, left, right gear compressed.
    ground: [Option<usize>; 3],
    g_load: GLoadMonitor,
    /// Per engine: start valve open, starter inlet pressure (PSI, -1 without a value), fire pushbutton
    /// released.
    valve: [Option<usize>; 4],
    starter_press: [Option<usize>; 4],
    fire: [Option<usize>; 4],
}

impl SdSource {
    pub fn new(core: &Core) -> Self {
        let ix = |n: &str| core.registry.lvar_index(n);
        Self {
            adr: std::array::from_fn(|k| {
                let n = |what: &str| ix(&format!("A32NX_ADIRS_ADR_{}_{what}", k + 1));
                [n("TOTAL_AIR_TEMPERATURE"), n("STATIC_AIR_TEMPERATURE"), n("ALTITUDE")]
            }),
            load: std::array::from_fn(|k| ix(&format!("A32NX_ADIRS_IR_{}_BODY_NORMAL_ACC", k + 1))),
            fqms: [ix("A32NX_FQMS_GROSS_WEIGHT"), ix("A32NX_FQMS_CENTER_OF_GRAVITY_MAC"),
                   ix("A32NX_FQMS_TOTAL_FUEL_ON_BOARD")],
            ground: [ix("A32NX_LGCIU_1_NOSE_GEAR_COMPRESSED"), ix("A32NX_LGCIU_1_LEFT_GEAR_COMPRESSED"),
                     ix("A32NX_LGCIU_1_RIGHT_GEAR_COMPRESSED")],
            g_load: GLoadMonitor::default(),
            valve: std::array::from_fn(|k| ix(&format!("A32NX_PNEU_ENG_{}_STARTER_VALVE_OPEN", k + 1))),
            starter_press: std::array::from_fn(|k| ix(&format!("A32NX_PNEU_ENG_{}_REGULATED_TRANSDUCER_PRESSURE", k + 1))),
            fire: std::array::from_fn(|k| ix(&format!("A32NX_FIRE_BUTTON_ENG{}", k + 1))),
        }
    }

    pub fn read(&mut self, core: &Core, time: f64) -> SdInput {
        SdInput { time, page: core.ecam.sd_page, perm: self.permanent(core, time), eng: self.eng(core) }
    }

    fn eng(&self, core: &Core) -> EngPage {
        let on = |d: &str| sim(core, d).is_some_and(|v| v > 0.5);
        let any_running = XP_RUNNING.iter().any(|d| on(d));
        let engines = std::array::from_fn(|i| {
            let x = XP_ENGINE[i];
            let starting = on(XP_STARTER[x]);
            let fire = raw(core, self.fire[i]).is_some_and(|v| v > 0.5);
            let powered = (any_running || starting) && !fire;
            let value = |v: Option<f64>| v.map(|v| v as f32).filter(|_| powered);
            let n3 = value(sim(core, XP_N2[x]));
            let valve_open = raw(core, self.valve[i]).is_some_and(|v| v > 0.5);
            EngColumn {
                n2: n3.map(|n| if n > 0.0 { n + 0.7 } else { n }),
                n3,
                ff: value(sim(core, XP_FF[x]).map(|kg_s| kg_s * 3600.0)),
                oil_qty: value(Some(core.oil.qty[i])),
                oil_temp: value(sim(core, XP_OIL_TEMP[x])),
                oil_press: value(core.oil.pressure(i, &core.sim)),
                vib: [None; 3],
                nac_temp: Some(NAC_TEMP).filter(|_| powered),
                starting,
                ignition: if on(XP_IGNITER[x]) { Ignition::A } else { Ignition::Off },
                start_valve: if valve_open { StartValve::Open } else { StartValve::Closed },
                starter_press: value(raw(core, self.starter_press[i]).filter(|&p| p >= 0.0)),
                alert: false,
            }
        });
        let reversers = XP_LEVER.iter().any(|d| tla(sim(core, d).unwrap_or(0.0) as f32) < -1.0);
        // Start parameters while an engine starts or its start valve is open [inferred: the ENG START selector
        // is not in the generated glue].
        let start_params = engines.iter().any(|e: &EngColumn| e.starting || e.start_valve == StartValve::Open);
        EngPage { engines, start_params, advisory_inhibited: (3..=7).contains(&core.ecam.phase) || reversers }
    }

    /// The first ADR with a valid value, for each of TAT, SAT and altitude [inferred: the CDS's ADR choice
    /// is not in the FCOM text read so far; 1, then 2, then 3 as the FADEC's].
    fn permanent(&mut self, core: &Core, time: f64) -> Permanent {
        let first = |k: usize| self.adr.iter().find_map(|a| adr(core, a[k]).normal());
        let (tat, sat, alt) = (first(0), first(1), first(2));
        let g = self.load.iter().find_map(|&i| adr(core, i).normal());
        let on_ground = self.ground.iter().any(|&i| raw(core, i).is_some_and(|v| v > 0.5));
        let word = |i: Option<usize>| match adr(core, i) {
            Adr::Normal(v) => Word::Normal(v),
            Adr::NoData => Word::NoData,
            Adr::Fail => Word::Fail,
        };
        Permanent {
            tat,
            sat,
            // While STD is selected on either side (FBW, review 017a); XX without SAT or altitude (p2670).
            isa: if STD_REFS.iter().any(|d| sim(core, d).is_some_and(|v| v > 0.5)) {
                Line::Shown(sat.zip(alt).map(|(s, a)| isa_deviation(s, a)))
            } else {
                Line::Hidden
            },
            utc: sim(core, XP_ZULU).map(|s| Utc { seconds: s, source: TimeSource::Gps }),
            g_load: self.g_load.update(time, g, !on_ground),
            gw: word(self.fqms[0]),
            gwcg: word(self.fqms[1]),
            // FOB needs no ZFW: no computed data shows as a failure (FBW, `SDv2/StatusArea.tsx:96-105`).
            fob: match word(self.fqms[2]) {
                Word::NoData => Word::Fail,
                w => w,
            },
        }
    }
}

/// The SD as a cockpit device: `fxpc_sd` on `SCREEN_DU_SD` (overlays/models.toml).
pub struct SdUnit {
    src: SdSource,
    sd: Sd,
}

impl SdUnit {
    pub fn new(core: &Core) -> Self {
        Self { src: SdSource::new(core), sd: Sd::default() }
    }
}

impl Unit for SdUnit {
    fn id(&self) -> &'static str {
        "fxpc_sd"
    }
    fn name(&self) -> &'static str {
        "FXPC system display"
    }
    fn size(&self) -> (f32, f32) {
        (W, H)
    }
    fn draw(&mut self, cv: &mut dyn Canvas, core: &Core, t: f64) {
        let inp = self.src.read(core, t);
        self.sd.draw(cv, &inp);
    }
    fn log_detail(&self) -> String {
        String::new()
    }
}
