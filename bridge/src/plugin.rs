//! The X-Plane plugin around the systems core.
//!
//! - Every L:var the A380 systems register is published as a writable dataref `fxpc/lvar/<name>`
//!   (int, float and double accessors) owned by this plugin. The factory's XLua glue finds these
//!   instead of creating them (tools/fxpc/glue.py), so each L:var has exactly one owner.
//! - Each flight loop samples the A:vars from their datarefs (overlays/systems.toml, shipped next to
//!   the plugin) and steps the systems by the flight-time delta (zero while paused).
//! - Status: `fxpc/systems/running` (1 while stepping), `fxpc/systems/tick_ms`, `fxpc/systems/start_state`.
//! - A panic inside FBW's code is caught, logged to Log.txt and stops the systems; X-Plane keeps running.
//! - Cockpit displays drawn natively (Panel Graphics, `pfd.rs`): the captain PFD is the cockpit device
//!   `fxpc_pfd_capt`, fed from FBW's IR 1 (IR 2 for CHECK ATT).
//! - Trace (`[trace]` in systems.toml): watched values logged on change, L:var writes from other
//!   plugins (the glue's commands), and summaries of how many L:vars other plugins read, so one
//!   Log.txt shows where a cockpit chain breaks (sim run 5: lamps dark, cause not in the log).
use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::{c_char, c_float, c_int, c_void, CStr, CString};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::ptr::null_mut;
use std::time::{Duration, Instant};

use systems::shared::arinc429::Arinc429Word;
use systems::simulation::StartState;

use crate::core::{start_state_from_name, Config, Core, TraceConfig};
use crate::pfd::{Pfd, PfdInput, H as PFD_H, W as PFD_W};
use crate::pg::*;
use crate::xplm::*;

struct Plugin {
    config: Config,
    core: Core,
    readers: HashMap<String, Option<Reader>>,
    lvar_names: Vec<String>,
    refs: Vec<XPLMDataRef>,
    frames: u64,
    last_flight_time: Option<f64>,
    tick_ms: f32,
    started: bool,
    running: bool,
    trace: Option<Trace>,
    displays: Displays,
}

/// The native displays: devices, font, and the systems variables they read.
struct Displays {
    t0: Instant,
    font: XPLMFontHandle,
    pfd_dev: XPLMAvionicsID,
    pfd: Pfd,
    pfd_frames: u64,
    /// IR 1 pitch, roll, lateral acceleration; IR 2 pitch, roll (indices into the L:var registry).
    ir: [Option<usize>; 5],
}

impl Displays {
    fn new(core: &Core) -> Self {
        let ix = |n: &str| core.registry.lvar_index(n);
        Self {
            t0: Instant::now(),
            font: null_mut(),
            pfd_dev: null_mut(),
            pfd: Pfd::default(),
            pfd_frames: 0,
            ir: [ix("A32NX_ADIRS_IR_1_PITCH"), ix("A32NX_ADIRS_IR_1_ROLL"), ix("A32NX_ADIRS_IR_1_BODY_LATERAL_ACC"),
                 ix("A32NX_ADIRS_IR_2_PITCH"), ix("A32NX_ADIRS_IR_2_ROLL")],
        }
    }
}

/// An ARINC 429 word from FBW's systems (f64 carrying the f32 value and the sign status), if its
/// status is normal operation.
fn arinc(core: &Core, i: Option<usize>) -> Option<f32> {
    let v = core.registry.lvars.get(i?)?.value;
    let w = Arinc429Word::<f64>::from(v);
    w.is_normal_operation().then(|| w.value() as f32)
}

fn pfd_input(core: &Core, d: &Displays) -> PfdInput {
    let att = |p, r| Some((arinc(core, p)?, arinc(core, r)?));
    PfdInput {
        time: d.t0.elapsed().as_secs_f64(),
        attitude: att(d.ir[0], d.ir[1]),
        other_attitude: att(d.ir[3], d.ir[4]),
        lat_acc_g: arinc(core, d.ir[2]),
    }
}

