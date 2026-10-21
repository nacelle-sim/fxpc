//! Thrust limits and idle N1 of FlyByWire's A380X FADEC, translated from C++ to Rust.
//!
//! Copyright (c) 2023-2024 FlyByWire Simulations; translation (c) 2026 FXPC. SPDX-License-Identifier: GPL-3.0.
//! Sources (PORTABLE, docs/10 row 8), at upstream 0a808f0:
//! - `fbw-a380x/src/wasm/fadec_a380x/src/Fadec/ThrustLimits_A380X.hpp` (`limits`, `finder`, `bleedTotal`,
//!   `limitN1`);
//! - `fbw-a380x/src/wasm/fadec_a380x/src/Fadec/Table1502_A380X.hpp` (`iCN3`, `iCN1`);
//! - `fbw-a380x/src/wasm/fadec_a380x/src/Fadec/EngineControl_A380X.cpp` (`updateThrustLimits`: the TO/GA
//!   blend and the MCT/TOGA adaptation; `generateIdleParameters`: idle N1);
//! - `fbw-common/src/wasm/fadec_common/src/Fadec.cpp` (`interpolate`, `cas2mach`) and `EngineRatios.hpp`
//!   (`theta`, `theta2`).
//!
//! Changes: Rust; the A/THR-dependent parts of `updateThrustLimits` are left out (the FLX latch while the
//! levers sit in FLX/MCT, and CLB capped by FLX after a FLEX takeoff), because FBW's A/THR is not ported.
//! FBW models the Trent 972, so these N1 values are the Trent's.

