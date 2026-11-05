//! The FCU's render target, `FCU` on FBW's `SCREEN_AUTOPILOT` node (`panel.cfg [VCockpit09]`, 2560 x 1280): six LCD
//! windows on one texture, drawn natively (`docs/10` row 13, values only). The AFS CP's two windows (SPD/MACH,
//! HDG/TRK, ALT, V/S/FPA) come next (recipe 05b); this file holds the device, the windows' rectangles and the
//! power supply, `efis.rs` the EFIS CPs' baro and ND data windows.
//!
//! The device is 1280 x 640, half FBW's target, the whole texture (UV 0-1) with the same UVs: 0.17 mm per px on
//! the glass. A window's rectangle is its quad's UV rectangle [measured: `fxpc.msfs_gltf.Reader` on
//! `A380_COCKPIT_LOD00.gltf`, one primitive of 24 vertices, docs/60 §9.3 (G11)]. The quads' u grows toward the
//! aircraft's right (glTF x falls) and v grows downward, so no window is mirrored. As for BAT (`bat.rs`),
//! canvas x = u x W and canvas y (up) = (1 - v) x H: `models.py` flips v for OBJ8 [inferred: the sim confirms].
//! Nothing is drawn outside the windows; a rectangle's ends past u 0 or 1 (the AFS pair) are off the texture.
//!
//! Which windows: from the glTF x of the quads (+X = aircraft left) and the p2538 figure (baro window outboard
//! of the ND data legends on the captain's panel; the F/O's panel is the mirror image on the glass), confirmed by
//! FBW's `FCU/style.scss:182-229` (`#baro-screen-1` at 120 % = u 0.60, `-2` at 160 % = u 0.80, `.NdData.LeftSide`
//! top 875 = v 0.34, `RightSide` top 1450 = v 0.57, all halved by `#Electricity`'s scale, `:35`).
//!
//! An EFIS CP's windows are drawn while its FCU channel is active. FBW's FCU (C++, not ported) powers each
//! channel from a bus, treats an outage over 20 ms as a fault and runs a 4 s self-test when power returns, with
//! nothing drawn until it ends (`FlyByWireInterface.cpp:2371-2372`, `fcu/Fcu.h:47-48`, `fcu/Fcu.cpp:8-60`,
//! `EisDisplay.tsx:22`): `ChannelPower`.
use crate::draw::Canvas;

pub mod efis;

pub use efis::EfisCp;

pub const W: f32 = 1280.0;
pub const H: f32 = 640.0;

/// A rectangle in device px: x0, y0 (bottom), x1, y1 (top).
pub type Rect = (f32, f32, f32, f32);

/// The six windows of the `FCU` texture, by position on the glass (glTF x of the quad, mm) and function.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Window {
    /// Captain's baro window, x +265.
    CaptBaro,
    /// Captain's ND data legends, x +183.
    CaptNdData,
    /// AFS CP left window (SPD/MACH and HDG/TRK), x +65.
    AfsLeft,
    /// AFS CP right window (ALT and V/S or FPA), x -66.
    AfsRight,
    /// F/O's ND data legends, x -183.
    FoNdData,
    /// F/O's baro window, x -266.
    FoBaro,
}

impl Window {
    pub const ALL: [Window; 6] =
        [Window::CaptBaro, Window::CaptNdData, Window::AfsLeft, Window::AfsRight, Window::FoNdData, Window::FoBaro];

    /// The quad's UV rectangle: u0, u1, v0, v1 (v0 the top edge).
    pub fn uv(self) -> (f32, f32, f32, f32) {
        match self {
            Window::CaptBaro => (0.5757, 0.7642, 0.3469, 0.5410),
            Window::CaptNdData => (0.0038, 0.4744, 0.3318, 0.5020),
            Window::AfsLeft => (-0.0353, 0.4417, 0.0207, 0.2113),
            Window::AfsRight => (0.5703, 1.0352, 0.0207, 0.2113),
            Window::FoNdData => (0.0038, 0.4744, 0.5537, 0.7241),
            Window::FoBaro => (0.7866, 0.9644, 0.3469, 0.5410),
        }
    }

    /// The glass, width x height in mm [measured: quad edges, G11].
    pub fn glass_mm(self) -> (f32, f32) {
        match self {
            Window::CaptBaro => (38.6, 20.2),
            Window::CaptNdData | Window::FoNdData => (111.8, 20.2),
            Window::AfsLeft => (101.0, 20.1),
            Window::AfsRight => (98.4, 20.1),
            Window::FoBaro => (36.3, 20.2),
        }
    }

    /// The window's rectangle in device px, including any part past the texture's edge.
    pub fn rect(self) -> Rect {
        let (u0, u1, v0, v1) = self.uv();
        (u0 * W, (1.0 - v1) * H, u1 * W, (1.0 - v0) * H)
    }

    /// The part of the rectangle that is on the texture.
    pub fn visible(self) -> Rect {
        let (x0, y0, x1, y1) = self.rect();
        (x0.max(0.0), y0.max(0.0), x1.min(W), y1.min(H))
    }

    /// The baro and ND data windows of an EFIS CP (0 captain, 1 F/O).
    pub fn efis(side: usize) -> (Window, Window) {
        if side == 0 { (Window::CaptBaro, Window::CaptNdData) } else { (Window::FoBaro, Window::FoNdData) }
    }
}