thread_local! {
    static STATE: RefCell<Option<Plugin>> = const { RefCell::new(None) };
    static CONFIG: RefCell<Option<Config>> = const { RefCell::new(None) };
    static EXTERNAL: RefCell<External> = RefCell::new(External::default());
}

/// What other plugins did through our L:var datarefs (filled by the accessors).
#[derive(Default)]
struct External {
    on: bool,
    read: Vec<bool>,
    writes: u64,
    changed: Vec<(usize, f64, f64)>,
}

enum Source {
    Lvar(usize),
    Ref(Option<Reader>),
}

struct Watch {
    name: String,
    source: Source,
    last: Option<String>,
}

impl Watch {
    fn new(name: &str, core: &Core) -> Self {
        let bare = name.strip_prefix("fxpc/lvar/").unwrap_or(name);
        let source = match core.registry.lvar_index(bare) {
            Some(i) => Source::Lvar(i),
            None if name.contains('/') => Source::Ref(Reader::find(name)),
            None => Source::Ref(Reader::find(&format!("fxpc/lvar/{name}"))),
        };
        Self { name: name.to_owned(), source, last: None }
    }

    fn value(&self, core: &Core) -> Option<f64> {
        match &self.source {
            Source::Lvar(i) => core.registry.lvars.get(*i).map(|l| l.value),
            Source::Ref(r) => r.as_ref().and_then(|r| r.get(None)),
        }
    }

    /// The value as logged: a number, or the text of a string dataref (the glue's last Lua error).
    fn shown(&self, core: &Core) -> String {
        if let Source::Ref(Some(r)) = &self.source {
            if let Some(t) = r.get_text() {
                return format!("{t:?}");
            }
        }
        fmt(self.value(core))
    }
}

fn fmt(v: Option<f64>) -> String {
    match v {
        None => "n/a".to_owned(),
        Some(v) if v.fract() == 0.0 && v.abs() < 1e9 => format!("{v:.0}"),
        Some(v) => format!("{v:.3}"),
    }
}

/// Seconds of flight time after stepping starts at which a summary line is written.
const SUMMARY_AT: [f64; 6] = [5.0, 30.0, 120.0, 300.0, 900.0, 1800.0];

struct Trace {
    watch: Vec<Watch>,
    summary: Vec<Watch>,
    lines: usize,
    max_lines: usize,
    start: Option<f64>,
    next_summary: usize,
    writes_per_lvar: HashMap<usize, u32>,
}

impl Trace {
    fn new(cfg: &TraceConfig, core: &Core) -> Option<Self> {
        if cfg.max_lines == 0 {
            return None;
        }
        let mut t = Self {
            watch: cfg.watch.iter().map(|n| Watch::new(n, core)).collect(),
            summary: cfg.summary.iter().map(|n| Watch::new(n, core)).collect(),
            lines: 0,
            max_lines: cfg.max_lines,
            start: None,
            next_summary: 0,
            writes_per_lvar: HashMap::new(),
        };
        let missing: Vec<&str> = t.watch.iter().chain(&t.summary)
            .filter(|w| matches!(w.source, Source::Ref(None))).map(|w| w.name.as_str()).collect();
        let own = t.watch.iter().chain(&t.summary).filter(|w| matches!(w.source, Source::Lvar(_))).count();
        t.line(&format!(
            "trace on: {} watched, {} in summaries ({} owned here, {} datarefs of other plugins){}",
            t.watch.len(), t.summary.len(), own, t.watch.len() + t.summary.len() - own - missing.len(),
            if missing.is_empty() { String::new() } else { format!("; not found: {}", missing.join(", ")) }));
        Some(t)
    }

    fn line(&mut self, msg: &str) {
        if self.lines < self.max_lines {
            log(&format!("trace {msg}"));
        } else if self.lines == self.max_lines {
            log("trace: line limit reached, no more trace lines");
        }
        self.lines += 1;
    }

