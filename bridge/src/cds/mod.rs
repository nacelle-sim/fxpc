//! What the native cockpit displays share (CDS, the A380's control and display system): the display
//! units the plugin creates as cockpit devices, the colour palette and the flashing flags. No X-Plane
//! dependency, so the plugin (`plugin.rs`) and the display bench (`bin/display_bench/`) drive the same
//! units.
use crate::core::Core;
use crate::displays::{BatUnit, EwdUnit, FcuUnit, PfdCapt, SdUnit};
use crate::draw::Canvas;

pub mod colour;
mod flag;
pub mod seg;

pub use flag::{pulse_level, Flag, Pulse};

/// One display unit's content: a cockpit device the plugin creates, drawn each frame from the systems.
/// `overlays/models.toml [[screen]]` binds its id to an FBW screen; the gate (`plugin-host`) fails on a
/// unit whose id no screen binds.
pub trait Unit {
    /// Cockpit device id, e.g. "fxpc_pfd_capt".
    fn id(&self) -> &'static str;
    /// Device name X-Plane shows for it.
    fn name(&self) -> &'static str;
    /// Screen size in device px.
    fn size(&self) -> (f32, f32);
    /// One frame from the systems; `t` is the display clock in seconds (flags).
    fn draw(&mut self, cv: &mut dyn Canvas, core: &Core, t: f64);
    /// Appended to the plugin's frame 1 and 600 log line for this device.
    fn log_detail(&self) -> String {
        String::new()
    }
}

/// Every display unit, in the order the plugin creates them.
pub fn units(core: &Core) -> Vec<Box<dyn Unit>> {
    vec![Box::new(PfdCapt::new(core)), Box::new(EwdUnit::new(core)), Box::new(SdUnit::new(core)),
         Box::new(BatUnit::new(core)), Box::new(FcuUnit::new(core))]
}
