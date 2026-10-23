//! The EWD on the bench: its manual inputs, and the plugin's own display unit for systems mode.
use fxpc_systems::cds::Unit;
use fxpc_systems::core::Core;
use fxpc_systems::displays::EwdUnit;
use fxpc_systems::draw::{Canvas, Null};
use fxpc_systems::cds::colour::GREEN;
use fxpc_systems::ecam::{Memo, MemoInputs};
use fxpc_systems::ewd::{memo_lines, Bleed, Engine, Ewd, EwdInput, Rating, Reverser, WdLine, H, W};

use super::{slider, toggle, Control, Screen, Values};

const G_ENG: &str = "Engines (all four; spread adds per engine)";
const G_THR: &str = "THR gauge";
const G_EGT: &str = "EGT";
const G_HEAD: &str = "Rating, bleed, flight";
const G_START: &str = "Start, AVAIL, failures";
const G_REV: &str = "Reverse (engines 2 and 3), degraded mode";
const G_WD: &str = "Warning display (memos)";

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
    slider("n1_over", "N1 exceedance memory (highest N1 above 111 %; 0 none)", G_START, 0.0, 120.0, 0.1, 0.0),
    toggle("rev_sel", "Reversers selected (lever in the reverse range)", G_REV, false),
    Control { default: 1.0, ..slider("rev_state", "Reverser (0 stowed, 1 in transit, 2 deployed)", G_REV, 0.0, 2.0, 1.0, 0.0) },
    Control { default: 60.0, ..slider("rev_thr", "Reverse thrust (% of max)", G_REV, 0.0, 100.0, 0.1, 30.0) },
    Control { default: 100.0, ..slider("rev_lever", "Reverser lever (% of max)", G_REV, 0.0, 100.0, 1.0, 0.0) },
    toggle("degraded", "DEGRADED mode (N1 replaces THR)", G_REV, false),
    Control { default: 96.8, ..slider("n1_max", "N1 MAX (%, degraded)", G_REV, 20.0, 111.0, 0.1, 0.0) },
    Control { default: 88.0, ..slider("lever_n1", "Thrust lever (N1 %, degraded)", G_REV, 20.0, 111.0, 0.1, 0.0) },
    slider("memo", "Memo (0 none, 1 T.O, 2 LDG)", G_WD, 0.0, 2.0, 1.0, 0.0),
    slider("memo_done", "Items done (bits: 1 first item ... 32 sixth)", G_WD, 0.0, 63.0, 1.0, 0.0),
    slider("memos_right", "Right column memos (0-3 examples)", G_WD, 0.0, 3.0, 1.0, 0.0),
];

/// Right column examples: the p2635-2636 figures' WING A-ICE and CLOCK INT, and FBW's PARK BRK ON
/// (`EcamMessages/index.ts`, review 016b).
const RIGHT_EXAMPLES: [&str; 3] = ["WING A-ICE", "CLOCK INT", "PARK BRK ON"];

/// The memo items done, from a bit mask, as the ECAM core's inputs (each bit makes one item green).
fn memo_items(m: Memo, done: u32) -> MemoInputs {
    let bit = |k: u32| done & (1 << k) != 0;
    match m {
        Memo::To => MemoInputs { signs_on: bit(0), cabin_ready: bit(1), spoilers_armed: bit(2),
                                 flaps_lever: bit(3).then_some(2), autobrake_rto: bit(4), to_config_normal: bit(5),
                                 gear_down: false },
        Memo::Ldg => MemoInputs { signs_on: bit(0), cabin_ready: bit(1), gear_down: bit(2),
                                  flaps_lever: bit(3).then_some(4), spoilers_armed: bit(4), ..Default::default() },
    }
}

#[derive(Default)]
pub struct EwdScreen {
    manual: Ewd,
    /// The exceedance input the manual display's memory was built with; a new value starts it afresh.
    n1_over: f32,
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
                reverser: (i == 1 || i == 2).then(|| {
                    let state = n("rev_state");
                    Reverser { selected: v.on("rev_sel"), unlocked: state >= 1, deployed: state == 2,
                               at_reverse_idle: v.on("running"), thr: v.get("rev_thr"), lever: v.get("rev_lever") }
                }),
                degraded: v.on("degraded"),
                n1_max: Some(v.get("n1_max")),
                lever_n1: Some(v.get("lever_n1")),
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
            reversers_selected: v.on("rev_sel"),
            wd_left: match n("memo") {
                1 => memo_lines(Memo::To, &memo_items(Memo::To, n("memo_done") as u32)),
                2 => memo_lines(Memo::Ldg, &memo_items(Memo::Ldg, n("memo_done") as u32)),
                _ => vec![],
            },
            wd_right: RIGHT_EXAMPLES[..n("memos_right").min(3)].iter()
                .map(|t| WdLine { text: (*t).to_owned(), colour: GREEN, title: false }).collect(),
        };
        // The N1 exceedance memory and the reverse gray sector's 1 s follow earlier frames: draw one
        // 2 s before with the exceedance, unseen.
        if v.get("n1_over") != self.n1_over {
            self.manual = Ewd::default();
            self.n1_over = v.get("n1_over");
        }
        let mut before = inp.clone();
        before.time = t - 2.0;
        if v.get("n1_over") > 111.0 {
            for e in before.engines.iter_mut() {
                e.n1 = Some(v.get("n1_over"));
            }
        }
        self.manual.draw(&mut Null, &before);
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