    fn frame(&mut self, now: f64, core: &Core, tick_ms: f32) {
        let t0 = *self.start.get_or_insert(now);
        let t = now - t0;
        let changed = EXTERNAL.with(|e| e.try_borrow_mut().map(|mut e| std::mem::take(&mut e.changed)).unwrap_or_default());
        for (i, old, new) in changed {
            let n = {
                let n = self.writes_per_lvar.entry(i).or_insert(0);
                *n += 1;
                *n
            };
            if n <= 10 {
                let name = core.registry.lvars.get(i).map(|l| l.name.as_str()).unwrap_or("?").to_owned();
                self.line(&format!("t={t:.1} s: another plugin wrote {name} {} -> {}{}", fmt(Some(old)), fmt(Some(new)),
                                   if n == 10 { " (further writes counted only)" } else { "" }));
            }
        }
        let mut msgs = vec![];
        for w in &mut self.watch {
            let v = Some(w.shown(core));
            if v != w.last {
                msgs.push(match &w.last {
                    None => format!("t={t:.1} s: {} = {}", w.name, v.as_deref().unwrap_or("")),
                    Some(old) => format!("t={t:.1} s: {} {} -> {}", w.name, old, v.as_deref().unwrap_or("")),
                });
                w.last = v;
            }
        }
        for m in msgs {
            self.line(&m);
        }
        if self.next_summary < SUMMARY_AT.len() && t >= SUMMARY_AT[self.next_summary] {
            self.next_summary += 1;
            let (read, writes) = EXTERNAL.with(|e| e.try_borrow().map(|e| (e.read.iter().filter(|r| **r).count(), e.writes)).unwrap_or((0, 0)));
            let values: Vec<String> = self.summary.iter().chain(&self.watch).map(|w| format!("{}={}", w.name, w.shown(core))).collect();
            self.line(&format!(
                "t={t:.0} s summary: other plugins read {read} of {} L:vars and wrote {writes} times; tick {tick_ms:.2} ms; {}",
                core.registry.lvars.len(), values.join(" ")));
        }
    }
}

fn guard<T: Default>(what: &str, f: impl FnOnce() -> T) -> T {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(v) => v,
        Err(_) => {
            log(&format!("panic in {what}; systems stopped"));
            STATE.with(|s| {
                if let Ok(mut s) = s.try_borrow_mut() {
                    if let Some(p) = s.as_mut() {
                        p.running = false;
                    }
                }
            });
            T::default()
        }
    }
}

impl Plugin {
    fn reader(&mut self, name: &str) -> Option<&Reader> {
        if !self.readers.contains_key(name) {
            let r = Reader::find(name);
            if r.is_none() {
                log(&format!("dataref not found, A:var keeps its stand-in value: {name}"));
            }
            self.readers.insert(name.to_owned(), r);
        }
        self.readers.get(name).and_then(|r| r.as_ref())
    }

    fn read(&mut self, name: &str, index: Option<usize>) -> Option<f64> {
        self.reader(name).and_then(|r| r.get(index))
    }

    /// Start state from the sim, as MSFS hands FBW one at flight start (`A32NX_START_STATE`).
    fn sim_start_state(&mut self) -> StartState {
        if let Some(s) = start_state_from_name(&self.config.bridge.start_state) {
            return s;
        }
        let on_ground = self.read("sim/flightmodel/failures/onground_any", None).unwrap_or(1.0) > 0.5;
        let running = self.read("sim/flightmodel/engine/ENGN_running", Some(0)).unwrap_or(0.0) > 0.5;
        match (on_ground, running) {
            (true, false) => StartState::Apron,
            (true, true) => StartState::Taxi,
            (false, _) => StartState::Cruise,
        }
    }

