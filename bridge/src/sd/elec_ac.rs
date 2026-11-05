//! The ELEC AC page (QTR DSC-24-20, p1775-1786; KAL p1665-1676; BRIEF p101-108) of FBW's A380 electrical system
//! (`fbw-a380x/src/wasm/systems/a380_systems/src/electrical/`).
//!
//! Geometry is measured on QTR's state figures at 400 dpi: p1811 (in flight) and p1803, p1807, p1830 (the DU image
//! 1 241 px wide, 0.61886 device px per figure px, from the black area's left and top edge), p1785 (EXT 1 and the APU
//! generators on the ground) and p1776 (the DU image 1 123 px wide, 0.68389); the generator body, DISC and OVHT from
//! the p1781 figures, scaled by the GEN label's cap height. The figures show the main zone only. Every anchor is
//! the ink's edge or centre, moved by B612 Mono's side bearing (0.07 em) as `apu.rs` does; the Airbus font is
//! about 12 % narrower than B612 Mono, so a long label ("AC EMER", "GALLEY PARTIALLY SHED") is drawn centred on
//! the figure's ink centre and is wider than the figure's [measured]. The title sits 2.7 px higher here than in
//! the figure [measured: baseline 31.6 against `title`'s 29]. FBW's layout agrees with the figure in x within
//! 2 px, but not in y (its AC busbars sit 36 px higher, its tie lines 22 px), so only the figure is used.
//!
//! The FCOM's: the busbars AC 1-4, AC ESS and AC EMER green while powered (p1778, p1782); TR 1, TR 2, APU TR and
//! ESS TR white, amber when failed or not powered (p1782); the engine generators in operation (the GEN label white,
//! load, voltage, green contactor triangle and its line; the triangle is absent while the generator is
//! disconnected), off (amber label, OFF) or disconnected from the engine (DISC), OVHT above 185 °C (p1781-1782);
//! the APU generators as on the APU page, with the units between the two boxes (p1778-1780, p1785); EXT 1-4 not
//! available (white triangle, label), available (brackets, voltage, frequency) or supplying (green triangle,
//! p1785-1786); the static inverter on standby or in operation, its triangle green while connected to AC EMER
//! (p1776-1778); the RAT on standby or in operation with its air screw gray (deployed) or amber (stowed but should
//! be deployed, p1783-1784); GALLEY / COMMERCIAL messages (p1780); load amber above 108 % for more than 10 s,
//! voltage normal from 110 to 120 V, frequency from 390 to 410 Hz (p1777-1784). The green lines show the power
//! flow; the FCOM gives them only as examples (p1804-1830): their conditions are FBW's contactor logic
//! (`SD/Pages/ElecAc/elements/AcBusTie.tsx:17-30`, `AcEssFeedLine.tsx`, `AcEssToAcEmerFeedLine.tsx`,
//! `Ac23BusTie.tsx`, `EngineGenerator.tsx`), which reproduces the lines of p1804-1809, p1816 and p1830 [measured].
//!
//! FBW's inputs and what differs: the AC ESS box reads `AC_ESS_SHED` and the AC EMER box `AC` `_ESS`, because FBW's
//! bus names are crossed (`shared/mod.rs:411-412`); the TRs read their own `ELEC_TR_n_POTENTIAL_NORMAL` where FBW
//! takes the AC bus as a proxy (`TransformerRectifier.tsx:32, 41-54`); FBW swaps the voltage and frequency checks on the
//! APU, EXT and STAT INV readouts (`ApuGenerator.tsx:58-63`, `ExternalPower.tsx`, `StaticInverter.tsx`), has no
//! 10 s overload timer, shows EXT n on the ground whatever the unit does, and an engine generator's OFF only from
//! its pushbutton (`EngineGenerator.tsx`; the FCOM figures show OFF on the ground with the engines stopped).
//! [Inferred: the generator is in operation while its pushbutton is not OFF and the assigned engine runs; the GEN
//! label is white then, as FBW's, which also needs `ENGINE_STATE` = 1 from the unported FADEC. The EXT n indication
//! shows while the unit is available (p1804-1810 show no EXT label for the others); "not available" has no
//! source (bench only). COMMERCIAL OFF with no AC busbar powered (p1803, p1821). A generator is OFF while it is not
//! in operation.]
//!
//! Not drawn: the generator bodies' shading (flat shapes), the boxes' rounded corners, the "no information" GEN
//! label of p1781, the amber contactor triangles of the static inverter's and RAT's failed contactors (FBW has no
//! failure for them).
use super::apu::{within, HZ, LOAD_MAX, LOAD_S, VOLTS};
use super::*;
use crate::cds::colour::{BLACK, CYAN, GREEN};

/// One engine generator (GEN 1-4).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EngGen {
    /// The GEN pb-sw is not OFF.
    pub pb_on: bool,
    /// The assigned engine runs.
    pub running: bool,
    /// Line contactor closed (990XU): connected to the electrical network.
    pub connected: bool,
    /// The IDG is disconnected from the engine.
    pub disc: bool,
    /// The generator's temperature is above 185 °C.
    pub ovht: bool,
    pub load: f32,
    pub volts: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum ExtState {
    #[default]
    Hidden,
    /// On the ground, not connected to the aircraft (p1785).
    NotAvailable,
    /// Connected: on standby, or supplying while `connected`.
    Available,
}

