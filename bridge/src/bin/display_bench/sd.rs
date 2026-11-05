//! The SD on the bench: its manual inputs, and the plugin's own display unit for systems mode.
use fxpc_systems::cds::Unit;
use fxpc_systems::core::Core;
use fxpc_systems::displays::SdUnit;
use fxpc_systems::draw::Canvas;
use fxpc_systems::sd::{ApuBleed, ApuGen, ApuPage, ElecAcPage, EngColumn, EngGen, EngPage, ExtState, ExtUnit, Galley, Ignition,
                       Line, Page, Permanent, Rat, Sd, SdInput, StartValve, StatInv, Ties, TimeSource, Utc, Word, H, W};

use super::{slider, toggle, Control, Screen, Values};

const G_PAGE: &str = "Page";
const G_PERM: &str = "Permanent data";
const G_ENG: &str = "ENG page (all four engines; spread adds per engine)";
const G_START: &str = "ENG page: start, alerts, failures";
const G_APU: &str = "APU page (page 1)";
const G_APU_STATES: &str = "APU page: generators, bleed, failures";
const G_ELEC: &str = "ELEC AC page (page 6)";
const G_ELEC_GEN: &str = "ELEC AC page: generators, EXT, APU (masks: 1 = GEN 1 / GEN A / EXT 1, 2 = GEN 2, 4, 8)";
const G_ELEC_BUS: &str = "ELEC AC page: busbars, ties, static inverter, RAT";

