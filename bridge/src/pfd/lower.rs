//! Lower area: slats/flaps display with speedbrakes, landing gear and rudder trim (DSC-31-20-20-140,
//! DSC-27-20-30, DSC-27-10-20, DSC-32-20-150), MEMO (-150), limitations and pitch trim (-160,
//! DSC-27-10-20 pitch trim display). Geometry on p2281 [measured] unless noted; the section figures
//! (p1984, p1985, p1987) are scaled to it by a shared feature.
use super::*;

const GREY: Rgba = [150.0 / 255.0, 150.0 / 255.0, 150.0 / 255.0, 1.0];

/// Separators: a grey line across at y 262.6 (x 10-754.7) and one down at x 323.2 to y 9.
const SEP_Y: f32 = 262.6;
const SEP_X: f32 = 323.2;
/// MEMO (left) and limitations (right): B612 Mono 26 (cap height 20 px), first baseline at y 221.2;
/// the next lines 30 px lower [inferred].
const LINE_Y: f32 = 221.2;
const LINE_DY: f32 = 30.0;

// Slats/flaps display (p2281 at 5x), Y up.
/// Wing profile, white.
const WING: [Pt; 11] = [(71.0, 78.5), (73.5, 93.0), (85.0, 95.5), (100.0, 96.5), (115.0, 96.0), (130.0, 94.5),
                        (145.0, 92.0), (153.0, 90.5), (151.5, 84.0), (155.0, 76.5), (71.0, 78.5)];
/// Upper surface drawn green with the flaps out (from mid-chord to the trailing edge).
const FLAP_SURFACE: [Pt; 4] = [(108.0, 96.5), (130.0, 94.5), (145.0, 92.0), (153.0, 90.5)];
/// Slat line ends by slat FPPU angle (FBW's SFCC: 286.48 deg at CONF 1-2, 327.39 at 2S-FULL), and the
/// index dots above them.
const SLAT_PATH: [(f32, Pt); 3] = [(0.0, (71.0, 78.5)), (286.48, (44.0, 74.0)), (327.39, (19.0, 70.0))];
const SLAT_DOTS: [Pt; 2] = [(44.5, 80.5), (20.0, 78.0)];
/// Flap line ends by flap FPPU angle (1+F, 2, 3, FULL), at the index triangles' top-left corners.
const FLAP_PATH: [(f32, Pt); 5] = [(0.0, (153.0, 90.5)), (215.68, (191.0, 75.5)), (259.28, (227.0, 60.5)),
                                   (297.59, (261.0, 46.5)), (338.99, (299.5, 30.5))];
/// Target angles per FLAPS_CONF_INDEX (0, 1, 1+F, 2, 2S, 3, FULL) [FBW sfcc slats/flaps_channel.rs].
const SLAT_TARGET: [f32; 7] = [0.0, 286.48, 286.48, 286.48, 327.39, 327.39, 327.39];
const FLAP_TARGET: [f32; 7] = [0.0, 0.0, 215.68, 259.28, 259.28, 297.59, 338.99];
/// "Indicates the selected configuration (1, 1+F, 2, 3, or FULL)" (p2040); 2S shows as 2 [inferred].
const CONF_TEXT: [&str; 7] = ["0", "1", "1+F", "2", "2", "3", "FULL"];
/// Speedbrakes (p1984 scaled by the wing chord, 0.323): a green panel hinged on the wing's upper
/// surface at 42 % chord, 22.6 px long; white marks for half and full extension at 27 and 77 deg,
/// 22.6-30.7 px from the hinge; the ground spoilers' cyan triangle 42 px above it.
const SPOILER_HINGE: Pt = (106.3, 96.5);

/// The PRIMs' optimum takeoff pitch trim (deg, nose up +) against the takeoff CG (% MAC): p1988's graph,
/// two straight pieces through (29, 5.8), (34.5, 4.7) and (43, -0.2) [measured roughly].
fn optimum_trim(cg: f32) -> f32 {
    if cg <= 34.5 { 5.8 - (cg - 29.0) * 0.2 } else { 4.7 - (cg - 34.5) * 0.5765 }
}

/// The takeoff CG (% MAC) for which a pitch trim is optimum (the inverse of `optimum_trim`).
fn trim_cg(trim: f32) -> f32 {
    if trim >= 4.7 { 29.0 + (5.8 - trim) / 0.2 } else { 34.5 + (4.7 - trim) / 0.5765 }
}

