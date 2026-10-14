//! Airspeed, FCOM DSC-31-20-20-40.
use super::*;

// Airspeed scale on the 768 x 1024 device, Y up [measured on p2281 at 400 dpi unless noted].
/// Speed reference line (yellow); 1.5 px above the aircraft symbol centre on the figure.
const SPD_REF_Y: f32 = REF_Y;
/// Grey scale between x 18 and 101.8, 205.4 px above and below the reference line (white lines close it).
const SPD_X0: f32 = 18.0;
const SPD_X1: f32 = 101.8;
const SPD_HALF: f32 = 205.4;
/// 10 kt marks 48.45 px apart (mean of 7 intervals between 200 and 120 kt).
pub const SPD_PX_PER_KT: f32 = 4.845;
/// Marks from x 87.1 to the scale's right edge (102.9); the closing lines reach x 128.
const SPD_TICK_X0: f32 = 87.1;
const SPD_TICK_X1: f32 = 102.9;
const SPD_LINE_X1: f32 = 128.0;
/// Labels every 20 kt, right edge at x 72.5, digits 20 px tall: B612 Mono 24.5 (digit height 0.77 em).
const SPD_LABEL_X: f32 = 72.5;
const SPD_LABEL_SIZE: f32 = 24.5;
/// "The airspeed scale ... starts at 30 kt" (FCOM p2292); FBW's ADR sends no computed data below
/// 30 kt (adirs.rs MINIMUM_CAS), so the scale then holds at 30 kt [inferred].
const SPD_MIN: f32 = 30.0;
/// Mach: B612 Mono 30.5, centred under the scale, baseline 69.5 px below its bottom line [measured
/// roughly: p2292's figure scaled to p2281 by its 10 kt spacing].
const MACH_X: f32 = 64.1;
const MACH_Y: f32 = SPD_REF_Y - SPD_HALF - 69.5;

