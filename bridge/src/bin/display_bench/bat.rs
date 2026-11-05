//! The BAT voltage display on the bench: its manual inputs, and the plugin's own display unit for systems mode.
use fxpc_systems::bat::{lights_test, Bat, BatInput, Selected, H, W};
use fxpc_systems::cds::Unit;
use fxpc_systems::core::Core;
use fxpc_systems::displays::BatUnit;
use fxpc_systems::draw::Canvas;

use super::{slider, toggle, Control, Screen, Values};

const G_BAT: &str = "BAT selector and voltage";
const G_TEST: &str = "ANN LT test";

/// Defaults: BAT 1 at 28.2 V (the p1773 figure shows 26.8 V). The voltage sweeps so the one-digit-at-a-time
/// refresh shows live.
const BAT_CONTROLS: &[Control] = &[
    Control { default: 3.0, ..slider("selector", "BAT selector (0 ESS, 1 APU, 2 OFF, 3 BAT 1, 4 BAT 2; outside 0-4 reads OFF)",
                                     G_BAT, -1.0, 5.0, 1.0, 0.0) },
    Control { default: 28.2, ..slider("volts", "Voltage of the selected battery (V)", G_BAT, 0.0, 32.0, 0.1, 3.0) },
    toggle("dc2", "DC 2 bus powered (the test needs it)", G_TEST, true),
    Control { default: 1.0, ..slider("ann", "ANN LT switch (0 TEST, 1 BRT, 2 DIM)", G_TEST, 0.0, 2.0, 1.0, 0.0) },
];

#[derive(Default)]
pub struct BatScreen {
    manual: Bat,
    /// The plugin's own display unit, fed by the systems run.
    unit: Option<BatUnit>,
}

impl Screen for BatScreen {
    fn id(&self) -> &'static str {
        "bat"
    }
    fn name(&self) -> &'static str {
        "BAT voltage (fxpc_bat)"
    }
    fn size(&self) -> (f32, f32) {
        (W, H)
    }
    fn controls(&self) -> &'static [Control] {
        BAT_CONTROLS
    }
    fn draw_manual(&mut self, cv: &mut dyn Canvas, t: f64, v: &Values) {
        let selected = Selected::from_knob(v.get("selector") as f64);
        let inp = BatInput {
            selected,
            volts: if selected == Selected::Off { 0.0 } else { v.get("volts") },
            test: lights_test(v.get("ann") as f64, v.on("dc2")),
        };
        self.manual.draw(cv, &inp, t);
    }
    fn draw_systems(&mut self, cv: &mut dyn Canvas, t: f64, core: &Core) {
        self.unit.get_or_insert_with(|| BatUnit::new(core)).draw(cv, core, t);
    }
    fn reset_systems(&mut self, core: &Core) {
        self.unit = Some(BatUnit::new(core));
    }
}