fn along(path: &[(f32, Pt)], angle: f32) -> Pt {
    let a = angle.max(0.0);
    for w in path.windows(2) {
        let ((a0, p0), (a1, p1)) = (w[0], w[1]);
        if a <= a1 {
            let k = ((a - a0) / (a1 - a0)).clamp(0.0, 1.0);
            return (p0.0 + (p1.0 - p0.0) * k, p0.1 + (p1.1 - p0.1) * k);
        }
    }
    path[path.len() - 1].1
}

fn flap_triangle(cv: &mut dyn Canvas, c: Rgba, (x, y): Pt) {
    cv.polygon(c, &[(x, y - 1.5), (x, y - 12.5), (x + 14.0, y - 12.5)]);
}

fn rgb(r: u8, g: u8, b: u8) -> Rgba {
    [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0]
}

fn mix(a: Rgba, b: Rgba, t: f32) -> Rgba {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t, 1.0]
}

/// A linear gradient as bands (Panel Graphics has flat fills only): `top` to `bottom`, or left to right
/// when `across`.
fn gradient(cv: &mut dyn Canvas, top: Rgba, bottom: Rgba, (x0, y0, x1, y1): (f32, f32, f32, f32), across: bool) {
    const N: usize = 8;
    for i in 0..N {
        let (a, b) = (i as f32 / N as f32, (i + 1) as f32 / N as f32);
        let c = mix(top, bottom, (a + b) / 2.0);
        // each band runs on under the next, so no seam shows between them
        let b = if i + 1 < N { b + 0.5 / (if across { x1 - x0 } else { y1 - y0 }) } else { b };
        if across {
            cv.rect(c, x0 + (x1 - x0) * a, y0, x0 + (x1 - x0) * b, y1);
        } else {
            cv.rect(c, x0, y1 - (y1 - y0) * a, x1, y1 - (y1 - y0) * b);
        }
    }
}

/// The pitch trim's bezel as p1987 draws it: a blue-grey frame, a raised plate inside it with a lit top-left
/// edge and a shadow below and to the right, and the two scales recessed into the plate (the left one dark
/// grey, lit from the left, with a light lip on its right and bottom; the right one black-rimmed). Colours
/// sampled from the figure [measured: p1987 at 400 dpi]; insets scaled from it onto p2281's frame and
/// slots.
fn trim_bezel(cv: &mut dyn Canvas) {
    let (l, r, b, t) = (602.5, 667.6, 4.8, 225.1);
    gradient(cv, rgb(87, 103, 126), rgb(62, 72, 84), (l, b, r, t), false);
    cv.rect(rgb(30, 38, 45), l, b, r, b + 2.0);
    cv.rect(rgb(72, 80, 90), r - 1.5, b, r, t);
    // the plate and its shadow
    let (pl, pr, pb, pt) = (608.0, 664.5, 11.5, 219.0);
    cv.rect(rgb(40, 46, 52), pl + 2.0, pb - 3.0, pr + 2.0, pt - 3.0);
    gradient(cv, rgb(106, 124, 138), rgb(86, 103, 117), (pl, pb, pr, pt), false);
    cv.rect(rgb(118, 136, 150), pl, pt - 1.5, pr, pt);
    cv.rect(rgb(130, 148, 164), pl, pb, pl + 2.0, pt);
    cv.rect(rgb(46, 51, 55), pl, pb, pr, pb + 3.0);
    // left scale: shadowed top and left inside, light lip right and bottom
    let (sl, sr, sb, st) = (618.0, 639.7, 20.3, 209.6);
    gradient(cv, rgb(75, 73, 76), rgb(35, 35, 35), (sl, sb, sr, st), true);
    cv.rect(rgb(22, 22, 22), sl, st - 3.0, sr, st);
    cv.rect(rgb(28, 28, 28), sl, sb, sl + 1.5, st);
    cv.rect(rgb(180, 182, 184), sr - 1.5, sb, sr, st - 3.0);
    cv.rect(rgb(214, 214, 214), sl, sb, sr, sb + 2.0);
    // right scale
    cv.rect(BLACK, 649.0, sb, 661.4, st);
    cv.rect(rgb(74, 74, 74), 650.5, sb + 1.5, 659.9, st - 1.5);
    cv.rect(rgb(150, 150, 150), 649.0, sb, 661.4, sb + 1.5);
}

fn circle(cv: &mut dyn Canvas, c: Rgba, (x, y): Pt, r: f32) {
    let pts: Vec<Pt> = (0..16).map(|i| {
        let a = i as f32 * std::f32::consts::TAU / 16.0;
        (x + r * a.cos(), y + r * a.sin())
    }).collect();
    cv.outline(c, 2.0, &pts);
}