    fn frame(&mut self, _elapsed: f32) {
        self.frames += 1;
        if !self.started {
            let ready_ref = self.config.bridge.ready_ref.clone();
            if self.frames < 2 || self.read(&ready_ref, None).unwrap_or(0.0) <= 0.0 {
                return;
            }
            self.started = true;
            // Datarefs describing the flight are settled by now; rebuild if the state differs.
            let state = self.sim_start_state();
            if state != self.core.start_state {
                let core = Core::new(&self.config, state);
                let same = core.registry.lvars.len() == self.lvar_names.len()
                    && core.registry.lvars.iter().zip(&self.lvar_names).all(|(a, b)| &a.name == b);
                if same {
                    self.core = core;
                } else {
                    log("rebuilt systems registered different variables; keeping the first build");
                }
            }
            log(&format!("start state {:?}; stepping (after {} frames)", self.core.start_state, self.frames));
            self.running = true;
            self.trace = Trace::new(&self.config.trace, &self.core);
            EXTERNAL.with(|e| *e.borrow_mut() = External { on: self.trace.is_some(), ..External::default() });
        }
        if !self.running {
            return;
        }
        let paused = self.read("sim/time/paused", None).unwrap_or(0.0) > 0.5;
        let now = self.read("sim/time/total_flight_time_sec", None).unwrap_or(0.0);
        if let Some(t) = self.trace.as_mut() {
            t.frame(now, &self.core, self.tick_ms);
        }
        let delta = match self.last_flight_time {
            Some(t) if !paused && now > t => now - t,
            _ => 0.0,
        };
        self.last_flight_time = Some(now);
        if delta <= 0.0 {
            return;
        }
        let t0 = Instant::now();
        // Sample A:vars first (needs &mut self for the reader cache), then step.
        let mut sampled: HashMap<(String, Option<usize>), f64> = HashMap::new();
        for (name, index) in self.core.datarefs() {
            if let Some(v) = self.read(&name, index) {
                sampled.insert((name, index), v);
            }
        }
        self.core.tick(Duration::from_secs_f64(delta), &mut |name, index| {
            sampled.get(&(name.to_owned(), index)).copied()
        });
        self.tick_ms = t0.elapsed().as_secs_f32() * 1000.0;
    }
}

// ---- dataref accessors (refcon = L:var index) -------------------------------------------------
/// Non-finite values (FBW writes NaN for e.g. TR currents with no voltage) read as 0: X-Plane
/// consumers such as OBJ8 animations have no use for NaN.
fn lvar_get(refcon: *mut c_void) -> f64 {
    EXTERNAL.with(|e| {
        if let Ok(mut e) = e.try_borrow_mut() {
            let i = refcon as usize;
            if e.on {
                if e.read.len() <= i {
                    e.read.resize(i + 1, false);
                }
                e.read[i] = true;
            }
        }
    });
    STATE.with(|s| {
        s.try_borrow()
            .ok()
            .and_then(|p| p.as_ref().and_then(|p| p.core.registry.lvars.get(refcon as usize).map(|l| l.value)))
            .filter(|v| v.is_finite())
            .unwrap_or(0.0)
    })
}

fn lvar_set(refcon: *mut c_void, v: f64) {
    STATE.with(|s| {
        if let Ok(mut p) = s.try_borrow_mut() {
            if let Some(l) = p.as_mut().and_then(|p| p.core.registry.lvars.get_mut(refcon as usize)) {
                let old = l.value;
                l.value = v;
                EXTERNAL.with(|e| {
                    if let Ok(mut e) = e.try_borrow_mut() {
                        if e.on {
                            e.writes += 1;
                            if old != v && e.changed.len() < 1000 {
                                e.changed.push((refcon as usize, old, v));
                            }
                        }
                    }
                });
            }
        }
    })
}

