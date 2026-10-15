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
        // The backup speed scale instead, in flight with all ADRs off (backup.rs).
        if inp.backup() {
            self.spd_flag.visible(false, t);
            self.mach_flag.flashes(false, t);
            self.mach_on = false;
            if let Some(b) = &inp.buss {
                self.buss(cv, b);
            }
            return;
        }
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

        self.speed_bugs(cv, inp, v, top, bot);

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

impl Pfd {
    /// Takeoff, characteristic and protection speeds on the airspeed scale (p2294-2303), clipped to the
    /// scale's height. Places on p2281 [measured]: VMAX red/black blocks 14 x 12.6 px at x 103.6-117.6;
    /// VFE next an amber "=" over the marks (x 87.5-101, 4.5 px apart); F/S a green dash x 101.5-117.6 and
    /// the letter (27 px tall) at x 129.6; VLS an amber line at x 111.5 with a top tick from x 103.5.
    /// Shapes from p2295-2302 and places for the others scaled from them [measured roughly].
    fn speed_bugs(&mut self, cv: &mut dyn Canvas, inp: &PfdInput, v: f32, top: f32, bot: f32) {
        let b = inp.speeds;
        let y = |kt: f32| SPD_REF_Y + (kt - v) * SPD_PX_PER_KT;
        cv.mask_begin();
        cv.rect(WHITE, 0.0, bot, 160.0, top);
        cv.mask_end();
        cv.mask_use(true);
        // VMAX: red and black blocks from VMAX up; the high speed protection: green "=", or an amber X when
        // it is lost (alternate or direct law).
        if let Some(vmax) = b.vmax {
            let mut yy = y(vmax);
            while yy < top {
                cv.rect(RED, 103.6, yy, 117.6, yy + 12.6);
                yy += 25.2;
            }
        }
        if let Some((kt, ok)) = b.high_prot {
            let yy = y(kt);
            if ok {
                cv.lines(GREEN, 2.5, &[(103.5, yy + 2.5), (117.5, yy + 2.5), (103.5, yy - 2.5), (117.5, yy - 2.5)]);
            } else {
                cv.lines(AMBER, 2.5, &[(103.5, yy + 6.0), (115.5, yy - 6.0), (103.5, yy - 6.0), (115.5, yy + 6.0)]);
            }
        }
        // Low speeds: VLS amber line, Vαprot amber/black blocks, Vαmax red, downwards (p2302).
        if let Some(vls) = b.vls {
            let yy = y(vls);
            let end = b.v_alpha_prot.map_or(bot, y);
            cv.lines(AMBER, 2.7, &[(103.5, yy), (112.9, yy), (111.5, yy), (111.5, end)]);
        }
        if let Some(vap) = b.v_alpha_prot {
            let end = b.v_alpha_max.map_or(bot, y);
            let mut yy = y(vap);
            while yy > end {
                cv.rect(AMBER, 108.5, (yy - 8.0).max(end), 114.5, yy);
                yy -= 16.0;
            }
        }
        if let Some(vam) = b.v_alpha_max {
            cv.rect(RED, 108.5, bot, 114.5, y(vam));
        }
        // VFE next (below 20 000 ft): amber "=" over the marks.
        if let Some(vfe) = b.vfe_next {
            let yy = y(vfe);
            cv.lines(AMBER, 2.5, &[(87.5, yy + 2.25), (101.0, yy + 2.25), (87.5, yy - 2.25), (101.0, yy - 2.25)]);
        }
        // Descent speed range: magenta "=" at both limits.
        if let Some((lo, hi)) = b.margins {
            for kt in [lo, hi] {
                let yy = y(kt);
                cv.lines(MAGENTA, 2.5, &[(103.5, yy + 2.25), (115.0, yy + 2.25), (103.5, yy - 2.25), (115.0, yy - 2.25)]);
            }
        }
        // F and S: green dash and letter; green dot: a green circle; the short-term managed speed: a
        // magenta dot (p2297-2298).
        for (kt, letter) in [(b.f, "F"), (b.s, "S")] {
            if let Some(kt) = kt {
                let yy = y(kt);
                cv.lines(GREEN, 2.5, &[(101.5, yy), (117.6, yy)]);
                cv.text(GREEN, 34.0, 129.6, yy - 13.5, letter, Just::Left);
            }
        }
        if let Some(gd) = b.green_dot {
            ring(cv, GREEN, (110.0, y(gd)), 5.5);
        }
        if let Some(st) = b.short_term {
            let yy = y(st);
            cv.polygon(MAGENTA, &[(107.0, yy), (110.0, yy + 3.0), (113.0, yy), (110.0, yy - 3.0)]);
        }
        // Takeoff: V1 a cyan "1", VR a cyan circle; V2 is the speed target (magenta); off the scale, V1 and
        // V2 as numbers at its top (p2295-2296).
        if let Some(v1) = b.v1 {
            if y(v1) <= top {
                cv.text(CYAN, 24.5, 106.0, y(v1) - 9.4, "1", Just::Left);
            }
        }
        if let Some(vr) = b.vr {
            ring(cv, CYAN, (110.0, y(vr)), 4.0);
        }
        cv.mask_use(false);
        let mut over = top + 5.0;
        for (kt, c) in [(b.v2, MAGENTA), (b.v1, CYAN)] {
            if let Some(kt) = kt.filter(|&k| y(k) > top) {
                cv.text(c, 24.5, 128.0, over, &format!("{}", kt.round() as i32), Just::Right);
                over += 26.0;
            }
        }
        // DECEL: green, where the Mach number is (p2300); SPD LIM: red, boxed (p2293) [places inferred].
        if b.decel {
            cv.text(GREEN, 30.5, MACH_X, MACH_Y - 34.0, "DECEL", Just::Center);
        }
        if b.spd_lim {
            cv.text(RED, 24.5, 118.0, top - 40.0, "SPD", Just::Left);
            cv.text(RED, 24.5, 118.0, top - 66.0, "LIM", Just::Left);
        }
    }
}

fn ring(cv: &mut dyn Canvas, c: Rgba, (x, y): Pt, r: f32) {
    let pts: Vec<Pt> = (0..14).map(|i| {
        let a = i as f32 * std::f32::consts::TAU / 14.0;
        (x + r * a.cos(), y + r * a.sin())
    }).collect();
    cv.outline(c, 2.2, &pts);
}