/// Defaults: the p2592 figure (CRUISE page; TAT -8, SAT -33, ISA +5, 13:28.00 GPS, GW 440 200, GWCG 39.5,
/// FOB 160 300).
const SD_CONTROLS: &[Control] = &[
    Control { default: 13.0, ..slider("page", "Page (-1 none, 0 ENG, 1 APU, ... 13 CRUISE, 14 STATUS, 15 VIDEO)", G_PAGE,
                                      -1.0, 15.0, 1.0, 0.0) },
    Control { default: -8.0, ..slider("tat", "TAT (deg C)", G_PERM, -70.0, 60.0, 1.0, 0.0) },
    Control { default: -33.0, ..slider("sat", "SAT (deg C)", G_PERM, -80.0, 60.0, 1.0, 0.0) },
    Control { default: 5.0, ..slider("isa", "ISA deviation (deg C)", G_PERM, -40.0, 40.0, 1.0, 0.0) },
    toggle("std", "STD selected (ISA line shown)", G_PERM, true),
    toggle("air_xx", "Air data not available (TAT, SAT, ISA: XX)", G_PERM, false),
    toggle("gload_shown", "G LOAD line shown (abnormal load for more than 2 s)", G_PERM, false),
    Control { default: 1.6, ..slider("gload", "Load factor (g)", G_PERM, -1.0, 3.0, 0.1, 0.0) },
    toggle("gload_xx", "Load factor not available (XX)", G_PERM, false),
    Control { default: 48_480.0, ..slider("utc", "UTC (s since 00:00)", G_PERM, 0.0, 86_399.0, 1.0, 0.0) },
    Control { default: 2.0, ..slider("clock", "Clock mode (0 normal, 1 INT, 2 GPS)", G_PERM, 0.0, 2.0, 1.0, 0.0) },
    toggle("utc_xx", "All time sources invalid (XX)", G_PERM, false),
    Control { default: 440_200.0, ..slider("gw", "GW (kg)", G_PERM, 0.0, 600_000.0, 100.0, 0.0) },
    Control { default: 39.5, ..slider("gwcg", "GWCG (% MAC)", G_PERM, 20.0, 50.0, 0.1, 0.0) },
    Control { default: 160_300.0, ..slider("fob", "FOB (kg)", G_PERM, 0.0, 260_000.0, 100.0, 0.0) },
    slider("fqms", "FQMS (0 normal, 1 no ZFW/ZFWCG entered, 2 failed)", G_PERM, 0.0, 2.0, 1.0, 0.0),
    // ENG page defaults: BRIEF p294's Trent page (N2 93.8, N3 92.6, FF 9 120, 118 deg C, 220 PSI, VIB 0.6 /
    // 0.2 / 0.3); its 18.4 qt is past FBW's 18.3 qt scale, so a typical Trent idle quantity.
    Control { default: 93.8, ..slider("n2", "N2 (%)", G_ENG, 0.0, 120.0, 0.1, 20.0) },
    Control { default: 92.6, ..slider("n3", "N3 (%)", G_ENG, 0.0, 120.0, 0.1, 20.0) },
    Control { default: 9120.0, ..slider("ff", "FF (kg/h)", G_ENG, 0.0, 20_000.0, 10.0, 3000.0) },
    Control { default: 14.7, ..slider("oil_qty", "Oil quantity (qt; advisory below 3.7)", G_ENG, 0.0, 20.0, 0.1, 6.0) },
    Control { default: 118.0, ..slider("oil_temp", "Oil temperature (deg C; pulses above 163, amber above 177)", G_ENG,
                                       -40.0, 200.0, 1.0, 40.0) },
    Control { default: 220.0, ..slider("oil_press", "Oil pressure (PSI; red at or below 25)", G_ENG, 0.0, 440.0, 1.0, 100.0) },
    Control { default: 0.6, ..slider("vib1", "VIB N1 (units; pulses above 5)", G_ENG, 0.0, 10.0, 0.1, 2.0) },
    Control { default: 0.2, ..slider("vib2", "VIB N2", G_ENG, 0.0, 10.0, 0.1, 0.0) },
    Control { default: 0.3, ..slider("vib3", "VIB N3", G_ENG, 0.0, 10.0, 0.1, 0.0) },
    Control { default: 240.0, ..slider("nac", "Nacelle temperature (deg C; pulses above 300)", G_ENG, 0.0, 520.0, 1.0, 150.0) },
    slider("eng_spread", "Spread between engines (x1 for %, x100 for FF, x10 for deg C and PSI)", G_ENG, -5.0, 5.0, 0.1, 0.0),
    toggle("inhibit", "Oil quantity advisory inhibited (takeoff, reversers)", G_ENG, false),
    slider("start_eng", "Engine in start or crank (0 none, 1-4): N3 box, white box, start parameters", G_START,
           0.0, 4.0, 1.0, 0.0),
    toggle("start_all", "Start parameters without an engine in start (ENG START at IGN START)", G_START, false),
    toggle("valve", "Start valve open (engine in start)", G_START, true),
    Control { default: 1.0, ..slider("ign", "Igniters (engine in start: 0 off, 1 A, 2 B, 3 AB)", G_START, 0.0, 3.0, 1.0, 0.0) },
    Control { default: 38.0, ..slider("start_press", "Starter inlet pressure (PSI; amber below 15, above 60 for 15 s)", G_START,
                                      0.0, 80.0, 1.0, 0.0) },
    slider("alert_eng", "Engine with an amber or red indication: amber box (0 none, 1-4)", G_START, 0.0, 4.0, 1.0, 0.0),
    slider("xx_eng", "Engine with no data: FADEC unpowered (0 none, 1-4)", G_START, 0.0, 4.0, 1.0, 0.0),
    // APU page defaults: the p3937 figure (GEN A and B 62 % / 115 V / 400 Hz, contactors open, BLEED 46 PSI
    // with the valve open, APU FU 500 kg, N1 90 %, N2 100 %, EGT 500 deg C with its red arc from 800, FUEL PRESS
    // LO, FLAP OPEN, OIL LVL LO).
    toggle("apu_master", "APU MASTER SW ON (off: standby generators, ECB words failed)", G_APU, true),
    toggle("apu_avail", "APU AVAIL", G_APU, true),
    Control { default: 90.0, ..slider("apu_n1", "N1 (%; red from 105)", G_APU, 0.0, 120.0, 1.0, 10.0) },
    Control { default: 100.0, ..slider("apu_n2", "N2 (%; red from 102)", G_APU, 0.0, 120.0, 1.0, 5.0) },
    Control { default: 500.0, ..slider("apu_egt", "EGT (deg C)", G_APU, 0.0, 1000.0, 1.0, 200.0) },
    Control { default: 800.0, ..slider("apu_egt_red", "EGT red limit (deg C; the ECB's, 600 to 1 280)", G_APU,
                                       600.0, 1280.0, 1.0, 0.0) },
    Control { default: 500.0, ..slider("apu_fu", "APU FU (kg)", G_APU, 0.0, 2000.0, 1.0, 0.0) },
    Control { default: 100.0, ..slider("apu_flap", "Air intake flap (%; MOVING from 10, OPEN above 90)", G_APU,
                                       0.0, 100.0, 1.0, 0.0) },
    toggle("apu_fuel_lo", "FUEL PRESS LO", G_APU, true),
    toggle("apu_oil_lo", "OIL LVL LO (pulses; inhibited in flight)", G_APU, true),
    toggle("apu_air", "In flight", G_APU, false),
    Control { default: 62.0, ..slider("apu_load", "Generator load (%; amber above 108 for 10 s)", G_APU_STATES,
                                      0.0, 150.0, 1.0, 0.0) },
    Control { default: 115.0, ..slider("apu_volts", "Generator voltage (V; normal 110-120)", G_APU_STATES,
                                       0.0, 130.0, 1.0, 0.0) },
    Control { default: 400.0, ..slider("apu_hz", "Generator frequency (Hz; normal 390-410)", G_APU_STATES,
                                       0.0, 450.0, 1.0, 0.0) },
    slider("apu_gen_off", "APU GEN pb-sw OFF (0 none, 1 GEN A, 2 GEN B)", G_APU_STATES, 0.0, 2.0, 1.0, 0.0),
    slider("apu_gen_conn", "Line contactor closed (0 none, 1 GEN A, 2 GEN B, 3 both)", G_APU_STATES, 0.0, 3.0, 1.0, 0.0),
    toggle("apu_bleed_open", "APU bleed valve open", G_APU_STATES, true),
    toggle("apu_bleed_pb", "APU BLEED pb-sw ON (abnormal valve: amber after 10 s)", G_APU_STATES, true),
    Control { default: 46.0, ..slider("apu_psi", "Bleed pressure (PSI)", G_APU_STATES, 0.0, 80.0, 1.0, 0.0) },
    toggle("apu_psi_xx", "Bleed pressure not available (XX)", G_APU_STATES, false),
    toggle("apu_fu_xx", "APU FU no longer computed (amber dashes)", G_APU_STATES, false),
    toggle("apu_ecb_xx", "N1, N2, EGT not available (XX)", G_APU_STATES, false),
    // ELEC AC page defaults: the p1776 figure (in flight, four generators 75 / 80 / 79 / 89 % at 115 V, the APU off,
    // AC 1 feeding AC ESS, GALLEY SHED).
    Control { default: 75.0, ..slider("elec_load1", "GEN 1 load (%; amber above 108 for 10 s)", G_ELEC, 0.0, 150.0, 1.0, 0.0) },
    Control { default: 80.0, ..slider("elec_load2", "GEN 2 load (%)", G_ELEC, 0.0, 150.0, 1.0, 0.0) },
    Control { default: 79.0, ..slider("elec_load3", "GEN 3 load (%)", G_ELEC, 0.0, 150.0, 1.0, 0.0) },
    Control { default: 89.0, ..slider("elec_load4", "GEN 4 load (%)", G_ELEC, 0.0, 150.0, 1.0, 0.0) },
    Control { default: 115.0, ..slider("elec_volts", "Voltage of every source (V; normal 110-120)", G_ELEC, 0.0, 130.0, 1.0, 0.0) },
    Control { default: 400.0, ..slider("elec_hz", "Frequency of EXT, APU and the static inverter (Hz; normal 390-410)", G_ELEC,
                                       0.0, 450.0, 1.0, 0.0) },
    Control { default: 2.0, ..slider("elec_galley", "Message (0 none, 1 COMMERCIAL OFF, 2 GALLEY SHED, 3 COMMERCIAL PARTIALLY SHED, 4 GALLEY PARTIALLY SHED)",
                                     G_ELEC, 0.0, 4.0, 1.0, 0.0) },
    slider("elec_gen_off", "GEN pb-sw OFF (mask)", G_ELEC_GEN, 0.0, 15.0, 1.0, 0.0),
    Control { default: 15.0, ..slider("elec_gen_run", "Engine running (mask)", G_ELEC_GEN, 0.0, 15.0, 1.0, 0.0) },
    Control { default: 15.0, ..slider("elec_gen_conn", "Line contactor closed (mask)", G_ELEC_GEN, 0.0, 15.0, 1.0, 0.0) },
    slider("elec_idg_disc", "IDG disconnected: DISC (mask)", G_ELEC_GEN, 0.0, 15.0, 1.0, 0.0),
    slider("elec_ovht", "Generator above 185 deg C: OVHT (mask)", G_ELEC_GEN, 0.0, 15.0, 1.0, 0.0),
    toggle("elec_apu_on", "APU MASTER SW ON (off: standby generators)", G_ELEC_GEN, false),
    slider("elec_apu_off", "APU GEN pb-sw OFF (mask, 1 = GEN A, 2 = GEN B)", G_ELEC_GEN, 0.0, 3.0, 1.0, 0.0),
    slider("elec_apu_conn", "APU line contactor closed (mask)", G_ELEC_GEN, 0.0, 3.0, 1.0, 0.0),
    Control { default: 86.0, ..slider("elec_apu_load", "APU generator load (%)", G_ELEC_GEN, 0.0, 150.0, 1.0, 0.0) },
    slider("elec_ext_avail", "EXT available (mask)", G_ELEC_GEN, 0.0, 15.0, 1.0, 0.0),
    slider("elec_ext_conn", "EXT supplying: contactor closed (mask)", G_ELEC_GEN, 0.0, 15.0, 1.0, 0.0),
    slider("elec_ext_na", "EXT not available: white triangle and label (mask; none in the sim)", G_ELEC_GEN, 0.0, 15.0, 1.0, 0.0),
    slider("elec_bus_off", "Busbar not powered (mask: 1-8 AC 1-4, 16 AC ESS, 32 AC EMER)", G_ELEC_BUS, 0.0, 63.0, 1.0, 0.0),
    slider("elec_tr_fail", "TR failed (mask: 1 TR 1, 2 TR 2, 4 APU TR, 8 ESS TR)", G_ELEC_BUS, 0.0, 15.0, 1.0, 0.0),
    Control { default: 1.0, ..slider("elec_ess_feed", "AC ESS feed (mask: 1 from AC 1, 2 from AC 4)", G_ELEC_BUS, 0.0, 3.0, 1.0, 0.0) },
    Control { default: 1.0, ..slider("elec_emer_feed", "AC EMER fed by AC ESS (3XB.1)", G_ELEC_BUS, 0.0, 1.0, 1.0, 0.0) },
    slider("elec_btc", "Bus tie contactors 980XU1-6 closed (mask)", G_ELEC_BUS, 0.0, 63.0, 1.0, 0.0),
    toggle("elec_sic", "System isolation contactor 900XU closed", G_ELEC_BUS, false),
    slider("elec_si", "Static inverter (0 standby, 1 in operation, 2 AC EMER contactor open)", G_ELEC_BUS, 0.0, 2.0, 1.0, 0.0),
    toggle("elec_si_fail", "Static inverter failed (amber)", G_ELEC_BUS, false),
    slider("elec_rat", "RAT (0 standby, 1 in operation, 2 stowed with the contactor closed)", G_ELEC_BUS, 0.0, 2.0, 1.0, 0.0),
    Control { default: 89.0, ..slider("elec_rat_load", "RAT load (%)", G_ELEC_BUS, 0.0, 150.0, 1.0, 0.0) },
];

