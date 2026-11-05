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
//!
//! APU page (sd/apu.rs), FBW's PW980 (`a380_systems/src/lib.rs:113`): the ECB's ARINC words (N1, N2, EGT
//! and its red limit, fuel used, low fuel pressure; failed while the MASTER SW is OFF), the overhead
//! pushbuttons, the APU generators' load, voltage and frequency and their line contactors 990XS1-2 (FBW,
//! `ApuGenerator.tsx:18-28`), the bleed valve, and the air intake flap. Bleed pressure: FBW's APU bleed
//! container pressure less the static pressure, which FBW's own SD notes it should use
//! (`ApuPage.tsx:71-75`; FBW's PW980 bleed pressure is a fixed 14.7 PSI, `apu/pw980.rs:85-87, 328-330`); the
//! first ADR with a valid static pressure, as for the permanent data [inferred]. No oil quantity in FBW's
//! APU: OIL LVL LO never shows in the sim.
//!
//! ELEC AC page (sd/elec_ac.rs), FBW's electrical system (`a380_systems/src/electrical/`): the busbars' powered
//! flags (FBW's AC ESS box reads `AC_ESS_SHED` and its AC EMER box `AC_ESS`: its bus names are crossed,
//! `shared/mod.rs:411-412`), the TRs' own normal-output flags, each generator's load and voltage, pushbutton,
//! line contactor and IDG, the external power unit, the static inverter, the emergency generator and the RAT,
//! and the contactors that draw the lines. An engine generator is in operation while its pushbutton is not OFF
//! and the assigned engine runs (X-Plane's flag, as the ENG page; FBW's `ENGINE_STATE` is the unported FADEC's)
//! [inferred]. The generator OVHT has no source (FBW has no generator temperature: its IDG oil outlet
//! temperature is another measurement), so it never shows in the sim. The external power unit shows while it is
//! available (FBW's `EXT_PWR_AVAIL:n`, set from X-Plane's ground power, `overlays/systems.toml`); "not
//! available" never shows. GALLEY / COMMERCIAL: COMMERCIAL OFF with the commercial pushbutton OFF or no AC
//! busbar powered, GALLEY SHED with the galley pushbutton OFF, GALLEY PARTIALLY SHED while FBW's galley flag is
//! set otherwise (its main galley sheds with only two generators on the main busbars, `galley.rs`) [inferred].
use super::{adr, arinc, raw, sim, STD_REFS};
use crate::cds::Unit;
use crate::core::Core;
use crate::draw::Canvas;
use crate::engines::{tla, XP_ENGINE, XP_FF, XP_IGNITER, XP_LEVER, XP_N2, XP_OIL_TEMP, XP_RUNNING, XP_STARTER};
use crate::pfd::Adr;
use crate::sd::{isa_deviation, ApuBleed, ApuGen, ApuPage, ElecAcPage, EngColumn, EngGen, EngPage, ExtState, ExtUnit, Galley,
                GLoadMonitor, Ignition, Line, Permanent, Rat, Sd, SdInput, StartValve, StatInv, Ties, TimeSource, Utc, Word,
                H, W};

/// FBW's stand-in nacelle temperature (`EngineColumn.tsx:94`).
const NAC_TEMP: f32 = 240.0;

/// Zulu time, seconds since midnight (DataRefs.txt:3587).
const XP_ZULU: &str = "sim/time/zulu_time_sec";
/// hPa to PSI.
const PSI_PER_HPA: f64 = 0.014_503_8;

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
    apu: ApuVars,
    elec: ElecVars,
}

/// FBW's electrical variables (sd/elec_ac.rs).
struct ElecVars {
    /// AC 1-4, AC ESS (FBW's `AC_ESS_SHED`) and AC EMER (`AC_ESS`) powered; TR 1, TR 2, APU TR (4) and ESS TR (3):
    /// output normal.
    ac: [Option<usize>; 6],
    tr: [Option<usize>; 4],
    /// Per engine generator: pb-sw ON, line contactor 990XU closed, IDG connected, load, voltage.
    gen: [[Option<usize>; 5]; 4],
    /// Per external unit: available, line contactor 990XG closed; the unit's voltage and frequency.
    ext: [[Option<usize>; 2]; 4],
    ext_vf: [Option<usize>; 2],
    /// Static inverter: 7XB and 3XB.2 closed, voltage, frequency. RAT: 5XE closed, stow position, load, voltage.
    stat_inv: [Option<usize>; 4],
    rat: [Option<usize>; 4],
    /// 3XC1, 3XC2, 3XB.1, 980XU1-6, 900XU.
    contactors: [Option<usize>; 10],
    /// Galley shed, commercial pb-sw ON, galley and cabin pb-sw AUTO.
    galley: [Option<usize>; 3],
}

