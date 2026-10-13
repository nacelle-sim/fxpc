//! The few XPLM functions the bridge uses, declared from the X-Plane SDK 4.3.0 C headers
//! (`xplane-sdk/CHeaders/XPLM`, BSD-style license). On Linux the symbols stay undefined and X-Plane
//! resolves them when it loads the plugin (`xplane-sdk/README.txt:24-27`).
#![allow(non_snake_case, dead_code)]
use std::ffi::{c_char, c_float, c_int, c_void, CString};

pub type XPLMDataRef = *mut c_void;
pub type XPLMPluginID = c_int;

// XPLMDataAccess.h:141-162
pub const XPLM_TYPE_INT: c_int = 1;
pub const XPLM_TYPE_FLOAT: c_int = 2;
pub const XPLM_TYPE_DOUBLE: c_int = 4;
pub const XPLM_TYPE_FLOAT_ARRAY: c_int = 8;
pub const XPLM_TYPE_INT_ARRAY: c_int = 16;
pub const XPLM_TYPE_DATA: c_int = 32;

// XPLMPlugin.h:194, 212
pub const XPLM_MSG_PLANE_LOADED: c_int = 102;
pub const XPLM_MSG_PLANE_UNLOADED: c_int = 106;

pub type GetI = Option<unsafe extern "C" fn(*mut c_void) -> c_int>;
pub type SetI = Option<unsafe extern "C" fn(*mut c_void, c_int)>;
pub type GetF = Option<unsafe extern "C" fn(*mut c_void) -> c_float>;
pub type SetF = Option<unsafe extern "C" fn(*mut c_void, c_float)>;
pub type GetD = Option<unsafe extern "C" fn(*mut c_void) -> f64>;
pub type SetD = Option<unsafe extern "C" fn(*mut c_void, f64)>;
pub type GetVI = Option<unsafe extern "C" fn(*mut c_void, *mut c_int, c_int, c_int) -> c_int>;
pub type SetVI = Option<unsafe extern "C" fn(*mut c_void, *mut c_int, c_int, c_int)>;
pub type GetVF = Option<unsafe extern "C" fn(*mut c_void, *mut c_float, c_int, c_int) -> c_int>;
pub type SetVF = Option<unsafe extern "C" fn(*mut c_void, *mut c_float, c_int, c_int)>;
pub type GetB = Option<unsafe extern "C" fn(*mut c_void, *mut c_void, c_int, c_int) -> c_int>;
pub type SetB = Option<unsafe extern "C" fn(*mut c_void, *mut c_void, c_int, c_int)>;
pub type FlightLoop = Option<unsafe extern "C" fn(c_float, c_float, c_int, *mut c_void) -> c_float>;

