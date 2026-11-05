//! The FCU device's inputs (`fcu/`): the two EFIS CPs' baro setting and unit, navaid selectors, ANN LT test and
//! bus power. FBW's FCU (C++, not ported) owns all of them on the aircraft; until it is ported:
//! - the baro setting is the PFD's source, `A32NX_FCU_LEFT/RIGHT_EIS_BARO_HPA` fed from X-Plane's pilot and
//!   copilot settings (`overlays/systems.toml [arinc_from_sim]`, nacelle-sim 2026-10-13), STD from X-Plane's flag
//!   (`STD_REFS`); the QNH preset has no source and stays hidden;
//! - the unit and the navaid selectors are the glue's L:vars (`A32NX_FCU_EFIS_L/R_BARO_IS_INHG`,
//!   `_NAVAID_1/2_MODE`, `overlays/systems.toml display_refs`), as are the ANN LT switch's;
//! - the channels' power is FBW's: the captain's channel on the DC ESS bus 108PH, the F/O's on DC 2
//!   (`FlyByWireInterface.cpp:2371-2372`), through `fcu::ChannelPower`.
//! A selector the glue does not publish reads as unit hPa and navaid off, the ANN switch as not testing.
use super::{arinc, raw, sim, STD_REFS};
use crate::cds::Unit;
use crate::core::Core;
use crate::draw::Canvas;
use crate::fcu::efis::{EfisCp, Navaid};
use crate::fcu::{Fcu, FcuInput, H, W};

const ANN_REF: &str = "fxpc/lvar/A32NX_OVHD_INTLT_ANN";
/// Per side (L, R): the unit selector and the two navaid selectors, the glue's L:vars.
const UNIT_REFS: [&str; 2] = ["fxpc/lvar/A32NX_FCU_EFIS_L_BARO_IS_INHG", "fxpc/lvar/A32NX_FCU_EFIS_R_BARO_IS_INHG"];
const NAVAID_REFS: [[&str; 2]; 2] = [
    ["fxpc/lvar/A32NX_FCU_EFIS_L_NAVAID_1_MODE", "fxpc/lvar/A32NX_FCU_EFIS_L_NAVAID_2_MODE"],
    ["fxpc/lvar/A32NX_FCU_EFIS_R_NAVAID_1_MODE", "fxpc/lvar/A32NX_FCU_EFIS_R_NAVAID_2_MODE"],
];

pub struct FcuSource {
    /// The ARINC words with the setting in hPa, captain and F/O.
    baro: [Option<usize>; 2],
    /// The buses that power the channels: DC ESS (108PH) and DC 2.
    bus: [Option<usize>; 2],
}

impl FcuSource {
    pub fn new(core: &Core) -> Self {
        let ix = |n: &str| core.registry.lvar_index(n);
        Self {
            baro: [ix("A32NX_FCU_LEFT_EIS_BARO_HPA"), ix("A32NX_FCU_RIGHT_EIS_BARO_HPA")],
            bus: [ix("A32NX_ELEC_108PH_BUS_IS_POWERED"), ix("A32NX_ELEC_DC_2_BUS_IS_POWERED")],
        }
    }

    pub fn read(&self, core: &Core) -> FcuInput {
        let test = sim(core, ANN_REF).is_some_and(|v| v < 0.5);
        let efis = std::array::from_fn(|k| EfisCp {
            powered: raw(core, self.bus[k]).is_some_and(|v| v > 0.5),
            test,
            std: sim(core, STD_REFS[k]).is_some_and(|v| v > 0.5),
            qnh_hpa: arinc(core, self.baro[k]),
            inhg: sim(core, UNIT_REFS[k]).is_some_and(|v| v > 0.5),
            preset_hpa: None,
            navaid: NAVAID_REFS[k].map(|r| sim(core, r).map_or(Navaid::Off, Navaid::from_var)),
        });
        FcuInput { efis }
    }
}

/// The FCU render target as a cockpit device: `fxpc_fcu` on the `FCU` screen (overlays/models.toml).
pub struct FcuUnit {
    src: FcuSource,
    fcu: Fcu,
}

impl FcuUnit {
    pub fn new(core: &Core) -> Self {
        Self { src: FcuSource::new(core), fcu: Fcu::default() }
    }
}

impl Unit for FcuUnit {
    fn id(&self) -> &'static str {
        "fxpc_fcu"
    }
    fn name(&self) -> &'static str {
        "FXPC AFS CP and EFIS CP windows"
    }
    fn size(&self) -> (f32, f32) {
        (W, H)
    }
    /// The self-test runs on simulation time, like BAT's refresh, so a paused sim holds it and the gate host's
    /// fast frames step it.
    fn draw(&mut self, cv: &mut dyn Canvas, core: &Core, _t: f64) {
        let inp = self.src.read(core);
        self.fcu.draw(cv, &inp, core.sim_time);
    }
    fn log_detail(&self) -> String {
        format!(", EFIS CPs active {} {}", self.fcu.active(0), self.fcu.active(1))
    }
}