fn apu_page(v: &Values) -> ApuPage {
    let n = |k: &str| v.get(k).round() as usize;
    let master = v.on("apu_master");
    // The ECB's words are failed while it is off (MASTER SW OFF).
    let ecb = |k: &str| (master && !v.on("apu_ecb_xx")).then_some(v.get(k));
    let gen = |i: usize| ApuGen {
        pb_on: n("apu_gen_off") != i + 1,
        connected: n("apu_gen_conn") & (1 << i) != 0,
        load: v.get("apu_load"),
        volts: v.get("apu_volts"),
        hz: v.get("apu_hz"),
    };
    ApuPage {
        master_on: master,
        avail: v.on("apu_avail"),
        gens: [gen(0), gen(1)],
        bleed: ApuBleed {
            valve_open: v.on("apu_bleed_open"),
            pb_on: v.on("apu_bleed_pb"),
            psi: (ecb("apu_n1").is_some() && !v.on("apu_psi_xx")).then_some(v.get("apu_psi")),
        },
        fuel_used: (master && !v.on("apu_fu_xx")).then_some(v.get("apu_fu")),
        n1: ecb("apu_n1"),
        n2: ecb("apu_n2"),
        egt: ecb("apu_egt"),
        egt_red: ecb("apu_egt_red"),
        fuel_press_lo: v.on("apu_fuel_lo"),
        flap: v.get("apu_flap"),
        oil_low: v.on("apu_oil_lo"),
        on_ground: !v.on("apu_air"),
    }
}