impl Pfd {
    pub(super) fn lower_area(&mut self, cv: &mut dyn Canvas, inp: &PfdInput) {
        let t = inp.time;
        cv.lines(GREY, 2.6, &[(10.0, SEP_Y), (754.7, SEP_Y), (SEP_X, SEP_Y), (SEP_X, 9.0)]);
        // MEMO: "A maximum of three memo lines" (p2353), from the FWS.
        for (i, line) in inp.memo.iter().take(3).enumerate() {
            cv.text(line.colour, 26.0, 22.0, LINE_Y - LINE_DY * i as f32, &line.text, Just::Left);
        }
        self.slats_flaps(cv, inp, t);
        self.rudder_trim(cv, inp, t);
        // Lower right: the pitch trim at takeoff and after landing, the limitations in flight (p2355).
        if self.pitch_trim_shown(inp) {
            self.pitch_trim(cv, inp);
        } else {
            for (i, line) in inp.limitations.iter().take(3).enumerate() {
                cv.text(line.colour, 26.0, 344.6, LINE_Y - LINE_DY * i as f32, &line.text, Just::Left);
            }
        }
    }

    fn slats_flaps(&mut self, cv: &mut dyn Canvas, inp: &PfdInput, t: f64) {
        cv.strip(WHITE, 2.4, &WING);
        // Landing gear: a green triangle when "all five landing gear are downlocked", nothing when uplocked
        // or failed (DSC-32-20-150); in transit nothing [inferred].
        if inp.gear_downlocked {
            cv.outline(GREEN, 2.5, &[(84.0, 37.0), (138.0, 37.0), (111.0, 9.0)]);
            cv.lines(GREEN, 2.5, &[(94.6, 37.0), (94.6, 26.0), (111.0, 37.0), (111.0, 9.0), (125.4, 37.0), (125.4, 23.9)]);
        }
        let Some(sf) = inp.slats_flaps else {
            // "The position of the slats/flaps is not valid": amber XX (p2039-2040) [place inferred].
            cv.text(AMBER, 22.5, 40.0, 70.0, "XX", Just::Center);
            cv.text(AMBER, 22.5, 175.0, 70.0, "XX", Just::Center);
            self.speedbrakes(cv, inp);
            return;
        };
        let conf = (sf.conf as usize).min(6);
        let (st, ft) = (SLAT_TARGET[conf], FLAP_TARGET[conf]);
        let moving = (sf.slat_deg - st).abs() > 0.5 || (sf.flap_deg - ft).abs() > 0.5;
        let clean = conf == 0 && !moving && sf.slat_deg < 0.5 && sf.flap_deg < 0.5;
        self.speedbrakes(cv, inp);
        if clean {
            return; // "The slats and flaps are fully retracted": the wing only (p2038)
        }
        // Index marks: white; the one the surface sits at green; the selected one cyan while moving.
        let at = |a: f32, b: f32| (a - b).abs() <= 0.5;
        for (i, &d) in SLAT_DOTS.iter().enumerate() {
            let a = SLAT_PATH[i + 1].0;
            let c = if moving && at(st, a) { CYAN } else if at(sf.slat_deg, a) { GREEN } else { WHITE };
            circle(cv, c, d, 3.5);
        }
        for &(a, p) in FLAP_PATH.iter().skip(1) {
            let c = if moving && at(ft, a) { CYAN } else if at(sf.flap_deg, a) { GREEN } else { WHITE };
            flap_triangle(cv, c, p);
        }
        // Slats and flaps: green lines from the leading and trailing edges to the current positions.
        cv.lines(GREEN, 2.6, &[SLAT_PATH[0].1, along(&SLAT_PATH, sf.slat_deg)]);
        if sf.flap_deg > 0.5 {
            let mut pts = FLAP_SURFACE.to_vec();
            pts.push(along(&FLAP_PATH, sf.flap_deg));
            cv.strip(GREEN, 2.6, &pts);
        }
        // "S"/"F" (white, B612 Mono 22.5); A LOCK in green, pulsing, where the S is (p2038) [pulse 1 Hz
        // between 40 and 100 % inferred].
        if sf.alpha_lock {
            let a = 0.7 + 0.3 * ((t * std::f64::consts::TAU).cos() as f32);
            cv.text([GREEN[0], GREEN[1], GREEN[2], a], 22.5, 15.0, 100.3, "A LOCK", Just::Left);
        } else {
            cv.text(WHITE, 22.5, 25.0, 100.3, "S", Just::Center);
        }
        cv.text(WHITE, 22.5, 219.0, 100.3, "F", Just::Center);
        // Configuration: green once reached; cyan in a cyan box while the surfaces move (p2040-2041).
        let text = CONF_TEXT[conf];
        if moving {
            let w = 0.65 * 29.5 * text.len() as f32 / 2.0 + 4.0;
            cv.outline(CYAN, 2.0, &[(111.2 - w, 41.0), (111.2 - w, 72.0), (111.2 + w, 72.0), (111.2 + w, 41.0)]);
        }
        cv.text(if moving { CYAN } else { GREEN }, 29.5, 111.2, 46.2, text, Just::Center);
    }

