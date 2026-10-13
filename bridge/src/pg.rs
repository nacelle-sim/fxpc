//! Panel Graphics and avionics devices (XPLM 440, X-Plane 12.4.4 beta). The SDK 4.3.0 headers in
//! `xplane-sdk/CHeaders` predate both; these declarations follow the 440 headers that XLua ships
//! (github.com/X-Plane/XLua `SDK/CHeaders/XPLM`, commit 58360d9, copied to
//! `xplane-sdk/xlua-master-headers/`; Laminar's BSD-style SDK license). Every symbol below is exported
//! by X-Plane 12.4.4-b4's `XPLM_64.so` [measured: `nm -D`].
#![allow(non_snake_case, non_camel_case_types, dead_code)]
use std::ffi::{c_char, c_float, c_int, c_uint, c_void, CString};

use crate::draw::{Canvas, Just, Pt, Rgba};

pub type XPLMAvionicsID = *mut c_void;
pub type XPLMFontHandle = *mut c_void;

// XPLMDisplay.h (440): XPLMWindowContentType
pub const XPLM_WINDOW_CONTENT_TYPE_PANEL_GRAPHICS: c_int = 1;
// XPLMPanelGraphics.h: XPLMCharSet_t, XPLMJustification_t
pub const XPLM_CHARSET_ASCII: c_int = 1;
pub const XPLM_JUST_LEFT: c_int = 0;
pub const XPLM_JUST_CENTER: c_int = 1;
pub const XPLM_JUST_RIGHT: c_int = 2;

pub type ScreenCallback = Option<unsafe extern "C" fn(*mut c_void)>;
pub type BezelCallback = Option<unsafe extern "C" fn(c_float, c_float, c_float, *mut c_void)>;
pub type BrightnessCallback = Option<unsafe extern "C" fn(c_float, c_float, c_float, *mut c_void) -> c_float>;
type AnyCallback = Option<unsafe extern "C" fn()>;