fn elec_ac_page(v: &Values) -> ElecAcPage {
    let mask = |k: &str, i: usize| v.get(k).round() as usize & (1 << i) != 0;
    let volts = v.get("elec_volts");
    let hz = v.get("elec_hz");
    let gens = std::array::from_fn(|i| EngGen {
        pb_on: !mask("elec_gen_off", i),
        running: mask("elec_gen_run", i),
        connected: mask("elec_gen_conn", i),
        disc: mask("elec_idg_disc", i),
        ovht: mask("elec_ovht", i),
        load: v.get(["elec_load1", "elec_load2", "elec_load3", "elec_load4"][i]),
        volts,
    });
    let apu = std::array::from_fn(|i| ApuGen {
        pb_on: !mask("elec_apu_off", i),
        connected: mask("elec_apu_conn", i),
        load: v.get("elec_apu_load"),
        volts,
        hz,
    });
    let ext = std::array::from_fn(|i| ExtUnit {
        state: if mask("elec_ext_avail", i) {
            ExtState::Available
        } else if mask("elec_ext_na", i) {
            ExtState::NotAvailable
        } else {
            ExtState::Hidden
        },
        connected: mask("elec_ext_conn", i),
        volts,
        hz,
    });
    let si = v.get("elec_si").round() as i32;
    let rat = v.get("elec_rat").round() as i32;
    ElecAcPage {
        ac: std::array::from_fn(|i| !mask("elec_bus_off", i)),
        ess: !mask("elec_bus_off", 4),
        emer: !mask("elec_bus_off", 5),
        tr: std::array::from_fn(|i| !mask("elec_tr_fail", i)),
        gens,
        apu_master: v.on("elec_apu_on"),
        apu,
        ext,
        stat_inv: StatInv { dc_closed: si > 0, emer_closed: si == 1, failed: v.on("elec_si_fail"), volts, hz },
        rat: Rat { contactor_closed: rat > 0, out: rat == 1, load: v.get("elec_rat_load"), volts },
        ties: Ties {
            ess_feed: [mask("elec_ess_feed", 0), mask("elec_ess_feed", 1)],
            emer: v.on("elec_emer_feed"),
            btc: std::array::from_fn(|i| mask("elec_btc", i)),
            sic: v.on("elec_sic"),
        },
        galley: match v.get("elec_galley").round() as i32 {
            1 => Galley::CommercialOff,
            2 => Galley::GalleyShed,
            3 => Galley::CommercialPartial,
            4 => Galley::GalleyPartial,
            _ => Galley::None,
        },
    }
}

