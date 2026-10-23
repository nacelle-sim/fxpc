//! Engine oil quantity and pressure of FlyByWire's A380X FADEC, translated from C++ to Rust.
//!
//! Copyright (c) 2023-2024 FlyByWire Simulations; translation (c) 2026 FXPC. SPDX-License-Identifier: GPL-3.0.
//! Sources (PORTABLE, docs/10 row 8), at upstream 0a808f0:
//! - `fbw-a380x/src/wasm/fadec_a380x/src/Fadec/EngineControl_A380X.cpp` (`updateOil`: quantity and pressure;
//!   the initial oil total; the loop that updates oil outside the start and shutdown sequences, `:82-96`);
//! - `fbw-a380x/src/wasm/fadec_a380x/src/Fadec/Polynomials_A380X.hpp` (`oilGulpPct`, `oilPressure`);
//! - `EngineControl_A380X.h:71-74` (`MAX_OIL`, `MIN_OIL`, `FORCE_LB_TO_N`).
//!
//! Changes: Rust; FBW draws each engine's oil total at random between 17.0 and 20.0 qt when the FADEC starts
//! (`EngineControl_A380X.cpp:185-190`), here four fixed totals in that range so frames are reproducible. FBW
//! also holds the oil during the shutdown sequence; X-Plane has no such flag, so only a start holds it. FBW's
//! oil temperature model is not taken (its own FIXME, `:1072`, and it needs FBW's start sequence): the SD
//! shows X-Plane's oil temperature. FBW models the Trent 972, so these values are the Trent's. N3 is the
//! high-pressure spool, which FBW takes from the sim's N2 (`:78`).

use std::collections::HashMap;

use super::{XP_ENGINE, XP_N2, XP_STARTER, XP_THRUST};

/// Oil totals (qt) per engine, within FBW's `MIN_OIL`..`MAX_OIL` (170..200 tenths of a quart).
const TOTALS_QT: [f64; 4] = [18.4, 19.1, 17.6, 18.8];
/// Oil burnt, qt per second (`updateOil`: 0.00011111 x deltaTime).
const BURN_QT_S: f64 = 0.000_111_11;

/// The fraction of the oil total out of the tank at a thrust (N) (`Polynomial_A380X::oilGulpPct`).
pub fn gulp(thrust_n: f64) -> f64 {
    (20.196_884_8 - 1.227_030_2e-6 * thrust_n + 1.784_42e-10 * thrust_n * thrust_n) / 100.0
}

/// Oil pressure (PSI) at an N3 (%) (`Polynomial_A380X::oilPressure`).
pub fn pressure(n3: f64) -> f64 {
    -0.889_21 + 0.237_11 * n3 + 0.006_82 * n3 * n3
}

/// The four engines' oil tanks.
pub struct EngineOil {
    total: [f64; 4],
    /// Usable quantity in the tank (qt).
    pub qty: [f64; 4],
}

impl Default for EngineOil {
    fn default() -> Self {
        Self { total: TOTALS_QT, qty: TOTALS_QT.map(|t| t * (1.0 - gulp(0.0))) }
    }
}

impl EngineOil {
    /// One step: outside a start sequence each engine's quantity is its total less the oil gulped at its
    /// thrust, less the oil burnt (`updateOil`).
    pub fn step(&mut self, dt: f64, sim: &HashMap<String, f64>) {
        for e in 0..4 {
            let x = XP_ENGINE[e];
            if sim.get(XP_STARTER[x]).is_some_and(|&v| v > 0.5) {
                continue;
            }
            let thrust = sim.get(XP_THRUST[x]).copied().unwrap_or(0.0);
            let burn = BURN_QT_S * dt;
            self.qty[e] = self.total[e] * (1.0 - gulp(thrust)) - burn;
            self.total[e] -= burn;
        }
    }

    /// Oil pressure (PSI) of an engine, from X-Plane's high-pressure spool.
    pub fn pressure(&self, e: usize, sim: &HashMap<String, f64>) -> Option<f64> {
        sim.get(XP_N2[XP_ENGINE[e]]).map(|&n3| pressure(n3))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gulp_and_pressure_follow_fbw_polynomials() {
        assert!((gulp(0.0) - 0.201_968_848).abs() < 1e-12);
        // 300 kN (TOGA): about 36 % of the oil out of the tank.
        assert!((gulp(300_000.0) - 0.3589).abs() < 1e-3);
        assert!((pressure(93.8) - 81.357).abs() < 1e-3);
        assert!(pressure(0.0) < 0.0);
    }

    #[test]
    fn quantity_drops_with_thrust_and_burns_slowly() {
        let mut oil = EngineOil::default();
        let mut sim = HashMap::new();
        sim.insert(XP_THRUST[0].to_owned(), 300_000.0);
        oil.step(1.0, &sim);
        assert!((oil.qty[0] - 18.4 * (1.0 - gulp(300_000.0)) + BURN_QT_S).abs() < 1e-9);
        assert!((oil.qty[2] - 17.6 * (1.0 - gulp(0.0)) + BURN_QT_S).abs() < 1e-9);
        sim.insert(XP_STARTER[0].to_owned(), 1.0);
        let before = oil.qty[0];
        oil.step(1.0, &sim);
        assert_eq!(oil.qty[0], before, "frozen during a start");
    }
}
