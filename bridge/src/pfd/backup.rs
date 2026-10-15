//! Backup scales, FCOM DSC-31-20-20-130 (p2347-2350) and DSC-34-10-30-10 (p3183-3186): "In flight, when
//! all ADRs are off", the backup speed scale (BUSS: angle of attack from the IRs) replaces the speed
//! scale and the GPS altitude replaces the barometric one (altitude.rs); the vertical speed is then not
//! available (vs.rs).
//!
//! Geometry from p2348 at 400 dpi (the whole PFD with both scales; aircraft symbol centre at (986.5, 1575),
//! 0.612 device px per figure px from the wings as p2284) and the BUSS detail on p2349 [measured unless
//! noted]. The FCOM gives the BUSS's bands as speed ranges (VLS to VFE or VMO) but not their angles of
//! attack per configuration: band edges and target come in as AoA degrees (bench inputs until a source
//! exists), and the scale's degrees-to-pixels ratio is [inferred] so that typical bands look like p2348.
use super::*;

/// The bar: x 513-610 figure px, its right edge within 4 px of the speed scale's, so placed there; as
/// tall as the speed scale (y 1246-1903 figure px, 329 above and 328 below the aircraft symbol).
const BAR_X1: f32 = 101.8;
const BAR_X0: f32 = BAR_X1 - 97.0 * 0.612;
const BAR_HALF: f32 = 205.4;
/// AoA scale [inferred]: 30 px per degree puts p2348's green band (27 px above to 37 below the reference)
/// at about 2 degrees.
pub const BUSS_PX_PER_DEG: f32 = 30.0;
/// AoA target: a green outline triangle pointing left, tip at x 600 figure px (inside the bar's edge),
/// base at 659, 55 figure px tall.
const TARGET_TIP_X: f32 = 336.0 + (600.0 - 986.5) * 0.612;
const TARGET_BASE_X: f32 = 336.0 + (659.0 - 986.5) * 0.612;
const TARGET_HALF: f32 = 27.5 * 0.612;
/// Current speed: a yellow line across the bar to x 636 figure px with a small yellow wedge at its end
/// (p2349) [wedge size measured roughly].
const REF_X1: f32 = 336.0 + (636.0 - 986.5) * 0.612;

/// BUSS inputs: AoA (deg; the median of the three, or this side's one of the two left, p3184-3185), the
/// AoA target, and the band edges: green from `green.0` (its fast end, lower AoA) to `green.1`, amber out
/// to `amber.0` and `amber.1`, red beyond.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Buss {
    pub aoa: f32,
    pub target: f32,
    pub green: (f32, f32),
    pub amber: (f32, f32),
}

impl Pfd {
    /// "High speeds ('FAST') toward the top, low speeds ('SLOW') toward the bottom" (p3185): lower AoA is
    /// higher on the bar, the bands moving past the fixed current-speed line.
    pub(super) fn buss(&mut self, cv: &mut dyn Canvas, b: &Buss) {
        let r = REF_Y;
        let (top, bot) = (r + BAR_HALF, r - BAR_HALF);
        let y = |aoa: f32| (r + (b.aoa - aoa) * BUSS_PX_PER_DEG).clamp(bot, top);
        let (x0, x1, xc) = (BAR_X0, BAR_X1, (BAR_X0 + BAR_X1) / 2.0);
        let (g_hi, g_lo, a_hi, a_lo) = (y(b.green.0), y(b.green.1), y(b.amber.0), y(b.amber.1));
        // Red everywhere, then amber and green over it. Amber is two triangles each side of a red V whose
        // point touches the green band ("increasing levels of intensity from amber to red", p3185; the V
        // as on p2348-2349).
        cv.rect(RED, x0, bot, x1, top);
        cv.polygon(AMBER, &[(x0, a_hi), (x0, g_hi), (xc, g_hi)]);
        cv.polygon(AMBER, &[(x1, a_hi), (xc, g_hi), (x1, g_hi)]);
        cv.polygon(AMBER, &[(x0, g_lo), (x0, a_lo), (xc, g_lo)]);
        cv.polygon(AMBER, &[(x1, g_lo), (xc, g_lo), (x1, a_lo)]);
        cv.rect(BUSS_GREEN, x0, g_lo, x1, g_hi);
        // FAST above the upper amber, SLOW below the lower one: 25 figure px clear of it, capitals 29
        // figure px (B612 Mono 22.5) [measured on p2348].
        let gap = 25.0 * 0.612;
        if a_hi + gap + 17.7 < top {
            cv.text(WHITE, 22.5, xc, a_hi + gap, "FAST", Just::Center);
        }
        if a_lo - gap - 17.7 > bot {
            cv.text(WHITE, 22.5, xc, a_lo - gap - 17.1, "SLOW", Just::Center);
        }
        // Current speed and AoA target.
        cv.lines(YELLOW, 3.0, &[(x0, r), (REF_X1, r)]);
        cv.polygon(YELLOW, &[(REF_X1 - 10.0, r), (REF_X1, r + 5.0), (REF_X1, r - 5.0)]);
        let ty = r + (b.aoa - b.target) * BUSS_PX_PER_DEG;
        if (ty - r).abs() <= BAR_HALF {
            cv.outline(GREEN, 3.0, &[(TARGET_TIP_X, ty), (TARGET_BASE_X, ty + TARGET_HALF), (TARGET_BASE_X, ty - TARGET_HALF)]);
        }
    }
}

/// The BUSS's green band: darker than the symbols' green (p2348: about 0/150/0) [measured].
const BUSS_GREEN: Rgba = [0.0, 150.0 / 255.0, 0.0, 1.0];
