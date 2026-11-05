//! The APU page (QTR DSC-49-20-40, p3937-3943; KAL p3903-3909; BRIEF p283) of FBW's PW980 APU
//! (`fbw-a380x/src/wasm/systems/a380_systems/src/lib.rs:67, 113`).
//!
//! Geometry is measured on QTR's page figure (p3937, 400 dpi: the DU image 1 151 px wide at (723.5, 1 391.5),
//! 0.66725 device px per figure px; the figure shows the main zone only). Text sizes come from the cap heights
//! (B612 Mono: 0.76 em), anchors from the ink and B612 Mono's side bearings. FBW's own layout
//! (`SD/Pages/Apu/ApuPage.tsx`) agrees within 3 px except the APU FU row (28 to 30 px further left in FBW),
//! the N1 value (18 px higher) and its smaller labels; the figure's places are used. States drawn only in the
//! small figures are scaled by their own elements: GEN A OFF (p3938: the box, 0.421 device px per px) and the
//! APU FU strike (p3940: the digits' cap height) [measured].
//!
//! The FCOM's: AVAIL; the generator on standby (MASTER SW OFF: label and contactor only), OFF (amber label,
//! OFF) or in operation (p3938); load amber above 108 % for more than 10 s, voltage normal from 110 to 120 V,
//! frequency from 390 to 410 Hz (p3939); the contactor triangle green while connected (p3938); APU FU crossed
//! by two amber dashes while the ECB does not compute it, keeping the last value (p3940); N1, N2 and EGT red
//! at or above their red limits, the lower borders of the red arcs, EGT's from the ECB (p3940-3941); OIL LVL
//! LO pulsing, inhibited in flight; FLAP MOVING / OPEN; FUEL PRESS LO; the bleed valve only with the MASTER SW
//! ON, amber when abnormally open with the APU BLEED pb-sw OFF or abnormally closed with it ON (p3942-3943).
//!
//! FBW's values where the FCOM gives none (`ApuPage.tsx`, `ApuGenerator.tsx`):
//! - N scale 0 to 120 % from 225° to 44° (`:179-184`), N1 red limit 105 % (`:166`; the figure's red arc
//!   starts at 104.9 %), N2 red limit 102 % (`:173`; the FCOM: "greater than 102 %"); values as integers;
//! - EGT scale 0 to 950 °C: 0-400 °C from 229° to 140°, 400-950 °C from 140° to -32° (`:326-336`; the
//!   figure's marks within 1.6°), marks at 0 and every 100 °C from 400; EGT in steps of 5 °C (`:303`); the
//!   red arc from the ECB's limit (`APU_EGT_WARNING`, `:305-307`);
//! - APU FU in steps of 10 kg (`:145`); bleed pressure in steps of 2 PSI, 0 with the valve closed (`:76-77`),
//!   XX without APU N or static pressure (`:102`); FLAP shown from 10 % open, OPEN above 90 % (`:541-543`);
//!   the stub and triangle above the valve only while it is open (`:107-112`); an abnormal valve after 10 s
//!   (`:87-99`).
//! FBW colours the voltage by the frequency check and the frequency by the voltage check
//! (`ApuGenerator.tsx:58-63`); the FCOM's are used. FBW turns the closed valve amber 10 s after the APU BLEED
//! pb-sw is ON, even during the APU start; here the closed valve is abnormal once the APU is AVAIL [inferred:
//! the valve opens with the APU available]. The ECB writes its words as failed while it is off (MASTER SW
//! OFF, `electronic_control_box.rs`, `write`), so N1, N2 and EGT then show XX and APU FU its strike
//! [inferred: the FCOM's "no longer calculated by the ECB"].
//!
//! Not drawn: the boxes' rounded corners (square here). OIL LVL LO has no source in FBW's APU (bench only),
//! so it does not call the APU page (p3942) either.
use super::*;
use crate::cds::colour::{dim, CYAN, GREEN, RED};
use crate::cds::Pulse;
use crate::draw::Shapes;

