//! A380 primary flight display, rebuilt clean-room from the A380 FCOM (DSC-31-20-20, "EFIS - PFD").
//! No FlyByWire display code is used: FBW's PFD is built on msfs-sdk (docs/10 row 13, REIMPLEMENT).
//! Its data comes from FBW's Rust systems (PORTABLE), e.g. the IR's ARINC 429 attitude words.
//!
//! Done so far: the attitude section, FCOM DSC-31-20-20-30 (PDF pages 2287-2290). Not drawn yet, for
//! want of data: bank and pitch protection marks and the laws they show (FCDC: FBW's flight controls,
//! M6), tail strike pitch limit and beta target (PRIMs), sideslip in flight (IR lateral acceleration is
//! used throughout), ATT HDG source switching (IR 3).
//! Geometry and colours are measured from the FCOM's PFD overview figure (DSC-31-20-20-10, p2281,
//! rendered at 400 dpi: screen 1205 x 1567 px, sphere and tick positions as fractions of it) and its
//! attitude figures (p2287-2289). Behaviour follows the FCOM text; anything the FCOM does not state is
//! marked [inferred].
use crate::draw::{Canvas, Just, Pt, Rgba};

pub const W: f32 = 768.0;
pub const H: f32 = 1024.0;

// Colours: bright core of each hue on the p2281 figure [measured].
pub const SKY: Rgba = [60.0 / 255.0, 91.0 / 255.0, 148.0 / 255.0, 1.0];
pub const GROUND: Rgba = [85.0 / 255.0, 53.0 / 255.0, 4.0 / 255.0, 1.0];
pub const WHITE: Rgba = [1.0, 1.0, 1.0, 1.0];
pub const YELLOW: Rgba = [252.0 / 255.0, 252.0 / 255.0, 13.0 / 255.0, 1.0];
pub const AMBER: Rgba = [229.0 / 255.0, 152.0 / 255.0, 27.0 / 255.0, 1.0];
pub const GREEN: Rgba = [26.0 / 255.0, 236.0 / 255.0, 26.0 / 255.0, 1.0];
pub const RED: Rgba = [249.0 / 255.0, 0.0, 6.0 / 255.0, 1.0];
pub const BLACK: Rgba = [0.0, 0.0, 0.0, 1.0];

// Attitude geometry on the 768 x 1024 device [measured on p2281 unless noted].
/// Aircraft symbol centre (screen fractions 0.441, 0.361 from the top).
pub const CX: f32 = 338.0;
pub const CY: f32 = 654.0;
/// The sphere is a circle cut by two vertical sides: circle centre 0.353 from the top, radius 0.259 of
/// the screen width; sides at 0.219 and 0.663 of the width.
const SPHERE_CY: f32 = 662.0;
const SPHERE_R: f32 = 201.0;
const SPHERE_X0: f32 = 168.0;
const SPHERE_X1: f32 = 509.0;
/// Pitch scale: on p2281 (scaled to this device) the -10 and -20 deg marks are 85 and 153 px below the
/// horizon; the figure is not exactly linear (p2287 neither), so the mean over 20 deg is used.
pub const PX_PER_DEG: f32 = 7.8;
/// Roll scale ticks sit on an arc about the aircraft symbol, just outside the sphere's top
/// (p2287 at 400 dpi: ticks at 10.3, 19.8, 30.1, 44.6 deg from vertical, symmetric about the fixed
/// yellow triangle, so the scale is fixed to the screen).
const ROLL_R: f32 = 212.0;
/// Sideslip index: 1 cm per 0.2 g, stop at 0.3 g (1.5 cm) [FCOM p2289]. The DU is 159 mm wide for
/// 768 px (FBW's screen quad, docs/60 §4) -> 48.3 px per cm.
const PX_PER_CM: f32 = 768.0 / 15.9;

/// What the PFD needs, already decoded from the systems.
#[derive(Clone, Debug, Default)]
pub struct PfdInput {
    /// Monotonic time in seconds (for flashing).
    pub time: f64,
    /// Pitch (nose up +) and roll (right wing down +) in degrees from this side's IR; None when its
    /// ARINC 429 status is not normal operation.
    pub attitude: Option<(f32, f32)>,
    /// The other PFD's attitude, for CHECK ATT.
    pub other_attitude: Option<(f32, f32)>,
    /// Body lateral acceleration in g (sideslip index on ground; in flight until sideslip is available).
    pub lat_acc_g: Option<f32>,
}

/// A flag that "flashes for 9 s, then remains steady" (FCOM, every PFD flag).
#[derive(Default)]
struct Flag {
    since: Option<f64>,
}

impl Flag {
    /// Updates the flag and says whether to draw it this frame. Flash rate 1 Hz [inferred].
    fn visible(&mut self, on: bool, t: f64) -> bool {
        if !on {
            self.since = None;
            return false;
        }
        let t0 = *self.since.get_or_insert(t);
        let age = t - t0;
        age >= 9.0 || age.fract() < 0.5
    }
}

#[derive(Default)]
pub struct Pfd {
    att_flag: Flag,
    check_att: Flag,
    chevrons: bool,
}

fn polar(r: f32, deg_from_up: f32) -> Pt {
    let a = deg_from_up.to_radians();
    (CX + r * a.sin(), CY + r * a.cos())
}

