//! The EWD on the bench: its manual inputs, and the plugin's own display unit for systems mode.
use fxpc_systems::cds::Unit;
use fxpc_systems::core::Core;
use fxpc_systems::displays::EwdUnit;
use fxpc_systems::draw::{Canvas, Null};
use fxpc_systems::ewd::{Bleed, Engine, Ewd, EwdInput, Rating, H, W};

use super::{slider, toggle, Control, Screen, Values};

const G_ENG: &str = "Engines (all four; spread adds per engine)";
const G_THR: &str = "THR gauge";
const G_EGT: &str = "EGT";
const G_HEAD: &str = "Rating, bleed, flight";
const G_START: &str = "Start, AVAIL, failures";

const EWD_CONTROLS: &[Control] = &[
    Control { default: 62.6, ..slider("thr", "THR (%)", G_ENG, 0.0, 100.0, 0.1, 30.0) },
    Control { default: 73.5, ..slider("n1", "N1 (%)", G_ENG, 0.0, 120.0, 0.1, 25.0) },
    Control { default: 621.0, ..slider("egt", "EGT (deg C)", G_ENG, -50.0, 1100.0, 1.0, 250.0) },
    slider("spread", "Spread between engines (THR %, N1 %, EGT x10)", G_ENG, -5.0, 5.0, 0.1, 0.0),
    toggle("running", "Engines running", G_ENG, true),
    toggle("sector", "Gray sector (at or above idle, NORMAL mode)", G_THR, true),
    Control { default: 4.2, ..slider("idle_thr", "Idle (THR %)", G_THR, 0.0, 30.0, 0.1, 0.0) },
    Control { default: 99.4, ..slider("toga_thr", "TOGA (THR %)", G_THR, 50.0, 100.0, 0.1, 0.0) },
    toggle("lever", "Thrust lever position shown", G_THR, true),
    Control { default: 62.6, ..slider("lever_thr", "Thrust lever (THR %)", G_THR, 0.0, 100.0, 0.1, 30.0) },
    toggle("athr", "A/THR active (THR command, transient arcs)", G_THR, false),
    Control { default: 80.0, ..slider("cmd_thr", "THR command (%)", G_THR, 0.0, 100.0, 0.1, 15.0) },
    Control { default: 3.0, ..slider("limit", "EGT limit (0 none, 1 745, 2 865, 3 970 deg C)", G_EGT, 0.0, 3.0, 1.0, 0.0) },
    Control { default: 4.0, ..slider("rating", "Rating (0 none, 1 TOGA, 2 GA SOFT, 3 MCT, 4 CLB, 5 DCLB2, 6 FLX, 7 D08)", G_HEAD,
                                     0.0, 7.0, 1.0, 0.0) },
    Control { default: 62.6, ..slider("limit_thr", "Thrust limit (THR %)", G_HEAD, 0.0, 100.0, 0.1, 0.0) },
    Control { default: 59.0, ..slider("flex", "FLEX temperature (deg C)", G_HEAD, 0.0, 80.0, 1.0, 0.0) },
    toggle("afloor", "A.FLOOR (alpha floor active)", G_HEAD, false),
    toggle("packs", "PACKS", G_HEAD, false),
    toggle("nai", "NAI", G_HEAD, false),
    toggle("wai", "WAI", G_HEAD, false),
    toggle("ground", "On ground", G_HEAD, false),
    toggle("takeoff", "Takeoff (EGT red rule, limit hidden)", G_HEAD, false),
    toggle("idle", "All engines at idle (IDLE in flight)", G_HEAD, false),
    slider("start_eng", "Engine in start sequence (0 none, 1-4)", G_START, 0.0, 4.0, 1.0, 0.0),
    slider("avail_eng", "Engine just started: AVAIL (0 none, 1-4)", G_START, 0.0, 4.0, 1.0, 0.0),
    slider("xx_eng", "Engine with no data (0 none, 1-4)", G_START, 0.0, 4.0, 1.0, 0.0),
];

#[derive(Default)]
pub struct EwdScreen {
    manual: Ewd,
    /// The plugin's own display unit, fed by the systems run.
    unit: Option<EwdUnit>,
}

fn rating(n: u8, limit: f32) -> Option<(Rating, f32)> {
    let mode = match n {
        1 => Rating::Toga,
        2 => Rating::GaSoft,
        3 => Rating::Mct,
        4 => Rating::Clb,
        5 => Rating::Dclb(2),
        6 => Rating::Flex,
        7 => Rating::Derated(8),
        _ => return None,
    };
    Some((mode, limit))
}

impl Screen for EwdScreen {
    fn id(&self) -> &'static str {
        "ewd"
    }
    fn name(&self) -> &'static str {
        "Engine/warning display (fxpc_ewd)"
    }
    fn size(&self) -> (f32, f32) {
        (W, H)
    }
    fn controls(&self) -> &'static [Control] {
        EWD_CONTROLS
    }
    fn draw_manual(&mut self, cv: &mut dyn Canvas, t: f64, v: &Values) {
        let n = |k: &str| v.get(k).round() as usize;
        let engines = std::array::from_fn(|i| {
            let d = v.get("spread") * (i as f32 - 1.5);
            let xx = n("xx_eng") == i + 1;
            Engine {
                thr: (!xx).then_some((v.get("thr") + d).clamp(0.0, 100.0)),
                n1: (!xx).then_some(v.get("n1") + d),
                egt: (!xx).then_some(v.get("egt") + d * 10.0),
                sector: v.on("sector").then_some((v.get("idle_thr"), v.get("toga_thr"))),
                lever_thr: v.on("lever").then_some(v.get("lever_thr")),
                command_thr: v.on("athr").then_some(v.get("cmd_thr")),
                egt_limit: [None, Some(745.0), Some(865.0), Some(970.0)][n("limit").min(3)],
                starting: n("start_eng") == i + 1,
                running: v.on("running"),
                at_idle: v.on("idle"),
                lever_above_idle: v.get("lever_thr") > v.get("idle_thr") + 1.0 && !v.on("idle"),
            }
        });
        let inp = EwdInput {
            time: t,
            engines,
            rating: rating(n("rating") as u8, v.get("limit_thr")),
            flex_temp: (n("rating") == 6).then_some(v.get("flex")),
            alpha_floor: v.on("afloor"),
            bleed: Bleed { packs: v.on("packs"), nai: v.on("nai"), wai: v.on("wai") },
            on_ground: v.on("ground"),
            takeoff: v.on("takeoff"),
            reversers_selected: false,
        };
        // AVAIL follows the end of a start: show the chosen engine 1 s after its start sequence ended.
        let k = n("avail_eng");
        if (1..=4).contains(&k) {
            let mut before = inp.clone();
            before.time = t - 1.0;
            before.engines[k - 1].starting = true;
            self.manual.draw(&mut Null, &before);
        }
        self.manual.draw(cv, &inp);
    }
    fn draw_systems(&mut self, cv: &mut dyn Canvas, t: f64, core: &Core) {
        self.unit.get_or_insert_with(|| EwdUnit::new(core)).draw(cv, core, t);
    }
    fn reset_systems(&mut self, core: &Core) {
        self.unit = Some(EwdUnit::new(core));
    }
}
