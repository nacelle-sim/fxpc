//! On ground indications, FCOM DSC-31-20-20-20 (p2283-2285): sidestick order, maximum sidestick
//! deflection, runway advisory. The FD yaw bar of the same section is drawn with the FD bars (guidance.rs).
//! The section's system messages (DISPLAY SYSTEM VERSIONS DISAGREE, CHECK CAPT PFD, ...) come from the
//! CDS monitoring and go in the FMA message line (`PfdInput::fma_message`).
use super::*;

// Geometry from the p2284 figure (400 dpi render, `fcom/figs/p2284hi-2284.png`): the aircraft symbol's
// centre square at (1068, 1456) figure px; scaled to the device by the sphere's sides (293 figure px
// from the centre for 178.7 device px) and the wings' outer ends (278 for 172.6): 0.612 device px per
// figure px. The figure's pitch scale does not match p2281's, so it is not used for the scale.
const K: f32 = 0.612;
/// Maximum sidestick deflection: four white corners centred on the aircraft symbol (within 3 figure px),
/// x 835-1302 and y 1277.5-1640 figure px, arms 50 figure px long, lines about 2.5 figure px.
const BOX_HALF_W: f32 = 233.5 * K;
const BOX_HALF_H: f32 = 181.25 * K;
const BOX_ARM: f32 = 50.0 * K;
/// Sidestick order: a white cross of double lines, open in the middle; arms 40 figure px from its centre,
/// the two lines 8.5 figure px apart.
const CROSS_ARM: f32 = 40.0 * K;
const CROSS_GAP: f32 = 4.25 * K;
/// Runway advisory: "RWY AHEAD" in yellow in a yellow box with a black inside, centred on the aircraft
/// symbol's x, 56 figure px above it; outer edge 284 x 62 figure px, border 7 figure px, capitals
/// 26 figure px high (B612 Mono's capitals are 0.76 em).
const RWY_DY: f32 = 56.0 * K;
const RWY_HALF_W: f32 = 142.0 * K;
const RWY_HALF_H: f32 = 31.0 * K;
const RWY_BORDER: f32 = 7.0 * K;
const RWY_FONT: f32 = 26.0 * K / 0.76;

impl Pfd {
    pub(super) fn on_ground_indications(&mut self, cv: &mut dyn Canvas, inp: &PfdInput) {
        // Drawn on the attitude sphere: not without attitude [inferred].
        if inp.attitude.is_none() {
            return;
        }
        // Sidestick order and maximum deflection: "Appears on ground, when one engine starts" (p2284-2285).
        if inp.on_ground && inp.engine_running {
            let (hw, hh, a) = (BOX_HALF_W, BOX_HALF_H, BOX_ARM);
            for (sx, sy) in [(-1.0, 1.0), (1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
                let (x, y) = (CX + sx * hw, CY + sy * hh);
                cv.strip(WHITE, 2.0, &[(x - sx * a, y), (x, y), (x, y - sy * a)]);
            }
            // The cross at full deflection reaches the corners; aft stick moves it up, right stick right
            // [inferred: the FCOM gives neither the scale nor the directions].
            if let Some((pitch, roll)) = inp.sidestick {
                let (x, y) = (CX + roll.clamp(-1.0, 1.0) * hw, CY + pitch.clamp(-1.0, 1.0) * hh);
                let (g, l) = (CROSS_GAP, CROSS_ARM);
                let mut seg = vec![];
                for s in [-1.0, 1.0] {
                    for o in [-g, g] {
                        seg.extend([(x + s * g, y + o), (x + s * l, y + o)]); // horizontal arms
                        seg.extend([(x + o, y + s * g), (x + o, y + s * l)]); // vertical arms
                    }
                }
                cv.lines(WHITE, 2.0, &seg);
            }
        }
        // Runway advisory: "The aircraft is on ground" and "The OANS detects that the aircraft approaches
        // a runway" (p2285). Steady: the PFD text gives no flashing (the ND's message flashes, p2460).
        if inp.on_ground && inp.rwy_ahead {
            let (x, y) = (CX, CY + RWY_DY);
            let (hw, hh, b) = (RWY_HALF_W, RWY_HALF_H, RWY_BORDER);
            cv.rect(BLACK, x - hw - 1.0, y - hh - 1.0, x + hw + 1.0, y + hh + 1.0); // the figure's dark edge
            let (iw, ih) = (hw - b / 2.0, hh - b / 2.0);
            cv.outline(YELLOW, b, &[(x - iw, y - ih), (x - iw, y + ih), (x + iw, y + ih), (x + iw, y - ih)]);
            cv.text(YELLOW, RWY_FONT, x, y - RWY_FONT * 0.38, "RWY AHEAD", Just::Center);
        }
    }
}
