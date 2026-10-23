//! The ENG page (QTR DSC-70-90-60, p4127-4134) of FBW's Trent 900 (nacelle-sim, 2026-10-22). The FCOMs
//! describe the GP7200 (N1, N2); BRIEF p294 shows the Trent's page: rows N2 % and N3 %, FF, OIL QT / °C /
//! PSI, VIB N1 / N2 / N3, and NAC °C scaled 0 to 520.
//!
//! Geometry is measured on QTR's page figure (p4128, 400 dpi: the DU image 1 126 px wide at (478, 668),
//! 0.68206 device px per figure px). The Trent's rows are BRIEF p294's, each placed by its offset from the
//! same row on BRIEF's GP7200 page beside it, which matches p4128 within 2.5 px [measured]. FBW's own Trent
//! layout (`SD/Pages/Engine/EngPage.tsx`) agrees within 4 px. The start parameters keep p4128's place: moved
//! down with the Trent's nacelle dials they would cross the zone's lower line [inferred].
//!
//! Engine values are FBW's Trent (review 017a) where the documents give none:
//! - oil quantity scale 0 to 18.3 qt, marks at 3.7 and 9.15 qt (`OilQuantityGauge.tsx:13-17, 51`; the same
//!   dial as p4128's, measured): the advisory limit is "the first white dash" (p4129), so 3.7 qt;
//! - FF rounded up to 10 kg/h (`EngineColumn.tsx:62`); oil temperature amber above 177 °C (`:74`, also the
//!   FCOM's GP7200 value, p4130); starter inlet pressure amber below 15 PSI (`StartValve.tsx:22`, p4134).
//!
//! The FCOM's where FBW has none: the advisory pulses (oil quantity, oil temperature above 163 °C,
//! vibration above 5 units, nacelle temperature above 300 °C), high starter pressure only after 15 s, the
//! A / B / AB igniters, negative oil temperatures, the amber attention getting box, and the oil pressure
//! scale (p4130: 0 to 100 PSI on the first half, 100 to 440 PSI on the second), red at or below 25 PSI.
//! FBW's 500 PSI scale (`OilPressureGauge.tsx:18-21`) does not fit its own needle law, and its Trent oil
//! pressure stays under 100 PSI (`engines::oil`), so the second half's top rarely shows. The amber band
//! from 25 to 39 PSI is drawn as both figures show it (p4128; BRIEF p294); no text names it [measured].
//!
//! Not drawn yet: N2 and N3 red limits and the red cross (the FCOM's 118.7 % is the GP7200's N2; no Trent
//! value found), degraded accuracy (crossed digits), FUEL FILTER CLOGGED and abnormal start valves (FWS
//! stream).
use super::*;
use crate::cds::colour::{dim, CYAN, GREEN, RED};
use crate::cds::Pulse;
use crate::draw::{Pt, Shapes};

/// Engine column centres: the dials' fitted centres on p4128, symmetric about the DU's centre [measured].
const COL_X: [f32; 4] = [70.5, 228.3, 539.7, 697.5];
/// Rows, device px from the top: value baselines, or dial centres (`_C`) [measured: BRIEF p294 Trent rows].
const N2_Y: f32 = 74.1;
const N3_Y: f32 = 113.2;
const FF_Y: f32 = 167.1;
const QTY_C: f32 = 275.7;
const TEMP_Y: f32 = 320.1;
const PRESS_C: f32 = 390.0;
const VIB_Y: [f32; 3] = [456.3, 491.1, 526.0];
const NAC_C: f32 = 608.0;
/// Start parameters (p4128): start valve centre, the valve's radius and stubs, starter pressure baseline,
/// the igniter letter (24 px, centred 18.8 px left of the valve) [measured].
const VALVE_C: f32 = 592.3;
const VALVE_R: f32 = 25.0;
const VALVE_STUB: f32 = 13.3;
const START_PRESS_Y: f32 = 655.5;
const IGN_Y: f32 = 552.5;
const IGN_DX: f32 = -18.8;