/// One FCU channel's power supply and self-test (FBW `fcu/Fcu.cpp:8-60`). The FCU starts without power, so
/// the first power-up runs the self-test [inferred: FBW's `powerSupplyFault` is never initialised].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChannelPower {
    outage: f64,
    fault: bool,
    self_test: f64,
}

/// An outage longer than this (s) is a power supply fault (`Fcu.h:47`).
pub const OUTAGE_FAULT_S: f64 = 0.02;
/// The self-test after power returns (s) (`Fcu.h:48`).
pub const SELF_TEST_S: f64 = 4.0;

impl Default for ChannelPower {
    fn default() -> Self {
        Self { outage: 0.0, fault: true, self_test: 0.0 }
    }
}

impl ChannelPower {
    /// One step of `dt` s with the channel's bus powered or not.
    pub fn step(&mut self, dt: f64, powered: bool) {
        if !powered {
            self.outage += dt;
        }
        if self.outage > OUTAGE_FAULT_S {
            self.fault = true;
        }
        if powered && self.fault {
            self.fault = false;
            self.self_test = SELF_TEST_S;
            self.outage = 0.0;
        }
        if self.self_test > 0.0 {
            self.self_test -= dt;
        }
    }

    /// The channel writes `A32NX_FCU_EFIS_*_CP_ACTIVE` once it is healthy: powered and past the self-test.
    pub fn active(&self) -> bool {
        !self.fault && self.self_test <= 0.0
    }
}

/// What the FCU's windows show: both EFIS CPs (captain, F/O).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct FcuInput {
    pub efis: [EfisCp; 2],
}

/// The FCU render target: the channels' power state and the windows.
#[derive(Default)]
pub struct Fcu {
    power: [ChannelPower; 2],
    last: Option<f64>,
}

impl Fcu {
    /// One frame at display time `t` (s): each powered, healthy EFIS CP draws its two windows.
    pub fn draw(&mut self, cv: &mut dyn Canvas, inp: &FcuInput, t: f64) {
        let dt = self.last.map_or(0.0, |l| (t - l).max(0.0));
        self.last = Some(t);
        for (side, cp) in inp.efis.iter().enumerate() {
            self.power[side].step(dt, cp.powered);
            if self.power[side].active() {
                let (baro, nd) = Window::efis(side);
                efis::baro(cv, baro.rect(), cp);
                efis::nd_data(cv, nd.rect(), cp);
            }
        }
    }

    pub fn active(&self, side: usize) -> bool {
        self.power[side].active()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_window_lies_on_the_texture() {
        for w in Window::ALL {
            let (x0, y0, x1, y1) = w.visible();
            assert!(x1 > x0 && y1 > y0, "{w:?}");
            assert!(x0 >= 0.0 && y0 >= 0.0 && x1 <= W && y1 <= H, "{w:?}");
        }
        // The EFIS windows are wholly inside; only the AFS pair reaches past the edges.
        for w in [Window::CaptBaro, Window::CaptNdData, Window::FoNdData, Window::FoBaro] {
            assert_eq!(w.rect(), w.visible(), "{w:?}");
        }
        assert!(Window::AfsLeft.rect().0 < 0.0 && Window::AfsRight.rect().2 > W);
    }

    #[test]
    fn a_rectangles_pixels_have_the_glass_aspect() {
        for w in Window::ALL {
            let (x0, y0, x1, y1) = w.rect();
            let (gw, gh) = w.glass_mm();
            let (px, glass) = ((x1 - x0) / (y1 - y0), gw / gh);
            assert!((px / glass - 1.0).abs() < 0.02, "{w:?}: {px} against {glass}");
        }
    }

    #[test]
    fn the_windows_do_not_overlap_and_sit_in_glass_order() {
        let overlap = |a: Rect, b: Rect| a.0 < b.2 && b.0 < a.2 && a.1 < b.3 && b.1 < a.3;
        for (i, a) in Window::ALL.iter().enumerate() {
            for b in &Window::ALL[i + 1..] {
                assert!(!overlap(a.rect(), b.rect()), "{a:?} {b:?}");
            }
        }
        // Left to right on the glass is falling x: u of the baro windows, outboard last on each side.
        let u = |w: Window| w.uv().0;
        assert!(u(Window::CaptBaro) < u(Window::FoBaro));
    }

    #[test]
    fn the_channel_is_active_after_a_self_test_of_four_seconds() {
        let mut p = ChannelPower::default();
        assert!(!p.active());
        p.step(0.0, false);
        assert!(!p.active());
        // Power arrives: the self-test runs, nothing is active during it.
        p.step(0.05, true);
        assert!(!p.active());
        p.step(3.9, true);
        assert!(!p.active());
        p.step(0.1, true);
        assert!(p.active());
    }

    #[test]
    fn a_short_dip_is_ridden_through_and_a_long_one_runs_the_test_again() {
        let mut p = ChannelPower::default();
        p.step(0.1, true);
        p.step(5.0, true);
        assert!(p.active());
        // 10 ms without power: no fault (the limit is 20 ms).
        p.step(0.01, false);
        p.step(0.1, true);
        assert!(p.active());
        // 30 ms: a fault, and the self-test when power returns.
        p.step(0.03, false);
        assert!(!p.active());
        p.step(0.1, true);
        assert!(!p.active());
        p.step(4.0, true);
        assert!(p.active());
    }
}