unsafe extern "C" fn get_d(r: *mut c_void) -> f64 {
    guard("dataref read", || lvar_get(r))
}
unsafe extern "C" fn get_f(r: *mut c_void) -> c_float {
    guard("dataref read", || lvar_get(r) as c_float)
}
unsafe extern "C" fn get_i(r: *mut c_void) -> c_int {
    guard("dataref read", || lvar_get(r).round() as c_int)
}
unsafe extern "C" fn set_d(r: *mut c_void, v: f64) {
    guard("dataref write", || lvar_set(r, v))
}
unsafe extern "C" fn set_f(r: *mut c_void, v: c_float) {
    guard("dataref write", || lvar_set(r, v as f64))
}
unsafe extern "C" fn set_i(r: *mut c_void, v: c_int) {
    guard("dataref write", || lvar_set(r, v as f64))
}

const STATUS_RUNNING: usize = 0;
const STATUS_TICK_MS: usize = 1;
const STATUS_START: usize = 2;

fn status(which: usize) -> f64 {
    STATE.with(|s| {
        s.try_borrow()
            .ok()
            .and_then(|p| {
                p.as_ref().map(|p| match which {
                    STATUS_RUNNING => p.running as i32 as f64,
                    STATUS_TICK_MS => p.tick_ms as f64,
                    _ => f64::from(p.core.start_state),
                })
            })
            .unwrap_or(0.0)
    })
}

unsafe extern "C" fn status_i(r: *mut c_void) -> c_int {
    guard("status read", || status(r as usize).round() as c_int)
}
unsafe extern "C" fn status_f(r: *mut c_void) -> c_float {
    guard("status read", || status(r as usize) as c_float)
}

fn register(name: &str, writable: bool, refcon: usize, status_ref: bool) -> XPLMDataRef {
    let Ok(c) = CString::new(name) else { return null_mut() };
    let r = refcon as *mut c_void;
    unsafe {
        if status_ref {
            XPLMRegisterDataAccessor(
                c.as_ptr(), XPLM_TYPE_INT | XPLM_TYPE_FLOAT, 0,
                Some(status_i), None, Some(status_f), None, None, None,
                None, None, None, None, None, None, r, r,
            )
        } else {
            XPLMRegisterDataAccessor(
                c.as_ptr(), XPLM_TYPE_INT | XPLM_TYPE_FLOAT | XPLM_TYPE_DOUBLE, writable as c_int,
                Some(get_i), Some(set_i), Some(get_f), Some(set_f), Some(get_d), Some(set_d),
                None, None, None, None, None, None, r, r,
            )
        }
    }
}

unsafe extern "C" fn pfd_draw(_refcon: *mut c_void) {
    guard("PFD draw", || {
        STATE.with(|s| {
            let Ok(mut p) = s.try_borrow_mut() else { return };
            let Some(p) = p.as_mut() else { return };
            let inp = pfd_input(&p.core, &p.displays);
            let d = &mut p.displays;
            d.pfd_frames += 1;
            if d.pfd_frames == 1 || d.pfd_frames == 600 {
                log(&format!("PFD (fxpc_pfd_capt): frame {}, bound={}, attitude {:?}", d.pfd_frames,
                             unsafe { XPLMIsAvionicsBound(d.pfd_dev) }, inp.attitude));
            }
            let mut cv = XplmCanvas { font: d.font };
            d.pfd.draw(&mut cv, &inp);
        })
    })
}

/// Full brightness for now; DU power from FBW's electrical model comes later.
unsafe extern "C" fn display_brightness(_rheo: c_float, _ambient: c_float, _bus: c_float, _refcon: *mut c_void) -> c_float {
    1.0
}