const BIG: f32 = 29.0;
const SMALL: f32 = 25.0;
const LABEL: f32 = 24.0;
/// Right edges of the values (text anchors) from the column centre: the figure's digit ink plus B612 Mono's
/// side bearing (0.072 em) [measured: p4128].
const N_DX: f32 = 33.9;
const FF_DX: f32 = 37.9;
const QTY_DX: f32 = 37.6;
const TEMP_DX: f32 = 29.0;
const PRESS_DX: f32 = 30.0;
const VIB_DX: f32 = 28.7;
/// Gray dashes between the columns, 11 px above the row's baseline (p4128: 83 of 255) [measured].
const DASH: Rgba = [83.0 / 255.0, 83.0 / 255.0, 83.0 / 255.0, 1.0];
const DASH_X: [(f32, f32); 4] = [(137.1, 163.7), (295.3, 321.9), (446.1, 472.7), (604.3, 630.9)];
/// The start box behind N3 (p4129: 86.9 x 43.2 px, gray 104 of 255; from the value's right edge + 9.0, the
/// baseline + 11.7, 31.5 px tall above it) [measured].
const START_BOX: Rgba = [104.0 / 255.0, 104.0 / 255.0, 104.0 / 255.0, 1.0];

/// Oil quantity dial (p4128: radius 53.6, 180° to 0°, inward marks 3.6 px long, needle 0.81 R to 1.22 R)
/// [measured]; FBW's Trent scale and marks.
const QTY_R: f32 = 53.6;
const QTY_MAX: f32 = 18.3;
const QTY_MARKS: [f32; 4] = [0.0, 3.7, 9.15, 18.3];
const QTY_ADVISORY: f32 = 3.7;
/// Oil pressure dial (p4128: radius 43.9; red and amber bands 5 px wide just inside the arc, amber to 145°;
/// needle 0.77 R to 1.3 R) [measured].
const PRESS_R: f32 = 43.9;
const PRESS_RED: f32 = 25.0;
const PRESS_AMBER_END: f32 = 145.0;
/// Nacelle temperature dial (p4128: as the oil pressure dial, needle 0.75 R to 1.26 R; BRIEF p294: 0 to 520).
const NAC_R: f32 = 43.9;
const NAC_MAX: f32 = 520.0;
const NAC_ADVISORY: f32 = 300.0;
/// Advisory and amber points (p4130-4131).
const TEMP_ADVISORY: f32 = 163.0;
const TEMP_AMBER: f32 = 177.0;
const VIB_ADVISORY: f32 = 5.0;
/// Starter inlet pressure: amber below 15 PSI, or above 60 PSI for 15 s (p4134).
const START_PRESS_LOW: f32 = 15.0;
const START_PRESS_HIGH: f32 = 60.0;
const START_PRESS_HIGH_S: f64 = 15.0;
/// Attention getting box, two brackets 119.2 px wide (p4132): the upper one from 14 px above the N2 digits to
/// 9.7 px under the FF row, the lower one from 68.6 px above the nacelle dial's centre to 55.1 px below it
/// [measured, offsets to the neighbouring rows: the figure's single column is laid out more tightly].
const BOX_HALF_W: f32 = 59.6;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Ignition {
    #[default]
    Off,
    A,
    B,
    AB,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum StartValve {
    #[default]
    Closed,
    Open,
}

/// One engine. None: not available (amber XX), as while its FADEC is not powered.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EngColumn {
    /// %: intermediate and high-pressure spools.
    pub n2: Option<f32>,
    pub n3: Option<f32>,
    /// kg/h.
    pub ff: Option<f32>,
    /// qt, °C, PSI.
    pub oil_qty: Option<f32>,
    pub oil_temp: Option<f32>,
    pub oil_press: Option<f32>,
    /// N1, N2 and N3 rotor vibrations (units).
    pub vib: [Option<f32>; 3],
    /// °C.
    pub nac_temp: Option<f32>,
    /// Start or crank sequence in progress: N3 on the gray box (p4129), the white attention getting box
    /// until AVAIL (p4131).
    pub starting: bool,
    pub ignition: Ignition,
    pub start_valve: StartValve,
    /// Starter inlet pressure (PSI).
    pub starter_press: Option<f32>,
    /// An amber or red indication for this engine on the EWD or this page: the amber attention getting box
    /// (p4132).
    pub alert: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EngPage {
    pub engines: [EngColumn; 4],
    /// The start parameters replace the nacelle temperatures, on every engine (p4132; the p4128 figure
    /// shows all four while one starts).
    pub start_params: bool,
    /// At takeoff or go-around, with the thrust reversers selected or in alpha floor: no oil quantity
    /// advisory (p4129).
    pub advisory_inhibited: bool,
}

/// Pulsing advisories and the high starter pressure timer, per engine.
#[derive(Default)]
pub(super) struct EngState {
    /// Oil quantity, oil temperature, vibrations N1-N3, nacelle temperature.
    pulses: [[Pulse; 6]; 4],
    high_press_since: [Option<f64>; 4],
}

/// Device y for a measure from the top (the figures are measured top down; the canvas is Y up).
fn y(top: f32) -> f32 {
    H - top
}

fn polar((x, y): Pt, r: f32, deg: f32) -> Pt {
    let a = deg.to_radians();
    (x + r * a.cos(), y + r * a.sin())
}

/// A radial stroke on a dial between two radii.
fn radial(cv: &mut dyn Canvas, c: Rgba, width: f32, centre: Pt, r0: f32, r1: f32, deg: f32) {
    cv.lines(c, width, &[polar(centre, r0, deg), polar(centre, r1, deg)]);
}

/// A value with one decimal, the tenth smaller ("93.8"), right-aligned at `x`; negative values show as 0
/// [inferred: no sign appears on the figures].
fn decimal(cv: &mut dyn Canvas, c: Rgba, x: f32, baseline: f32, v: f32) {
    let s = format!("{:.1}", v.max(0.0));
    let (int, tenth) = s.split_at(s.len() - 2);
    big_small(cv, c, BIG, SMALL / BIG, x, y(baseline), int, tenth);
}

fn advisory(level: Option<f32>) -> Rgba {
    dim(GREEN, level.unwrap_or(1.0))
}

fn qty_angle(q: f32) -> f32 {
    180.0 * (1.0 - (q / QTY_MAX).clamp(0.0, 1.0))
}

/// The oil pressure scale is not linear (p4130): 0 to 100 PSI on the first half, 100 to 440 on the second.
fn press_angle(p: f32) -> f32 {
    let a = if p <= 100.0 { 180.0 - 0.9 * p } else { 90.0 - 90.0 * (p - 100.0) / 340.0 };
    a.clamp(0.0, 180.0)
}

fn nac_angle(t: f32) -> f32 {
    180.0 * (1.0 - (t / NAC_MAX).clamp(0.0, 1.0))
}

impl Sd {
    pub(super) fn eng_page(&mut self, cv: &mut dyn Canvas, inp: &SdInput) {
        title(cv, Page::Eng.title());
        let page = &inp.eng;
        self.eng_labels(cv, page);
        for (i, e) in page.engines.iter().enumerate() {
            self.eng_column(cv, inp.time, page, i, e);
        }
    }

    /// The labels between engines 2 and 3 (p4128; BRIEF p294 for N3 and VIB N3).
    fn eng_labels(&self, cv: &mut dyn Canvas, page: &EngPage) {
        let label = |cv: &mut dyn Canvas, c: Rgba, x: f32, top: f32, s: &str| cv.text(c, LABEL, x, y(top), s, Just::Center);
        for (top, n) in [(N2_Y, "N2"), (N3_Y, "N3")] {
            label(cv, WHITE, 372.8, top, n);
            label(cv, CYAN, 404.8, top, "%");
        }
        label(cv, WHITE, 372.8, FF_Y - 13.0, "FF");
        label(cv, CYAN, 385.4, FF_Y + 23.2, "KG/H");
        label(cv, WHITE, 382.0, QTY_C - 33.3, "OIL");
        label(cv, CYAN, 386.4, QTY_C + 2.9, "QT");
        label(cv, CYAN, 385.7, TEMP_Y, "°C");
        label(cv, CYAN, 381.6, PRESS_C + 0.9, "PSI");
        cv.text(WHITE, LABEL, 376.2, y(VIB_Y[0]), "VIB", Just::Right);
        for (top, n) in VIB_Y.iter().zip(["N1", "N2", "N3"]) {
            cv.text(WHITE, LABEL, 380.9, y(*top), n, Just::Left);
        }
        if page.start_params {
            label(cv, WHITE, 399.6, 557.2, "IGN");
            label(cv, CYAN, 392.5, 652.7, "PSI");
        } else {
            label(cv, WHITE, 384.3, NAC_C - 33.0, "NAC");
            label(cv, CYAN, 385.0, NAC_C + 0.4, "°C");
        }
        for top in [N2_Y, N3_Y, FF_Y].into_iter().chain(VIB_Y) {
            for (x0, x1) in DASH_X {
                cv.lines(DASH, 2.5, &[(x0, y(top - 11.0)), (x1, y(top - 11.0))]);
            }
        }
    }

    fn eng_column(&mut self, cv: &mut dyn Canvas, t: f64, page: &EngPage, i: usize, e: &EngColumn) {
        let x = COL_X[i];
        let st = &mut self.eng;
        let xx = |cv: &mut dyn Canvas, top: f32| super::xx(cv, BIG, x, y(top), Just::Center);
        // N2, N3: N3 on the gray box during a start or crank (p4129; on the Trent's high-pressure spool, as
        // FBW, `EngineColumn.tsx:51`).
        match e.n2 {
            Some(v) => decimal(cv, GREEN, x + N_DX, N2_Y, v),
            None => xx(cv, N2_Y),
        }
        if e.starting {
            let (r, b) = (x + N_DX + 9.0, y(N3_Y + 11.7));
            cv.rect(START_BOX, r - 86.9, b, r, b + 43.2);
        }
        match e.n3 {
            Some(v) => decimal(cv, GREEN, x + N_DX, N3_Y, v),
            None => xx(cv, N3_Y),
        }
        match e.ff {
            Some(v) => cv.text(GREEN, BIG, x + FF_DX, y(FF_Y), &format!("{}", ((v / 10.0).ceil() * 10.0) as i64), Just::Right),
            None => xx(cv, FF_Y),
        }
        // Oil quantity.
        let c = (x, y(QTY_C));
        cv.arc(WHITE, 2.0, c, QTY_R, 0.0, 180.0);
        for m in QTY_MARKS {
            radial(cv, WHITE, 2.0, c, QTY_R - 3.6, QTY_R, qty_angle(m));
        }
        match e.oil_qty {
            Some(q) => {
                let low = q < QTY_ADVISORY && !page.advisory_inhibited;
                let colour = advisory(st.pulses[i][0].level(low, t, f64::INFINITY));
                radial(cv, colour, 4.0, c, 0.81 * QTY_R, 1.22 * QTY_R, qty_angle(q));
                decimal(cv, colour, x + QTY_DX, QTY_C + 1.5, q);
            }
            None => xx(cv, QTY_C + 1.5),
        }
        // Oil temperature: may be negative with the engine stopped (p4130).
        match e.oil_temp {
            Some(v) => {
                let colour = if v > TEMP_AMBER {
                    AMBER
                } else {
                    advisory(st.pulses[i][1].level(v > TEMP_ADVISORY, t, f64::INFINITY))
                };
                cv.text(colour, BIG, x + TEMP_DX, y(TEMP_Y), &format!("{}", v.round() as i32), Just::Right);
            }
            None => xx(cv, TEMP_Y),
        }
        // Oil pressure.
        let c = (x, y(PRESS_C));
        let red = press_angle(PRESS_RED);
        cv.arc(WHITE, 2.0, c, PRESS_R, 0.0, PRESS_AMBER_END);
        cv.arc(AMBER, 5.0, c, PRESS_R - 1.7, PRESS_AMBER_END, red);
        cv.arc(RED, 5.0, c, PRESS_R - 1.7, red, 180.0);
        for deg in [0.0, 90.0] {
            radial(cv, WHITE, 2.0, c, PRESS_R - 3.0, PRESS_R, deg);
        }
        match e.oil_press {
            Some(p) => {
                let colour = if p <= PRESS_RED { RED } else { GREEN };
                radial(cv, colour, 4.0, c, 0.77 * PRESS_R, 1.3 * PRESS_R, press_angle(p));
                cv.text(colour, BIG, x + PRESS_DX, y(PRESS_C + 3.0), &format!("{}", p.max(0.0).round() as i32), Just::Right);
            }
            None => xx(cv, PRESS_C + 3.0),
        }
        // Vibrations.
        for (k, top) in VIB_Y.into_iter().enumerate() {
            match e.vib[k] {
                Some(v) => {
                    let colour = advisory(st.pulses[i][2 + k].level(v > VIB_ADVISORY, t, f64::INFINITY));
                    decimal(cv, colour, x + VIB_DX, top, v);
                }
                None => xx(cv, top),
            }
        }
        if page.start_params {
            self.start_params(cv, t, i, e);
        } else {
            self.nac(cv, t, i, e);
        }
        // Attention getting box: amber on an alert, else white during a start or crank (p4131-4132).
        let colour = if e.alert {
            Some(AMBER)
        } else {
            e.starting.then_some(WHITE)
        };
        if let Some(colour) = colour {
            let (l, r) = (x - BOX_HALF_W, x + BOX_HALF_W);
            let (top, upper_end) = (y(N2_Y - 22.5 - 14.0), y(FF_Y + 9.7));
            cv.lines(colour, 2.0, &[(l, upper_end), (l, top), (l, top), (r, top), (r, top), (r, upper_end)]);
            let (lower_start, bottom) = (y(NAC_C - 68.6), y(NAC_C + 55.1));
            cv.lines(colour, 2.0, &[(l, lower_start), (l, bottom), (l, bottom), (r, bottom), (r, bottom), (r, lower_start)]);
        }
    }

    /// Nacelle temperature dial, with the scale's ends under engines 1 and 4 (p4128; BRIEF p294: 520).
    fn nac(&mut self, cv: &mut dyn Canvas, t: f64, i: usize, e: &EngColumn) {
        let x = COL_X[i];
        let c = (x, y(NAC_C));
        cv.arc(WHITE, 2.0, c, NAC_R, 0.0, 180.0);
        for deg in [0.0, nac_angle(NAC_ADVISORY), 180.0] {
            radial(cv, WHITE, 2.0, c, NAC_R - 3.0, NAC_R, deg);
        }
        match e.nac_temp {
            Some(v) => {
                let colour = advisory(self.eng.pulses[i][5].level(v > NAC_ADVISORY, t, f64::INFINITY));
                radial(cv, colour, 4.0, c, 0.75 * NAC_R, 1.26 * NAC_R, nac_angle(v));
            }
            None => super::xx(cv, BIG, x, y(NAC_C - 4.0), Just::Center),
        }
        if i == 0 {
            cv.text(WHITE, LABEL, x - NAC_R, y(NAC_C + 31.1), "0", Just::Center);
        } else if i == 3 {
            cv.text(WHITE, LABEL, x + 53.1, y(NAC_C + 31.1), "520", Just::Right);
        }
    }

    /// Start valve, igniters and starter inlet pressure (p4133-4134).
    fn start_params(&mut self, cv: &mut dyn Canvas, t: f64, i: usize, e: &EngColumn) {
        let x = COL_X[i];
        let c = (x, y(VALVE_C));
        cv.circle(GREEN, 2.0, c, VALVE_R, 48);
        cv.lines(GREEN, 2.0, &[(x, c.1 - VALVE_R), (x, c.1 - VALVE_R - VALVE_STUB)]);
        match e.start_valve {
            StartValve::Open => cv.lines(GREEN, 2.0, &[(x, c.1 + VALVE_R + VALVE_STUB), (x, c.1 - VALVE_R)]),
            StartValve::Closed => cv.lines(GREEN, 2.0, &[(x - VALVE_R, c.1), (x + VALVE_R, c.1)]),
        }
        let ign = match e.ignition {
            Ignition::Off => None,
            Ignition::A => Some("A"),
            Ignition::B => Some("B"),
            Ignition::AB => Some("AB"),
        };
        if let Some(s) = ign {
            cv.text(GREEN, LABEL, x + IGN_DX, y(IGN_Y), s, Just::Center);
        }
        let high = e.starter_press.is_some_and(|p| p > START_PRESS_HIGH);
        let since = &mut self.eng.high_press_since[i];
        *since = if high { Some(since.unwrap_or(t)) } else { None };
        match e.starter_press {
            Some(p) => {
                let amber = p < START_PRESS_LOW || since.is_some_and(|s| t - s >= START_PRESS_HIGH_S);
                let colour = if amber { AMBER } else { GREEN };
                cv.text(colour, BIG, x, y(START_PRESS_Y), &format!("{}", p.max(0.0).round() as i32), Just::Center);
            }
            None => super::xx(cv, BIG, x, y(START_PRESS_Y), Just::Center),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oil_pressure_scale_halves() {
        assert_eq!(press_angle(0.0), 180.0);
        assert_eq!(press_angle(25.0), 157.5);
        assert_eq!(press_angle(100.0), 90.0);
        assert_eq!(press_angle(440.0), 0.0);
        // p4128: 220 PSI at 58° [measured].
        assert!((press_angle(220.0) - 58.2).abs() < 0.1);
    }

    #[test]
    fn fbw_oil_quantity_marks_fall_on_the_figure_ticks() {
        // p4128's inner ticks: 180°, 143.3°, 90°, 0° [measured].
        let a: Vec<f32> = QTY_MARKS.iter().map(|&m| qty_angle(m)).collect();
        assert!((a[1] - 143.6).abs() < 0.1 && a[2] == 90.0 && a[0] == 180.0 && a[3] == 0.0);
    }
}
