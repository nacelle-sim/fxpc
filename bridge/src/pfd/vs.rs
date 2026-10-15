//! Vertical speed, FCOM DSC-31-20-20-80.
use super::*;

// Vertical speed scale, Y up [measured on p2281 at 400 dpi; zero mark on p2320].
/// Zero level (y 655.7 on the figure, level with the speed reference line).
const VS_ZERO_Y: f32 = REF_Y;
/// Grey background: left edge x 706; right edge x 753.6 within 174.2 px of zero, slanting in to x 732.7
/// at the ends, 249 px from zero.
const VS_X0: f32 = 706.0;
const VS_X1: f32 = 753.6;
const VS_X1_END: f32 = 732.7;
const VS_HALF: f32 = 249.0;
const VS_SLANT: f32 = 174.2;
/// Marks: 9.4 x 6.1 px boxes at 1000, 2000, 6000 ft/min (labels "1", "2", "6" right-aligned at x 719.1,
/// B612 Mono 22.5), 1.5 px dashes at 500, 1500, 4000, from x 724.3 to the boxes' right edge (732.2).
const VS_MARK_X0: f32 = 722.7;
const VS_MARK_X1: f32 = 732.2;
/// The pointer lies on the line from a pivot at (796.9, zero), just off the screen, through the value on
/// the scale, drawn between x 732.7 and 764.1 (p2281: needle at -900 ft/min from (732.7, -112) to
/// (764.1, -59) about zero).
const VS_PIVOT_X: f32 = 796.9;
const VS_PTR_X0: f32 = 732.7;
const VS_PTR_X1: f32 = 764.1;

/// Pixels from zero for a vertical speed: linear to 1000 ft/min (129.7 px), then 50.8 px per 1000 to
/// 2000, then 13 px per 1000 to 6000 [measured: marks at 500, 1500 and 4000 fall on this].
pub fn vs_px(fpm: f32) -> f32 {
    let a = fpm.abs().min(6000.0);
    let px = if a <= 1000.0 {
        a * 0.1297
    } else if a <= 2000.0 {
        129.7 + (a - 1000.0) * 0.0508
    } else {
        180.5 + (a - 2000.0) * 0.013006
    };
    px.copysign(fpm)
}

impl Pfd {
    /// FCOM DSC-31-20-20-80 (p2319-2322).
    pub(super) fn vertical_speed(&mut self, cv: &mut dyn Canvas, inp: &PfdInput) {
        // "When the backup altitude scale is displayed, the vertical speed indication is not available"
        // (p3186): nothing drawn, as on p2348.
        if inp.backup() {
            self.vs_flag.visible(false, inp.time);
            return;
        }
        let z = VS_ZERO_Y;
        let (top, bot) = (z + VS_HALF, z - VS_HALF);
        cv.polygon(TAPE, &[(VS_X0, top), (VS_X1_END, top), (VS_X1, z + VS_SLANT), (VS_X1, z - VS_SLANT),
                           (VS_X1_END, bot), (VS_X0, bot)]);
        let mut dashes = vec![];
        for (fpm, label) in [(500.0, ""), (1000.0, "1"), (1500.0, ""), (2000.0, "2"), (4000.0, ""), (6000.0, "6")] {
            for sign in [1.0f32, -1.0] {
                let y = z + vs_px(sign * fpm);
                if label.is_empty() {
                    dashes.extend([(724.3, y), (VS_MARK_X1, y)]);
                } else {
                    cv.rect(WHITE, VS_MARK_X0, y - 3.05, VS_MARK_X1, y + 3.05);
                    cv.text(WHITE, 22.5, 719.1, y - 22.5 * 0.385, label, Just::Right);
                }
            }
        }
        cv.lines(WHITE, 1.5, &dashes);
        // Zero: a yellow bar from the scale's left edge to the marks (p2320: 26.7 x 6.6 px).
        cv.rect(YELLOW, VS_X0, z - 3.3, VS_MARK_X1 + 0.5, z + 3.3);

        // V/S: "The vertical speed information is not available, neither from the IRs, nor from the ADRs."
        // Red (p2322); place and size [inferred]; the scale stays [inferred: the FCOM does not say
        // "instead of the scale" here, as it does for SPD, ALT and HDG].
        let Some((fpm, source)) = inp.vs else {
            if self.vs_flag.visible(true, inp.time) {
                cv.text(RED, 26.5, (VS_X0 + VS_X1) / 2.0, z + 41.0, "V/S", Just::Center);
            }
            return;
        };
        self.vs_flag.visible(false, inp.time);
        // Amber "if the vertical speed is: above 6 000 ft/min (below -6 000 ft/min), or below -2 000 ft/min,
        // and the aircraft radio altitude is between 1 000 ft and 2 500 ft, or below -1 200 ft/min, and the
        // aircraft radio altitude is below 1 000 ft" (p2320-2321).
        let ra = inp.radio_alt_ft;
        let amber = fpm.abs() > 6000.0
            || (fpm < -2000.0 && ra.is_some_and(|h| (1000.0..=2500.0).contains(&h)))
            || (fpm < -1200.0 && ra.is_some_and(|h| h < 1000.0));
        let col = if amber { AMBER } else { GREEN };
        let tip = (VS_PTR_X0, z + vs_px(fpm));
        let k = (VS_PTR_X1 - VS_PTR_X0) / (VS_PIVOT_X - VS_PTR_X0);
        cv.lines(col, 3.6, &[tip, (VS_PTR_X1, tip.1 + (z - tip.1) * k)]); // 4 px across on p2281
        // Digits in hundreds of ft/min ("09", "20", "70"), "only ... above 200 ft/min, or below -200 ft/min",
        // in a black box beside the pointer's tip: under it in descent, over it in climb (p2281, p2320);
        // its frame is amber when the ADRs provide the vertical speed (p2322).
        if fpm.abs() > 200.0 {
            let (h, gap) = (27.1, 4.6);
            let (b0, b1) = if fpm < 0.0 { (tip.1 - gap - h, tip.1 - gap) } else { (tip.1 + gap, tip.1 + gap + h) };
            cv.rect(BLACK, 732.7, b0, 765.2, b1);
            if source == VsSource::Adr {
                cv.outline(AMBER, 2.0, &[(732.7, b0), (732.7, b1), (765.2, b1), (765.2, b0)]);
            }
            let hundreds = ((fpm.abs() / 100.0).round() as i32).min(99);
            cv.text(col, 22.5, 734.8, b0 + 6.4, &format!("{hundreds:02}"), Just::Left);
        }
    }
}
