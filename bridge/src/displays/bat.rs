//! The BAT voltage display's inputs (`bat.rs`): the selected battery's potential from FBW's batteries
//! (`A32NX_ELEC_BAT_n_POTENTIAL`, n = 1 BAT 1, 2 BAT 2, 3 ESS, 4 APU: `a380_systems/src/electrical/
//! direct_current.rs:78-85`), DC 2's power for the ANN LT test (FBW `BatDisplay.tsx:14`), and the two cockpit
//! switches, which are the glue's L:vars (not in the systems' list; overlays/systems.toml `display_refs`): the
//! BAT selector (`A380X_OVHD_ELEC_BAT_SELECTOR_KNOB`) and the ANN LT switch (`A32NX_OVHD_INTLT_ANN`).
//! A selector the glue does not publish reads as OFF and an ANN switch it does not publish as not testing:
//! FBW's MSFS would read an unset L:var as 0, which is ESS and TEST [inferred: a display that stays at 88.8
//! without the glue would hide the voltage].
use super::{raw, sim};
use crate::bat::{lights_test, Bat, BatInput, Selected, H, W};
use crate::cds::Unit;
use crate::core::Core;
use crate::draw::Canvas;

const SELECTOR_REF: &str = "fxpc/lvar/A380X_OVHD_ELEC_BAT_SELECTOR_KNOB";
const ANN_REF: &str = "fxpc/lvar/A32NX_OVHD_INTLT_ANN";

pub struct BatSource {
    /// `A32NX_ELEC_BAT_n_POTENTIAL`, n = 1-4.
    potential: [Option<usize>; 4],
    dc2: Option<usize>,
}

impl BatSource {
    pub fn new(core: &Core) -> Self {
        let ix = |n: &str| core.registry.lvar_index(n);
        Self {
            potential: std::array::from_fn(|k| ix(&format!("A32NX_ELEC_BAT_{}_POTENTIAL", k + 1))),
            dc2: ix("A32NX_ELEC_DC_2_BUS_IS_POWERED"),
        }
    }

    pub fn read(&self, core: &Core) -> BatInput {
        let selected = sim(core, SELECTOR_REF).map_or(Selected::Off, Selected::from_knob);
        // FBW writes NaN for some electrical values without power (see `plugin.rs`, lvar_get).
        let volts = selected.number().and_then(|n| raw(core, self.potential[n - 1])).filter(|v| v.is_finite());
        let dc2 = raw(core, self.dc2).is_some_and(|v| v > 0.5);
        BatInput { selected, volts: volts.unwrap_or(0.0) as f32, test: lights_test(sim(core, ANN_REF).unwrap_or(1.0), dc2) }
    }
}

/// The BAT voltage display as a cockpit device: `fxpc_bat` on the `BAT` screen (overlays/models.toml).
pub struct BatUnit {
    src: BatSource,
    bat: Bat,
}

impl BatUnit {
    pub fn new(core: &Core) -> Self {
        Self { src: BatSource::new(core), bat: Bat::default() }
    }
}

impl Unit for BatUnit {
    fn id(&self) -> &'static str {
        "fxpc_bat"
    }
    fn name(&self) -> &'static str {
        "FXPC BAT voltage"
    }
    fn size(&self) -> (f32, f32) {
        (W, H)
    }
    /// The refresh runs on simulation time, as FBW's own FIXME wants (`BatDisplay.tsx:52`: "this should
    /// probably use simulation time, not deltaTime"): a paused sim holds the digits, and the gate host, whose
    /// frames take microseconds of wall time, steps them.
    fn draw(&mut self, cv: &mut dyn Canvas, core: &Core, _t: f64) {
        let inp = self.src.read(core);
        self.bat.draw(cv, &inp, core.sim_time);
    }
}