fn eng_page(v: &Values) -> EngPage {
    let n = |k: &str| v.get(k).round() as usize;
    let engines = std::array::from_fn(|i| {
        let d = v.get("eng_spread") * (i as f32 - 1.5);
        let ok = n("xx_eng") != i + 1;
        let val = |k: &str, scale: f32| ok.then_some(v.get(k) + d * scale);
        let starting = n("start_eng") == i + 1;
        EngColumn {
            n2: val("n2", 1.0),
            n3: val("n3", 1.0),
            ff: val("ff", 100.0),
            oil_qty: val("oil_qty", 0.1),
            oil_temp: val("oil_temp", 10.0),
            oil_press: val("oil_press", 10.0),
            vib: [val("vib1", 0.1), val("vib2", 0.1), val("vib3", 0.1)],
            nac_temp: val("nac", 10.0),
            starting,
            ignition: match (starting, n("ign")) {
                (true, 1) => Ignition::A,
                (true, 2) => Ignition::B,
                (true, 3) => Ignition::AB,
                _ => Ignition::Off,
            },
            start_valve: if starting && v.on("valve") { StartValve::Open } else { StartValve::Closed },
            starter_press: val("start_press", 0.0),
            alert: n("alert_eng") == i + 1,
        }
    });
    EngPage { engines, start_params: v.on("start_all") || n("start_eng") > 0, advisory_inhibited: v.on("inhibit") }
}