impl Pfd {
    /// FCOM DSC-31-20-20-40, general airspeed indications (p2291-2294).
    pub(super) fn airspeed(&mut self, cv: &mut dyn Canvas, inp: &PfdInput) {
        let t = inp.time;
        let xc = (SPD_X0 + SPD_X1) / 2.0;
        // SPD "appears, instead of the airspeed scale, when no speed information is available".
        let speed = match inp.cas {
            Adr::Normal(v) => Some(v.max(SPD_MIN)),
            Adr::NoData => Some(SPD_MIN),
            Adr::Fail => None,
        };
        if self.spd_flag.visible(speed.is_none(), t) {
            cv.text(RED, 30.5, xc, SPD_REF_Y - 11.7, "SPD", Just::Center); // red as on p2292; size [inferred]
        }
        // Mach "appears ... if the aircraft speed is more than M 0.5. No longer appears, if the aircraft
        // speed is less than M 0.45"; the MACH flag "flashes for 9 s, then no longer appears".
        self.mach_on = match inp.mach.normal() {
            Some(m) => if self.mach_on { m >= 0.45 } else { m > 0.5 },
            None => false,
        };
        if self.mach_flag.flashes(inp.mach == Adr::Fail, t) {
            cv.text(RED, 30.5, MACH_X, MACH_Y, "MACH", Just::Center); // red as on p2294; place [inferred]
        }
        if let (true, Some(m)) = (self.mach_on, inp.mach.normal()) {
            let thousandths = (m * 1000.0).round().clamp(0.0, 999.0) as i32;
            cv.text(GREEN, 30.5, MACH_X, MACH_Y, &format!(".{thousandths:03}"), Just::Center); // ".626" (p2292)
        }
        let Some(v) = speed else {
            self.trend_on = false;
            return;
        };

        let (top, bot) = (SPD_REF_Y + SPD_HALF, SPD_REF_Y - SPD_HALF);
        cv.rect(TAPE, SPD_X0, bot, SPD_X1, top);
        // Marks and labels scroll under the scale's ends: clip them to it.
        cv.mask_begin();
        cv.rect(WHITE, SPD_X0, bot, SPD_X1 + 1.0, top);
        cv.mask_end();
        cv.mask_use(true);
        let span = SPD_HALF / SPD_PX_PER_KT + 5.0;
        let first = (((v - span).max(SPD_MIN) / 10.0).ceil() * 10.0) as i32;
        let mut marks = vec![];
        let mut kt = first;
        while (kt as f32) <= v + span {
            let y = SPD_REF_Y + (kt as f32 - v) * SPD_PX_PER_KT;
            marks.extend([(SPD_TICK_X0, y), (SPD_TICK_X1, y)]);
            if kt % 20 == 0 {
                cv.text(WHITE, SPD_LABEL_SIZE, SPD_LABEL_X, y - SPD_LABEL_SIZE * 0.385, &kt.to_string(), Just::Right);
            }
            kt += 10;
        }
        cv.lines(WHITE, 2.5, &marks);
        cv.mask_use(false);
        cv.lines(WHITE, 2.5, &[(SPD_X0, top), (SPD_LINE_X1, top), (SPD_X0, bot), (SPD_LINE_X1, bot)]);

        // Speed trend: "the airspeed that the aircraft will reach in 10 s ... Appears, when the speed trend
        // is more than 2 kt. No longer appears, when the speed trend is less than 1 kt." A yellow line from
        // the reference line with an open arrowhead (p2281, p2292) [measured: x 86.6, head 13.3 x 13.6 px].
        let trend = if matches!(inp.cas, Adr::Normal(_)) { inp.speed_trend_kt } else { None };
        self.trend_on = match trend {
            Some(d) => if self.trend_on { d.abs() >= 1.0 } else { d.abs() > 2.0 },
            None => false,
        };
        if let (true, Some(d)) = (self.trend_on, trend) {
            let x = 86.6;
            let tip = SPD_REF_Y + (d * SPD_PX_PER_KT).clamp(-SPD_HALF, SPD_HALF);
            let back = -13.3 * d.signum();
            cv.lines(YELLOW, 2.5, &[(x, SPD_REF_Y), (x, tip)]);
            cv.strip(YELLOW, 2.5, &[(x - 6.8, tip + back), (x, tip), (x + 6.8, tip + back)]);
        }

        // Speed target (p2293-2294): an open triangle beside the scale, cyan when selected, magenta when
        // managed (p2281: 30 px from the scale's edge to 30.6 px tall, its narrow side 6 px); off the scale,
        // its value at that end [place inferred].
        if let Some((target, kind)) = inp.speed_target {
            let y = SPD_REF_Y + (target - v) * SPD_PX_PER_KT;
            let c = kind.colour();
            if (y - SPD_REF_Y).abs() <= SPD_HALF {
                cv.outline(c, 2.5, &[(103.5, y + 3.0), (133.6, y + 15.3), (133.6, y - 15.3), (103.5, y - 3.0)]);
            } else {
                let yy = if y > SPD_REF_Y { top + 5.0 } else { bot - 25.0 };
                cv.text(c, 24.5, xc, yy, &format!("{}", target.round() as i32), Just::Center);
            }
        }

        // Speed reference line (p2293): a yellow line across the marks ending in a triangle pointing at
        // the scale, and a yellow dash at the scale's left edge [measured: line x 85-117.5, triangle to x
        // 127.5, 11.8 px high; dash x 11.4-25.4].
        cv.lines(YELLOW, 2.6, &[(85.1, SPD_REF_Y), (117.5, SPD_REF_Y), (11.4, SPD_REF_Y), (25.4, SPD_REF_Y)]);
        cv.polygon(YELLOW, &[(117.0, SPD_REF_Y), (127.5, SPD_REF_Y + 5.9), (127.5, SPD_REF_Y - 5.9)]);
    }
}
