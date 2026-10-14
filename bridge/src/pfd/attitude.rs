//! Attitude, FCOM DSC-31-20-20-30.
use super::*;

// Attitude geometry on the 768 x 1024 device [measured on p2281 unless noted].
/// The sphere is a circle cut by two vertical sides (p2281: top 166.7 and bottom 579.7 from the screen
/// top, sides 178.7 px either side of the centre) [measured].
const SPHERE_CY: f32 = 650.8;
const SPHERE_R: f32 = 206.5;
const SPHERE_X0: f32 = CX - 178.7;
const SPHERE_X1: f32 = CX + 178.7;
/// Pitch scale: on p2281 the +20, -10 and -20 deg marks are 152, 83.5 and 154.3 px from the horizon; the
/// figure is not exactly linear (p2287 neither), so the mean over +-20 deg is used.
pub const PX_PER_DEG: f32 = 7.66;
/// Roll scale: radial boxes from the sphere's top edge (208 px from the aircraft symbol) outwards, at 10,
/// 20, 30 deg (p2287 at 400 dpi: 10.3, 19.8, 30.1, 44.6 deg from vertical), fixed to the screen.
const ROLL_R: f32 = 208.0;
/// Sideslip index: 1 cm per 0.2 g, stop at 0.3 g (1.5 cm) [FCOM p2289]. The DU is 159 mm wide for
/// 768 px (FBW's screen quad, docs/60 §4) -> 48.3 px per cm.
const PX_PER_CM: f32 = 768.0 / 15.9;

fn polar(r: f32, deg_from_up: f32) -> Pt {
    let a = deg_from_up.to_radians();
    (CX + r * a.sin(), CY + r * a.cos())
}

/// The sphere outline as one convex polygon: the circle between the two vertical sides.
pub(super) fn sphere_outline() -> Vec<Pt> {
    let mut pts = vec![];
    let half = |x: f32| (SPHERE_R * SPHERE_R - (x - CX).powi(2)).max(0.0).sqrt();
    let n = 48;
    for i in 0..=n {
        // top arc, left to right
        let x = SPHERE_X0 + (SPHERE_X1 - SPHERE_X0) * i as f32 / n as f32;
        pts.push((x, SPHERE_CY + half(x)));
    }
    for i in 0..=n {
        // bottom arc, right to left
        let x = SPHERE_X1 - (SPHERE_X1 - SPHERE_X0) * i as f32 / n as f32;
        pts.push((x, SPHERE_CY - half(x)));
    }
    pts
}

impl Pfd {
    /// FCOM DSC-31-20-20-30 (p2287-2290).
    pub(super) fn attitude(&mut self, cv: &mut dyn Canvas, inp: &PfdInput) {
        let t = inp.time;
        // ATT: "No attitude data is available. The attitude and guidance indications no longer appear."
        let Some((pitch, roll)) = inp.attitude else {
            self.chevrons = false;
            self.check_att.visible(false, t);
            if self.att_flag.visible(true, t) {
                cv.text(RED, 41.0, CX, CY - 14.3, "ATT", Just::Center); // position [inferred]
            }
            return;
        };
        self.att_flag.visible(false, t);

        let outline = sphere_outline();
        cv.mask_begin();
        cv.polygon(WHITE, &outline);
        cv.mask_end();

        // Earth-referenced part: sky, ground, horizon, pitch scale, roll index and sideslip index.
        cv.mask_use(true);
        cv.push();
        cv.rotate(CX, CY, roll);
        cv.translate(0.0, -pitch * PX_PER_DEG);
        let big = 2000.0;
        cv.rect(SKY, CX - big, CY, CX + big, CY + big);
        cv.rect(GROUND, CX - big, CY - big, CX + big, CY);
        cv.lines(WHITE, 3.0, &[(CX - big, CY), (CX + big, CY)]);
        self.pitch_scale(cv, pitch, roll);
        // Heading marks on the horizon every 10 deg, at the heading scale's spacing (p2281: 6.5 px under
        // the line), and the selected heading bar on it when the FDs are off (p2324, cyan) [bar inferred].
        if let Some(hdg) = inp.heading {
            let mut marks = vec![];
            let first = ((hdg - 30.0) / 10.0).ceil() as i32 * 10;
            for d in (first..=first + 60).step_by(10) {
                let x = CX + (d as f32 - hdg) * heading::HDG_PX_PER_DEG;
                marks.extend([(x, CY), (x, CY - 6.5)]);
            }
            cv.lines(WHITE, 2.5, &marks);
            if let (Some(sel), None) = (inp.hdg_target, inp.fd) {
                let x = CX + ((sel - hdg + 540.0).rem_euclid(360.0) - 180.0) * heading::HDG_PX_PER_DEG;
                cv.lines(CYAN, 3.0, &[(x, CY), (x, CY + 16.0)]);
            }
        }
        cv.pop();
        cv.mask_use(false);

        // Roll index and sideslip index turn with the horizon but are not clipped by the sphere
        // (p2287: they sit on the sphere's top edge, under the fixed scale).
        cv.push();
        cv.rotate(CX, CY, roll);
        self.roll_index(cv, inp.lat_acc_g);
        cv.pop();

        self.roll_scale(cv);
        self.guidance(cv, inp); // FD bars and FPV under the aircraft symbol (p2281)
        self.aircraft_symbol(cv);

        // CHECK ATT: "Attitude data on both PFDs differs by more than 5 deg."
        let disagree = inp.other_attitude.is_some_and(|(p2, r2)| (p2 - pitch).abs() > 5.0 || (r2 - roll).abs() > 5.0);
        if self.check_att.visible(disagree, t) {
            cv.text(AMBER, 26.0, SPHERE_X0 + 8.0, CY + 120.0, "CHECK ATT", Just::Left); // position [inferred]
        }
    }