#[derive(Default)]
pub struct SdScreen {
    manual: Sd,
    /// The plugin's own display unit, fed by the systems run.
    unit: Option<SdUnit>,
}

impl Screen for SdScreen {
    fn id(&self) -> &'static str {
        "sd"
    }
    fn name(&self) -> &'static str {
        "System display (fxpc_sd)"
    }
    fn size(&self) -> (f32, f32) {
        (W, H)
    }
    fn controls(&self) -> &'static [Control] {
        SD_CONTROLS
    }
    fn draw_manual(&mut self, cv: &mut dyn Canvas, t: f64, v: &Values) {
        let n = |k: &str| v.get(k).round() as i32;
        let air = |k: &str| (!v.on("air_xx")).then_some(v.get(k));
        let fqms = |x: f32| match n("fqms") {
            0 => Word::Normal(x),
            1 => Word::NoData,
            _ => Word::Fail,
        };
        let perm = Permanent {
            tat: air("tat"),
            sat: air("sat"),
            isa: if v.on("std") { Line::Shown(air("isa")) } else { Line::Hidden },
            utc: (!v.on("utc_xx")).then(|| Utc {
                seconds: v.get("utc") as f64,
                source: match n("clock") {
                    1 => TimeSource::Int,
                    2 => TimeSource::Gps,
                    _ => TimeSource::Normal,
                },
            }),
            g_load: if v.on("gload_shown") { Line::Shown((!v.on("gload_xx")).then_some(v.get("gload"))) } else { Line::Hidden },
            gw: fqms(v.get("gw")),
            gwcg: fqms(v.get("gwcg")),
            // FOB needs no ZFW: only the failure shows (FBW, `SDv2/StatusArea.tsx:96-105`).
            fob: if n("fqms") == 2 { Word::Fail } else { Word::Normal(v.get("fob")) },
        };
        let inp = SdInput { time: t, page: Page::from_code(v.get("page") as f64), perm, eng: eng_page(v), apu: apu_page(v),
                            elec_ac: elec_ac_page(v) };
        // The high starter pressure turns amber after 15 s, a generator overload and an abnormal APU bleed valve
        // after 10 s, and APU FU keeps its last computed value: draw one frame 16 s before, unseen, with the
        // value computed.
        let mut before = inp.clone();
        before.time = t - 16.0;
        before.apu.fuel_used = Some(v.get("apu_fu"));
        self.manual.draw(&mut fxpc_systems::draw::Null, &before);
        self.manual.draw(cv, &inp);
    }
    fn draw_systems(&mut self, cv: &mut dyn Canvas, t: f64, core: &Core) {
        self.unit.get_or_insert_with(|| SdUnit::new(core)).draw(cv, core, t);
    }
    fn reset_systems(&mut self, core: &Core) {
        self.unit = Some(SdUnit::new(core));
    }
}