/// One external power unit (EXT 1-4).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ExtUnit {
    pub state: ExtState,
    /// Line contactor closed (990XG): the unit supplies the network.
    pub connected: bool,
    pub volts: f32,
    pub hz: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StatInv {
    /// The DC contactor 7XB and the AC EMER contactor 3XB.2 are closed.
    pub dc_closed: bool,
    pub emer_closed: bool,
    pub failed: bool,
    pub volts: f32,
    pub hz: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rat {
    /// The emergency generator contactor 5XE is closed.
    pub contactor_closed: bool,
    /// The air screw is deployed.
    pub out: bool,
    pub load: f32,
    pub volts: f32,
}

/// Contactors that draw lines.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ties {
    /// 3XC1 and 3XC2: AC 1 and AC 4 feed AC ESS.
    pub ess_feed: [bool; 2],
    /// 3XB.1: AC ESS feeds AC EMER.
    pub emer: bool,
    /// Bus tie contactors 980XU1-6.
    pub btc: [bool; 6],
    /// 900XU: the system isolation contactor.
    pub sic: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Galley {
    #[default]
    None,
    CommercialOff,
    GalleyShed,
    CommercialPartial,
    GalleyPartial,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ElecAcPage {
    /// AC 1-4 powered.
    pub ac: [bool; 4],
    pub ess: bool,
    pub emer: bool,
    /// TR 1, TR 2, APU TR and ESS TR: output normal.
    pub tr: [bool; 4],
    pub gens: [EngGen; 4],
    /// APU MASTER SW ON, and the APU generators.
    pub apu_master: bool,
    pub apu: [ApuGen; 2],
    pub ext: [ExtUnit; 4],
    pub stat_inv: StatInv,
    pub rat: Rat,
    pub ties: Ties,
    pub galley: Galley,
}

/// The p1776 figure: in flight on the four engine generators, the APU off, normal feed lines.
impl Default for ElecAcPage {
    fn default() -> Self {
        let gen = |load| EngGen { pb_on: true, running: true, connected: true, load, volts: 115.0, ..Default::default() };
        Self {
            ac: [true; 4],
            ess: true,
            emer: true,
            tr: [true; 4],
            gens: [gen(75.0), gen(80.0), gen(79.0), gen(89.0)],
            apu_master: false,
            apu: [ApuGen { pb_on: true, ..Default::default() }; 2],
            ext: [ExtUnit::default(); 4],
            stat_inv: StatInv::default(),
            rat: Rat::default(),
            ties: Ties { ess_feed: [true, false], emer: true, ..Default::default() },
            galley: Galley::GalleyShed,
        }
    }
}

/// Overload timers: GEN 1-4, APU GEN A and B, the RAT.
#[derive(Default)]
pub(super) struct ElecAcState {
    overload_since: [Option<f64>; 7],
}

/// The page's gray: box fill and frames, the bracket lines (p1807: 64 and 125 of 255) [measured].
const FILL: Rgba = [64.0 / 255.0, 64.0 / 255.0, 64.0 / 255.0, 1.0];
const LIGHT: Rgba = [125.0 / 255.0, 125.0 / 255.0, 125.0 / 255.0, 1.0];
/// The generator body's flat gray (p1811: 100 to 106 on the lit side, 30 on the other).
const BODY: Rgba = [64.0 / 255.0, 64.0 / 255.0, 64.0 / 255.0, 1.0];

/// Text sizes from the cap heights: labels and units, the TR labels, the busbars' text and digit, the generator
/// label, digit and values, OFF, DISC and OVHT [measured].
const LABEL: f32 = 22.0;
const TR_LABEL: f32 = 24.0;
const BUS_TEXT: f32 = 29.0;
const BUS_DIGIT: f32 = 35.0;
const GEN_LABEL: f32 = 26.0;
const GEN_DIGIT: f32 = 28.0;
const VALUE: f32 = 29.0;
const OFF_SIZE: f32 = 25.0;
/// B612 Mono's side bearing, em.
const BEARING: f32 = 0.07;
/// Contactor triangles: half width and height; lines' width [measured].
const TRI_HALF: f32 = 9.3;
const TRI_H: f32 = 16.2;
const LINE_W: f32 = 2.0;

/// AC EMER and AC ESS: box (left, top, right, bottom) of the frame's centre line, text baseline and centre [measured].
const EMER: (f32, f32, f32, f32) = (313.5, 25.8, 452.5, 63.5);
const ESS: (f32, f32, f32, f32) = (313.5, 133.2, 452.5, 170.0);
const EMER_Y: f32 = 56.5;
const ESS_Y: f32 = 164.9;
const BUS_CX: f32 = 383.4;
/// AC 1-4: boxes' left and right, top and bottom; "AC" and the digit from the left edge; baselines [measured].
const AC_X: [(f32, f32); 4] = [(56.5, 164.4), (179.6, 287.6), (480.4, 587.7), (604.2, 710.9)];
const AC_TOP: f32 = 294.8;
const AC_BOTTOM: f32 = 329.7;
const AC_TEXT_DX: f32 = 22.6;
const AC_DIGIT_DX: f32 = 88.8;
const AC_Y: f32 = 325.0;
const AC_DIGIT_Y: f32 = 325.5;
/// TR labels: texts (centre, baseline), triangle's x and apex (TR 1, TR 2, APU TR, ESS TR) [measured].
type TrLabel = ([(&'static str, f32, f32); 2], f32, f32);
const TR_LABELS: [TrLabel; 4] = [
    ([("TR", 179.5, 269.6), ("1", 209.0, 269.6)], 193.1, 274.8),
    ([("TR", 480.5, 269.6), ("2", 512.5, 269.6)], 493.6, 274.5),
    ([("APU", 693.5, 246.3), ("TR", 695.9, 269.8)], 694.3, 273.0),
    ([("ESS", 417.1, 86.6), ("TR", 417.3, 109.8)], 417.4, 115.5),
];

/// The lines: AC ESS feeds from AC 1 and AC 4, the bus ties above the busbars (x, from the arch's y to the busbars'
/// top), the APU generators' lines, the tie between AC 2 and AC 3 [measured].
const FEED_X: [f32; 2] = [110.2, 657.6];
const FEED_Y: f32 = 152.2;
const TIE_X: [f32; 4] = [139.9, 233.5, 533.5, 628.0];
const ARCH_Y: f32 = 220.6;
const APU_X: [f32; 2] = [336.7, 432.0];
const AC23_Y: f32 = 312.2;

/// STAT INV: contactor triangle's apex and base, the words' ink edges on standby (STAT's left, INV's right,
/// baseline), the box in operation, its words, readouts' right edges and baselines, units' left edge. The words are
/// smaller than the figure's cap height, which B612 Mono's width would not fit [measured].
const SI_APEX: (f32, f32) = (494.5, 45.8);
const SI_BASE: (f32, f32, f32) = (510.6, 35.9, 55.7);
const SI_SIZE: f32 = 20.0;
const SI_WORDS: (f32, f32, f32) = (521.1, 613.3, 55.1);
const SI_BOX: (f32, f32, f32, f32) = (514.0, 4.7, 641.4, 85.6);
const SI_BOX_WORDS: (f32, f32, f32) = (524.2, 630.6, 28.2);
const SI_VALUE_X: f32 = 586.7;
const SI_Y: [f32; 2] = [54.5, 79.2];
const SI_UNIT_X: f32 = 590.0;

/// RAT: triangle's apex and base x, top and bottom; standby label; the box, its label, readouts, units; the air
/// screw's x range, top and bottom [measured].
const RAT_APEX: (f32, f32) = (290.9, 93.8);
const RAT_BASE: (f32, f32, f32) = (274.2, 83.5, 104.0);
const RAT_LABEL: (f32, f32) = (245.4, 102.1);
const RAT_BOX: (f32, f32, f32, f32) = (187.3, 53.6, 270.7, 132.1);
const RAT_BOX_LABEL: (f32, f32) = (229.6, 76.1);
const RAT_VALUE_X: f32 = 245.7;
const RAT_Y: [f32; 2] = [102.1, 126.9];
const RAT_UNIT_X: f32 = 246.5;
const RAT_SCREW: (f32, f32, f32, f32) = (160.0, 178.0, 52.6, 133.7);
const RAT_LINE_X: f32 = 348.9;

/// Engine generators: the line's x, the readouts' right edge, the body's half width, window and extent [measured].
const GEN_LINE_X: [f32; 4] = [110.8, 233.5, 533.5, 658.0];
const GEN_VALUE_X: [f32; 4] = [132.4, 257.4, 560.1, 683.2];
const GEN_APEX: f32 = 436.5;
const GEN_BODY: [(f32, f32); 8] = [(-44.0, 443.5), (44.0, 443.5), (50.0, 450.0), (50.0, 548.0), (28.0, 609.0), (-28.0, 609.0),
                                   (-50.0, 548.0), (-50.0, 450.0)];
const GEN_WINDOW: (f32, f32, f32) = (-38.0, 457.0, 541.0);
/// The ink's left edge of GEN, DISC and OVHT and the digit's right edge from the readouts' right edge, baselines:
/// label, load, voltage, OFF, DISC, OVHT; the units' left edges (GEN 1 and 3 only) [measured; DISC and OVHT from
/// p1781's figures, scaled by the label's cap height].
const GEN_LABEL_DX: f32 = -56.3;
const GEN_DIGIT_DX: f32 = 7.0;
const GEN_DISC_DX: f32 = -57.2;
const GEN_OVHT_DX: f32 = -59.5;
const GEN_Y: [f32; 6] = [476.2, 505.6, 534.3, 513.0, 590.4, 566.5];
const GEN_UNIT_DX: [f32; 2] = [27.3, 29.1];
const GEN_UNIT_Y: [f32; 2] = [508.1, 533.5];

/// APU generators: label and units' x, baselines; GEN A and B labels' centres; triangles; the brackets; readouts'
/// right edges and baselines; OFF [measured].
const APU_LABEL: (f32, f32) = (385.0, 393.0);
const APU_GEN_X: [f32; 2] = [335.7, 431.0];
const APU_GEN_Y: f32 = 426.4;
const APU_APEX: f32 = 386.8;
const APU_BRACKET: [(f32, f32); 2] = [(294.0, 377.5), (389.7, 473.7)];
const APU_BOX: (f32, f32, f32, f32) = (416.5, 437.5, 511.2, 516.7);
const APU_STUB: f32 = 6.0;
const APU_VALUE_X: [f32; 2] = [362.8, 458.4];
const APU_Y: [f32; 3] = [455.5, 482.7, 509.3];
const APU_UNIT_X: f32 = 384.4;
const APU_UNIT_Y: [f32; 3] = [458.4, 482.7, 508.7];
const APU_OFF_Y: f32 = 479.5;

/// EXT 1-4: labels' left ink, the digit's centre and the readouts' right ink from it, baselines, brackets (left and
/// right from the label's left ink, top, bottom), triangles, the units' x for each pair [measured on EXT 1-3; EXT 4
/// from FBW's x layout, `ExternalPower.tsx`: the label 1 px left of FBW's, as EXT 1-3 are].
const EXT_X: [f32; 4] = [34.9, 157.8, 548.9, 671.9];
const EXT_TRI_X: [f32; 4] = [68.4, 190.3, 576.8, 699.8];
const EXT_TRI_Y: f32 = 329.6;
const EXT_LABEL_Y: f32 = 372.0;
const EXT_DIGIT_DX: f32 = 53.6;
const EXT_VALUE_DX: f32 = 55.7;
const EXT_Y: [f32; 2] = [398.6, 426.0];
const EXT_BRACKET: (f32, f32, f32, f32) = (-8.0, 361.5, 68.4, 433.5);
const EXT_BRACKET_STUB: f32 = 5.0;
const EXT_UNIT_X: [f32; 2] = [127.0, 641.4];
const EXT_UNIT_Y: [f32; 2] = [398.5, 426.4];

/// The galley message: baseline, size [measured].
const GALLEY_Y: f32 = 645.8;

/// The lines drawn between the bus tie contactors (FBW, `AcBusTie.tsx:17-30`).
#[derive(Debug, Default, PartialEq)]
struct TieLines {
    /// The vertical lines above AC 1-4.
    ac: [bool; 4],
    /// AC 1 to AC 2, AC 3 to AC 4, AC 2 to GEN A's line, GEN B's line to AC 3, GEN A's to GEN B's line.
    h12: bool,
    h34: bool,
    a: bool,
    b: bool,
    sic: bool,
}

fn tie_lines(t: &Ties, apu: [bool; 2]) -> TieLines {
    let [b1, b2, b3, b4, ..] = t.btc;
    let [la, lb] = apu;
    let sic = t.sic;
    let ac = [b1 && (b2 || la || sic), b2 && (b1 || la || sic), b3 && (b4 || lb || sic), b4 && (b3 || lb || sic)];
    TieLines { ac, h12: ac[0], h34: ac[3], a: (b1 || b2) && (la || sic), b: (b3 || b4) && (lb || sic), sic }
}

fn put(cv: &mut dyn Canvas, c: Rgba, size: f32, x: f32, top: f32, s: &str, just: Just) {
    cv.text(c, size, x, y(top), s, just);
}

/// A left anchor for text whose ink starts at `ink`.
fn left(ink: f32, size: f32) -> f32 {
    ink - BEARING * size
}

fn right(ink: f32, size: f32) -> f32 {
    ink + BEARING * size
}

fn flow(cv: &mut dyn Canvas, pts: &[Pt]) {
    let pts: Vec<Pt> = pts.iter().map(|&(x, top)| (x, y(top))).collect();
    cv.strip(GREEN, LINE_W, &pts);
}

/// A contactor triangle pointing up, with its apex at `top`.
fn tri_up(cv: &mut dyn Canvas, c: Rgba, x: f32, top: f32) {
    cv.outline(c, LINE_W, &[(x, y(top)), (x + TRI_HALF, y(top + TRI_H)), (x - TRI_HALF, y(top + TRI_H))]);
}

fn rect_pts((l, t, r, b): (f32, f32, f32, f32)) -> [Pt; 4] {
    [(l, y(t)), (r, y(t)), (r, y(b)), (l, y(b))]
}

/// A busbar or readout box: gray fill, light frame.
fn bar(cv: &mut dyn Canvas, r: (f32, f32, f32, f32)) {
    cv.polygon(FILL, &rect_pts(r));
    cv.outline(LIGHT, LINE_W, &rect_pts(r));
}

fn normal(ok: bool) -> Rgba {
    if ok { GREEN } else { AMBER }
}

impl Sd {
    pub(super) fn elec_ac_page(&mut self, cv: &mut dyn Canvas, inp: &SdInput) {
        title(cv, Page::ElecAc.title());
        let p = &inp.elec_ac;
        elec_lines(cv, p);
        elec_buses(cv, p);
        elec_stat_inv(cv, &p.stat_inv);
        self.elec_rat(cv, inp.time, &p.rat);
        for i in 0..4 {
            self.elec_eng_gen(cv, inp.time, &p.gens[i], i);
        }
        self.elec_apu(cv, inp.time, p);
        for i in 0..4 {
            elec_ext(cv, &p.ext[i], i);
        }
        for (a, b) in [(0, 1), (2, 3)] {
            if p.ext[a].state == ExtState::Available || p.ext[b].state == ExtState::Available {
                let x = EXT_UNIT_X[a / 2];
                for (s, top) in ["V", "HZ"].into_iter().zip(EXT_UNIT_Y) {
                    put(cv, CYAN, LABEL, x, top, s, Just::Center);
                }
            }
        }
        elec_galley(cv, p);
    }

    /// An overload for more than 10 s turns the load amber (p1779, p1782, p1783).
    fn overload(&mut self, k: usize, t: f64, load: f32, active: bool) -> bool {
        let since = &mut self.elec_ac.overload_since[k];
        *since = if active && load > LOAD_MAX { Some(since.unwrap_or(t)) } else { None };
        since.is_some_and(|s| t - s > LOAD_S)
    }

    /// GEN 1-4 (p1781-1782).
    fn elec_eng_gen(&mut self, cv: &mut dyn Canvas, t: f64, g: &EngGen, i: usize) {
        let (lx, xv) = (GEN_LINE_X[i], GEN_VALUE_X[i]);
        if g.connected {
            flow(cv, &[(lx, AC_BOTTOM), (lx, GEN_APEX)]);
            tri_up(cv, GREEN, lx, GEN_APEX);
        }
        let body: Vec<Pt> = GEN_BODY.iter().map(|&(dx, top)| (lx + dx, y(top))).collect();
        cv.polygon(BODY, &body);
        cv.outline(LIGHT, LINE_W, &body);
        let (dx, wt, wb) = GEN_WINDOW;
        cv.polygon(BLACK, &rect_pts((lx + dx, wt, lx - dx, wb)));
        let operating = g.pb_on && g.running && !g.disc;
        let label = if operating { WHITE } else { AMBER };
        put(cv, label, GEN_LABEL, left(xv + GEN_LABEL_DX, GEN_LABEL), GEN_Y[0], "GEN", Just::Left);
        put(cv, label, GEN_DIGIT, right(xv + GEN_DIGIT_DX, GEN_DIGIT), GEN_Y[0], &format!("{}", i + 1), Just::Right);
        let overload = self.overload(i, t, g.load, operating);
        if operating {
            let c = [normal(!overload), normal(within(g.volts, VOLTS))];
            for ((v, top), c) in [g.load, g.volts].into_iter().zip([GEN_Y[1], GEN_Y[2]]).zip(c) {
                put(cv, c, VALUE, right(xv, VALUE), top, &format!("{}", v.round() as i32), Just::Right);
            }
            if g.ovht {
                put(cv, AMBER, GEN_LABEL, left(xv + GEN_OVHT_DX, GEN_LABEL), GEN_Y[5], "OVHT", Just::Left);
            }
        } else {
            put(cv, WHITE, OFF_SIZE, xv, GEN_Y[3], "OFF", Just::Right);
        }
        if g.disc {
            put(cv, AMBER, GEN_LABEL, left(xv + GEN_DISC_DX, GEN_LABEL), GEN_Y[4], "DISC", Just::Left);
        }
        if i % 2 == 0 {
            for ((s, top), dx) in ["%", "V"].into_iter().zip(GEN_UNIT_Y).zip(GEN_UNIT_DX) {
                put(cv, CYAN, LABEL, left(xv + dx, LABEL), top, s, Just::Left);
            }
        }
    }

    /// The RAT, on standby or in operation (p1783-1784).
    fn elec_rat(&mut self, cv: &mut dyn Canvas, t: f64, r: &Rat) {
        let shown = r.contactor_closed || r.out;
        let (ax, ay) = RAT_APEX;
        let (bx, top, bottom) = RAT_BASE;
        if r.contactor_closed {
            flow(cv, &[(ax, ay), (RAT_LINE_X, ay), (RAT_LINE_X, ESS.1)]);
        }
        let tri = if r.contactor_closed { GREEN } else { WHITE };
        cv.outline(tri, LINE_W, &[(ax, y(ay)), (bx, y(top)), (bx, y(bottom))]);
        let overload = self.overload(6, t, r.load, shown);
        if !shown {
            put(cv, WHITE, LABEL, RAT_LABEL.0, RAT_LABEL.1, "RAT", Just::Center);
            return;
        }
        bar_frame(cv, RAT_BOX);
        put(cv, WHITE, LABEL, RAT_BOX_LABEL.0, RAT_BOX_LABEL.1, "RAT", Just::Center);
        let value = |v: f32| format!("{}", v.round() as i32);
        put(cv, normal(!overload), VALUE, right(RAT_VALUE_X, VALUE), RAT_Y[0], &value(r.load), Just::Right);
        put(cv, normal(within(r.volts, VOLTS)), VALUE, right(RAT_VALUE_X, VALUE), RAT_Y[1], &value(r.volts), Just::Right);
        put(cv, CYAN, LABEL, left(RAT_UNIT_X, LABEL), RAT_Y[0] + 1.0, "%", Just::Left);
        put(cv, CYAN, LABEL, left(RAT_UNIT_X + 1.3, LABEL), RAT_Y[1], "V", Just::Left);
        // The air screw: two triangles meeting at the middle, joined to the box (amber while it is still stowed).
        let (l, rt, top, bottom) = RAT_SCREW;
        let (mx, my) = ((l + rt) / 2.0, (top + bottom) / 2.0);
        let c = if r.contactor_closed && !r.out { AMBER } else { LIGHT };
        cv.outline(c, LINE_W, &[(l, y(top)), (rt, y(top)), (mx, y(my))]);
        cv.outline(c, LINE_W, &[(mx, y(my)), (rt, y(bottom)), (l, y(bottom))]);
        cv.lines(c, LINE_W, &[(mx, y(my)), (RAT_BOX.0, y(my))]);
    }

    /// APU GEN A and B, as on the APU page (p1778-1780, p1785), with the units between the boxes.
    fn elec_apu(&mut self, cv: &mut dyn Canvas, t: f64, p: &ElecAcPage) {
        put(cv, WHITE, LABEL, APU_LABEL.0, APU_LABEL.1, "APU", Just::Center);
        for i in 0..2 {
            let g = &p.apu[i];
            let x = APU_X[i];
            if g.connected {
                flow(cv, &[(x, ARCH_Y), (x, APU_APEX)]);
            }
            tri_up(cv, if g.connected { GREEN } else { WHITE }, x, APU_APEX);
            let label = if p.apu_master && !g.pb_on { AMBER } else { WHITE };
            put(cv, label, LABEL, APU_GEN_X[i], APU_GEN_Y, ["GEN A", "GEN B"][i], Just::Center);
            let overload = self.overload(4 + i, t, g.load, p.apu_master && g.pb_on);
            if !p.apu_master {
                continue;
            }
            apu_bracket(cv, i);
            if !g.pb_on {
                put(cv, WHITE, OFF_SIZE, APU_VALUE_X[i], APU_OFF_Y, "OFF", Just::Right);
                continue;
            }
            let c = [normal(!overload), normal(within(g.volts, VOLTS)), normal(within(g.hz, HZ))];
            for ((v, top), c) in [g.load, g.volts, g.hz].into_iter().zip(APU_Y).zip(c) {
                put(cv, c, VALUE, APU_VALUE_X[i], top, &format!("{}", v.round() as i32), Just::Right);
            }
        }
        if p.apu_master {
            for (s, top) in ["%", "V", "HZ"].into_iter().zip(APU_UNIT_Y) {
                put(cv, CYAN, LABEL, APU_UNIT_X, top, s, Just::Center);
            }
        }
    }
}

/// A box without fill (the RAT's and the static inverter's).
fn bar_frame(cv: &mut dyn Canvas, r: (f32, f32, f32, f32)) {
    cv.outline(LIGHT, LINE_W, &rect_pts(r));
}

/// The lines of the power flow, under the boxes (p1804-1830).
fn elec_lines(cv: &mut dyn Canvas, p: &ElecAcPage) {
    let t = &p.ties;
    if t.emer {
        flow(cv, &[(BUS_CX, EMER.3), (BUS_CX, ESS.1)]);
    }
    for (k, on) in t.ess_feed.into_iter().enumerate() {
        if on {
            let x = FEED_X[k];
            let end = if k == 0 { ESS.0 } else { ESS.2 };
            flow(cv, &[(x, AC_TOP), (x, FEED_Y), (end, FEED_Y)]);
        }
    }
    if p.stat_inv.dc_closed && p.stat_inv.emer_closed {
        flow(cv, &[(EMER.2, SI_APEX.1), (SI_APEX.0, SI_APEX.1)]);
    }
    let l = tie_lines(t, [p.apu[0].connected, p.apu[1].connected]);
    for (k, on) in l.ac.into_iter().enumerate() {
        if on {
            flow(cv, &[(TIE_X[k], ARCH_Y), (TIE_X[k], AC_TOP)]);
        }
    }
    let h = |a: f32, b: f32| [(a, ARCH_Y), (b, ARCH_Y)];
    for (on, a, b) in [(l.h12, TIE_X[0], TIE_X[1]), (l.a, TIE_X[1], APU_X[0]), (l.sic, APU_X[0], APU_X[1]),
                       (l.b, APU_X[1], TIE_X[2]), (l.h34, TIE_X[2], TIE_X[3])] {
        if on {
            flow(cv, &h(a, b));
        }
    }
    if t.btc[4] && t.btc[5] {
        flow(cv, &[(AC_X[1].1, AC23_Y), (AC_X[2].0, AC23_Y)]);
    }
}

/// The busbars with their TRs.
fn elec_buses(cv: &mut dyn Canvas, p: &ElecAcPage) {
    bar(cv, EMER);
    put(cv, normal(p.emer), BUS_TEXT, BUS_CX, EMER_Y, "AC EMER", Just::Center);
    bar(cv, ESS);
    put(cv, normal(p.ess), BUS_TEXT, BUS_CX, ESS_Y, "AC ESS", Just::Center);
    for (i, &(l, r)) in AC_X.iter().enumerate() {
        bar(cv, (l, AC_TOP, r, AC_BOTTOM));
        let c = normal(p.ac[i]);
        put(cv, c, BUS_TEXT, l + AC_TEXT_DX, AC_Y, "AC", Just::Left);
        put(cv, c, BUS_DIGIT, l + AC_DIGIT_DX, AC_DIGIT_Y, &format!("{}", i + 1), Just::Right);
    }
    for (ok, (words, tx, apex)) in p.tr.into_iter().zip(TR_LABELS) {
        let c = if ok { WHITE } else { AMBER };
        for (s, x, top) in words {
            put(cv, c, TR_LABEL, x, top, s, Just::Center);
        }
        tri_up(cv, c, tx, apex);
    }
}

/// The static inverter (p1776-1778); FBW's triangle colours (`StaticInverter.tsx:35-43`).
fn elec_stat_inv(cv: &mut dyn Canvas, s: &StatInv) {
    let shown = s.dc_closed || s.emer_closed;
    let ok = within(s.volts, VOLTS) && within(s.hz, HZ);
    let tri = if s.failed || (s.dc_closed && (!ok || !s.emer_closed)) {
        AMBER
    } else if s.dc_closed {
        GREEN
    } else {
        WHITE
    };
    let (ax, ay) = SI_APEX;
    let (bx, top, bottom) = SI_BASE;
    cv.outline(tri, LINE_W, &[(ax, y(ay)), (bx, y(top)), (bx, y(bottom))]);
    let label = if s.failed { AMBER } else { WHITE };
    let (a, b, top) = if shown { SI_BOX_WORDS } else { SI_WORDS };
    if shown {
        bar_frame(cv, SI_BOX);
    }
    put(cv, label, SI_SIZE, left(a, SI_SIZE), top, "STAT", Just::Left);
    put(cv, label, SI_SIZE, right(b, SI_SIZE), top, "INV", Just::Right);
    if !shown {
        return;
    }
    for (((v, ok), top), unit) in [(s.volts, within(s.volts, VOLTS)), (s.hz, within(s.hz, HZ))].into_iter().zip(SI_Y).zip(["V", "HZ"]) {
        put(cv, normal(ok), VALUE, right(SI_VALUE_X, VALUE), top, &format!("{}", v.round() as i32), Just::Right);
        put(cv, CYAN, LABEL, left(SI_UNIT_X, LABEL), top, unit, Just::Left);
    }
}

/// The brackets around an APU generator's readouts: open on the side facing the other generator, where the units
/// are, and with a stub at each top corner (p1785).
fn apu_bracket(cv: &mut dyn Canvas, i: usize) {
    let (l, r) = APU_BRACKET[i];
    let (top, gap_top, gap_bottom, bottom) = APU_BOX;
    let stub = if i == 0 { -APU_STUB } else { APU_STUB };
    let (outer, inner) = if i == 0 { (l, r) } else { (r, l) };
    let w = 3.0;
    cv.strip(LIGHT, w, &[(outer - stub, y(top)), (outer, y(top)), (outer, y(bottom)), (inner, y(bottom)), (inner, y(gap_bottom))]);
    cv.strip(LIGHT, w, &[(inner + stub, y(top)), (inner, y(top)), (inner, y(gap_top))]);
}

/// EXT 1-4 (p1785-1786). The unit's triangle abuts its busbar.
fn elec_ext(cv: &mut dyn Canvas, e: &ExtUnit, i: usize) {
    if e.state == ExtState::Hidden {
        return;
    }
    let x = EXT_X[i];
    tri_up(cv, if e.connected { GREEN } else { WHITE }, EXT_TRI_X[i], EXT_TRI_Y);
    put(cv, WHITE, TR_LABEL, left(x, TR_LABEL), EXT_LABEL_Y, "EXT", Just::Left);
    put(cv, WHITE, TR_LABEL, x + EXT_DIGIT_DX, EXT_LABEL_Y, &format!("{}", i + 1), Just::Center);
    if e.state != ExtState::Available {
        return;
    }
    let (dx0, top, dx1, bottom) = EXT_BRACKET;
    for (bx, s) in [(x + dx0, EXT_BRACKET_STUB), (x + dx1, -EXT_BRACKET_STUB)] {
        cv.strip(LIGHT, 3.0, &[(bx + s, y(top)), (bx, y(top)), (bx, y(bottom)), (bx + s, y(bottom))]);
    }
    for (v, ok, top) in [(e.volts, within(e.volts, VOLTS), EXT_Y[0]), (e.hz, within(e.hz, HZ), EXT_Y[1])] {
        put(cv, normal(ok), VALUE, right(x + EXT_VALUE_DX, VALUE), top, &format!("{}", v.round() as i32), Just::Right);
    }
}

/// GALLEY / COMMERCIAL (p1780), white, centred where the figures draw each [measured; the commercial partial
/// message from the commercial one: inferred].
fn elec_galley(cv: &mut dyn Canvas, p: &ElecAcPage) {
    let (s, cx) = match p.galley {
        Galley::None => return,
        Galley::CommercialOff => ("COMMERCIAL OFF", 384.6),
        Galley::GalleyShed => ("GALLEY SHED", 379.9),
        Galley::CommercialPartial => ("COMMERCIAL PARTIALLY SHED", 384.6),
        Galley::GalleyPartial => ("GALLEY PARTIALLY SHED", 379.7),
    };
    put(cv, WHITE, LABEL, cx, GALLEY_Y, s, Just::Center);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cds::colour::{AMBER, WHITE};
    use crate::draw::Svg;

    fn render(sd: &mut Sd, time: f64, elec_ac: ElecAcPage) -> String {
        let mut svg = Svg::new(W, H, "B612 Mono");
        sd.draw(&mut svg, &SdInput { time, page: Some(Page::ElecAc), elec_ac, ..Default::default() });
        svg.finish()
    }

    fn has_text(svg: &str, c: Rgba, s: &str) -> bool {
        let fill = format!("fill=\"rgb({},{},{})\"", (c[0] * 255.0).round(), (c[1] * 255.0).round(), (c[2] * 255.0).round());
        svg.split("<text").any(|e| e.contains(&fill) && e.contains(&format!(">{s}</text>")))
    }

    #[test]
    fn generator_overload_turns_amber_after_10_s() {
        let mut page = ElecAcPage::default();
        page.gens[0].load = 110.0;
        let mut sd = Sd::default();
        assert!(has_text(&render(&mut sd, 0.0, page.clone()), GREEN, "110"));
        assert!(has_text(&render(&mut sd, 10.0, page.clone()), GREEN, "110"));
        assert!(has_text(&render(&mut sd, 10.5, page.clone()), AMBER, "110"));
        // The load back below 108 % clears the timer.
        page.gens[0].load = 100.0;
        assert!(has_text(&render(&mut sd, 11.0, page), GREEN, "100"));
    }

    #[test]
    fn generator_voltage_outside_110_to_120_is_amber() {
        let mut page = ElecAcPage::default();
        page.gens[1].volts = 125.0;
        let svg = render(&mut Sd::default(), 0.0, page);
        assert!(has_text(&svg, AMBER, "125") && has_text(&svg, GREEN, "80"));
    }

    #[test]
    fn busbar_not_powered_is_amber() {
        let mut page = ElecAcPage::default();
        page.ess = false;
        page.ac[2] = false;
        let svg = render(&mut Sd::default(), 0.0, page);
        assert!(has_text(&svg, AMBER, "AC ESS") && has_text(&svg, GREEN, "AC EMER") && has_text(&svg, GREEN, "AC"));
        assert!(has_text(&svg, AMBER, "AC") && has_text(&svg, AMBER, "3"));
    }

    #[test]
    fn tr_not_powered_is_amber() {
        let mut page = ElecAcPage::default();
        assert!(!render(&mut Sd::default(), 0.0, page.clone()).contains("rgb(229,152,27)\" text-anchor=\"middle\">ESS<"));
        page.tr[3] = false;
        let svg = render(&mut Sd::default(), 0.0, page);
        assert!(has_text(&svg, AMBER, "ESS") && has_text(&svg, WHITE, "1"));
    }

    #[test]
    fn generator_off_shows_off_and_amber_label() {
        let mut page = ElecAcPage::default();
        page.gens[3] = EngGen { pb_on: false, ..page.gens[3] };
        let svg = render(&mut Sd::default(), 0.0, page);
        assert!(has_text(&svg, WHITE, "OFF") && has_text(&svg, AMBER, "GEN") && has_text(&svg, WHITE, "GEN"));
    }

    #[test]
    fn disconnected_idg_shows_disc() {
        let mut page = ElecAcPage::default();
        assert!(!render(&mut Sd::default(), 0.0, page.clone()).contains(">DISC<"));
        page.gens[0].disc = true;
        assert!(has_text(&render(&mut Sd::default(), 0.0, page), AMBER, "DISC"));
    }

    #[test]
    fn overheat_shows_ovht_in_operation_only() {
        let mut page = ElecAcPage::default();
        page.gens[2].ovht = true;
        assert!(has_text(&render(&mut Sd::default(), 0.0, page.clone()), AMBER, "OVHT"));
        page.gens[2].pb_on = false;
        assert!(!render(&mut Sd::default(), 0.0, page).contains(">OVHT<"));
    }

    #[test]
    fn units_follow_gen_1_and_3_only() {
        let svg = render(&mut Sd::default(), 0.0, ElecAcPage::default());
        // Two units, plus the permanent data's own "%".
        assert_eq!(svg.matches(">%</text>").count(), 3);
    }

    #[test]
    fn ext_unit_states() {
        let mut page = ElecAcPage::default();
        assert!(!render(&mut Sd::default(), 0.0, page.clone()).contains(">EXT<"));
        page.ext[0] = ExtUnit { state: ExtState::Available, connected: false, volts: 115.0, hz: 400.0 };
        let svg = render(&mut Sd::default(), 0.0, page.clone());
        assert!(has_text(&svg, CYAN, "HZ") && has_text(&svg, GREEN, "115") && has_text(&svg, GREEN, "400"));
        page.ext[0].volts = 100.0;
        assert!(has_text(&render(&mut Sd::default(), 0.0, page), AMBER, "100"));
    }

    #[test]
    fn rat_standby_and_in_operation() {
        let mut page = ElecAcPage::default();
        let standby = render(&mut Sd::default(), 0.0, page.clone());
        assert!(has_text(&standby, WHITE, "RAT"));
        page.rat = Rat { contactor_closed: true, out: true, load: 50.0, volts: 115.0 };
        let svg = render(&mut Sd::default(), 0.0, page.clone());
        assert!(has_text(&svg, GREEN, "50") && has_text(&svg, GREEN, "115"));
        // Contactor closed with the air screw still stowed: amber screw (p1784).
        let stowed = Rat { out: false, ..page.rat };
        page.rat = stowed;
        let amber = render(&mut Sd::default(), 0.0, page).matches("rgb(229,152,27)").count();
        assert!(amber >= 1);
    }

    #[test]
    fn static_inverter_failed_is_amber() {
        let mut page = ElecAcPage::default();
        page.stat_inv = StatInv { dc_closed: true, emer_closed: true, failed: true, volts: 115.0, hz: 400.0 };
        let svg = render(&mut Sd::default(), 0.0, page);
        assert!(svg.contains("rgb(229,152,27)"));
    }

    #[test]
    fn galley_messages() {
        for (g, s, c) in [(Galley::GalleyShed, "GALLEY SHED", WHITE), (Galley::CommercialOff, "COMMERCIAL OFF", WHITE),
                          (Galley::CommercialPartial, "COMMERCIAL PARTIALLY SHED", WHITE)] {
            let page = ElecAcPage { galley: g, ..Default::default() };
            assert!(has_text(&render(&mut Sd::default(), 0.0, page), c, s), "{s}");
        }
        let page = ElecAcPage { galley: Galley::None, ..Default::default() };
        assert!(!render(&mut Sd::default(), 0.0, page).contains("SHED"));
    }

    #[test]
    fn bus_tie_lines_follow_the_contactors() {
        let none = Ties::default();
        assert_eq!(tie_lines(&none, [false; 2]), TieLines::default());
        // AC 1 and AC 2 tied: both verticals and the horizontal between them.
        let t = Ties { btc: [true, true, false, false, false, false], ..none };
        let l = tie_lines(&t, [false; 2]);
        assert!(l.ac[0] && l.ac[1] && l.h12 && !l.ac[2] && !l.h34 && !l.a);
        // The APU generator A line joins AC 1 and AC 2 to GEN A's line.
        let t = Ties { btc: [true, false, false, false, false, false], ..none };
        let l = tie_lines(&t, [true, false]);
        assert!(l.ac[0] && l.a && !l.b);
    }
}