/// One APU generator (GEN A, GEN B).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ApuGen {
    /// The APU GEN pb-sw is not OFF.
    pub pb_on: bool,
    /// Line contactor closed: connected to the electrical network (p3938).
    pub connected: bool,
    /// %, V, Hz.
    pub load: f32,
    pub volts: f32,
    pub hz: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ApuBleed {
    pub valve_open: bool,
    /// The APU BLEED pb-sw is ON.
    pub pb_on: bool,
    /// Bleed air pressure above static pressure (PSI); None: not available (amber XX).
    pub psi: Option<f32>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ApuPage {
    /// APU MASTER SW ON.
    pub master_on: bool,
    pub avail: bool,
    pub gens: [ApuGen; 2],
    pub bleed: ApuBleed,
    /// kg used since the last reset; None while the ECB does not compute it.
    pub fuel_used: Option<f32>,
    /// N1 and N2 (%), EGT and its red limit (°C); None: not available.
    pub n1: Option<f32>,
    pub n2: Option<f32>,
    pub egt: Option<f32>,
    pub egt_red: Option<f32>,
    pub fuel_press_lo: bool,
    /// Air intake flap opening (%).
    pub flap: f32,
    /// Low APU oil quantity (inhibited in flight here).
    pub oil_low: bool,
    pub on_ground: bool,
}

/// Overload and abnormal valve timers, the OIL LVL LO pulse, the last computed APU FU.
#[derive(Default)]
pub(super) struct ApuState {
    overload_since: [Option<f64>; 2],
    valve_abnormal_since: Option<f64>,
    oil: Pulse,
    fuel_used: f32,
}

/// Lines of the boxes and the separation bracket: the figure's gray, as the ENG page's dashes (p3937: 77 to
/// 81 of 255 at the blurred lines' centres; p4128: 83) [measured].
const LINE: Rgba = [83.0 / 255.0, 83.0 / 255.0, 83.0 / 255.0, 1.0];

/// AVAIL: left edge, baseline (device px from the top), size [measured].
const AVAIL_X: f32 = 324.4;
const AVAIL_Y: f32 = 58.5;
const AVAIL_SIZE: f32 = 34.0;

/// Generator boxes: left lines' centres, width, top and bottom lines, the top's corner stubs [measured].
const GEN_X: [f32; 2] = [79.0, 192.5];
const GEN_W: f32 = 82.0;
const GEN_TOP: f32 = 103.0;
const GEN_BOTTOM: f32 = 210.5;
const GEN_STUB: f32 = 5.0;
/// "GEN A" centred on its box, baseline [measured].
const GEN_LABEL_Y: f32 = 118.5;
/// Contactor triangle: centre from the box's left line, apex, base, half width [measured].
const TRI_DX: f32 = 39.5;
const TRI_APEX: f32 = 82.0;
const TRI_BASE: f32 = 95.0;
const TRI_HALF: f32 = 7.0;
/// Load, voltage and frequency: right edges from the box's left line, baselines; units centred between the
/// boxes [measured].
const GEN_VALUE_DX: f32 = 70.0;
const GEN_VALUE_Y: [f32; 3] = [151.5, 176.5, 202.5];
const UNIT_X: f32 = 176.3;
const UNIT_Y: [f32; 3] = [150.5, 176.5, 201.5];
/// OFF (p3938): right edge from the box's left line, baseline from its top, size [measured].
const OFF_DX: f32 = 69.0;
const OFF_DY: f32 = 58.0;
const OFF_SIZE: f32 = 23.0;
/// Generator load limit (%), for more than 10 s; voltage (V) and frequency (Hz) ranges (p3939).
pub(super) const LOAD_MAX: f32 = 108.0;
pub(super) const LOAD_S: f64 = 10.0;
pub(super) const VOLTS: (f32, f32) = (110.0, 120.0);
pub(super) const HZ: (f32, f32) = (390.0, 410.0);

/// Bleed: valve centre and radius, the triangle above it (apex, base, half width), the box, the label's
/// centre and baseline, the value's right edge and baseline, PSI's left edge and baseline [measured].
const VALVE: (f32, f32) = (620.0, 112.0);
const VALVE_R: f32 = 19.5;
const BLEED_TRI_APEX: f32 = 60.5;
const BLEED_TRI_BASE: f32 = 73.0;
const BLEED_TRI_HALF: f32 = 8.5;
const BLEED_BOX: (f32, f32, f32, f32) = (559.0, 149.5, 678.5, 211.5);
const BLEED_LABEL: (f32, f32) = (620.0, 173.5);
const BLEED_VALUE: (f32, f32) = (614.2, 205.5);
const BLEED_PSI: (f32, f32) = (622.1, 203.5);
/// The abnormal valve, confirmed (FBW, `ApuPage.tsx:87-99`).
const VALVE_ABNORMAL_S: f64 = 10.0;

/// Separation bracket: line, ends, lower ends [measured].
const SEP_Y: f32 = 241.5;
const SEP_X: (f32, f32) = (30.0, 741.0);
const SEP_END: f32 = 270.0;
/// APU FU: label's left edge, value's right edge, KG's left edge, baselines [measured].
const FU_LABEL_X: f32 = 288.6;
const FU_VALUE_X: f32 = 469.8;
const FU_KG_X: f32 = 495.9;
const FU_Y: f32 = 273.5;
const FU_KG_Y: f32 = 274.0;
const FU_SIZE: f32 = 24.0;
/// The strike (p3940): two amber dashes at 0.375 and 0.60 of the digits' cap height, from 6.6 px before the
/// digits to 4.6 px after them, 1.5 px wide [measured].
const STRIKE: [f32; 2] = [0.375, 0.60];

/// N dial: centre, radius, ticks inward from the arc, the red band's radii, the needle's outer end [measured].
const N_C: (f32, f32) = (165.3, 347.4);
const N_R: f32 = 63.8;
const N_TICK: f32 = 15.0;
const N_RED_R: (f32, f32) = (55.8, 62.4);
const N_NEEDLE: f32 = 1.12;
const N_MAX: f32 = 120.0;
const N1_RED: f32 = 105.0;
const N2_RED: f32 = 102.0;
/// N1 and N2: values' right edge and baselines, labels' left edge and baselines, the % between them [measured].
const N_VALUE_X: f32 = 237.3;
const N1_Y: f32 = 388.5;
const N2_Y: f32 = 453.5;
const N_LABEL_X: f32 = 250.5;
const N1_LABEL_Y: f32 = 387.5;
const N2_LABEL_Y: f32 = 451.5;
const N_PERCENT: (f32, f32) = (265.5, 419.5);

/// EGT dial: centre, radius, ticks, the red band's radii, the needle's outer end [measured].
const EGT_C: (f32, f32) = (165.8, 553.4);
const EGT_R: f32 = 62.4;
const EGT_TICK: f32 = 10.0;
const EGT_RED_R: (f32, f32) = (59.2, 65.8);
const EGT_NEEDLE: f32 = 1.15;
const EGT_MAX: f32 = 950.0;
const EGT_MARKS: [f32; 7] = [0.0, 400.0, 500.0, 600.0, 700.0, 800.0, 900.0];
/// Dial labels (hundreds of °C): centre, baseline [measured].
const EGT_LABELS: [(&str, f32, f32); 4] = [("0", 139.5, 591.5), ("5", 158.5, 527.5), ("7", 191.5, 538.5), ("9", 208.5, 569.5)];
/// EGT label's left edge and baseline, value's right edge and baseline, °C's left edge [measured].
const EGT_LABEL: (f32, f32) = (242.7, 581.5);
const EGT_VALUE: (f32, f32) = (249.6, 619.5);
const EGT_UNIT_X: f32 = 254.4;

/// Memos: left edge, baselines, size [measured].
const MEMO_X: f32 = 484.5;
const FUEL_PRESS_Y: f32 = 393.5;
const FLAP_Y: f32 = 463.5;
const OIL_Y: f32 = 538.5;
const MEMO: f32 = 28.0;
/// FLAP MOVING from 10 % open, FLAP OPEN above 90 % (FBW, `ApuPage.tsx:541-543`).
const FLAP_SHOWN: f32 = 10.0;
const FLAP_OPEN: f32 = 90.0;

/// Text sizes from the figure's cap heights: labels and units, the row names (APU FU, EGT), values [measured].
const LABEL: f32 = 22.0;
const NAME: f32 = 24.0;
const BIG: f32 = 35.0;
const GEN_VALUE: f32 = 29.0;
/// B612 Mono's cap height (`sd/mod.rs` TITLE_SIZE's note).
const CAP_EM: f32 = 0.76;

fn n_angle(n: f32) -> f32 {
    225.0 - 181.0 * (n / N_MAX).clamp(0.0, 1.0)
}

/// The EGT scale is not linear: 0 to 400 °C on the first 89°, 400 to 950 °C on the next 172°.
fn egt_angle(t: f32) -> f32 {
    let t = t.clamp(0.0, EGT_MAX);
    if t <= 400.0 {
        229.0 - 89.0 * t / 400.0
    } else {
        140.0 - 172.0 * (t - 400.0) / 550.0
    }
}

pub(super) fn within(v: f32, (lo, hi): (f32, f32)) -> bool {
    (lo..=hi).contains(&v)
}

impl Sd {
    pub(super) fn apu_page(&mut self, cv: &mut dyn Canvas, inp: &SdInput) {
        title(cv, Page::Apu.title());
        let p = &inp.apu;
        if p.avail {
            cv.text(GREEN, AVAIL_SIZE, AVAIL_X, y(AVAIL_Y), "AVAIL", Just::Left);
        }
        for i in 0..2 {
            self.apu_gen(cv, inp.time, p, i);
        }
        if p.master_on {
            for (s, top) in ["%", "V", "HZ"].into_iter().zip(UNIT_Y) {
                cv.text(CYAN, LABEL, UNIT_X, y(top), s, Just::Center);
            }
        }
        self.apu_bleed(cv, inp.time, p);
        let (x0, x1) = SEP_X;
        cv.strip(LINE, 2.0, &[(x0, y(SEP_END)), (x0, y(SEP_Y)), (x1, y(SEP_Y)), (x1, y(SEP_END))]);
        self.apu_fuel_used(cv, p);
        apu_n(cv, p);
        apu_egt(cv, p);
        self.apu_memos(cv, inp.time, p);
    }

    /// GEN A or B (p3938-3939).
    fn apu_gen(&mut self, cv: &mut dyn Canvas, t: f64, p: &ApuPage, i: usize) {
        let g = &p.gens[i];
        let l = GEN_X[i];
        let r = l + GEN_W;
        let tri = if g.connected { GREEN } else { WHITE };
        let tx = l + TRI_DX;
        cv.outline(tri, 2.0, &[(tx, y(TRI_APEX)), (tx + TRI_HALF, y(TRI_BASE)), (tx - TRI_HALF, y(TRI_BASE))]);
        let label = if p.master_on && !g.pb_on { AMBER } else { WHITE };
        cv.text(label, LABEL, l + GEN_W / 2.0, y(GEN_LABEL_Y), ["GEN A", "GEN B"][i], Just::Center);
        let since = &mut self.apu.overload_since[i];
        if !p.master_on {
            *since = None;
            return;
        }
        let (top, bottom) = (y(GEN_TOP), y(GEN_BOTTOM));
        cv.strip(LINE, 2.0, &[(l + GEN_STUB, top), (l, top), (l, bottom), (r, bottom), (r, top), (r - GEN_STUB, top)]);
        if !g.pb_on {
            *since = None;
            cv.text(WHITE, OFF_SIZE, l + OFF_DX, y(GEN_TOP + OFF_DY), "OFF", Just::Right);
            return;
        }
        *since = if g.load > LOAD_MAX { Some(since.unwrap_or(t)) } else { None };
        let overload = since.is_some_and(|s| t - s > LOAD_S);
        let colours = [!overload, within(g.volts, VOLTS), within(g.hz, HZ)].map(|ok| if ok { GREEN } else { AMBER });
        for ((v, top), c) in [g.load, g.volts, g.hz].into_iter().zip(GEN_VALUE_Y).zip(colours) {
            cv.text(c, GEN_VALUE, l + GEN_VALUE_DX, y(top), &format!("{}", v.round() as i32), Just::Right);
        }
    }

    /// Bleed valve and pressure (p3942-3943).
    fn apu_bleed(&mut self, cv: &mut dyn Canvas, t: f64, p: &ApuPage) {
        let b = &p.bleed;
        let abnormal = p.master_on && ((b.valve_open && !b.pb_on) || (!b.valve_open && b.pb_on && p.avail));
        let since = &mut self.apu.valve_abnormal_since;
        *since = if abnormal { Some(since.unwrap_or(t)) } else { None };
        if p.master_on {
            let c = if since.is_some_and(|s| t - s >= VALVE_ABNORMAL_S) { AMBER } else { GREEN };
            let (vx, vy) = (VALVE.0, y(VALVE.1));
            cv.circle(c, 2.0, (vx, vy), VALVE_R, 48);
            cv.lines(c, 2.0, &[(vx, y(BLEED_BOX.1)), (vx, vy - VALVE_R)]);
            if b.valve_open {
                cv.lines(c, 2.0, &[(vx, vy - VALVE_R), (vx, y(BLEED_TRI_BASE))]);
                cv.outline(c, 2.0, &[(vx, y(BLEED_TRI_APEX)), (vx + BLEED_TRI_HALF, y(BLEED_TRI_BASE)),
                                     (vx - BLEED_TRI_HALF, y(BLEED_TRI_BASE))]);
            } else {
                cv.lines(c, 2.0, &[(vx - VALVE_R, vy), (vx + VALVE_R, vy)]);
            }
        }
        let (x0, top, x1, bottom) = BLEED_BOX;
        cv.outline(LINE, 2.0, &[(x0, y(top)), (x1, y(top)), (x1, y(bottom)), (x0, y(bottom))]);
        cv.text(WHITE, LABEL, BLEED_LABEL.0, y(BLEED_LABEL.1), "BLEED", Just::Center);
        let (vx, vy) = BLEED_VALUE;
        match b.psi {
            Some(psi) => {
                let shown = if b.valve_open { (psi / 2.0).round() * 2.0 } else { 0.0 };
                cv.text(GREEN, GEN_VALUE, vx, y(vy), &format!("{}", shown.max(0.0) as i32), Just::Right);
            }
            None => xx(cv, GEN_VALUE, vx, y(vy), Just::Right),
        }
        cv.text(CYAN, LABEL, BLEED_PSI.0, y(BLEED_PSI.1), "PSI", Just::Left);
    }
}

impl Sd {
    /// APU FU (p3940): the last computed value, struck through while the ECB does not compute it.
    fn apu_fuel_used(&mut self, cv: &mut dyn Canvas, p: &ApuPage) {
        cv.text(WHITE, NAME, FU_LABEL_X, y(FU_Y), "APU FU", Just::Left);
        if let Some(kg) = p.fuel_used {
            self.apu.fuel_used = kg;
        }
        let s = format!("{}", ((self.apu.fuel_used / 10.0).round() * 10.0).max(0.0) as i64);
        cv.text(GREEN, FU_SIZE, FU_VALUE_X, y(FU_Y), &s, Just::Right);
        if p.fuel_used.is_none() {
            // From 6.6 px before the first digit's ink to 4.6 px after the last's (side bearings 1.7 px).
            let x0 = FU_VALUE_X - ADVANCE_EM * FU_SIZE * s.chars().count() as f32 - 4.9;
            for k in STRIKE {
                let top = y(FU_Y - k * CAP_EM * FU_SIZE);
                cv.lines(AMBER, 1.5, &[(x0, top), (FU_VALUE_X + 2.9, top)]);
            }
        }
        cv.text(CYAN, LABEL, FU_KG_X, y(FU_KG_Y), "KG", Just::Left);
    }

    /// FUEL PRESS LO, FLAP MOVING / OPEN, OIL LVL LO (p3942).
    fn apu_memos(&mut self, cv: &mut dyn Canvas, t: f64, p: &ApuPage) {
        if p.fuel_press_lo {
            cv.text(AMBER, MEMO, MEMO_X, y(FUEL_PRESS_Y), "FUEL PRESS LO", Just::Left);
        }
        if p.flap >= FLAP_SHOWN {
            let s = if p.flap > FLAP_OPEN { "FLAP OPEN" } else { "FLAP MOVING" };
            cv.text(GREEN, MEMO, MEMO_X, y(FLAP_Y), s, Just::Left);
        }
        if let Some(level) = self.apu.oil.level(p.oil_low && p.on_ground, t, f64::INFINITY) {
            cv.text(dim(GREEN, level), MEMO, MEMO_X, y(OIL_Y), "OIL LVL LO", Just::Left);
        }
    }
}

/// N dial, N1 and N2 (p3940-3941).
fn apu_n(cv: &mut dyn Canvas, p: &ApuPage) {
    let c = (N_C.0, y(N_C.1));
    cv.arc(WHITE, 2.0, c, N_R, n_angle(N_MAX), n_angle(0.0));
    cv.ring(RED, c, N_RED_R.0, N_RED_R.1, n_angle(N_MAX), n_angle(N1_RED));
    for m in [0.0, 50.0, 100.0] {
        radial(cv, WHITE, 2.0, c, N_R - N_TICK, N_R, n_angle(m));
    }
    // Tens of %: "0" centred, "10" right-aligned [measured].
    cv.text(WHITE, LABEL, 138.7, y(380.5), "0", Just::Center);
    cv.text(WHITE, LABEL, 187.5, y(321.5), "10", Just::Right);
    let colour = |v: f32, red: f32| if v >= red { RED } else { GREEN };
    if let Some(n) = p.n1 {
        radial(cv, colour(n, N1_RED), 4.0, c, 0.0, N_NEEDLE * N_R, n_angle(n));
    }
    for (v, red, top) in [(p.n1, N1_RED, N1_Y), (p.n2, N2_RED, N2_Y)] {
        match v {
            Some(v) => cv.text(colour(v, red), BIG, N_VALUE_X, y(top), &format!("{}", v.round() as i32), Just::Right),
            None => xx(cv, BIG, N_VALUE_X, y(top), Just::Right),
        }
    }
    cv.text(WHITE, LABEL, N_LABEL_X, y(N1_LABEL_Y), "N1", Just::Left);
    cv.text(CYAN, LABEL, N_PERCENT.0, y(N_PERCENT.1), "%", Just::Center);
    cv.text(WHITE, LABEL, N_LABEL_X, y(N2_LABEL_Y), "N2", Just::Left);
}

/// EGT dial and value (p3941).
fn apu_egt(cv: &mut dyn Canvas, p: &ApuPage) {
    let c = (EGT_C.0, y(EGT_C.1));
    cv.arc(WHITE, 2.0, c, EGT_R, egt_angle(EGT_MAX), egt_angle(0.0));
    if let Some(red) = p.egt_red {
        cv.ring(RED, c, EGT_RED_R.0, EGT_RED_R.1, egt_angle(EGT_MAX), egt_angle(red));
    }
    for m in EGT_MARKS {
        radial(cv, WHITE, 2.0, c, EGT_R - EGT_TICK, EGT_R, egt_angle(m));
    }
    for (s, x, top) in EGT_LABELS {
        cv.text(WHITE, LABEL, x, y(top), s, Just::Center);
    }
    cv.text(WHITE, NAME, EGT_LABEL.0, y(EGT_LABEL.1), "EGT", Just::Left);
    let (vx, vy) = EGT_VALUE;
    match p.egt {
        Some(t) => {
            let shown = (t / 5.0).round() * 5.0;
            let colour = if p.egt_red.is_some_and(|r| t >= r) { RED } else { GREEN };
            radial(cv, colour, 4.0, c, 0.0, EGT_NEEDLE * EGT_R, egt_angle(shown));
            cv.text(colour, BIG, vx, y(vy), &format!("{}", shown as i32), Just::Right);
        }
        None => xx(cv, BIG, vx, y(vy), Just::Right),
    }
    cv.text(CYAN, LABEL, EGT_UNIT_X, y(vy), "°C", Just::Left);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::draw::Svg;

    #[test]
    fn n_scale_matches_the_figure() {
        // p3937: marks at 225.3°, 149.1°, 73.5°; the red arc from 66.1° to 44.8° [measured].
        assert_eq!(n_angle(0.0), 225.0);
        assert!((n_angle(50.0) - 149.1).abs() < 1.0 && (n_angle(100.0) - 73.5).abs() < 1.0);
        assert!((n_angle(N1_RED) - 66.1).abs() < 1.0 && (n_angle(N_MAX) - 44.8).abs() < 1.0);
    }

    #[test]
    fn egt_scale_matches_the_figure() {
        // p3937: marks at 229.0°, 141.4°, 77.3°, 45.2°, 13.5°, -17.1°; the needle at 500 °C at 108.4° [measured].
        for (t, deg) in [(0.0, 229.0), (400.0, 141.4), (500.0, 108.4), (600.0, 77.3), (700.0, 45.2), (800.0, 13.5), (900.0, -17.1)] {
            assert!((egt_angle(t) - deg).abs() < 1.6, "{t} °C at {} not {deg}", egt_angle(t));
        }
        assert_eq!(egt_angle(2000.0), -32.0);
    }

    fn render(sd: &mut Sd, time: f64, apu: ApuPage) -> String {
        let mut svg = Svg::new(W, H, "B612 Mono");
        sd.draw(&mut svg, &SdInput { time, page: Some(Page::Apu), apu, ..Default::default() });
        svg.finish()
    }

    /// The page's own XX (values at 35 and 29 px; the permanent data zone has its own).
    fn xx_count(svg: &str) -> usize {
        ["35", "29"].iter().map(|size| svg.matches(&format!("font-size=\"{size}\" fill=\"rgb(229,152,27)\" text-anchor=\"end\">XX</text>")).count()).sum()
    }

    fn has_text(svg: &str, c: Rgba, s: &str) -> bool {
        let fill = format!("fill=\"rgb({},{},{})\"", (c[0] * 255.0).round(), (c[1] * 255.0).round(), (c[2] * 255.0).round());
        svg.split("<text").any(|e| e.contains(&fill) && e.contains(&format!(">{s}</text>")))
    }

    #[test]
    fn generator_overload_turns_amber_after_10_s() {
        let gen = ApuGen { pb_on: true, connected: true, load: 110.0, volts: 115.0, hz: 400.0 };
        let page = ApuPage { master_on: true, gens: [gen; 2], ..Default::default() };
        let mut sd = Sd::default();
        assert!(has_text(&render(&mut sd, 0.0, page.clone()), GREEN, "110"));
        assert!(has_text(&render(&mut sd, 10.0, page.clone()), GREEN, "110"));
        assert!(has_text(&render(&mut sd, 10.5, page.clone()), AMBER, "110"));
        // FBW swaps the voltage and frequency checks; here 125 V is amber and 400 Hz green (p3939).
        let page = ApuPage { gens: [ApuGen { volts: 125.0, load: 50.0, ..gen }; 2], ..page };
        let svg = render(&mut sd, 11.0, page);
        assert!(has_text(&svg, AMBER, "125") && has_text(&svg, GREEN, "400") && has_text(&svg, GREEN, "50"));
    }

    #[test]
    fn standby_off_and_failed_words() {
        let mut sd = Sd::default();
        // MASTER SW OFF: standby generators (no values, no units), no valve; N1, N2, EGT and the bleed pressure
        // XX; APU FU struck.
        let svg = render(&mut sd, 0.0, ApuPage::default());
        assert!(has_text(&svg, WHITE, "GEN A") && !svg.contains(">HZ</text>") && !svg.contains(">OFF</text>"));
        assert_eq!(xx_count(&svg), 4);
        assert_eq!(svg.matches("stroke=\"rgb(229,152,27)\" stroke-width=\"1.5\"").count(), 2);
        // GEN B pb-sw OFF with the APU on: amber label, OFF; the last computed APU FU, not struck.
        let on = ApuGen { pb_on: true, load: 20.0, volts: 115.0, hz: 400.0, ..Default::default() };
        let page = ApuPage { master_on: true, gens: [on, ApuGen { pb_on: false, ..on }], fuel_used: Some(123.0),
                             ..Default::default() };
        let svg = render(&mut sd, 1.0, page.clone());
        assert!(has_text(&svg, AMBER, "GEN B") && has_text(&svg, WHITE, "OFF") && has_text(&svg, WHITE, "GEN A"));
        assert!(has_text(&svg, GREEN, "120") && !svg.contains("stroke-width=\"1.5\""));
        let svg = render(&mut sd, 2.0, ApuPage { fuel_used: None, ..page });
        assert!(has_text(&svg, GREEN, "120") && svg.contains("stroke-width=\"1.5\""));
    }

    #[test]
    fn red_limits_and_memos() {
        let mut sd = Sd::default();
        let page = ApuPage { master_on: true, n1: Some(105.0), n2: Some(101.6), egt: Some(931.0), egt_red: Some(930.0),
                             fuel_press_lo: true, flap: 50.0, oil_low: true, on_ground: false, ..Default::default() };
        let svg = render(&mut sd, 0.0, page.clone());
        assert!(has_text(&svg, RED, "105") && has_text(&svg, GREEN, "102") && has_text(&svg, RED, "930"));
        assert!(has_text(&svg, AMBER, "FUEL PRESS LO") && has_text(&svg, GREEN, "FLAP MOVING"));
        assert!(!svg.contains(">OIL LVL LO</text>"), "inhibited in flight");
        let svg = render(&mut sd, 1.0, ApuPage { flap: 95.0, on_ground: true, ..page });
        assert!(has_text(&svg, GREEN, "FLAP OPEN") && svg.contains(">OIL LVL LO</text>"));
    }

    #[test]
    fn bleed_valve_abnormal_after_10_s_and_pressure_steps() {
        let mut sd = Sd::default();
        let bleed = ApuBleed { valve_open: false, pb_on: true, psi: Some(47.2) };
        let page = ApuPage { master_on: true, avail: true, bleed, ..Default::default() };
        let amber_circle = |svg: &str| svg.contains("stroke=\"rgb(229,152,27)\" stroke-width=\"2\"");
        let svg = render(&mut sd, 0.0, page.clone());
        assert!(!amber_circle(&svg) && has_text(&svg, GREEN, "0"), "closed: 0 PSI");
        assert!(amber_circle(&render(&mut sd, 10.0, page.clone())), "abnormally closed for 10 s");
        let page = ApuPage { bleed: ApuBleed { valve_open: true, ..bleed }, ..page };
        let svg = render(&mut sd, 11.0, page.clone());
        assert!(!amber_circle(&svg) && has_text(&svg, GREEN, "48"), "open: steps of 2 PSI");
        // N1, N2 and EGT are XX here too; the pressure adds a fourth.
        assert_eq!(xx_count(&svg), 3);
        let svg = render(&mut sd, 12.0, ApuPage { bleed: ApuBleed { psi: None, ..page.bleed }, ..page });
        assert_eq!(xx_count(&svg), 4);
    }
}