    /// Pitch scale: 10 deg marks from -80 to +80 and 2.5 deg marks from -10 to +30 (FCOM p2288).
    /// Drawn in the rotated, pitch-shifted frame, so y = CY + deg * PX_PER_DEG.
    fn pitch_scale(&mut self, cv: &mut dyn Canvas, pitch: f32, roll: f32) {
        let mut segs: Vec<Pt> = vec![];
        let mut q = -320; // quarter steps of 2.5 deg: -80 .. +80
        while q <= 320 {
            let deg = q as f32 * 0.25;
            let y = CY + deg * PX_PER_DEG;
            q += 10;
            if deg == 0.0 {
                continue;
            }
            let ten = deg % 10.0 == 0.0;
            let fine = (-10.0..=30.0).contains(&deg);
            if !ten && !fine {
                continue;
            }
            // p2281: 10 deg marks 43 px either side, numbers ending 66 px from the centre; 5 deg and 2.5
            // deg marks medium and short (p2287) [measured roughly].
            let half = if ten { 43.0 } else if deg % 5.0 == 0.0 { 22.0 } else { 11.5 };
            segs.extend([(CX - half, y), (CX + half, y)]);
            if ten {
                let label = format!("{}", deg.abs() as i32);
                cv.text(WHITE, 22.5, CX - 66.0, y - 8.2, &label, Just::Right);
                cv.text(WHITE, 22.5, CX + 66.0, y - 8.2, &label, Just::Left);
            }
        }
        cv.lines(WHITE, 2.5, &segs);

        // Recovery chevrons: appear above 25 deg / below -13 deg pitch or above 45 deg bank, go when
        // pitch is back under 22 deg / over -10 deg and bank under 40 deg (FCOM p2288; the FCOM joins the
        // removal conditions with "or", read here as all three) [inferred]. Red chevrons pointing to the
        // horizon (p2288 figure); their places on the scale [inferred].
        let excess = pitch > 25.0 || pitch < -13.0 || roll.abs() > 45.0;
        let back = pitch < 22.0 && pitch > -10.0 && roll.abs() < 40.0;
        self.chevrons = if self.chevrons { !back } else { excess };
        if self.chevrons {
            for d in [30.0f32, 40.0, 50.0, 60.0, 70.0] {
                chevron(cv, CY + (d + 5.0) * PX_PER_DEG, -1.0);
            }
            for d in [-20.0f32, -30.0, -40.0, -50.0, -60.0] {
                chevron(cv, CY + (d - 5.0) * PX_PER_DEG, 1.0);
            }
        }
    }