/// Altitude (ft), corner point and limit point (deg C), CN1 flat, CN1 last, CN1 flex (%), per row;
/// rows 0-20 TO, 21-41 GA, 42-58 CLB, 59-71 MCT (`ThrustLimits_A380X::limits`).
const LIMITS: [[f64; 6]; 72] = [
    // TO
    [-2000.0, 48.000, 55.000, 81.351, 79.370, 61.535],
    [-1000.0, 46.000, 55.000, 82.605, 80.120, 62.105],
    [0.0, 44.000, 55.000, 83.832, 80.776, 62.655],
    [500.0, 42.000, 52.000, 84.210, 81.618, 62.655],
    [1000.0, 42.000, 52.000, 84.579, 81.712, 62.655],
    [2000.0, 40.000, 50.000, 85.594, 82.720, 62.655],
    [3000.0, 36.000, 48.000, 86.657, 83.167, 61.960],
    [4000.0, 32.000, 46.000, 87.452, 83.332, 61.206],
    [5000.0, 29.000, 44.000, 88.833, 84.166, 61.206],
    [6000.0, 25.000, 42.000, 90.232, 84.815, 61.206],
    [7000.0, 21.000, 40.000, 91.711, 85.565, 61.258],
    [8000.0, 17.000, 38.000, 93.247, 86.225, 61.777],
    [9000.0, 15.000, 36.000, 94.031, 86.889, 60.968],
    [10000.0, 13.000, 34.000, 94.957, 88.044, 60.935],
    [11000.0, 12.000, 32.000, 95.295, 88.526, 59.955],
    [12000.0, 11.000, 30.000, 95.568, 88.818, 58.677],
    [13000.0, 10.000, 28.000, 95.355, 88.819, 59.323],
    [14000.0, 10.000, 26.000, 95.372, 89.311, 59.965],
    [15000.0, 8.000, 24.000, 95.686, 89.907, 58.723],
    [16000.0, 5.000, 22.000, 96.160, 89.816, 57.189],
    [16600.0, 5.000, 22.000, 96.560, 89.816, 57.189],
    // GA
    [-2000.0, 47.751, 54.681, 84.117, 81.901, 63.498],
    [-1000.0, 45.771, 54.681, 85.255, 82.461, 63.920],
    [0.0, 43.791, 54.681, 86.411, 83.021, 64.397],
    [500.0, 42.801, 52.701, 86.978, 83.740, 64.401],
    [1000.0, 41.811, 52.701, 87.568, 83.928, 64.525],
    [2000.0, 38.841, 50.721, 88.753, 84.935, 64.489],
    [3000.0, 36.861, 48.741, 89.930, 85.290, 63.364],
    [4000.0, 32.901, 46.761, 91.004, 85.836, 62.875],
    [5000.0, 28.941, 44.781, 92.198, 86.293, 62.614],
    [6000.0, 24.981, 42.801, 93.253, 86.563, 62.290],
    [7000.0, 21.022, 40.821, 94.273, 86.835, 61.952],
    [8000.0, 17.062, 38.841, 94.919, 87.301, 62.714],
    [9000.0, 15.082, 36.861, 95.365, 87.676, 61.692],
    [10000.0, 13.102, 34.881, 95.914, 88.150, 60.906],
    [11000.0, 12.112, 32.901, 96.392, 88.627, 59.770],
    [12000.0, 11.122, 30.921, 96.640, 89.206, 58.933],
    [13000.0, 10.132, 28.941, 96.516, 89.789, 60.503],
    [14000.0, 9.142, 26.961, 96.516, 90.475, 62.072],
    [15000.0, 9.142, 24.981, 96.623, 90.677, 59.333],
    [16000.0, 7.162, 23.001, 96.845, 90.783, 58.045],
    [16600.0, 5.182, 21.022, 97.366, 91.384, 58.642],
    // CLB
    [-2000.0, 30.800, 56.870, 80.280, 72.000, 0.000],
    [2000.0, 20.990, 48.157, 82.580, 74.159, 0.000],
    [5000.0, 16.139, 43.216, 84.642, 75.737, 0.000],
    [8000.0, 7.342, 38.170, 86.835, 77.338, 0.000],
    [10000.0, 4.051, 34.518, 88.183, 77.999, 0.000],
    [10000.1, 4.051, 34.518, 87.453, 77.353, 0.000],
    [12000.0, 0.760, 30.865, 88.303, 78.660, 0.000],
    [15000.0, -4.859, 25.039, 89.748, 79.816, 0.000],
    [17000.0, -9.934, 19.813, 90.668, 80.895, 0.000],
    [20000.0, -15.822, 13.676, 92.106, 81.894, 0.000],
    [24000.0, -22.750, 6.371, 94.588, 83.543, 0.000],
    [27000.0, -29.105, -0.304, 96.203, 85.358, 0.000],
    [29314.0, -32.049, -3.377, 96.820, 85.906, 0.000],
    [31000.0, -34.980, -6.452, 98.568, 86.909, 0.000],
    [35000.0, -45.679, -17.150, 100.977, 89.570, 0.000],
    [39000.0, -45.679, -17.150, 103.085, 90.377, 0.000],
    [41500.0, -45.679, -17.150, 104.509, 91.476, 0.000],
    // MCT
    [-1000.0, 26.995, 54.356, 82.465, 74.086, 0.000],
    [3000.0, 18.170, 45.437, 86.271, 77.802, 0.000],
    [7000.0, 9.230, 40.266, 89.128, 79.604, 0.000],
    [11000.0, 4.019, 31.046, 92.194, 82.712, 0.000],
    [15000.0, -5.226, 21.649, 95.954, 85.622, 0.000],
    [17000.0, -9.913, 20.702, 97.520, 85.816, 0.000],
    [20000.0, -15.129, 15.321, 99.263, 86.770, 0.000],
    [22000.0, -19.947, 10.382, 98.977, 86.661, 0.000],
    [25000.0, -25.397, 4.731, 99.424, 86.623, 0.000],
    [27000.0, -30.369, -0.391, 99.730, 87.711, 0.000],
    [31000.0, -36.806, -7.165, 101.958, 89.534, 0.000],
    [35000.0, -43.628, -14.384, 103.375, 90.095, 0.000],
    [39000.0, -47.286, -18.508, 104.234, 91.663, 0.000],
];