    fn speedbrakes(&mut self, cv: &mut dyn Canvas, inp: &PfdInput) {
        let Some(sb) = inp.speedbrake else { return };
        if sb.commanded <= 0.02 && !sb.armed {
            return; // "The speed brakes are retracted": nothing (p1983)
        }
        let (hx, hy) = SPOILER_HINGE;
        let ray = |deg: f32, r: f32| (hx + r * deg.to_radians().cos(), hy + r * deg.to_radians().sin());
        // "The first line of the scale corresponds to the half extended position; the second line ... the
        // fully extended position in flight" (p1984).
        cv.lines(WHITE, 2.5, &[ray(27.0, 22.6), ray(27.0, 30.7), ray(77.0, 22.6), ray(77.0, 30.7)]);
        if sb.armed {
            // "Ground spoilers are armed. The blue triangle represents the fully extended position."
            let (x, y) = (hx, hy + 42.0);
            cv.polygon(CYAN, &[(x - 5.5, y + 6.5), (x + 5.5, y + 6.5), (x, y - 6.5)]);
        }
        if sb.commanded > 0.02 {
            // The commanded position; half extension at the first mark [scale between marks inferred].
            let c = sb.commanded.min(1.0);
            let deg = if c <= 0.5 { c / 0.5 * 27.0 } else { 27.0 + (c - 0.5) / 0.5 * 50.0 };
            cv.lines(GREEN, 2.6, &[(hx, hy), ray(deg, 22.6)]);
        }
    }

    /// DSC-27-10-20 "Rudder trim indication on the slats/flaps display" (p1985): shown while it is
    /// trimmed beyond L/R 1 deg (0.3 deg on ground under 60 kt) and 7 s after; also 7 s after any change.
    /// Place on the PFD and scale (full box = the aircraft's maximum rudder trim) [inferred].
    fn rudder_trim(&mut self, cv: &mut dyn Canvas, inp: &PfdInput, t: f64) {
        let Some((deg, max)) = inp.rudder_trim_deg.zip(inp.rudder_trim_max_deg) else { return };
        let slow_ground = inp.on_ground && inp.ground_speed_kt.is_none_or(|g| g < 60.0);
        let beyond = deg.abs() > if slow_ground { 0.3 } else { 1.0 };
        if self.rud_last.is_none_or(|l| (l - deg).abs() > 0.05) || beyond {
            self.rud_until = t + 7.0;
        }
        self.rud_last = Some(deg);
        if t > self.rud_until {
            return;
        }
        let (x0, x1, y0, y1) = (200.0, 315.0, 150.0, 169.0);
        let xc = (x0 + x1) / 2.0;
        cv.text(WHITE, 22.5, x0, y1 + 8.0, "RUD TRIM", Just::Left);
        cv.outline(GREY, 2.0, &[(x0, y0), (x0, y1), (x1, y1), (x1, y0)]);
        cv.lines(if deg.abs() > 0.05 { WHITE } else { GREY }, 2.0, &[(xc, y0), (xc, y1)]);
        let x = xc + (deg / max.max(1.0)).clamp(-1.0, 1.0) * (x1 - x0) / 2.0;
        let ym = (y0 + y1) / 2.0;
        cv.polygon(CYAN, &[(x, ym + 9.5), (x + 8.0, ym), (x, ym - 9.5), (x - 8.0, ym)]);
        // "On ground, the digital rudder trim indication is amber to indicate that the rudder trim is not
        // in the neutral range" (digits on ground only [inferred from the two figures]).
        if inp.on_ground {
            let side = if deg < 0.0 { "L" } else { "R" };
            let c = if deg.abs() > 0.3 { AMBER } else { WHITE };
            let s = format!("{side} {:.1}", deg.abs());
            cv.text(c, 24.5, x0, y0 - 25.0, &s, Just::Left);
            // The degree sign is drawn: X-Plane's font is ASCII only.
            circle(cv, c, (x0 + 0.65 * 24.5 * s.len() as f32 + 4.0, y0 - 9.0), 2.5);
        }
    }