    /// The yellow roll index triangle and the sideslip trapezoid under it (p2281: index apex on the
    /// fixed triangle's, 24 px tall, 26.4 px wide; trapezoid 38 px wide on top, 53 at the bottom, from
    /// 30.5 to 43 px under the apex) [measured].
    fn roll_index(&mut self, cv: &mut dyn Canvas, lat_acc_g: Option<f32>) {
        let r = ROLL_R - 1.0;
        let tri = [(CX, CY + r), (CX - 13.2, CY + r - 24.0), (CX + 13.2, CY + r - 24.0)];
        cv.outline(YELLOW, 2.5, &tri);
        // 1 cm per 0.2 g, stop at 0.3 g. Direction (index moves opposite to the lateral acceleration,
        // like a ball) [inferred, check in the sim].
        let Some(g) = lat_acc_g else {
            cv.text(RED, 22.5, CX, CY + r - 50.0, "SI", Just::Center); // invalid: red "SI" (p2289 figure)
            return;
        };
        let dx = (-g / 0.2 * PX_PER_CM).clamp(-1.5 * PX_PER_CM, 1.5 * PX_PER_CM);
        let (y0, y1) = (CY + r - 30.5, CY + r - 43.0);
        let trap = [(CX + dx - 26.4, y1), (CX + dx - 19.0, y0), (CX + dx + 19.0, y0), (CX + dx + 26.4, y1)];
        cv.outline(YELLOW, 2.5, &trap);
    }

    /// Fixed roll scale: marks at 0, 10, 20, 30 and 45 deg (FCOM p2288); 0 is the fixed yellow triangle.
    fn roll_scale(&mut self, cv: &mut dyn Canvas) {
        for a in [-30.0f32, -20.0, -10.0, 10.0, 20.0, 30.0] {
            // small radial boxes [measured shape, p2287 at 400 dpi]
            let (w, l) = (4.0, 14.0);
            let rad = a.to_radians();
            let (s, c) = (rad.sin(), rad.cos());
            let p = |r: f32, side: f32| (CX + r * s + side * c, CY + r * c - side * s);
            cv.outline(WHITE, 2.0, &[p(ROLL_R, -w), p(ROLL_R + l, -w), p(ROLL_R + l, w), p(ROLL_R, w)]);
        }
        let mut segs = vec![];
        for a in [-45.0f32, 45.0] {
            segs.push(polar(ROLL_R, a));
            segs.push(polar(ROLL_R + 16.0, a));
        }
        cv.lines(WHITE, 2.5, &segs);
        // the fixed triangle: apex on the sphere's top, 20 px tall, 28 px wide (p2281) [measured]
        let tri = [(CX, CY + ROLL_R - 1.0), (CX - 14.0, CY + ROLL_R + 19.0), (CX + 14.0, CY + ROLL_R + 19.0)];
        cv.polygon(BLACK, &tri);
        cv.outline(YELLOW, 2.5, &tri);
    }

    /// Fixed aircraft reference: two L-shaped wings and a centre square, black with a yellow outline
    /// and a dark edge (p2281 at 4x: wings 172.6 to 95.6 px from the centre, bar from 6.5 above to 7.75
    /// below it, stub 15.5 px wide down to 27.25 below; square 14 px) [measured].
    fn aircraft_symbol(&mut self, cv: &mut dyn Canvas) {
        let edge = |cv: &mut dyn Canvas, pts: &[Pt]| {
            cv.outline(BLACK, 7.0, pts);
            cv.outline(YELLOW, 3.0, pts);
        };
        for side in [-1.0f32, 1.0] {
            let (outer, inner) = (CX + side * 172.6, CX + side * 95.6);
            let (top, bot, stub) = (CY + 6.5, CY - 7.75, CY - 27.25);
            let x_in = inner + side * 15.5; // the stub hangs from the inner end of the bar
            cv.rect(BLACK, outer.min(inner), bot, outer.max(inner), top);
            cv.rect(BLACK, x_in.min(inner), stub, x_in.max(inner), bot);
            edge(cv, &[(outer, top), (inner, top), (inner, stub), (x_in, stub), (x_in, bot), (outer, bot)]);
        }
        let s = 7.0;
        let sq = [(CX - s, CY - s), (CX - s, CY + s), (CX + s, CY + s), (CX + s, CY - s)];
        cv.polygon(BLACK, &sq);
        edge(cv, &sq);
    }
}

/// A red chevron pointing up (dir 1) or down (dir -1) at height y, in the pitch-scale frame.
fn chevron(cv: &mut dyn Canvas, y: f32, dir: f32) {
    let (w, h, t) = (35.6, 22.5 * dir, 10.2 * dir);
    // Each arm is a parallelogram (polygons must be convex); the stroke thickens away from the apex.
    for s in [-1.0f32, 1.0] {
        cv.polygon(RED, &[(CX + s * w, y - h), (CX, y), (CX, y - t), (CX + s * w, y - h - t)]);
    }
}