extern "C" {
    pub fn XPLMDebugString(inString: *const c_char);
    pub fn XPLMGetMyID() -> XPLMPluginID;
    pub fn XPLMGetPluginInfo(
        inPlugin: XPLMPluginID,
        outName: *mut c_char,
        outFilePath: *mut c_char,
        outSignature: *mut c_char,
        outDescription: *mut c_char,
    );
    pub fn XPLMEnableFeature(inFeature: *const c_char, inEnable: c_int);
    pub fn XPLMGetSystemPath(outSystemPath: *mut c_char); // XPLMUtilities.h:95

    pub fn XPLMFindDataRef(inDataRefName: *const c_char) -> XPLMDataRef;
    pub fn XPLMGetDataRefTypes(inDataRef: XPLMDataRef) -> c_int;
    pub fn XPLMGetDatai(inDataRef: XPLMDataRef) -> c_int;
    pub fn XPLMGetDataf(inDataRef: XPLMDataRef) -> c_float;
    pub fn XPLMGetDatad(inDataRef: XPLMDataRef) -> f64;
    pub fn XPLMGetDatavi(inDataRef: XPLMDataRef, outValues: *mut c_int, inOffset: c_int, inMax: c_int) -> c_int;
    pub fn XPLMGetDatavf(inDataRef: XPLMDataRef, outValues: *mut c_float, inOffset: c_int, inMax: c_int) -> c_int;
    pub fn XPLMGetDatab(inDataRef: XPLMDataRef, outValue: *mut c_void, inOffset: c_int, inMaxBytes: c_int) -> c_int;
    pub fn XPLMRegisterDataAccessor(
        inDataName: *const c_char,
        inDataType: c_int,
        inIsWritable: c_int,
        inReadInt: GetI,
        inWriteInt: SetI,
        inReadFloat: GetF,
        inWriteFloat: SetF,
        inReadDouble: GetD,
        inWriteDouble: SetD,
        inReadIntArray: GetVI,
        inWriteIntArray: SetVI,
        inReadFloatArray: GetVF,
        inWriteFloatArray: SetVF,
        inReadData: GetB,
        inWriteData: SetB,
        inReadRefcon: *mut c_void,
        inWriteRefcon: *mut c_void,
    ) -> XPLMDataRef;
    pub fn XPLMUnregisterDataAccessor(inDataRef: XPLMDataRef);

    pub fn XPLMRegisterFlightLoopCallback(inFlightLoop: FlightLoop, inInterval: c_float, inRefcon: *mut c_void);
    pub fn XPLMUnregisterFlightLoopCallback(inFlightLoop: FlightLoop, inRefcon: *mut c_void);
}

/// Write one line to X-Plane's Log.txt.
pub fn log(msg: &str) {
    if let Ok(s) = CString::new(format!("FXPC systems: {msg}\n")) {
        unsafe { XPLMDebugString(s.as_ptr()) }
    }
}

/// Read a dataref (scalar or one array element) as f64, whatever its type.
pub struct Reader {
    pub dref: XPLMDataRef,
    pub types: c_int,
}

impl Reader {
    pub fn find(name: &str) -> Option<Self> {
        let c = CString::new(name).ok()?;
        let dref = unsafe { XPLMFindDataRef(c.as_ptr()) };
        if dref.is_null() {
            return None;
        }
        let types = unsafe { XPLMGetDataRefTypes(dref) };
        Some(Self { dref, types })
    }

    /// A byte-array dataref (XLua's "string" datarefs) as text, up to its first NUL; None if not one.
    pub fn get_text(&self) -> Option<String> {
        if self.types & XPLM_TYPE_DATA == 0 || self.types & (XPLM_TYPE_INT | XPLM_TYPE_FLOAT | XPLM_TYPE_DOUBLE) != 0 {
            return None;
        }
        let mut buf = vec![0u8; 512];
        let n = unsafe { XPLMGetDatab(self.dref, buf.as_mut_ptr() as *mut c_void, 0, buf.len() as c_int) };
        buf.truncate(n.clamp(0, 512) as usize);
        if let Some(z) = buf.iter().position(|b| *b == 0) {
            buf.truncate(z);
        }
        Some(String::from_utf8_lossy(&buf).into_owned())
    }

    pub fn get(&self, index: Option<usize>) -> Option<f64> {
        unsafe {
            match index {
                None if self.types & XPLM_TYPE_DOUBLE != 0 => Some(XPLMGetDatad(self.dref)),
                None if self.types & XPLM_TYPE_FLOAT != 0 => Some(XPLMGetDataf(self.dref) as f64),
                None if self.types & XPLM_TYPE_INT != 0 => Some(XPLMGetDatai(self.dref) as f64),
                Some(i) if self.types & XPLM_TYPE_FLOAT_ARRAY != 0 => {
                    let mut v: c_float = 0.0;
                    (XPLMGetDatavf(self.dref, &mut v, i as c_int, 1) == 1).then_some(v as f64)
                }
                Some(i) if self.types & XPLM_TYPE_INT_ARRAY != 0 => {
                    let mut v: c_int = 0;
                    (XPLMGetDatavi(self.dref, &mut v, i as c_int, 1) == 1).then_some(v as f64)
                }
                _ => None,
            }
        }
    }
}
