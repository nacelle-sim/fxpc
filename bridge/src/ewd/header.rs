//! Engine display items (FCOM DSC-70-90-40, p4113-4118): attention getting box, A.FLOOR, thrust rating
//! mode and limit, FLEX temperature, bleed supply, IDLE, AVAIL, and the parameter labels.
use super::*;

/// Header line baseline and sizes (p2599: "CLB" cap height 22.6 px, limit digits 19.8, "%" 15.0;
/// B612's cap height is 0.759 em) [measured].
const HEAD_Y: f32 = 987.4;
const MODE_SIZE: f32 = 29.8;
const LIMIT_SIZE: f32 = 26.1;
const PCT_SIZE: f32 = 19.8;
const MODE_X: f32 = 272.8;
/// The limit's tenths' right edge and the "%" left edge (p2599: 423.8, 438.2) [measured].
const LIMIT_X: f32 = 424.0;
const PCT_X: f32 = 438.2;
/// IDLE pulses for 10 s, then remains steady (p4118); the same for AVAIL on a relight [inferred: the
/// FCOM gives the relight pulse but not its length].
const PULSE_S: f64 = 10.0;

impl Ewd {
    /// The labels between engines 2 and 3, and the N1 separators (p2599) [measured]; a separator next to
    /// a degraded engine's N1 gauge is not drawn (FBW: `EWD.tsx:331-371`, review 016a).
    pub(super) fn labels(&mut self, cv: &mut dyn Canvas, inp: &EwdInput) {
        cv.text(WHITE, 25.0, MID_X, 895.0, "THR", Just::Center);
        cv.text(CYAN, 18.0, MID_X, 877.0, "%", Just::Center);
        cv.text(WHITE, 25.0, MID_X, 797.0, "N1", Just::Center);
        cv.text(CYAN, 18.0, MID_X, 776.6, "%", Just::Center);
        cv.text(WHITE, 25.0, MID_X, 703.5, "EGT", Just::Center);
        cv.text(CYAN, 18.0, MID_X, 682.0, "°C", Just::Center);
        let degraded = |i: usize| inp.engines[i].degraded;
        let seps = [((167.5, 193.0), degraded(0) || degraded(1)), ((330.0, 355.5), degraded(1)),
                    ((415.0, 439.5), degraded(2)), ((577.6, 601.6), degraded(2) || degraded(3))];
        for ((x0, x1), hidden) in seps {
            if !hidden {
                cv.lines(BOX, 2.5, &[(x0, 790.0), (x1, 790.0)]);
            }
        }
    }

    pub(super) fn header(&mut self, cv: &mut dyn Canvas, inp: &EwdInput) {
        let t = inp.time;
        if inp.alpha_floor {
            cv.text(AMBER, MODE_SIZE, 18.0, HEAD_Y, "A. FLOOR", Just::Left);
        }
        // With the reversers selected the rating and the bleed supply are not shown (FBW: `EWD.tsx:169-173`;
        // the FCOM lists no reverse rating, p4116-4117).
        let rating = inp.rating.filter(|_| !inp.reversers_selected);
        if let Some((mode, limit)) = rating {
            cv.text(CYAN, MODE_SIZE, MODE_X, HEAD_Y, &mode.label(), Just::Left);
            tenths(cv, GREEN, LIMIT_SIZE, 0.83, LIMIT_X, HEAD_Y, limit);
            cv.text(CYAN, PCT_SIZE, PCT_X, HEAD_Y, "%", Just::Left);
            if let (Rating::Flex, Some(temp)) = (mode, inp.flex_temp) {
                cv.text(CYAN, PCT_SIZE, PCT_X + 22.0, HEAD_Y, &format!("{}°C", temp.round() as i32), Just::Left);
            }
        }
        // Bleed supply, right of the header (p4114) [inferred position].
        let b = inp.bleed;
        let parts: Vec<&str> = [(b.packs, "PACKS"), (b.nai, "NAI"), (b.wai, "WAI")].iter().filter(|p| p.0).map(|p| p.1).collect();
        if !parts.is_empty() && !inp.reversers_selected {
            cv.text(GREEN, PCT_SIZE, 750.0, HEAD_Y, &parts.join("/"), Just::Right);
        }
        // IDLE: "in flight, at least three engines are at idle" (p4118), under the header between
        // engines 2 and 3 (p4114) [inferred position].
        let idle = !inp.on_ground && inp.engines.iter().filter(|e| e.at_idle).count() >= 3;
        if let Some(k) = self.idle.level(idle, t, PULSE_S) {
            cv.text(dim(GREEN, k), MODE_SIZE * 0.8, MID_X, 948.0, "IDLE", Just::Center);
        }
        for i in 0..4 {
            self.avail(cv, inp, i);
            self.attention(cv, inp, i);
        }
    }

    /// AVAIL: after an engine start, "at or above idle"; it pulses after a relight in flight; gone after
    /// 1 min in flight or 10 s on ground, or once the thrust lever is above idle (p4118).
    fn avail(&mut self, cv: &mut dyn Canvas, inp: &EwdInput, i: usize) {
        let e = &inp.engines[i];
        let Some((since, in_flight)) = self.engines[i].avail_since else { return };
        let age = inp.time - since;
        let gone = age > if inp.on_ground { 10.0 } else { 60.0 } || e.lever_above_idle || !e.running;
        if gone {
            self.engines[i].avail_since = None;
            return;
        }
        let c = dim(GREEN, if in_flight { pulse_level(age, PULSE_S) } else { 1.0 });
        // Across the THR gauge, boxed (p4114) [inferred: box from the figure].
        let (x, y) = (THR_X[i] + 2.0, THR_Y + 8.0);
        cv.rect(crate::cds::colour::BLACK, x - 38.0, y - 6.0, x + 38.0, y + 24.0);
        cv.outline(c, 2.0, &[(x - 38.0, y - 6.0), (x - 38.0, y + 24.0), (x + 38.0, y + 24.0), (x + 38.0, y - 6.0)]);
        cv.text(c, 24.0, x, y, "AVAIL", Just::Center);
    }

    /// The attention getting box: white during a start or crank until AVAIL, amber as soon as an amber
    /// or red indication appears for the engine (p4115-4116). Brackets above the THR gauge and under the
    /// EGT gauge (p4115) [measured, approximately].
    fn attention(&mut self, cv: &mut dyn Canvas, inp: &EwdInput, i: usize) {
        let e = &inp.engines[i];
        // In DEGRADED mode THR is unavailable by design: the N1 gauge stands in for it (p4125).
        let amber = (e.thr.is_none() && !e.degraded) || e.n1.is_none() || e.egt.is_none()
            || e.n1.is_some_and(|n| n > thrust::N1_RED)
            || e.egt.is_some_and(|t| self.egt_colour(inp, i, t) != GREEN);
        let white = e.starting;
        let c = if amber { AMBER } else if white { WHITE } else { return };
        let (x0, x1) = (THR_X[i] - 59.0, THR_X[i] + 85.0);
        let (top, bottom) = (970.0, 656.0);
        cv.strip(c, 2.5, &[(x0, top - 36.0), (x0, top), (x1, top), (x1, top - 36.0)]);
        cv.strip(c, 2.5, &[(x0, bottom + 55.0), (x0, bottom), (x1, bottom), (x1, bottom + 55.0)]);
    }
}