/// The sphere outline as one convex polygon: the circle between the two vertical sides.
fn sphere_outline() -> Vec<Pt> {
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
    pub fn draw(&mut self, cv: &mut dyn Canvas, inp: &PfdInput) {
        self.attitude(cv, inp);
    }

    /// FCOM DSC-31-20-20-30 (p2287-2290).
    fn attitude(&mut self, cv: &mut dyn Canvas, inp: &PfdInput) {
        let t = inp.time;
        // ATT: "No attitude data is available. The attitude and guidance indications no longer appear."
        let Some((pitch, roll)) = inp.attitude else {
            self.chevrons = false;
            self.check_att.visible(false, t);
            if self.att_flag.visible(true, t) {
                cv.text(RED, 40.0, CX, CY - 14.0, "ATT", Just::Center); // position [inferred]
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
        cv.pop();
        cv.mask_use(false);

        // Roll index and sideslip index turn with the horizon but are not clipped by the sphere
        // (p2287: they sit on the sphere's top edge, under the fixed scale).
        cv.push();
        cv.rotate(CX, CY, roll);
        self.roll_index(cv, inp.lat_acc_g);
        cv.pop();

        self.roll_scale(cv);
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
            // p2281 scaled to this device: 10 deg marks 41 px either side, numbers ending 63 px from the
            // centre; 5 deg and 2.5 deg marks medium and short (p2287) [measured roughly].
            let half = if ten { 41.0 } else if deg % 5.0 == 0.0 { 21.0 } else { 11.0 };
            segs.extend([(CX - half, y), (CX + half, y)]);
            if ten {
                let label = format!("{}", deg.abs() as i32);
                cv.text(WHITE, 22.0, CX - 63.0, y - 8.0, &label, Just::Right);
                cv.text(WHITE, 22.0, CX + 63.0, y - 8.0, &label, Just::Left);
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

    /// The yellow roll index triangle and the sideslip trapezoid under it (FCOM p2289 figure).
    fn roll_index(&mut self, cv: &mut dyn Canvas, lat_acc_g: Option<f32>) {
        let r = ROLL_R - 9.0; // a gap under the fixed triangle, as on p2289
        let tri = [(CX, CY + r), (CX - 10.0, CY + r - 16.0), (CX + 10.0, CY + r - 16.0)];
        cv.outline(YELLOW, 2.5, &tri);
        // 1 cm per 0.2 g, stop at 0.3 g. Direction (index moves opposite to the lateral acceleration,
        // like a ball) [inferred, check in the sim].
        let Some(g) = lat_acc_g else {
            cv.text(RED, 22.0, CX, CY + r - 44.0, "SI", Just::Center); // invalid: red "SI" (p2289 figure)
            return;
        };
        let dx = (-g / 0.2 * PX_PER_CM).clamp(-1.5 * PX_PER_CM, 1.5 * PX_PER_CM);
        let (y0, y1) = (CY + r - 20.0, CY + r - 30.0);
        let trap = [(CX + dx - 15.0, y1), (CX + dx - 11.0, y0), (CX + dx + 11.0, y0), (CX + dx + 15.0, y1)];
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
        let tri = [(CX, CY + ROLL_R), (CX - 11.0, CY + ROLL_R + 18.0), (CX + 11.0, CY + ROLL_R + 18.0)];
        cv.polygon(BLACK, &tri);
        cv.outline(YELLOW, 2.5, &tri);
    }

    /// Fixed aircraft reference: two L-shaped wings and a centre square, black with a yellow outline
    /// and a dark edge (p2281 scaled to this device: wings 168 to 93 px from the centre, bar 17 px with
    /// its top 10 px above the centre, stub 17 px wide down to 26 px below; square 18 px) [measured].
    fn aircraft_symbol(&mut self, cv: &mut dyn Canvas) {
        let edge = |cv: &mut dyn Canvas, pts: &[Pt]| {
            cv.outline(BLACK, 7.0, pts);
            cv.outline(YELLOW, 3.0, pts);
        };
        for side in [-1.0f32, 1.0] {
            let (outer, inner) = (CX + side * 168.0, CX + side * 93.0);
            let (top, bot, stub) = (CY + 10.0, CY - 7.0, CY - 26.0);
            let x_in = inner + side * 17.0; // the stub hangs from the inner end of the bar
            cv.rect(BLACK, outer.min(inner), bot, outer.max(inner), top);
            cv.rect(BLACK, x_in.min(inner), stub, x_in.max(inner), bot);
            edge(cv, &[(outer, top), (inner, top), (inner, stub), (x_in, stub), (x_in, bot), (outer, bot)]);
        }
        let s = 9.0;
        let sq = [(CX - s, CY - s), (CX - s, CY + s), (CX + s, CY + s), (CX + s, CY - s)];
        cv.polygon(BLACK, &sq);
        edge(cv, &sq);
    }
}

/// A red chevron pointing up (dir 1) or down (dir -1) at height y, in the pitch-scale frame.
fn chevron(cv: &mut dyn Canvas, y: f32, dir: f32) {
    let (w, h, t) = (34.0, 22.0 * dir, 10.0 * dir);
    // Each arm is a parallelogram (polygons must be convex); the stroke thickens away from the apex.
    for s in [-1.0f32, 1.0] {
        cv.polygon(RED, &[(CX + s * w, y - h), (CX, y), (CX, y - t), (CX + s * w, y - h - t)]);
    }
}