fn create_displays(d: &mut Displays) {
    let mut path = vec![0 as c_char; 1024];
    unsafe { XPLMGetSystemPath(path.as_mut_ptr()) };
    let root = unsafe { CStr::from_ptr(path.as_ptr()) }.to_string_lossy().into_owned();
    // B612 is the cockpit font (docs/10 §3); X-Plane ships B612 Mono [measured: Resources/fonts].
    let face = PathBuf::from(&root).join("Resources").join("fonts").join("B612Mono-Regular.ttf");
    unsafe {
        d.font = XPLMCreateFont(XPLM_CHARSET_ASCII);
        let ok = CString::new(face.to_string_lossy().into_owned()).map(|c| XPLMFontAddFace(d.font, c.as_ptr())).unwrap_or(0);
        if ok == 0 {
            log(&format!("PFD font not loaded: {}", face.display()));
        }
    }
    let id = CString::new("fxpc_pfd_capt").unwrap_or_default();
    let name = CString::new("FXPC captain PFD").unwrap_or_default();
    let mut params = XPLMCreateAvionics_t {
        structSize: std::mem::size_of::<XPLMCreateAvionics_t>() as c_int,
        screenWidth: PFD_W as c_int,
        screenHeight: PFD_H as c_int,
        bezelWidth: PFD_W as c_int,
        bezelHeight: PFD_H as c_int,
        screenOffsetX: 0,
        screenOffsetY: 0,
        drawOnDemand: 0,
        bezelDrawCallback: None,
        drawCallback: Some(pfd_draw),
        bezelClickCallback: None,
        bezelRightClickCallback: None,
        bezelScrollCallback: None,
        bezelCursorCallback: None,
        screenTouchCallback: None,
        screenRightTouchCallback: None,
        screenScrollCallback: None,
        screenCursorCallback: None,
        keyboardCallback: None,
        brightnessCallback: Some(display_brightness),
        deviceID: id.as_ptr(),
        deviceName: name.as_ptr(),
        refcon: null_mut(),
        contentType: XPLM_WINDOW_CONTENT_TYPE_PANEL_GRAPHICS,
        windowWithChrome: 0,
        browserLoadFinishedFunc: None,
        browserLoadErrorFunc: None,
    };
    d.pfd_dev = unsafe { XPLMCreateAvionicsEx(&mut params) };
    if d.pfd_dev.is_null() {
        log("PFD device fxpc_pfd_capt not created");
    } else {
        // X-Plane restores a device's popup from Output/preferences/Miscellaneous.prf; keep it closed.
        unsafe { XPLMSetAvionicsPopupVisible(d.pfd_dev, 0) };
        log("PFD device fxpc_pfd_capt created (768 x 1024, Panel Graphics)");
    }
}

unsafe extern "C" fn flight_loop(elapsed: c_float, _: c_float, _: c_int, _: *mut c_void) -> c_float {
    guard("flight loop", || {
        STATE.with(|s| {
            if let Ok(mut p) = s.try_borrow_mut() {
                if let Some(p) = p.as_mut() {
                    p.frame(elapsed);
                }
            }
        })
    });
    -1.0
}

fn plugin_dir() -> Option<PathBuf> {
    let mut buf = vec![0 as c_char; 2048];
    unsafe { XPLMGetPluginInfo(XPLMGetMyID(), null_mut(), buf.as_mut_ptr(), null_mut(), null_mut()) };
    let path = unsafe { CStr::from_ptr(buf.as_ptr()) }.to_string_lossy().into_owned();
    // <aircraft>/plugins/fxpc_systems/lin_x64/fxpc_systems.xpl -> <aircraft>/plugins/fxpc_systems
    PathBuf::from(path).parent()?.parent().map(PathBuf::from)
}

fn copy_out(dst: *mut c_char, s: &str) {
    let b = s.as_bytes();
    let n = b.len().min(255);
    unsafe {
        std::ptr::copy_nonoverlapping(b.as_ptr() as *const c_char, dst, n);
        *dst.add(n) = 0;
    }
}