/// CN3, corrected N1 at Mach 0.2 (low and high bound, equal) and corrected N1 at Mach 0.9
/// (`Table1502_A380X::table1502`).
const TABLE_1502: [[f64; 4]; 13] = [
    [16.012, 0.000, 0.000, 17.000],
    [19.355, 1.6253, 1.6253, 17.345],
    [22.874, 2.1385, 2.1385, 18.127],
    [50.147, 10.949, 10.949, 26.627],
    [60.000, 16.299, 16.299, 33.728],
    [67.742, 22.240, 22.240, 40.082],
    [73.021, 26.877, 26.877, 43.854],
    [78.299, 35.047, 35.047, 48.899],
    [81.642, 43.625, 43.625, 53.557],
    [85.337, 63.107, 63.107, 63.107],
    [87.977, 74.757, 74.757, 74.757],
    [97.800, 97.200, 97.200, 97.200],
    [118.000, 115.347, 115.347, 115.347],
];

/// The FADEC's limit types (`limitN1` `type`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rating {
    Takeoff = 0,
    GoAround = 1,
    Climb = 2,
    MaxContinuous = 3,
}

/// Air data and bleed demands the limits depend on.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Conditions {
    /// Pressure altitude (ft).
    pub pressure_altitude_ft: f64,
    /// Static air temperature (deg C).
    pub ambient_temp_c: f64,
    /// Static pressure (hPa).
    pub ambient_pressure_hpa: f64,
    pub mach: f64,
    /// Packs on, nacelle anti-ice and wing anti-ice in use.
    pub packs: bool,
    pub nacelle_anti_ice: bool,
    pub wing_anti_ice: bool,
}

/// N1 limits (%) as FBW's FADEC writes them (`A32NX_AUTOTHRUST_THRUST_LIMIT_*`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ThrustLimits {
    pub idle: f64,
    pub toga: f64,
    /// 0 without a FLEX temperature.
    pub flex: f64,
    pub clb: f64,
    pub mct: f64,
}

/// `Fadec::interpolate`: linear, clamped to the end values.
fn interpolate(x: f64, x0: f64, x1: f64, y0: f64, y1: f64) -> f64 {
    if x0 == x1 || x < x0 {
        return y0;
    }
    if x > x1 {
        return y1;
    }
    (y0 * (x1 - x) + y1 * (x - x0)) / (x1 - x0)
}

/// `Fadec::cas2mach`: Mach for a CAS (kt) at a static pressure (hPa).
fn cas2mach(cas: f64, ambient_pressure: f64) -> f64 {
    let k = 2188648.141;
    let delta = ambient_pressure / 1013.0;
    ((5.0 * (((cas.powi(2) / k + 1.0).powf(3.5) * (1.0 / delta)) - (1.0 / delta) + 1.0).powf(0.285714286)) - 5.0).sqrt()
}

/// `EngineRatios::theta`.
fn theta(ambient_temp: f64) -> f64 {
    (273.15 + ambient_temp) / 288.15
}

/// `EngineRatios::theta2`.
fn theta2(mach: f64, ambient_temp: f64) -> f64 {
    theta(ambient_temp) * (1.0 + 0.2 * mach.powi(2))
}

/// `ThrustLimits_A380X::finder`: the first row at or above `altitude`, from `index`.
fn finder(altitude: f64, mut index: usize) -> usize {
    while altitude >= LIMITS[index][0] {
        index += 1;
    }
    index
}

/// `ThrustLimits_A380X::bleedTotal`: the N1 derating for packs, nacelle and wing anti-ice.
fn bleed_total(rating: Rating, altitude: f64, oat: f64, cp: f64, lp: f64, flex_temp: f64, c: &Conditions) -> f64 {
    let on = |b: bool| if b { 1.0 } else { 0.0 };
    let (packs, nai, wai) = (on(c.packs), on(c.nacelle_anti_ice), on(c.wing_anti_ice));
    if flex_temp > lp && (rating as u8) <= 1 {
        return packs * -0.6 + nai * -0.7 + wai * -0.7;
    }
    let (low, cold) = (altitude < 8000.0, oat < cp);
    let (n1_packs, n1_nai, n1_wai) = match (rating, low, cold) {
        (Rating::Takeoff, true, true) => (-0.4, -0.6, -0.7),
        (Rating::Takeoff, true, false) => (-0.5, -0.6, -0.7),
        (Rating::Takeoff, false, true) => (-0.6, -0.8, -0.8),
        (Rating::Takeoff, false, false) => (-0.7, -0.8, -0.8),
        (Rating::GoAround, true, _) => (-0.4, -0.6, -0.6),
        (Rating::GoAround, false, _) => (-0.6, -0.7, -0.8),
        (Rating::Climb, true, false) => (-0.2, -0.8, -0.4),
        (Rating::Climb, false, false) => (-0.3, -0.8, -0.4),
        (Rating::MaxContinuous, _, false) => (-0.6, -0.9, -1.2),
        // FBW's std::map has no entry for CLB/MCT below the corner point: `operator[]` inserts zeros.
        (Rating::Climb | Rating::MaxContinuous, _, true) => (0.0, 0.0, 0.0),
    };
    packs * n1_packs + nai * n1_nai + wai * n1_wai
}