    /// "The pitch trim position is displayed on ground, before takeoff and after landing. After takeoff,
    /// it disappears when the aircraft is 50 ft above the runway; after landing, it is displayed when the
    /// ground speed is below 30 kt" (p1986).
    fn pitch_trim_shown(&mut self, inp: &PfdInput) -> bool {
        if !inp.on_ground && inp.radio_alt_ft.is_none_or(|h| h > 50.0) {
            self.flown = true;
        }
        inp.pitch_trim_deg.is_some()
            && (inp.on_ground || inp.radio_alt_ft.is_some_and(|h| h <= 50.0) && !self.flown)
            && (!self.flown || inp.ground_speed_kt.is_some_and(|g| g < 30.0))
    }

    /// Pitch trim display (p1987-1989; p1987 scaled to p2281 by the lower area's separators, 0.6206).
    fn pitch_trim(&mut self, cv: &mut dyn Canvas, inp: &PfdInput) {
        let Some(trim) = inp.pitch_trim_deg else { return };
        // The scale is linear in takeoff CG: the green band 29-43 % (5.8 deg nose up to 0.2 nose down)
        // between y 63.1 and 177.8.
        let y_of = |cg: f32| (63.1 + (cg - 29.0) * 8.19).clamp(20.3, 209.6);
        trim_bezel(cv);
        for i in 0..7 {
            let y = 20.3 + 189.3 * (i as f32 + 0.2) / 7.0;
            cv.rect(rgb(233, 233, 233), 650.5, y, 659.9, y + 16.0);
        }
        cv.outline(GREEN, 2.5, &[(618.0, 63.1), (618.0, 177.8), (639.7, 177.8), (639.7, 63.1)]);
        // GWCG (FQMS): a magenta box with its value, and the +-1.5 deg band around its optimum trim on the
        // scale (p1987: 43 px tall at 36.5 %).
        if let Some(cg) = inp.gw_cg {
            let (lo, hi) = (trim_cg(optimum_trim(cg) + 1.5), trim_cg(optimum_trim(cg) - 1.5));
            cv.outline(MAGENTA, 2.0, &[(625.5, y_of(lo)), (625.5, y_of(hi)), (633.6, y_of(hi)), (633.6, y_of(lo))]);
            // the box widened to B612 Mono's width (p1987: 46.6 x 20.5 px for "36.5 %")
            cv.outline(MAGENTA, 2.0, &[(674.0, 131.0), (674.0, 154.0), (738.0, 154.0), (738.0, 131.0)]);
            cv.text(MAGENTA, 18.0, 677.0, 136.0, &format!("{cg:.1}"), Just::Left);
            cv.text(CYAN, 18.0, 736.0, 136.0, "%", Just::Right);
        }
        // The trim: "T.O THS FOR" the takeoff CG it suits, green within 1.5 deg of the optimum for the
        // GWCG, amber beyond, red OUT OF RANGE outside the green band (p1988-1989).
        let in_band = (-0.2..=5.8).contains(&trim);
        let on_target = inp.gw_cg.is_some_and(|cg| (trim - optimum_trim(cg)).abs() <= 1.5);
        let col = if !in_band { RED } else if on_target { GREEN } else { AMBER };
        let y = y_of(trim_cg(trim));
        cv.lines([200.0 / 255.0, 200.0 / 255.0, 200.0 / 255.0, 1.0], 2.0, &[(618.0, y + 4.0), (639.7, y + 4.0), (618.0, y - 4.0), (639.7, y - 4.0)]);
        cv.polygon(col, &[(605.6, y + 6.0), (605.6, y - 6.0), (618.0, y)]);
        // B612 Mono 18 from x 405 (the figure's narrower font: 20 px from x 450) so the text ends before
        // the scale.
        if in_band {
            cv.text(WHITE, 18.0, 405.0, 136.0, "T.O THS FOR", Just::Left);
            cv.text(col, 18.0, 539.0, 136.0, &format!("{:.1}", trim_cg(trim)), Just::Left);
            cv.text(CYAN, 18.0, 587.0, 136.0, "%", Just::Left);
        } else {
            cv.text(WHITE, 18.0, 405.0, 136.0, "T.O THS", Just::Left);
            cv.text(RED, 18.0, 497.0, 146.0, "OUT OF", Just::Left); // two lines beside the scale (p1988)
            cv.text(RED, 18.0, 497.0, 124.0, "RANGE", Just::Left);
        }
    }
}
