//! The SD on the bench: its manual inputs, and the plugin's own display unit for systems mode.
use fxpc_systems::cds::Unit;
use fxpc_systems::core::Core;
use fxpc_systems::displays::SdUnit;
use fxpc_systems::draw::Canvas;
use fxpc_systems::sd::{EngColumn, EngPage, Ignition, Line, Page, Permanent, Sd, SdInput, StartValve, TimeSource, Utc, Word,
                       H, W};

use super::{slider, toggle, Control, Screen, Values};

const G_PAGE: &str = "Page";
const G_PERM: &str = "Permanent data";
const G_ENG: &str = "ENG page (all four engines; spread adds per engine)";
const G_START: &str = "ENG page: start, alerts, failures";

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
];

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
        let inp = SdInput { time: t, page: Page::from_code(v.get("page") as f64), perm, eng: eng_page(v) };
        // The high starter pressure turns amber after 15 s: draw one frame 16 s before, unseen.
        let mut before = inp.clone();
        before.time = t - 16.0;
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