/// `ThrustLimits_A380X::limitN1`: the N1 limit (%) of one rating; `flex_temp` 0 for none.
pub fn limit_n1(rating: Rating, altitude: f64, c: &Conditions, flex_temp: f64) -> f64 {
    let (row_min, row_max, mach) = match rating {
        Rating::Takeoff => (0, 20, 0.0),
        Rating::GoAround => (21, 41, 0.225),
        Rating::Climb => (42, 58, if altitude <= 10000.0 {
            cas2mach(250.0, c.ambient_pressure_hpa)
        } else {
            cas2mach(300.0, c.ambient_pressure_hpa).min(0.78)
        }),
        Rating::MaxContinuous => (59, 71, cas2mach(230.0, c.ambient_pressure_hpa)),
    };
    let (lo, hi) = if altitude <= LIMITS[row_min][0] {
        (row_min, row_min)
    } else if altitude >= LIMITS[row_max][0] {
        (row_max, row_max)
    } else {
        let hi = finder(altitude, row_min);
        (hi - 1, hi)
    };
    let col = |k: usize| interpolate(altitude, LIMITS[lo][0], LIMITS[hi][0], LIMITS[lo][k], LIMITS[hi][k]);
    let (cp, lp, cn1_flat, cn1_last, cn1_flex) = (col(1), col(2), col(3), col(4), col(5));
    let t = c.ambient_temp_c;
    let cn1 = if flex_temp > 0.0 && (rating as u8) <= 1 {
        if flex_temp <= cp {
            cn1_flat
        } else if flex_temp > lp {
            let m = (cn1_flex - cn1_last) / (100.0 - lp);
            m * flex_temp + (cn1_flex - m * 100.0)
        } else {
            let m = (cn1_last - cn1_flat) / (lp - cp);
            m * flex_temp + (cn1_last - m * lp)
        }
    } else if t <= cp {
        cn1_flat
    } else {
        let m = (cn1_last - cn1_flat) / (lp - cp);
        m * t + (cn1_last - m * lp)
    };
    cn1 * theta2(mach, t).sqrt() + bleed_total(rating, altitude, t, cp, lp, flex_temp, c)
}

/// `Table1502_A380X::iCN3`: expected corrected N3 at idle (%).
fn idle_cn3(pressure_altitude: f64, mach: f64) -> f64 {
    63.0 / (((288.15 - 1.98 * pressure_altitude / 1000.0) / 288.15).sqrt() * (1.0 + 0.2 * mach.powi(2)).sqrt())
}

/// `Table1502_A380X::iCN1`: expected corrected N1 at idle (%).
fn idle_cn1(pressure_altitude: f64, mach: f64) -> f64 {
    let cn3 = idle_cn3(pressure_altitude, mach);
    let mut i = 0;
    while i < 13 && TABLE_1502[i][0] <= cn3 {
        i += 1;
    }
    let i = i.clamp(1, 12); // FBW's loop would index outside the table below row 0 or past row 12
    let (lo, hi) = (TABLE_1502[i - 1], TABLE_1502[i]);
    let at_02 = interpolate(cn3, lo[0], hi[0], lo[1], hi[1]);
    let at_09 = interpolate(cn3, lo[0], hi[0], lo[3], hi[3]);
    interpolate(mach, 0.2, 0.9, at_02, at_09)
}

/// Idle N1 (%) (`generateIdleParameters`).
pub fn idle_n1(c: &Conditions) -> f64 {
    idle_cn1(c.pressure_altitude_ft, c.mach) * theta2(0.0, c.ambient_temp_c).sqrt()
}

