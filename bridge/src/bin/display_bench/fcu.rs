//! The FCU device on the bench: manual inputs for both EFIS CPs, and the plugin's own display unit for systems mode.
use fxpc_systems::cds::Unit;
use fxpc_systems::core::Core;
use fxpc_systems::displays::FcuUnit;
use fxpc_systems::draw::Canvas;
use fxpc_systems::fcu::efis::{EfisCp, Navaid};
use fxpc_systems::fcu::{Fcu, FcuInput, H, W};

use super::{slider, toggle, Control, Screen, Values};

const G_TEST: &str = "ANN LT test";

/// Defaults: both CPs powered on QNH 1 024 hPa as the QTR p2539 figure shows (QNH 1 024), navaids off.
const FCU_CONTROLS: &[Control] = &[
    Control { default: 1.0, ..slider("ann", "ANN LT switch (0 TEST, 1 BRT, 2 DIM)", G_TEST, 0.0, 2.0, 1.0, 0.0) },
    toggle("c_power", "Captain: FCU channel powered (the 4 s self-test runs after power-up)", "Captain EFIS CP", true),
    Control { default: 1024.0, ..slider("c_hpa", "Captain: QNH setting (hPa; 745-1 100)", "Captain EFIS CP", 700.0, 1150.0, 1.0, 0.0) },
    toggle("c_std", "Captain: STD selected", "Captain EFIS CP", false),
    toggle("c_inhg", "Captain: unit inHg (else hPa)", "Captain EFIS CP", false),
    Control { default: 0.0, ..slider("c_preset", "Captain: small number at the top right in hPa: the preset in STD, p2538 shows it in QNH too (0 hidden)", "Captain EFIS CP", 0.0, 1100.0, 1.0, 0.0) },
    Control { default: 0.0, ..slider("c_nav1", "Captain: navaid 1 (0 off, 1 ADF, 2 VOR)", "Captain EFIS CP", 0.0, 2.0, 1.0, 0.0) },
    Control { default: 0.0, ..slider("c_nav2", "Captain: navaid 2 (0 off, 1 ADF, 2 VOR)", "Captain EFIS CP", 0.0, 2.0, 1.0, 0.0) },
    toggle("f_power", "F/O: FCU channel powered (the 4 s self-test runs after power-up)", "F/O EFIS CP", true),
    Control { default: 1024.0, ..slider("f_hpa", "F/O: QNH setting (hPa; 745-1 100)", "F/O EFIS CP", 700.0, 1150.0, 1.0, 0.0) },
    toggle("f_std", "F/O: STD selected", "F/O EFIS CP", false),
    toggle("f_inhg", "F/O: unit inHg (else hPa)", "F/O EFIS CP", false),
    Control { default: 0.0, ..slider("f_preset", "F/O: QNH preset in hPa, shown in STD (0 none)", "F/O EFIS CP", 0.0, 1100.0, 1.0, 0.0) },
    Control { default: 0.0, ..slider("f_nav1", "F/O: navaid 1 (0 off, 1 ADF, 2 VOR)", "F/O EFIS CP", 0.0, 2.0, 1.0, 0.0) },
    Control { default: 0.0, ..slider("f_nav2", "F/O: navaid 2 (0 off, 1 ADF, 2 VOR)", "F/O EFIS CP", 0.0, 2.0, 1.0, 0.0) },
];

fn efis(v: &Values, p: &str) -> EfisCp {
    let preset = v.get(&format!("{p}preset"));
    EfisCp {
        powered: v.on(&format!("{p}power")),
        test: v.get("ann") < 0.5,
        std: v.on(&format!("{p}std")),
        qnh_hpa: Some(v.get(&format!("{p}hpa"))),
        inhg: v.on(&format!("{p}inhg")),
        preset_hpa: (preset > 0.0).then_some(preset),
        navaid: ["nav1", "nav2"].map(|n| Navaid::from_var(v.get(&format!("{p}{n}")) as f64)),
    }
}

#[derive(Default)]
pub struct FcuScreen {
    manual: Fcu,
    /// The plugin's own display unit, fed by the systems run.
    unit: Option<FcuUnit>,
}

impl Screen for FcuScreen {
    fn id(&self) -> &'static str {
        "fcu"
    }
    fn name(&self) -> &'static str {
        "AFS CP and EFIS CP windows (fxpc_fcu)"
    }
    fn size(&self) -> (f32, f32) {
        (W, H)
    }
    fn controls(&self) -> &'static [Control] {
        FCU_CONTROLS
    }
    fn draw_manual(&mut self, cv: &mut dyn Canvas, t: f64, v: &Values) {
        let inp = FcuInput { efis: [efis(v, "c_"), efis(v, "f_")] };
        self.manual.draw(cv, &inp, t);
    }
    fn draw_systems(&mut self, cv: &mut dyn Canvas, t: f64, core: &Core) {
        self.unit.get_or_insert_with(|| FcuUnit::new(core)).draw(cv, core, t);
    }
    fn reset_systems(&mut self, core: &Core) {
        self.unit = Some(FcuUnit::new(core));
    }
}