#[no_mangle]
pub unsafe extern "C" fn XPluginStart(name: *mut c_char, sig: *mut c_char, desc: *mut c_char) -> c_int {
    copy_out(name, "FXPC A380 systems");
    copy_out(sig, "fxpc.a380x.systems");
    copy_out(desc, "FlyByWire A380X Rust systems (GPLv3, (c) FlyByWire Simulations) in X-Plane");
    std::panic::set_hook(Box::new(|info| {
        log(&format!("PANIC: {info}"));
        let bt = std::backtrace::Backtrace::force_capture().to_string();
        let frames: Vec<&str> = bt.lines().filter(|l| l.contains("systems::") || l.contains("a380_systems::")).take(12).collect();
        log(&format!("PANIC backtrace (FBW frames): {}", frames.join(" | ")));
    }));
    if let Ok(f) = CString::new("XPLM_USE_NATIVE_PATHS") {
        XPLMEnableFeature(f.as_ptr(), 1);
    }
    guard("start", || {
        let Some(dir) = plugin_dir() else {
            log("cannot locate the plugin folder; systems disabled");
            return;
        };
        let path = dir.join("systems.toml");
        match std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|t| Config::parse(&t)) {
            Ok(c) => CONFIG.with(|s| *s.borrow_mut() = Some(c)),
            Err(e) => log(&format!("{}: {e}; systems disabled", path.display())),
        }
    });
    1
}

#[no_mangle]
pub unsafe extern "C" fn XPluginEnable() -> c_int {
    guard("enable", || {
        let Some(config) = CONFIG.with(|c| c.borrow().clone()) else { return };
        let t0 = Instant::now();
        let first = start_state_from_name(&config.bridge.start_state).unwrap_or(StartState::Apron);
        let core = Core::new(&config, first);
        let lvar_names: Vec<String> = core.registry.lvars.iter().map(|l| l.name.clone()).collect();
        let mapped = core.registry.avars.iter().filter(|(_, s, _)| s.dataref.is_some()).count();
        let mut refs = vec![];
        for (i, n) in lvar_names.iter().enumerate() {
            refs.push(register(&format!("fxpc/lvar/{n}"), true, i, false));
        }
        refs.push(register("fxpc/systems/running", false, STATUS_RUNNING, true));
        refs.push(register("fxpc/systems/tick_ms", false, STATUS_TICK_MS, true));
        refs.push(register("fxpc/systems/start_state", false, STATUS_START, true));
        log(&format!(
            "FlyByWire A380 systems built in {:.0} ms: {} L:vars published as fxpc/lvar/*, {} A:vars ({} from datarefs, {} stand-ins)",
            t0.elapsed().as_secs_f64() * 1000.0,
            lvar_names.len(),
            core.registry.avars.len(),
            mapped,
            core.registry.avars.len() - mapped
        ));
        let displays = Displays::new(&core);
        STATE.with(|s| {
            *s.borrow_mut() = Some(Plugin {
                config,
                core,
                readers: HashMap::new(),
                lvar_names,
                refs,
                frames: 0,
                last_flight_time: None,
                tick_ms: 0.0,
                started: false,
                running: false,
                trace: None,
                displays,
            })
        });
        XPLMRegisterFlightLoopCallback(Some(flight_loop), -1.0, null_mut());
        // Devices are created once STATE holds the plugin: X-Plane may call the draw callback at once.
        let mut d = STATE.with(|s| s.borrow_mut().as_mut().map(|p| std::mem::replace(&mut p.displays, Displays::new(&p.core))));
        if let Some(d) = d.as_mut() {
            create_displays(d);
        }
        STATE.with(|s| {
            if let (Some(p), Some(d)) = (s.borrow_mut().as_mut(), d) {
                p.displays = d;
            }
        });
    });
    1
}

#[no_mangle]
pub unsafe extern "C" fn XPluginDisable() {
    XPLMUnregisterFlightLoopCallback(Some(flight_loop), null_mut());
    let p = STATE.with(|s| s.borrow_mut().take());
    if let Some(p) = p {
        if !p.displays.pfd_dev.is_null() {
            XPLMDestroyAvionics(p.displays.pfd_dev);
        }
        if !p.displays.font.is_null() {
            XPLMDestroyFont(p.displays.font);
        }
        for r in p.refs {
            if !r.is_null() {
                XPLMUnregisterDataAccessor(r);
            }
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn XPluginStop() {}

#[no_mangle]
pub unsafe extern "C" fn XPluginReceiveMessage(_from: c_int, _msg: c_int, _param: *mut c_void) {}