/// The thrust limits FBW's FADEC writes each update (`updateThrustLimits`, without the A/THR-dependent
/// parts: see the module header). `flex_temp` in deg C, 0 for none.
pub fn thrust_limits(c: &Conditions, flex_temp: f64) -> ThrustLimits {
    let alt = c.pressure_altitude_ft;
    let to_alt = alt.min(16600.0);
    let to = limit_n1(Rating::Takeoff, to_alt, c, 0.0);
    let ga = limit_n1(Rating::GoAround, to_alt, c, 0.0);
    let (flex_to, flex_ga) = if flex_temp > 0.0 {
        (limit_n1(Rating::Takeoff, to_alt, c, flex_temp), limit_n1(Rating::GoAround, to_alt, c, flex_temp))
    } else {
        (0.0, 0.0)
    };
    let clb = limit_n1(Rating::Climb, alt, c, 0.0);
    let mut mct = limit_n1(Rating::MaxContinuous, alt, c, 0.0);
    // Transition between the TO and GA limits.
    let mach_low = ((c.mach - 0.04) / 0.04).clamp(0.0, 1.0);
    let flex = flex_to + (flex_ga - flex_to) * mach_low;
    let mut toga = to + (ga - to) * mach_low;
    // MCT and TOGA transitions.
    let mach_factor = ((c.mach - 0.37) / 0.05).clamp(0.0, 1.0);
    let alt_low = ((alt - 16600.0) / 500.0).clamp(0.0, 1.0);
    let alt_high = ((alt - 25000.0) / 500.0).clamp(0.0, 1.0);
    if alt >= 25000.0 {
        mct = clb.max(mct + (clb - mct) * alt_high);
        toga = mct;
    } else if mct > toga {
        mct = toga + (mct - toga) * (alt_low + mach_factor).min(1.0);
        toga = mct;
    } else {
        toga += (mct - toga) * (alt_low + mach_factor).min(1.0);
    }
    ThrustLimits { idle: idle_n1(c), toga, flex, clb, mct }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sea_level(temp: f64) -> Conditions {
        Conditions { pressure_altitude_ft: 0.0, ambient_temp_c: temp, ambient_pressure_hpa: 1013.0, ..Default::default() }
    }

    #[test]
    fn takeoff_limit_is_the_flat_rating_below_the_corner_point() {
        // TO row 2 (0 ft): CP 44 deg C, CN1 flat 83.832 %; at ISA (15 deg C) theta2 = 1.
        let n1 = limit_n1(Rating::Takeoff, 0.0, &sea_level(15.0), 0.0);
        assert!((n1 - 83.832).abs() < 1e-9, "{n1}");
    }

    #[test]
    fn takeoff_limit_falls_between_corner_and_limit_points() {
        // 50 deg C at 0 ft, between CP 44 and LP 55: on the line from 83.832 to 80.776, then sqrt(theta2).
        let c = sea_level(50.0);
        let cn1 = 80.776 + (83.832 - 80.776) * (55.0 - 50.0) / (55.0 - 44.0);
        let expect = cn1 * ((273.15 + 50.0) / 288.15_f64).sqrt();
        assert!((limit_n1(Rating::Takeoff, 0.0, &c, 0.0) - expect).abs() < 1e-9);
    }

    #[test]
    fn packs_derate_the_takeoff_limit() {
        let mut c = sea_level(15.0);
        c.packs = true;
        // TO, below 8000 ft, colder than the corner point: packs -0.4 % N1.
        assert!((limit_n1(Rating::Takeoff, 0.0, &c, 0.0) - (83.832 - 0.4)).abs() < 1e-9);
    }

    #[test]
    fn toga_is_mct_above_25000_ft_and_idle_is_below_toga() {
        let c = Conditions { pressure_altitude_ft: 35000.0, ambient_temp_c: -54.0, ambient_pressure_hpa: 238.4,
                             mach: 0.85, ..Default::default() };
        let l = thrust_limits(&c, 0.0);
        assert_eq!(l.toga, l.mct);
        assert!(l.mct >= l.clb);
        let ground = thrust_limits(&sea_level(15.0), 0.0);
        assert!(ground.idle > 10.0 && ground.idle < ground.toga, "{ground:?}");
    }
}
