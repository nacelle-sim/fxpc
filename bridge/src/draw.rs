//! A small 2-D drawing interface for the cockpit displays, with two backends:
//! - `pg::XplmCanvas` (plugin feature): X-Plane's Panel Graphics, inside an avionics draw callback;
//! - `Svg` (here): the same drawing as an SVG file, so a display can be rendered and checked without
//!   X-Plane (`fxpc_display_bench`, the readiness gate).
//!
//! Coordinates follow Panel Graphics (XPLMPanelGraphics.h, XPLM 440): pixels, X right, Y up, origin at
//! the bottom left of the device's screen. Rotations are in degrees, counterclockwise positive.
//! Rules carried over from Panel Graphics so both backends agree:
//! - `polygon` must be convex (XPLMPolygon "draws a filled convex polygon");
//! - the mask is recorded with no transform active, and `rotate` is never used to set a mask
//!   (Panel Graphics forbids axis-aligned routines while a rotation is in effect).
use std::fmt::Write as _;

/// Colour as red, green, blue, alpha in 0..1.
pub type Rgba = [f32; 4];
pub type Pt = (f32, f32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Just {
    Left,
    Center,
    Right,
}

pub trait Canvas {
    /// Filled convex polygon.
    fn polygon(&mut self, c: Rgba, pts: &[Pt]);
    /// Separate segments: points 0-1, 2-3, …
    fn lines(&mut self, c: Rgba, width: f32, pts: &[Pt]);
    /// Connected open line.
    fn strip(&mut self, c: Rgba, width: f32, pts: &[Pt]);
    /// Closed outline.
    fn outline(&mut self, c: Rgba, width: f32, pts: &[Pt]);
    /// Text with its baseline at y.
    fn text(&mut self, c: Rgba, size: f32, x: f32, y: f32, s: &str, just: Just);
    fn push(&mut self);
    fn pop(&mut self);
    fn translate(&mut self, dx: f32, dy: f32);
    fn rotate(&mut self, cx: f32, cy: f32, deg: f32);
    /// Start recording the clip mask (draw convex polygons, then `mask_end`).
    fn mask_begin(&mut self);
    fn mask_end(&mut self);
    /// Clip what follows to the recorded mask (true) or stop clipping (false).
    fn mask_use(&mut self, on: bool);

    fn rect(&mut self, c: Rgba, x0: f32, y0: f32, x1: f32, y1: f32) {
        self.polygon(c, &[(x0, y0), (x0, y1), (x1, y1), (x1, y0)]);
    }
}

/// Draws nothing: steps a display's state (flag timers, latches) between the frames that are kept.
pub struct Null;

impl Canvas for Null {
    fn polygon(&mut self, _: Rgba, _: &[Pt]) {}
    fn lines(&mut self, _: Rgba, _: f32, _: &[Pt]) {}
    fn strip(&mut self, _: Rgba, _: f32, _: &[Pt]) {}
    fn outline(&mut self, _: Rgba, _: f32, _: &[Pt]) {}
    fn text(&mut self, _: Rgba, _: f32, _: f32, _: f32, _: &str, _: Just) {}
    fn push(&mut self) {}
    fn pop(&mut self) {}
    fn translate(&mut self, _: f32, _: f32) {}
    fn rotate(&mut self, _: f32, _: f32, _: f32) {}
    fn mask_begin(&mut self) {}
    fn mask_end(&mut self) {}
    fn mask_use(&mut self, _: bool) {}
}

// ---- SVG backend ----------------------------------------------------------------------------------

/// Records drawing as SVG. Y is flipped once at the root so the content keeps Panel Graphics' Y-up
/// coordinates; text is flipped back so it reads upright.
pub struct Svg {
    w: f32,
    h: f32,
    font: String,
    body: String,
    /// Open `<g>` elements per `push` level.
    levels: Vec<usize>,
    mask: Option<String>,
    masks: Vec<String>,
    recording: bool,
    clip_open: bool,
}

fn col(c: Rgba) -> String {
    let b = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("rgb({},{},{})", b(c[0]), b(c[1]), b(c[2]))
}

fn pts_attr(pts: &[Pt]) -> String {
    pts.iter().map(|(x, y)| format!("{x:.2},{y:.2}")).collect::<Vec<_>>().join(" ")
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

impl Svg {
    pub fn new(w: f32, h: f32, font: &str) -> Self {
        Self { w, h, font: font.to_owned(), body: String::new(), levels: vec![0], mask: None, masks: vec![],
               recording: false, clip_open: false }
    }

    fn put(&mut self, el: String) {
        if self.recording {
            self.mask.get_or_insert_with(String::new).push_str(&el);
        } else {
            self.body.push_str(&el);
        }
    }

    fn opacity(c: Rgba) -> String {
        if c[3] < 1.0 { format!(" opacity=\"{:.3}\"", c[3]) } else { String::new() }
    }

    pub fn finish(mut self) -> String {
        if self.clip_open {
            self.body.push_str("</g>");
        }
        while let Some(n) = self.levels.pop() {
            for _ in 0..n {
                self.body.push_str("</g>");
            }
        }
        let mut out = String::new();
        let _ = write!(out, "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\">\
<defs>{defs}</defs><rect width=\"{w}\" height=\"{h}\" fill=\"black\"/>\
<g transform=\"translate(0,{h}) scale(1,-1)\">{body}</g></svg>\n",
            w = self.w, h = self.h, defs = self.masks.join(""), body = self.body);
        out
    }
}

impl Canvas for Svg {
    fn polygon(&mut self, c: Rgba, pts: &[Pt]) {
        let el = format!("<polygon points=\"{}\" fill=\"{}\"{}/>", pts_attr(pts), col(c), Self::opacity(c));
        self.put(el);
    }
    fn lines(&mut self, c: Rgba, width: f32, pts: &[Pt]) {
        let mut d = String::new();
        for p in pts.chunks_exact(2) {
            let _ = write!(d, "M{:.2},{:.2}L{:.2},{:.2}", p[0].0, p[0].1, p[1].0, p[1].1);
        }
        let el = format!("<path d=\"{d}\" stroke=\"{}\" stroke-width=\"{width}\" fill=\"none\"{}/>", col(c), Self::opacity(c));
        self.put(el);
    }
    fn strip(&mut self, c: Rgba, width: f32, pts: &[Pt]) {
        let el = format!("<polyline points=\"{}\" stroke=\"{}\" stroke-width=\"{width}\" fill=\"none\"{}/>",
                         pts_attr(pts), col(c), Self::opacity(c));
        self.put(el);
    }
    fn outline(&mut self, c: Rgba, width: f32, pts: &[Pt]) {
        let el = format!("<polygon points=\"{}\" stroke=\"{}\" stroke-width=\"{width}\" fill=\"none\"{}/>",
                         pts_attr(pts), col(c), Self::opacity(c));
        self.put(el);
    }
    fn text(&mut self, c: Rgba, size: f32, x: f32, y: f32, s: &str, just: Just) {
        let anchor = match just {
            Just::Left => "start",
            Just::Center => "middle",
            Just::Right => "end",
        };
        let el = format!("<text transform=\"translate({x:.2},{y:.2}) scale(1,-1)\" font-family=\"{}\" font-size=\"{size}\" \
fill=\"{}\" text-anchor=\"{anchor}\">{}</text>", self.font, col(c), esc(s));
        self.put(el);
    }
    fn push(&mut self) {
        self.levels.push(0);
    }
    fn pop(&mut self) {
        if let Some(n) = self.levels.pop() {
            for _ in 0..n {
                self.body.push_str("</g>");
            }
        }
        if self.levels.is_empty() {
            self.levels.push(0);
        }
    }
    fn translate(&mut self, dx: f32, dy: f32) {
        self.body.push_str(&format!("<g transform=\"translate({dx:.2},{dy:.2})\">"));
        if let Some(n) = self.levels.last_mut() {
            *n += 1;
        }
    }
    fn rotate(&mut self, cx: f32, cy: f32, deg: f32) {
        // Inside the Y-flipped root, SVG's rotate turns counterclockwise on screen, as Panel Graphics does.
        self.body.push_str(&format!("<g transform=\"rotate({deg:.3},{cx:.2},{cy:.2})\">"));
        if let Some(n) = self.levels.last_mut() {
            *n += 1;
        }
    }
    fn mask_begin(&mut self) {
        self.recording = true;
        self.mask = Some(String::new());
    }
    fn mask_end(&mut self) {
        self.recording = false;
        let id = self.masks.len();
        let inner = self.mask.take().unwrap_or_default();
        // The mask's polygons are in root (Y-up) coordinates, the same space the clipped group uses.
        self.masks.push(format!("<clipPath id=\"m{id}\">{inner}</clipPath>"));
    }
    fn mask_use(&mut self, on: bool) {
        if self.clip_open {
            self.body.push_str("</g>");
            self.clip_open = false;
        }
        if on && !self.masks.is_empty() {
            self.body.push_str(&format!("<g clip-path=\"url(#m{})\">", self.masks.len() - 1));
            self.clip_open = true;
        }
    }
}