/// XPLMDisplay.h (440) lines 841-968: the 4.1.0 fields, then the 440 ones after `refcon`.
#[repr(C)]
pub struct XPLMCreateAvionics_t {
    pub structSize: c_int,
    pub screenWidth: c_int,
    pub screenHeight: c_int,
    pub bezelWidth: c_int,
    pub bezelHeight: c_int,
    pub screenOffsetX: c_int,
    pub screenOffsetY: c_int,
    pub drawOnDemand: c_int,
    pub bezelDrawCallback: BezelCallback,
    pub drawCallback: ScreenCallback,
    pub bezelClickCallback: AnyCallback,
    pub bezelRightClickCallback: AnyCallback,
    pub bezelScrollCallback: AnyCallback,
    pub bezelCursorCallback: AnyCallback,
    pub screenTouchCallback: AnyCallback,
    pub screenRightTouchCallback: AnyCallback,
    pub screenScrollCallback: AnyCallback,
    pub screenCursorCallback: AnyCallback,
    pub keyboardCallback: AnyCallback,
    pub brightnessCallback: BrightnessCallback,
    pub deviceID: *const c_char,
    pub deviceName: *const c_char,
    pub refcon: *mut c_void,
    // XPLM440
    pub contentType: c_int,
    pub windowWithChrome: c_int,
    pub browserLoadFinishedFunc: AnyCallback,
    pub browserLoadErrorFunc: AnyCallback,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct XPLMVertex_t {
    pub x: c_float,
    pub y: c_float,
}

extern "C" {
    pub fn XPLMCreateAvionicsEx(inParams: *mut XPLMCreateAvionics_t) -> XPLMAvionicsID;
    pub fn XPLMDestroyAvionics(inHandle: XPLMAvionicsID);
    pub fn XPLMIsAvionicsBound(inHandle: XPLMAvionicsID) -> c_int;
    pub fn XPLMSetAvionicsPopupVisible(inHandle: XPLMAvionicsID, inVisible: c_int);

    pub fn XPLMMakeColor(red: c_float, green: c_float, blue: c_float, alpha: c_float) -> u32;
    pub fn XPLMLinesWithWidth(color: u32, lineWidth: c_float, vertices: *const XPLMVertex_t, count: c_int);
    pub fn XPLMLineStripWithWidth(color: u32, lineWidth: c_float, pts: *const XPLMVertex_t, count: c_int);
    pub fn XPLMLineLoopWithWidth(color: u32, lineWidth: c_float, pts: *const XPLMVertex_t, count: c_int);
    pub fn XPLMPolygon(color: u32, vertices: *const XPLMVertex_t, count: c_int);

    pub fn XPLMCreateFont(charset: c_int) -> XPLMFontHandle;
    pub fn XPLMDestroyFont(font: XPLMFontHandle);
    pub fn XPLMFontAddFace(font: XPLMFontHandle, ttf_path: *const c_char) -> c_int;
    pub fn XPLMFontDrawString(font: XPLMFontHandle, color: u32, fontSize: c_float, x: c_float, y: c_float,
                              string: *const c_char, justification: c_int);

    pub fn XPLMTransformPush();
    pub fn XPLMTransformPop();
    pub fn XPLMTransformTranslate(dx: c_float, dy: c_float);
    pub fn XPLMTransformRotate(centerX: c_float, centerY: c_float, angle: c_float);

    pub fn XPLMBeginSetupStencilMask(bits: c_uint, mask: c_uint);
    pub fn XPLMEndSetupStencilMask();
    pub fn XPLMUseStencilMask(bits: c_uint, mask: c_uint);
    pub fn XPLMClearStencilMask();
}

fn verts(pts: &[Pt]) -> Vec<XPLMVertex_t> {
    pts.iter().map(|&(x, y)| XPLMVertex_t { x, y }).collect()
}

fn color(c: Rgba) -> u32 {
    unsafe { XPLMMakeColor(c[0], c[1], c[2], c[3]) }
}

/// Panel Graphics backend. Only valid inside an avionics draw callback (main thread).
pub struct XplmCanvas {
    pub font: XPLMFontHandle,
}

impl Canvas for XplmCanvas {
    fn polygon(&mut self, c: Rgba, pts: &[Pt]) {
        if pts.len() >= 3 {
            let v = verts(pts);
            unsafe { XPLMPolygon(color(c), v.as_ptr(), v.len() as c_int) }
        }
    }
    fn lines(&mut self, c: Rgba, width: f32, pts: &[Pt]) {
        if pts.len() >= 2 {
            let v = verts(pts);
            unsafe { XPLMLinesWithWidth(color(c), width, v.as_ptr(), (v.len() & !1) as c_int) }
        }
    }
    fn strip(&mut self, c: Rgba, width: f32, pts: &[Pt]) {
        if pts.len() >= 2 {
            let v = verts(pts);
            unsafe { XPLMLineStripWithWidth(color(c), width, v.as_ptr(), v.len() as c_int) }
        }
    }
    fn outline(&mut self, c: Rgba, width: f32, pts: &[Pt]) {
        if pts.len() >= 2 {
            let v = verts(pts);
            unsafe { XPLMLineLoopWithWidth(color(c), width, v.as_ptr(), v.len() as c_int) }
        }
    }
    fn text(&mut self, c: Rgba, size: f32, x: f32, y: f32, s: &str, just: Just) {
        if self.font.is_null() {
            return;
        }
        let Ok(cs) = CString::new(s) else { return };
        let j = match just {
            Just::Left => XPLM_JUST_LEFT,
            Just::Center => XPLM_JUST_CENTER,
            Just::Right => XPLM_JUST_RIGHT,
        };
        unsafe { XPLMFontDrawString(self.font, color(c), size, x, y, cs.as_ptr(), j) }
    }
    fn push(&mut self) {
        unsafe { XPLMTransformPush() }
    }
    fn pop(&mut self) {
        unsafe { XPLMTransformPop() }
    }
    fn translate(&mut self, dx: f32, dy: f32) {
        unsafe { XPLMTransformTranslate(dx, dy) }
    }
    fn rotate(&mut self, cx: f32, cy: f32, deg: f32) {
        unsafe { XPLMTransformRotate(cx, cy, deg) }
    }
    fn mask_begin(&mut self) {
        unsafe {
            XPLMUseStencilMask(0, 0);
            XPLMClearStencilMask();
            XPLMBeginSetupStencilMask(1, 1);
        }
    }
    fn mask_end(&mut self) {
        unsafe { XPLMEndSetupStencilMask() }
    }
    fn mask_use(&mut self, on: bool) {
        unsafe {
            if on { XPLMUseStencilMask(1, 1) } else { XPLMUseStencilMask(0, 0) }
        }
    }
}