/// FBW's APU variables (sd/apu.rs).
struct ApuVars {
    /// MASTER SW ON, AVAIL, APU BLEED pb-sw ON, bleed valve open, intake flap (%).
    master: Option<usize>,
    avail: Option<usize>,
    bleed_pb: Option<usize>,
    bleed_valve: Option<usize>,
    flap: Option<usize>,
    /// ECB words: N1, N2, EGT, EGT red limit, fuel used, low fuel pressure.
    n: Option<usize>,
    n2: Option<usize>,
    egt: Option<usize>,
    egt_red: Option<usize>,
    fuel_used: Option<usize>,
    fuel_press_lo: Option<usize>,
    /// Bleed container pressure (PSI, absolute); ADR 1-3 corrected average static pressure (hPa).
    bleed_press: Option<usize>,
    static_press: [Option<usize>; 3],
    /// Per generator: pb-sw ON, line contactor closed, load, voltage, frequency.
    gen: [[Option<usize>; 5]; 2],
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
            elec: ElecVars {
                ac: std::array::from_fn(|k| match k {
                    0..=3 => ix(&format!("A32NX_ELEC_AC_{}_BUS_IS_POWERED", k + 1)),
                    4 => ix("A32NX_ELEC_AC_ESS_SHED_BUS_IS_POWERED"),
                    _ => ix("A32NX_ELEC_AC_ESS_BUS_IS_POWERED"),
                }),
                tr: [1, 2, 4, 3].map(|n| ix(&format!("A32NX_ELEC_TR_{n}_POTENTIAL_NORMAL"))),
                gen: std::array::from_fn(|k| {
                    let n = k + 1;
                    [ix(&format!("A32NX_OVHD_ELEC_ENG_GEN_{n}_PB_IS_ON")), ix(&format!("A32NX_ELEC_CONTACTOR_990XU{n}_IS_CLOSED")),
                     ix(&format!("A32NX_ELEC_ENG_GEN_{n}_IDG_IS_CONNECTED")), ix(&format!("A32NX_ELEC_ENG_GEN_{n}_LOAD")),
                     ix(&format!("A32NX_ELEC_ENG_GEN_{n}_POTENTIAL"))]
                }),
                ext: std::array::from_fn(|k| {
                    let n = k + 1;
                    [ix(&format!("A32NX_EXT_PWR_AVAIL:{n}")), ix(&format!("A32NX_ELEC_CONTACTOR_990XG{n}_IS_CLOSED"))]
                }),
                ext_vf: [ix("A32NX_ELEC_EXT_PWR_POTENTIAL"), ix("A32NX_ELEC_EXT_PWR_FREQUENCY")],
                stat_inv: [ix("A32NX_ELEC_CONTACTOR_7XB_IS_CLOSED"), ix("A32NX_ELEC_CONTACTOR_3XB.2_IS_CLOSED"),
                           ix("A32NX_ELEC_STAT_INV_POTENTIAL"), ix("A32NX_ELEC_STAT_INV_FREQUENCY")],
                rat: [ix("A32NX_ELEC_CONTACTOR_5XE_IS_CLOSED"), ix("A32NX_RAT_STOW_POSITION"), ix("A32NX_ELEC_EMER_GEN_LOAD"),
                      ix("A32NX_ELEC_EMER_GEN_POTENTIAL")],
                contactors: ["3XC1", "3XC2", "3XB.1", "980XU1", "980XU2", "980XU3", "980XU4", "980XU5", "980XU6", "900XU"]
                    .map(|c| ix(&format!("A32NX_ELEC_CONTACTOR_{c}_IS_CLOSED"))),
                galley: [ix("A32NX_ELEC_GALLEY_IS_SHED"), ix("A32NX_OVHD_ELEC_COMMERCIAL_PB_IS_ON"),
                         ix("A32NX_OVHD_ELEC_GALY_AND_CAB_PB_IS_AUTO")],
            },
            apu: ApuVars {
                master: ix("A32NX_OVHD_APU_MASTER_SW_PB_IS_ON"),
                avail: ix("A32NX_OVHD_APU_START_PB_IS_AVAILABLE"),
                bleed_pb: ix("A32NX_OVHD_PNEU_APU_BLEED_PB_IS_ON"),
                bleed_valve: ix("A32NX_APU_BLEED_AIR_VALVE_OPEN"),
                flap: ix("A32NX_APU_FLAP_OPEN_PERCENTAGE"),
                n: ix("A32NX_APU_N"),
                n2: ix("A32NX_APU_N2"),
                egt: ix("A32NX_APU_EGT"),
                egt_red: ix("A32NX_APU_EGT_WARNING"),
                fuel_used: ix("A32NX_APU_FUEL_USED"),
                fuel_press_lo: ix("A32NX_APU_LOW_FUEL_PRESSURE_FAULT"),
                bleed_press: ix("A32NX_PNEU_APU_BLEED_CONTAINER_PRESSURE"),
                static_press: std::array::from_fn(|k| ix(&format!("A32NX_ADIRS_ADR_{}_CORRECTED_AVERAGE_STATIC_PRESSURE", k + 1))),
                gen: std::array::from_fn(|k| {
                    let n = k + 1;
                    [ix(&format!("A32NX_OVHD_ELEC_APU_GEN_{n}_PB_IS_ON")), ix(&format!("A32NX_ELEC_CONTACTOR_990XS{n}_IS_CLOSED")),
                     ix(&format!("A32NX_ELEC_APU_GEN_{n}_LOAD")), ix(&format!("A32NX_ELEC_APU_GEN_{n}_POTENTIAL")),
                     ix(&format!("A32NX_ELEC_APU_GEN_{n}_FREQUENCY"))]
                }),
            },
        }
    }

    pub fn read(&mut self, core: &Core, time: f64) -> SdInput {
        let apu = self.apu(core);
        SdInput { time, page: core.ecam.sd_page, perm: self.permanent(core, time), eng: self.eng(core),
                  elec_ac: self.elec_ac(core, &apu), apu }
    }

    /// The APU's generators are the APU page's.
    fn elec_ac(&self, core: &Core, apu: &ApuPage) -> ElecAcPage {
        let e = &self.elec;
        let on = |i: Option<usize>| raw(core, i).is_some_and(|v| v > 0.5);
        // FBW writes NaN for some electrical values without power (see `plugin.rs`, lvar_get).
        let num = |i: Option<usize>| raw(core, i).filter(|v| v.is_finite()).unwrap_or(0.0) as f32;
        let sim_on = |d: &str| sim(core, d).is_some_and(|v| v > 0.5);
        let ac_powered = e.ac[..4].iter().any(|&i| on(i));
        let [t3xc1, t3xc2, t3xb1, b1, b2, b3, b4, b5, b6, sic] = e.contactors;
        let unit = |k: usize| {
            let [avail, closed] = e.ext[k];
            let (volts, hz) = (num(e.ext_vf[0]), num(e.ext_vf[1]));
            ExtUnit { state: if on(avail) { ExtState::Available } else { ExtState::Hidden }, connected: on(closed), volts, hz }
        };
        let galley = if !on(e.galley[1]) || !ac_powered {
            Galley::CommercialOff
        } else if !on(e.galley[2]) {
            Galley::GalleyShed
        } else if on(e.galley[0]) {
            Galley::GalleyPartial
        } else {
            Galley::None
        };
        ElecAcPage {
            ac: std::array::from_fn(|k| on(e.ac[k])),
            ess: on(e.ac[4]),
            emer: on(e.ac[5]),
            tr: e.tr.map(on),
            gens: std::array::from_fn(|k| {
                let g = e.gen[k];
                EngGen {
                    pb_on: on(g[0]),
                    running: sim_on(XP_RUNNING[XP_ENGINE[k]]),
                    connected: on(g[1]),
                    disc: !on(g[2]),
                    ovht: false,
                    load: num(g[3]),
                    volts: num(g[4]),
                }
            }),
            apu_master: apu.master_on,
            apu: apu.gens,
            ext: std::array::from_fn(unit),
            stat_inv: StatInv { dc_closed: on(e.stat_inv[0]), emer_closed: on(e.stat_inv[1]), failed: false,
                                volts: num(e.stat_inv[2]), hz: num(e.stat_inv[3]) },
            rat: Rat { contactor_closed: on(e.rat[0]), out: raw(core, e.rat[1]).is_some_and(|v| v > 0.9), load: num(e.rat[2]),
                       volts: num(e.rat[3]) },
            ties: Ties { ess_feed: [on(t3xc1), on(t3xc2)], emer: on(t3xb1), btc: [b1, b2, b3, b4, b5, b6].map(on), sic: on(sic) },
            galley,
        }
    }

    fn apu(&self, core: &Core) -> ApuPage {
        let a = &self.apu;
        let on = |i: Option<usize>| raw(core, i).is_some_and(|v| v > 0.5);
        // FBW writes NaN for some electrical values without power (see `plugin.rs`, lvar_get).
        let num = |i: Option<usize>| raw(core, i).filter(|v| v.is_finite()).unwrap_or(0.0) as f32;
        let n1 = arinc(core, a.n);
        let static_psi = a.static_press.iter().find_map(|&i| adr(core, i).normal()).map(|hpa| f64::from(hpa) * PSI_PER_HPA);
        let psi = raw(core, a.bleed_press).zip(static_psi).filter(|_| n1.is_some()).map(|(p, s)| (p - s) as f32);
        ApuPage {
            master_on: on(a.master),
            avail: on(a.avail),
            gens: a.gen.map(|g| ApuGen { pb_on: on(g[0]), connected: on(g[1]), load: num(g[2]), volts: num(g[3]), hz: num(g[4]) }),
            bleed: ApuBleed { valve_open: on(a.bleed_valve), pb_on: on(a.bleed_pb), psi },
            fuel_used: arinc(core, a.fuel_used),
            n1,
            n2: arinc(core, a.n2),
            egt: arinc(core, a.egt),
            egt_red: arinc(core, a.egt_red),
            fuel_press_lo: arinc(core, a.fuel_press_lo).is_some_and(|v| v > 0.5),
            flap: num(a.flap),
            oil_low: false,
            on_ground: self.ground.iter().any(|&i| raw(core, i).is_some_and(|v| v > 0.5)),
        }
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
