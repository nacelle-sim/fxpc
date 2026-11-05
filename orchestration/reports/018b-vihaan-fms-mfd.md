# 018b — Vihaan's port (reference): the native FMS and MFD

Brief 018b, revision 1 | Model: gemini-3.8-flash-high | Date: 2026-11-04 | Vihaan HEAD: 98d4279f32894408f5917ca7157d05c42c35f8d3 | Upstream HEAD: 0a808f087932b8c46a022b9d98d35f04151a12a4

## 1. Crates

| Crate / Path | Purpose | Lines | Tests (`#[test]`) | Dependencies (`Cargo.toml`) | Role (Draws / Computes) | Citation |
|---|---|---|---|---|---|---|
| `crates/fms` | FlyByWire's flight management logic translated to Rust, without any simulator dependency | 7,482 | 44 | `serde`, `serde_json`, `fms_data` | Only computes (no drawing) | `Other-A380-Conversion/crates/fms/Cargo.toml:5,8-11` |
| `crates/fms_lnav` | LNAV geometry for the A380 FMS: legs, transitions, path vectors, guidance | 4,667 | 16 | `serde_json` | Only computes (guidance geometry; no drawing) | `Other-A380-Conversion/crates/fms_lnav/Cargo.toml:5,10-11` |
| `crates/fms_vnav` | FlyByWire's vertical guidance and predictions (fmgc vnav) translated to Rust, without any simulator dependency | 9,080 | 43 | None (`serde_json` in dev-dependencies) | Only computes (vertical guidance/profile; no drawing) | `Other-A380-Conversion/crates/fms_vnav/Cargo.toml:5,8-12` |
| `crates/fms_perf` | The A380X FMS performance and speeds logic: operating speeds, managed speed targets, take-off V speeds, weights and the flight phase manager | 3,384 | 51 | None (`serde_json` in dev-dependencies) | Only computes (speeds/perf logic; no drawing) | `Other-A380-Conversion/crates/fms_perf/Cargo.toml:5,11-12` |
| `crates/fms_data` | A380X FMS performance, fuel/load and approach data entry: entry ranges, defaults and invalidation rules | 1,726 | 20 | `serde` (`serde_json` in dev-dependencies) | Only computes (entry validation/storage; no drawing) | `Other-A380-Conversion/crates/fms_data/Cargo.toml:5,12-16` |
| `crates/fms_host` | The A380X FMS host on a worker thread: flight plans, LNAV/VNAV guidance, EFIS vectors and symbols, speeds and flight plan bus topics | 6,995 | 13 | `fms`, `fms_lnav`, `fms_vnav`, `fms_perf`, `fms_data`, `serde`, `serde_json` | Only computes (worker thread hosting FMS; no drawing) | `Other-A380-Conversion/crates/fms_host/Cargo.toml:5,14-21` |
| `crates/mfd_host` | The native A380X MFD: page models from the native FMS host and variables, UI state, and KCCU/keyboard input to FMS commands | 3,333 | 12 | `mfd_tree`, `mfd_native`, `mfd_pages_a`, `mfd_pages_b`, `mfd_pages_c`, `mfd_pages_d`, `fms`, `fms_data`, `fms_host` | Only computes (page models, input handling, serializes HTML string; does not render pixels) | `Other-A380-Conversion/crates/mfd_host/Cargo.toml:5,14-23` |
| `crates/mfd_native` | Evaluates CSS cascade on MFD trees and generates flattened HTML/CSS string markup for display | 454 | 3 | `mfd_tree`, `css_cascade`, `serde_json` | Only computes (CSS cascade calculation and HTML string generation; does not render pixels) | `Other-A380-Conversion/crates/mfd_native/Cargo.toml:7-11` |
| `crates/mfd_tree` | Tree data structure (`Node`, `Kid`, `Shape`) for MFD UI elements, styles, attributes, and SVG shapes | 158 | 3 | `serde`, `serde_json` | Only computes (data structures; no drawing) | `Other-A380-Conversion/crates/mfd_tree/Cargo.toml:6-8` |
| `crates/mfd_pages_a` | Pure functions from page model to `Node` tree reproducing FBW TSX DOM for shell and ACTIVE F-PLN | 1,575 | 0 | `mfd_tree`, `serde`, `serde_json` | Only computes (constructs UI Node tree; no drawing) | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-a.md:1-3`, `Other-A380-Conversion/crates/mfd_pages_a/Cargo.toml:8-11` |
| `crates/mfd_pages_b` | Pure functions from page model to `Node` tree reproducing FBW TSX DOM for INIT, FUEL & LOAD, PERF | 3,297 | 12 | `mfd_tree`, `serde`, `serde_json` | Only computes (constructs UI Node tree; no drawing) | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-b.md:1-3`, `Other-A380-Conversion/crates/mfd_pages_b/Cargo.toml:7-10` |
| `crates/mfd_pages_c` | Pure functions from page model to `Node` tree reproducing FBW TSX DOM for DATA, POSITION, SEC INDEX, WIND, VERT REV, revisions | 4,446 | 19 | `mfd_tree`, `mfd_pages_a` | Only computes (constructs UI Node tree; no drawing) | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-c.md:1-3`, `Other-A380-Conversion/crates/mfd_pages_c/Cargo.toml:6-9` |
| `crates/mfd_pages_d` | Native page trees for the A380X MFD ATCCOM, SURV and FCU BKUP pages | 1,747 | 0 | `mfd_tree`, `serde`, `serde_json` | Only computes (constructs UI Node tree; no drawing) | `Other-A380-Conversion/crates/mfd_pages_d/Cargo.toml:5,11-15` |
| `tools/fms_oracle/` | Python tooling and golden test scenarios to package MFD-only MSFS bundle and verify FMS outputs against JSON recordings | 59 | 0 | None (Python stdlib: `shutil`, `sys`, `pathlib`) | Only computes (offline Python testing/verification; no drawing) | `Other-A380-Conversion/tools/fms_oracle/make_pkg.py:1-4`, `Other-A380-Conversion/tools/fms_oracle/same.py:1-4` |

## 2. FBW sources cited

| Cited path | Citing file:line | Upstream path in `fbw-aircraft/` |
|---|---|---|
| `guidance/vnav/FlightModel.ts` | `Other-A380-Conversion/crates/fms_vnav/src/flight_model.rs:1` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/vnav/FlightModel.ts` |
| `guidance/vnav/EngineModel.ts` | `Other-A380-Conversion/crates/fms_vnav/src/engine.rs:1` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/vnav/EngineModel.ts` |
| `WindProfile.ts` | `Other-A380-Conversion/crates/fms_vnav/src/wind.rs:214` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/vnav/wind/WindProfile.ts` |
| `FlightPlanTrackProfile.ts` | `Other-A380-Conversion/crates/fms_vnav/src/wind.rs:214` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/vnav/wind/FlightPlanTrackProfile.ts` |
| `WindObserver.ts` | `Other-A380-Conversion/crates/fms_vnav/src/wind.rs:214` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/vnav/wind/WindObserver.ts` |
| `guidance/vnav/ConstraintReader.ts` | `Other-A380-Conversion/crates/fms_vnav/src/constraints.rs:1` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/vnav/ConstraintReader.ts` |
| `guidance/vnav/takeoff/TakeoffPathBuilder.ts` | `Other-A380-Conversion/crates/fms_vnav/src/takeoff.rs:1` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/vnav/takeoff/TakeoffPathBuilder.ts` |
| `guidance/vnav/VnavDriver.ts` | `Other-A380-Conversion/crates/fms_vnav/src/driver.rs:1` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/vnav/VnavDriver.ts` |
| `guidance/vnav/descent/ApproachPathBuilder.ts` | `Other-A380-Conversion/crates/fms_vnav/src/approach.rs:1` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/vnav/descent/ApproachPathBuilder.ts` |
| `BisectionMethod.ts` | `Other-A380-Conversion/crates/fms_vnav/src/approach.rs:1` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/vnav/BisectionMethod.ts` |
| `guidance/vnav/cruise/CruisePathBuilder.ts` | `Other-A380-Conversion/crates/fms_vnav/src/cruise.rs:1` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/vnav/cruise/CruisePathBuilder.ts` |
| `guidance/vnav/common.ts` | `Other-A380-Conversion/crates/fms_vnav/src/atmosphere.rs:1` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/vnav/common.ts` |
| `guidance/vnav/CostIndex.ts` | `Other-A380-Conversion/crates/fms_vnav/src/managed.rs:1` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/vnav/CostIndex.ts` |
| `FMC/fmgc.ts` | `Other-A380-Conversion/crates/fms_vnav/src/managed.rs:1` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/FMC/fmgc.ts` |
| `guidance/vnav/CruiseToDescentCoordinator.ts` | `Other-A380-Conversion/crates/fms_vnav/src/coordinator.rs:1` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/vnav/CruiseToDescentCoordinator.ts` |
| `descent/ProfileInterceptCalculator.ts` | `Other-A380-Conversion/crates/fms_vnav/src/coordinator.rs:1` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/vnav/descent/ProfileInterceptCalculator.ts` |
| `guidance/vnav/descent/AircraftToProfileRelation.ts` | `Other-A380-Conversion/crates/fms_vnav/src/guidance.rs:1` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/vnav/descent/AircraftToProfileRelation.ts` |
| `SpeedMargin.ts` | `Other-A380-Conversion/crates/fms_vnav/src/guidance.rs:1` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/vnav/descent/SpeedMargin.ts` |
| `TodGuidance.ts` | `Other-A380-Conversion/crates/fms_vnav/src/guidance.rs:1` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/vnav/descent/TodGuidance.ts` |
| `DescentGuidance.ts` | `Other-A380-Conversion/crates/fms_vnav/src/guidance.rs:2` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/vnav/descent/DescentGuidance.ts` |
| `LatchedDescentGuidance.ts` | `Other-A380-Conversion/crates/fms_vnav/src/guidance.rs:2` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/vnav/descent/LatchedDescentGuidance.ts` |
| `guidance/vnav/Predictions.ts` | `Other-A380-Conversion/crates/fms_vnav/src/predictions.rs:1` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/vnav/Predictions.ts` |
| `guidance/vnav/VerticalProfileManager.ts` | `Other-A380-Conversion/crates/fms_vnav/src/nd.rs:1` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/vnav/VerticalProfileManager.ts` |
| `shared/src/autopilot.ts` | `Other-A380-Conversion/crates/fms_vnav/src/modes.rs:1` | `fbw-aircraft/fbw-a380x/src/systems/shared/src/autopilot.ts` |
| `DescentStrategy.ts` | `Other-A380-Conversion/crates/fms_vnav/src/descent.rs:1` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/vnav/descent/DescentStrategy.ts` |
| `IdlePathBuilder.ts` | `Other-A380-Conversion/crates/fms_vnav/src/descent.rs:1` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/vnav/descent/IdlePathBuilder.ts` |
| `GeometricPathPlanner.ts` | `Other-A380-Conversion/crates/fms_vnav/src/descent.rs:2` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/vnav/descent/GeometricPathPlanner.ts` |
| `GeometricPathBuilder.ts` | `Other-A380-Conversion/crates/fms_vnav/src/descent.rs:2` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/vnav/descent/GeometricPathBuilder.ts` |
| `DescentPathBuilder.ts` | `Other-A380-Conversion/crates/fms_vnav/src/descent.rs:2` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/vnav/descent/DescentPathBuilder.ts` |
| `profile/TemporaryCheckpointSequence.ts` | `Other-A380-Conversion/crates/fms_vnav/src/descent.rs:2` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/vnav/profile/TemporaryCheckpointSequence.ts` |
| `guidance/vnav/climb/ClimbPathBuilder.ts` | `Other-A380-Conversion/crates/fms_vnav/src/climb.rs:1` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/vnav/climb/ClimbPathBuilder.ts` |
| `flightplanning/A380AircraftConfig.ts` | `Other-A380-Conversion/crates/fms_vnav/src/config.rs:1` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/flightplanning/A380AircraftConfig.ts` |
| `guidance/vnav/descent/TacticalDescentPathBuilder.ts` | `Other-A380-Conversion/crates/fms_vnav/src/tactical.rs:1` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/vnav/descent/TacticalDescentPathBuilder.ts` |
| `guidance/vnav/climb/ClimbStrategy.ts` | `Other-A380-Conversion/crates/fms_vnav/src/strategy.rs:1` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/vnav/climb/ClimbStrategy.ts` |
| `guidance/vnav/profile/BaseGeometryProfile.ts` | `Other-A380-Conversion/crates/fms_vnav/src/profile.rs:1` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/vnav/profile/BaseGeometryProfile.ts` |
| `NavGeometryProfile.ts` | `Other-A380-Conversion/crates/fms_vnav/src/profile.rs:1` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/vnav/profile/NavGeometryProfile.ts` |
| `VerticalProfileComputationParameters.ts` | `Other-A380-Conversion/crates/fms_vnav/src/profile.rs:2` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/vnav/VerticalProfileComputationParameters.ts` |
| `guidance/vnav/climb/SpeedProfile.ts` | `Other-A380-Conversion/crates/fms_vnav/src/speed_profile.rs:1` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/vnav/climb/SpeedProfile.ts` |
| `wtsdk.ts` | `Other-A380-Conversion/docs/superpowers/specs/2026-10-21-native-fms-mfd-design.md:20` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/wtsdk.ts` |
| `FlightManagementComputer.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-21-native-fms-mfd.md:64` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/FMC/FlightManagementComputer.ts` |
| `lnav/legs/IF.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-lnav.md:7` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/lnav/legs/IF.ts` |
| `lnav/legs/TF.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-lnav.md:7` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/lnav/legs/TF.ts` |
| `lnav/legs/DF.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-lnav.md:7` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/lnav/legs/DF.ts` |
| `lnav/legs/CF.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-lnav.md:7` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/lnav/legs/CF.ts` |
| `lnav/legs/RF.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-lnav.md:7` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/lnav/legs/RF.ts` |
| `lnav/legs/XF.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-lnav.md:7` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/lnav/legs/XF.ts` |
| `lnav/legs/Leg.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-lnav.md:7` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/lnav/legs/Leg.ts` |
| `lnav/transitions/FixedRadiusTransition.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-lnav.md:8` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/lnav/transitions/FixedRadiusTransition.ts` |
| `lnav/transitions/PathCaptureTransition.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-lnav.md:8` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/lnav/transitions/PathCaptureTransition.ts` |
| `utilss/CourseChange.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-lnav.md:8` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/lnav/transitions/utilss/CourseChange.ts` |
| `TransitionPicker.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-lnav.md:8` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/lnav/TransitionPicker.ts` |
| `Geometry.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-lnav.md:9` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/Geometry.ts` |
| `lnav/CommonGeometry.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-lnav.md:9` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/lnav/CommonGeometry.ts` |
| `lnav/PathVector.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-lnav.md:9` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/lnav/PathVector.ts` |
| `lnav/LnavDriver.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-lnav.md:10` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/lnav/LnavDriver.ts` |
| `lnav/HpathLaw.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-lnav.md:10` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/lnav/HpathLaw.ts` |
| `CI.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-lnav.md:19` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/lnav/legs/CI.ts` |
| `CourseCaptureTransition.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-lnav.md:19` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/lnav/transitions/CourseCaptureTransition.ts` |
| `FA.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-lnav.md:21` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/lnav/legs/FA.ts` |
| `FC.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-lnav.md:21` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/lnav/legs/FC.ts` |
| `FM.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-lnav.md:21` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/lnav/legs/FM.ts` |
| `CA.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-lnav.md:22` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/lnav/legs/CA.ts` |
| `CR.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-lnav.md:22` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/lnav/legs/CR.ts` |
| `GuidanceController.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-lnav.md:35` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/GuidanceController.ts` |
| `GeometryFactory.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-lnav.md:38` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/geometry/GeometryFactory.ts` |
| `flightplanning/data/wind.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-vnav.md:58` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/flightplanning/data/wind.ts` |
| `WindUtils.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-vnav.md:65` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/vnav/wind/WindUtils.ts` |
| `fbw-a380x/src/systems/shared/src/OperatingSpeeds.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-perf.md:7` | `fbw-aircraft/fbw-a380x/src/systems/shared/src/OperatingSpeeds.tsx` |
| `fbw-a380x/src/systems/shared/src/PerformanceConstants.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-perf.md:8` | `fbw-aircraft/fbw-a380x/src/systems/shared/src/PerformanceConstants.ts` |
| `OperatingAltitudes.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-perf.md:8` | `fbw-aircraft/fbw-a380x/src/systems/shared/src/OperatingAltitudes.tsx` |
| `flightphase.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-perf.md:8` | `fbw-aircraft/fbw-a380x/src/systems/shared/src/flightphase.ts` |
| `FmcAircraftInterface.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-perf.md:9` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/FMC/FmcAircraftInterface.ts` |
| `MfdFmsPerf.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-perf.md:12` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/pages/FMS/MfdFmsPerf.tsx` |
| `pages/common/DataEntryFormats.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-perf.md:12` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/pages/common/DataEntryFormats.tsx` |
| `FlightPhaseManager.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-perf.md:13` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/flightphase/FlightPhaseManager.ts` |
| `Phase.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-perf.md:13` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/flightphase/Phase.ts` |
| `FlightPlan.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-phase2.md:10` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/flightplanning/plans/FlightPlan.ts` |
| `BaseFlightPlan.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-phase2.md:10` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/flightplanning/plans/BaseFlightPlan.ts` |
| `FlightPlanLeg.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-phase2.md:10` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/flightplanning/legs/FlightPlanLeg.ts` |
| `FlightPlanService.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-phase2.md:11` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/flightplanning/FlightPlanService.ts` |
| `FlightPlanManager.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-phase2.md:11` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/flightplanning/FlightPlanManager.ts` |
| `SimBriefUplinkAdapter.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-phase2.md:12` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/flightplanning/uplink/SimBriefUplinkAdapter.ts` |
| `A380FlightPlanPerformanceData.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-fms-data.md:3` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/flightplanning/plans/performance/A380FlightPlanPerformanceData.ts` |
| `FlightPlanPerformanceData.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-fms-data.md:3` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/flightplanning/plans/performance/FlightPlanPerformanceData.ts` |
| `FmsFlightPlanPage.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-fms-data.md:3` | not found |
| `MfdFmsFuelLoad.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-fms-data.md:3` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/pages/FMS/MfdFmsFuelLoad.tsx` |
| `MfdFmsInit.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-fms-data.md:3` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/pages/FMS/MfdFmsInit.tsx` |
| `host/MFD.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-native-assembly.md:10` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/MFD.tsx` |
| `dom.cpp` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-native-assembly.md:9` | not found (native C++ in `a380-displays`) |
| `core/src/layout.cpp` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-native-assembly.md:36` | not found (native C++ in `a380-displays` DomDisplay) |
| `MFD/MFD.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-a.md:7` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/MFD.tsx` |
| `AbstractHeader.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-a.md:8` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/pages/common/AbstractHeader.tsx` |
| `FmsHeader.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-a.md:8` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/pages/common/FmsHeader.tsx` |
| `Footer.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-a.md:8` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/pages/common/Footer.tsx` |
| `FmsPage.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-a.md:8` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/pages/common/FmsPage.tsx` |
| `ActivePageTitleBar.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-a.md:8` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/pages/common/ActivePageTitleBar.tsx` |
| `Button.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-a.md:9` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/UiWidgets/Button.tsx` |
| `DropdownMenu.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-a.md:9` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/UiWidgets/DropdownMenu.tsx` |
| `PageSelectorDropdownMenu.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-a.md:9` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/UiWidgets/PageSelectorDropdownMenu.tsx` |
| `InputField.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-a.md:9` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/UiWidgets/InputField.tsx` |
| `IconButton.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-a.md:9` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/UiWidgets/IconButton.tsx` |
| `ContextMenu.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-a.md:9` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/UiWidgets/ContextMenu.tsx` |
| `ConditionalComponent.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-a.md:9` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/UiWidgets/ConditionalComponent.tsx` |
| `MouseCursor.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-a.md:9` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/UiWidgets/MouseCursor.tsx` |
| `shapes.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-a.md:9` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/UiWidgets/shapes.tsx` |
| `MfdMsgList.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-a.md:10` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/pages/FMS/MfdMsgList.tsx` |
| `MfdFmsPageNotAvail.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-a.md:10` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/pages/FMS/MfdFmsPageNotAvail.tsx` |
| `F-PLN/MfdFmsFpln.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-a.md:10` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/pages/FMS/F-PLN/MfdFmsFpln.tsx` |
| `DestinationWindow.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-a.md:10` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/pages/FMS/F-PLN/DestinationWindow.tsx` |
| `InsertNextWptFrom.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-a.md:10` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/pages/FMS/F-PLN/InsertNextWptFrom.tsx` |
| `FplnRevisionsMenu.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-a.md:10` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/pages/FMS/F-PLN/FplnRevisionsMenu.tsx` |
| `MfdFmsFplnDuplicateNames.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-a.md:10` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/pages/FMS/F-PLN/MfdFmsFplnDuplicateNames.tsx` |
| `CpnyFplnButtonUtils.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-b.md:11` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/shared/CpnyFplnButtonUtils.tsx` |
| `CpnyWindButtonUtils.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-b.md:11` | not found |
| `MfdFmsFplnVertRev.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-c.md:20` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/pages/FMS/F-PLN/MfdFmsFplnVertRev.tsx` |
| `MfdAtccomConnect.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-d.md:7` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/pages/ATCCOM/MfdAtccomConnect.tsx` |
| `MfdAtccomRequest.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-d.md:7` | not found |
| `MfdAtccomMsgRecord.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-d.md:7` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/pages/ATCCOM/MfdAtccomMsgRecord.tsx` |
| `MfdAtccomDAtis.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-d.md:7` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/pages/ATCCOM/MfdAtccomDAtis.tsx` |
| `DAtisBlock.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-d.md:7` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/pages/ATCCOM/DAtisBlock.tsx` |
| `MfdAtccomFooter.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-d.md:7` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/pages/ATCCOM/MfdAtccomFooter.tsx` |
| `NewAtisIcon.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-d.md:7` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/pages/ATCCOM/Elements/NewAtisIcon.tsx` |
| `AutoUpdateIcon.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-d.md:7` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/pages/ATCCOM/Elements/AutoUpdateIcon.tsx` |
| `AutoPrintIcon.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-d.md:7` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/pages/ATCCOM/Elements/AutoPrintIcon.tsx` |
| `MfdSurvControls.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-d.md:8` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/pages/SURV/MfdSurvControls.tsx` |
| `MfdSurvStatusSwitching.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-d.md:8` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/pages/SURV/MfdSurvStatusSwitching.tsx` |
| `MfdFcuBkupAfs.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-d.md:9` | not found |
| `MfdFcuBkupEfis.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-d.md:9` | not found |
| `FcuBkupWidgets.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-d.md:9` | not found |
| `AdscButton.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-d.md:10` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/UiWidgets/AdscButton.tsx` |
| `SurvButton.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-d.md:10` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/UiWidgets/SurvButton.tsx` |
| `SurvStatusButton.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-d.md:10` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/UiWidgets/SurvStatusButton.tsx` |
| `SurvStatusItem.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-d.md:10` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/UiWidgets/SurvStatusItem.tsx` |
| `RadioButtonGroup.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-d.md:10` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/UiWidgets/RadioButtonGroup.tsx` |
| `ConfirmationDialog.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-d.md:10` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/UiWidgets/ConfirmationDialog.tsx` |
| `RequestMenuButton.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-d.md:10` | not found |
| `MfdPageDirectory.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-d.md:11` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/MfdPageDirectory.tsx` |
| `manifest.ts` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-d.md:30` | not found |
| `MfdAtccomMsgRecordAll.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-d.md:37` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/pages/ATCCOM/MfdAtccomMsgRecordAll.tsx` |
| `MfdAtccomMsgRecordMonitored.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-d.md:37` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/pages/ATCCOM/MfdAtccomMsgRecordMonitored.tsx` |
| `MfdAtccomMsgRecordExpand.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-d.md:37` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/pages/ATCCOM/MfdAtccomMsgRecordExpand.tsx` |
| `MfdAtccomDAtisReceived.tsx` | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-d.md:37` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/pages/ATCCOM/MfdAtccomDAtisReceived.tsx` |
| `FmcService.ts` | `Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:18` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/FMC/FmcService.ts` |
| `FlightPlanLegNaming.ts` | `Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:31` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/flightplanning/legs/FlightPlanLegNaming.ts` |
| `DmeArcTransition.ts` | `Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:33` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/lnav/transitions/DmeArcTransition.ts` |
| `HX.ts` | `Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:34` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/lnav/legs/HX.ts` |
| `VM.ts` | `Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:38` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/guidance/lnav/legs/VM.ts` |
| `landingsystem.ts` | `Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:40` | `fbw-aircraft/fbw-a32nx/src/systems/fmgc/src/flightplanning/data/landingsystem.ts` |
| `MfdFmsFplnArr.tsx` | `Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:41` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/pages/FMS/F-PLN/MfdFmsFplnArr.tsx` |

## 3. Nav data

Vihaan's FMS reads navigation data from X-Plane 12's native file formats and directory structure. The navigation data engine lives in `Other-A380-Conversion/src/navdata/` and is exposed to the FMS via the Rust trait `NavDatabase` defined in `Other-A380-Conversion/crates/fms/src/navdb.rs:161-173`. The concrete adapter connecting `NavDatabase` to X-Plane's parsed data is `FmsNavDb` in `Other-A380-Conversion/src/fms_navdb.rs:14-17`.

### File sources and precedence rules

X-Plane navigation data files are discovered and prioritized by `Sources::find` in `Other-A380-Conversion/src/navdata/db.rs:144-203`:

1. **Global data (`Custom Data/` overrides `Resources/default data/`):**
   - Navaids: `earth_nav.dat` (VHF navaids: VOR, VOR/DME, VORTAC, TACAN, standalone DME, NDB, Localizers, Glideslopes, ILS DMEs) (`Other-A380-Conversion/src/navdata/db.rs:190`).
   - Fixes / Waypoints: `earth_fix.dat` (5-letter waypoints, coordinates, region codes) (`Other-A380-Conversion/src/navdata/db.rs:191`).
   - Airways: `earth_awy.dat` (Enroute airway segments, low/high altitude structure, directional restrictions) (`Other-A380-Conversion/src/navdata/db.rs:192`).
   - Holding patterns: `earth_hold.dat` (Terminal and enroute holding patterns) (`Other-A380-Conversion/src/navdata/db.rs:193`).
   - Airport metadata: `earth_aptmeta.dat` (Transition altitude, transition level) (`Other-A380-Conversion/src/navdata/db.rs:194`).
   - User overrides (optional): `user_nav.dat` and `user_fix.dat` in `Custom Data/` add user-defined fixes and navaids (`Other-A380-Conversion/src/navdata/db.rs:195-196`).

2. **Instrument procedures (CIFP):**
   - Per-airport ARINC 424 files: `<ICAO>.dat` (e.g. `EGLL.dat`, `KJFK.dat`).
   - Search paths: `Custom Data/CIFP/` (priority 1), followed by `Resources/default data/CIFP/` (priority 2) (`Other-A380-Conversion/src/navdata/db.rs:198`).
   - Parsed by `Other-A380-Conversion/src/navdata/cifp.rs:1-6` into SIDs, STARs, approaches, runway transitions, enroute transitions, and ARINC 424 leg types (`IF`, `TF`, `CF`, `DF`, `FA`, `CA`, `CI`, `CR`, `RF`, etc.).

3. **Airports and Scenery Packs:**
   - Evaluated in `Custom Scenery/scenery_packs.ini` order (`Other-A380-Conversion/src/navdata/db.rs:167-181`).
   - Each active scenery pack's `Earth nav data/apt.dat` is loaded, with `Global Scenery/Global Airports/Earth nav data/apt.dat` taking lowest priority (`Other-A380-Conversion/src/navdata/db.rs:162,183`).
   - Localizer overrides from scenery packs: `Earth nav data/earth_nav.dat` inside scenery packs (such as Laminar hand-placed localizer corrections in Global Airports) override default localizers when `ils_from_scenery` is enabled (`Other-A380-Conversion/src/navdata/db.rs:163,184,206-216`).

### FMS abstraction and test isolation

- `NavDatabase` trait (`Other-A380-Conversion/crates/fms/src/navdb.rs:161-173`) abstracts all query methods: `airport()`, `runways()`, `departures()`, `arrivals()`, `approaches()`, `search_fix()`, `search_airway()`, `navaids()`, `engine_out_departure()`.
- Crate tests and offline oracle runners avoid touching X-Plane files by utilizing `MemoryNavDb` (`Other-A380-Conversion/crates/fms/src/navdb.rs:240`) backed by JSON fixtures (`Other-A380-Conversion/crates/fms/tests/fixtures/navdb.json`).

## 4. Interfaces

| Name | Direction | Meaning | Citation |
|---|---|---|---|
| `A32NX_FG_CROSS_TRACK_ERROR` | Published | Lateral cross-track error (NM) for autopilot flight guidance (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/guidance.rs:275` |
| `A32NX_FG_TRACK_ANGLE_ERROR` | Published | Track angle error (degrees) for autopilot flight guidance (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/guidance.rs:279` |
| `A32NX_FG_PHI_COMMAND` | Published | Commanded bank angle (degrees) for lateral guidance (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/guidance.rs:283` |
| `A32NX_FG_PHI_LIMIT` | Published | Bank angle limit (degrees) based on active leg type (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/guidance.rs:254` |
| `A32NX_FG_CURRENT_LATERAL_LAW` | Published | Active lateral law index (0: none, 1: tracking, 2: capture, etc.) (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/guidance.rs:252` |
| `A32NX_FM_LATERAL_FLIGHTPLAN_AVAIL` | Published | Lateral flight plan valid and available for NAV mode (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/guidance.rs:271` |
| `A32NX_GPS_WP_DISTANCE` | Published | Distance to active waypoint (NM) (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/guidance.rs:287` |
| `A32NX_FM1_NAV_CAPTURE_CONDITION` | Published | FMGC 1 lateral capture criteria met (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/guidance.rs:370` |
| `A32NX_FM2_NAV_CAPTURE_CONDITION` | Published | FMGC 2 lateral capture criteria met (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/guidance.rs:371` |
| `A32NX_EFIS_{side}_TO_WPT_IDENT_0` | Published | TO waypoint ident ARINC packed word 0 (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/guidance.rs:190` |
| `A32NX_EFIS_{side}_TO_WPT_IDENT_1` | Published | TO waypoint ident ARINC packed word 1 (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/guidance.rs:191` |
| `A32NX_EFIS_{side}_TO_WPT_BEARING` | Published | Magnetic bearing to TO waypoint (degrees) (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/guidance.rs:414` |
| `A32NX_EFIS_{side}_TO_WPT_TRUE_BEARING` | Published | True bearing to TO waypoint (degrees) (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/guidance.rs:415` |
| `A32NX_EFIS_{side}_TO_WPT_DISTANCE` | Published | Distance to TO waypoint (NM) (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/guidance.rs:416` |
| `A32NX_EFIS_{side}_TO_WPT_ETA` | Published | Estimated time of arrival at TO waypoint (seconds from midnight) (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/guidance.rs:417` |
| `A32NX_FM_VERTICAL_PROFILE_AVAIL` | Published | VNAV computed vertical profile available (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/vnav.rs:429` |
| `A32NX_FG_REQUESTED_VERTICAL_MODE` | Published | Flight guidance requested vertical mode enum (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/vnav.rs:401` |
| `A32NX_FG_TARGET_ALTITUDE` | Published | VNAV target altitude (ft) (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/vnav.rs:402` |
| `A32NX_FG_TARGET_VERTICAL_SPEED` | Published | VNAV commanded vertical speed (ft/min) (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/vnav.rs:403` |
| `A32NX_FG_ALTITUDE_CONSTRAINT` | Published | Next altitude constraint (ft) (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/vnav.rs:494` |
| `A32NX_PFD_TARGET_ALTITUDE` | Published | Target altitude on PFD altitude tape (ft) (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/vnav.rs:404` |
| `A32NX_PFD_LINEAR_DEVIATION_ACTIVE` | Published | PFD VNAV linear deviation active indicator (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/vnav.rs:405` |
| `A32NX_PFD_VERTICAL_PROFILE_LATCHED` | Published | Descent vertical profile latched (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/vnav.rs:406` |
| `A32NX_PFD_MSG_TD_REACHED` | Published | Top of Descent reached message flag (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/vnav.rs:410` |
| `A32NX_SPEEDS_MANAGED_PFD` | Published | Managed speed target for PFD speed bug (kt) (FBW L:var) | `Other-A380-Conversion/crates/fms_perf/src/outputs.rs:22` |
| `A32NX_SPEEDS_MANAGED_ATHR` | Published | Managed speed target for autothrust (kt) (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/vnav.rs:413` |
| `A32NX_SPEEDS_GD` | Published | Green Dot engine-out / operating speed (kt) (FBW L:var) | `Other-A380-Conversion/crates/fms_perf/src/outputs.rs:14` |
| `A32NX_SPEEDS_S` | Published | Slat retraction speed S (kt) (FBW L:var) | `Other-A380-Conversion/crates/fms_perf/src/outputs.rs:15` |
| `A32NX_SPEEDS_F` | Published | Flap retraction speed F (kt) (FBW L:var) | `Other-A380-Conversion/crates/fms_perf/src/outputs.rs:16` |
| `A32NX_SPEEDS_VS` | Published | Stall speed Vs1g (kt) (FBW L:var) | `Other-A380-Conversion/crates/fms_perf/src/outputs.rs:17` |
| `A32NX_SPEEDS_VLS` | Published | Lowest selectable speed Vls (kt) (FBW L:var) | `Other-A380-Conversion/crates/fms_perf/src/outputs.rs:18` |
| `A32NX_SPEEDS_VMAX` | Published | Maximum operating speed Vmax (kt) (FBW L:var) | `Other-A380-Conversion/crates/fms_perf/src/outputs.rs:19` |
| `A32NX_SPEEDS_VFEN` | Published | Next flap extension speed Vfe next (kt) (FBW L:var) | `Other-A380-Conversion/crates/fms_perf/src/outputs.rs:20` |
| `A32NX_SPEEDS_VAPP` | Published | Approach speed Vapp (kt) (FBW L:var) | `Other-A380-Conversion/crates/fms_perf/src/outputs.rs:21` |
| `A32NX_PFD_SHOW_SPEED_MARGINS` | Published | Display speed margins on PFD tape flag (FBW L:var) | `Other-A380-Conversion/crates/fms_perf/src/outputs.rs:31` |
| `A32NX_PFD_LOWER_SPEED_MARGIN` | Published | PFD lower speed margin (kt) (FBW L:var) | `Other-A380-Conversion/crates/fms_perf/src/outputs.rs:32` |
| `A32NX_PFD_UPPER_SPEED_MARGIN` | Published | PFD upper speed margin (kt) (FBW L:var) | `Other-A380-Conversion/crates/fms_perf/src/outputs.rs:33` |
| `A32NX_FMGC_FLIGHT_PHASE` | Published | FMGC flight phase enum (FBW L:var) | `Other-A380-Conversion/crates/fms_perf/src/outputs.rs:24` |
| `AIRLINER_FLIGHT_PHASE` | Published | Airliner flight phase enum (FBW L:var) | `Other-A380-Conversion/crates/fms_perf/src/outputs.rs:25` |
| `AIRLINER_V1_SPEED` | Published | Takeoff V1 speed (kt) (FBW L:var) | `Other-A380-Conversion/crates/fms_perf/src/outputs.rs:26` |
| `AIRLINER_VR_SPEED` | Published | Takeoff Vr speed (kt) (FBW L:var) | `Other-A380-Conversion/crates/fms_perf/src/outputs.rs:28` |
| `AIRLINER_V2_SPEED` | Published | Takeoff V2 speed (kt) (FBW L:var) | `Other-A380-Conversion/crates/fms_perf/src/outputs.rs:27` |
| `A32NX_AIRLINER_TO_FLEX_TEMP` | Published | Takeoff flex temperature (°C) (FBW L:var) | `Other-A380-Conversion/crates/fms_perf/src/outputs.rs:29` |
| `A32NX_FM_GROSS_WEIGHT` | Published | FMS calculated gross weight (kg) (FBW L:var) | `Other-A380-Conversion/crates/fms_perf/src/outputs.rs:30` |
| `A380X_FM_LANDING_CONF3` | Published | CONF 3 landing selection active (FBW L:var) | `Other-A380-Conversion/crates/fms_perf/src/outputs.rs:23` |
| `A380X_FM_APPROACH_HEADWIND_COMPONENT` | Published | Approach headwind component ARINC word (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/core.rs:1132` |
| `A380X_FMS_DEST_EFOB_BELOW_MIN` | Published | Destination EFOB below minimum fuel flag (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/core.rs:930` |
| `A32NX_FM_HOLD_DECEL` | Published | Deceleration to holding speed active flag (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/core.rs:1012` |
| `A32NX_FM_HOLD_SPEED` | Published | FMS holding speed target (kt) (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/core.rs:1013` |
| `A32NX_AIRLINER_CRUISE_ALTITUDE` | Published | Active flight plan cruise altitude (ft) (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/core.rs:593` |
| `AIRLINER_MINIMUM_DESCENT_ALTITUDE` | Published | Approach baro minimum MDA (ft) (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/core.rs:1306` |
| `AIRLINER_DECISION_HEIGHT` | Published | Approach radio minimum DH (ft) (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/core.rs:1307` |
| `A32NX_FMGC_L_RNP` / `_R_RNP` | Published | Required navigation performance RNP (NM) (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/core.rs:1329` |
| `A32NX_FMGC_L_NAV_ACCURACY_HIGH` / `_R_` | Published | Navigation accuracy HIGH flag (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/core.rs:1333` |
| `A32NX_EFIS_VECTORS_{side}_{group}` | Published | ND map flight plan path vectors and arcs (GENERIC_DATA event) | `Other-A380-Conversion/crates/fms_host/src/efis.rs:227` |
| `A32NX_EFIS_{side}_SYMBOLS` | Published | ND waypoint, pseudo-waypoint, and profile symbols (GENERIC_DATA event) | `Other-A380-Conversion/crates/fms_host/src/symbols.rs:517` |
| `vdSymbols_{side}` | Published | Vertical Display (VD) profile symbols (Event Bus topic) | `Other-A380-Conversion/crates/fms_host/src/symbols.rs:518` |
| `a32nx_fms_vertical_target_profile` | Published | Vertical profile target trajectory for VD (Event Bus topic) | `Other-A380-Conversion/crates/fms_host/src/vnav.rs:563` |
| `a32nx_fms_vertical_constraints` | Published | Altitude/speed constraints list for VD (Event Bus topic) | `Other-A380-Conversion/crates/fms_host/src/vnav.rs:564` |
| `a32nx_fms_vertical_actual_profile` | Published | Actual flown/predicted profile for VD (Event Bus topic) | `Other-A380-Conversion/crates/fms_host/src/vnav.rs:565` |
| `a32nx_fms_vertical_descent_profile` | Published | Descent profile trajectory for VD (Event Bus topic) | `Other-A380-Conversion/crates/fms_host/src/vnav.rs:566` |
| `flightPlan.setPerformanceData.{key}` | Published | Performance data sync event to instruments (Event Bus topic) | `Other-A380-Conversion/crates/fms_host/src/core/plan_sync.rs:277` |
| `fbw/fms/mfd/model` | Published | Full MFD page data model JSON payload (X-Plane data dataref) | `Other-A380-Conversion/docs/superpowers/specs/2026-10-21-native-fms-mfd-design.md:41,90` |
| `fbw/fms/mfd/seq` | Published | MFD model revision sequence number (X-Plane int dataref) | `Other-A380-Conversion/docs/superpowers/specs/2026-10-21-native-fms-mfd-design.md:90` |
| `xp-ui.bus` (`topic: a380.mfd.dom`) | Published | Full native MFD styled HTML/DOM document (Generic Data topic) | `Other-A380-Conversion/src/mfd_native_host.rs:13,195` |
| `A:PLANE LATITUDE` / `A:PLANE LONGITUDE` | Read | Aircraft present position (SimVar) | `Other-A380-Conversion/crates/fms_host/src/inputs.rs:168-169` |
| `A:GPS GROUND TRUE TRACK` | Read | Aircraft ground track degrees true (SimVar) | `Other-A380-Conversion/crates/fms_host/src/inputs.rs:170` |
| `A:PLANE HEADING DEGREES TRUE` | Read | Aircraft heading degrees true (SimVar) | `Other-A380-Conversion/crates/fms_host/src/inputs.rs:171` |
| `A:MAGVAR` | Read | Magnetic variation (degrees) (SimVar) | `Other-A380-Conversion/crates/fms_host/src/inputs.rs:172` |
| `A:GPS GROUND SPEED` | Read | Aircraft ground speed (kt) (SimVar) | `Other-A380-Conversion/crates/fms_host/src/inputs.rs:173` |
| `A:AIRSPEED TRUE` | Read | True airspeed (kt) (SimVar) | `Other-A380-Conversion/crates/fms_host/src/inputs.rs:174` |
| `E:ZULU TIME` | Read | Zulu time (seconds from midnight) (Env) | `Other-A380-Conversion/crates/fms_host/src/inputs.rs:175` |
| `A:SIM ON GROUND` | Read | Aircraft weight on wheels flag (SimVar) | `Other-A380-Conversion/crates/fms_host/src/inputs.rs:176` |
| `A:PLANE ALT ABOVE GROUND` | Read | Aircraft radio altitude above terrain (ft) (SimVar) | `Other-A380-Conversion/crates/fms_host/src/inputs.rs:179` |
| `A:INDICATED ALTITUDE` | Read | Indicated barometric altitude (ft) (SimVar) | `Other-A380-Conversion/crates/fms_host/src/inputs.rs:180` |
| `A:AUTOPILOT ALTITUDE LOCK VAR:3` | Read | FCU selected altitude knob value (ft) (SimVar) | `Other-A380-Conversion/crates/fms_host/src/inputs.rs:207` |
| `A:AMBIENT TEMPERATURE` | Read | Outside air temperature (°C) (SimVar) | `Other-A380-Conversion/crates/fms_host/src/inputs.rs:220` |
| `A:AMBIENT WIND DIRECTION` / `VELOCITY` | Read | True wind direction and speed (kt) (SimVar) | `Other-A380-Conversion/crates/fms_host/src/inputs.rs:221-222` |
| `L:A32NX_ADIRS_ADR_{i}_ALTITUDE` | Read | ADR pressure altitude ARINC word (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/inputs.rs:181` |
| `L:A32NX_ADIRS_ADR_{i}_COMPUTED_AIRSPEED` | Read | ADR computed airspeed (CAS) ARINC word (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/inputs.rs:183` |
| `L:A32NX_ADIRS_IR_{i}_VERTICAL_SPEED` | Read | Inertial vertical speed ARINC word (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/inputs.rs:202` |
| `L:A32NX_ENGINE_N1:{1..4}` | Read | Engine N1 percentages (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/inputs.rs:162` |
| `L:A32NX_FLAPS_HANDLE_INDEX` | Read | Flap handle position index 0..4 (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/inputs.rs:187` |
| `L:A32NX_LEFT_SPOILER_1_COMMANDED_POSITION` | Read | Speedbrake spoiler position for drag calculations (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/inputs.rs:188` |
| `L:A32NX_FMA_LATERAL_MODE` / `_ARMED` | Read | Active and armed autopilot lateral modes (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/inputs.rs:192-193` |
| `L:A32NX_FMA_VERTICAL_MODE` / `_ARMED` | Read | Active and armed autopilot vertical modes (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/inputs.rs:194-195` |
| `L:A32NX_AUTOPILOT_VS_SELECTED` | Read | FCU selected vertical speed (ft/min) (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/inputs.rs:196` |
| `L:A32NX_AUTOPILOT_FPA_SELECTED` | Read | FCU selected flight path angle (degrees) (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/inputs.rs:197` |
| `L:A32NX_AUTOPILOT_SPEED_SELECTED` | Read | FCU selected airspeed (kt) (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/inputs.rs:198` |
| `L:A32NX_FCU_SPD_MANAGED_DOT` | Read | FCU managed speed pushed state (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/inputs.rs:200` |
| `L:A32NX_AUTOPILOT_ACTIVE` | Read | Autopilot master engagement flag (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/inputs.rs:201` |
| `L:A32NX_AUTOTHRUST_THRUST_LIMIT_TOGA` | Read | Autothrust takeoff TOGA N1 rating (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/inputs.rs:199` |
| `L:A32NX_EFIS_{side}_ND_MODE` / `_RANGE` | Read | EFIS ND display mode and range (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/inputs.rs:208-209` |
| `L:A32NX_PRIM_{i}_FCTL_LAW_STATUS_WORD` | Read | PRIM flight control law status and master selection word (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/inputs.rs:214` |
| `L:A32NX_FQMS_GROSS_WEIGHT` / `_TOTAL_FUEL` | Read | FQMS measured gross weight and total fuel (kg) (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/inputs.rs:223-224` |
| `L:A32NX_AIRFRAME_ZFW` / `_CG_PERCENT_MAC` | Read | Airframe zero fuel weight and CG (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/inputs.rs:230-231` |
| `L:A32NX_FM_ENABLE_APPROACH_PHASE` | Read | Approach phase pilot activation trigger (FBW L:var) | `Other-A380-Conversion/crates/fms_host/src/inputs.rs:178` |
| `fbw/fms/mfd/action` | Read | Pilot KCCU keyboard and mouse click actions from C++ MFD (X-Plane dataref) | `Other-A380-Conversion/docs/superpowers/specs/2026-10-21-native-fms-mfd-design.md:42,93` |

### FBW L:var classification

All variables listed above with prefix `A32NX_`, `A380X_`, or `AIRLINER_` are FlyByWire L:var names. In the conversion codebase, they are read from or written to via the plugin's internal variable store (`Vars`) to preserve exact drop-in compatibility with FlyByWire's JavaScript/TypeScript instruments and systems. Standard MSFS simulation variables retain their `A:` and `E:` prefixes in `from_vars`.

## 5. Testing

### Test oracle architecture

The test oracle (`tools/fms_oracle/` and `src/js/msfs/fms_oracle.rs`) runs FlyByWire's unmodified upstream TypeScript FMS offline inside a headless QuickJS runtime embedded within the plugin (`Other-A380-Conversion/docs/superpowers/specs/2026-10-21-native-fms-mfd-design.md:98-100`).

1. **Test harness:**
   - `Other-A380-Conversion/tools/fms_oracle/make_pkg.py`: creates an isolated, MFD-only MSFS package from the upstream tree, stripping out other cockpit displays to focus purely on the MFD and FMGC (`Other-A380-Conversion/tools/fms_oracle/make_pkg.py:11-20`).
   - Scenarios execute in QuickJS (`Other-A380-Conversion/docs/superpowers/plans/2026-10-21-native-fms-mfd.md:58-60`). At each step, `fms_oracle_snapshot.js` serializes FlyByWire's internal FMS state (plans, legs, predictions, performance data, guidance variables, generic data events) directly into JSON.
   - `Other-A380-Conversion/tools/fms_oracle/same.py`: verifies that consecutive runs produce bit-for-bit identical golden outputs (`Other-A380-Conversion/tools/fms_oracle/same.py:5-10`).

2. **What tests compare against:**
   - **FMS/LNAV/VNAV crates:** Compare against the recorded JSON oracle outputs (replaying identical pilot inputs, uplinks, and simulated flight trajectories). For instance, `fms_vnav/tests/predictions.rs` compares 64 vertical profile checkpoints and 13 waypoint predictions (asserting tolerances of 0.01 NM distance, 1 s time, 1 ft altitude, 0.5 kt speed, and 10 kg fuel against FBW's golden run) (`Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-vnav.md:51-53,79`).
   - **MFD page crates (`mfd_pages_a` to `mfd_pages_d`):** Compare their rendered `mfd_tree::Node` structures directly against captured Chromium DOM trees extracted from live MSFS sessions (the "v15 captures") using `compare.py --styles` to assert 0 difference in DOM elements, attributes, inline styles, and SVG shapes (`Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-native-assembly.md:46-50`).
   - **Performance calculations (`fms_perf`):** Compare against closed-form lookup tables, formula unit tests, and oracle baseline dumps (`Other-A380-Conversion/crates/fms_perf/tests/units.rs`, `oracle.rs`).

3. **Golden data locations:**
   - Golden test scenarios (in-repo): `Other-A380-Conversion/tools/fms_oracle/scenarios/` (contains 21 scenario JSON files: `uplink-egll-kjfk.json`, `predictions-egll-kjfk.json`, `predictions-egll-kjfk-winds.json`, `predictions-egll-kjfk-winds2.json`, `predictions-egll-kjfk-inflight.json`, `flight2-egll-kjfk-sid.json`, `flight2-egll-kjfk-arr-hold.json`, `flight2-egll-kjfk-arr-app.json`, `flight2-egll-kjfk-app-missed.json`, `perf-data-egll-kjfk.json`, `dirto-egll-kjfk.json`, `sequence-egll-kjfk.json`, `altn-egll-kjfk.json`, etc.).
   - In-repo unit test fixtures: `Other-A380-Conversion/crates/fms/tests/fixtures/navdb.json` (canned fixes, airways, and procedures for offline testing).
   - Generated development goldens (external build artifact directory on developer machine): `E:/fbw-build/fms-oracle/*.json` and `E:/fbw-build/mfd-pages-*/` (`Other-A380-Conversion/crates/fms_vnav/tests/oracle.rs:8`).

4. **Test counts across crates:**
   - `crates/fms`: 44 tests (`serialize.rs:3`, `entries.rs:13`, `perf.rs:1`, `oracle.rs:8`, `flightplan_spec.rs:15`, `geo.rs:1`, `wind_uplink.rs:2`, `uplink.rs:1`)
   - `crates/fms_lnav`: 16 tests (`oracle.rs:1`, `flight.rs:2`, `picker.rs:1`, `geometry.rs:12`)
   - `crates/fms_vnav`: 43 tests (`wind.rs:6`, `descent.rs:5`, `predictions.rs:8`, `star_descent.rs:3`, `coordinator.rs:5`, `oracle.rs:3`, `profile.rs:7`, `guidance.rs:6`)
   - `crates/fms_perf`: 51 tests (`units.rs:45`, `oracle.rs:6`)
   - `crates/fms_data`: 20 tests (`oracle.rs:1`, `service.rs:1`, `entry.rs:9`, `defaults.rs:6`, `checks.rs:3`)
   - `crates/fms_host`: 13 tests (`oracle_replay.rs:6`, `pwp.rs:2`, `core.rs:5`)
   - `crates/mfd_host`: 12 tests (`hit.rs:1`, `model.rs:1`, `tests.rs:10`)
   - `crates/mfd_native`: 3 tests (`lib.rs:3`)
   - `crates/mfd_tree`: 3 tests (`lib.rs:3`)
   - `crates/mfd_pages_a`: 0 unit tests (evaluated via comparison scripts against 19 DOM captures)
   - `crates/mfd_pages_b`: 12 tests (`tests.rs:12`, plus DOM comparison against 12 captures)
   - `crates/mfd_pages_c`: 19 tests (`fpln_rev.rs:6`, `vert_rev.rs:3`, `radio.rs:1`, `entry.rs:9`, plus DOM comparison against 55 captures)
   - `crates/mfd_pages_d`: 0 unit tests (evaluated via DOM capture extraction and comparison)
   - `tools/fms_oracle`: 0 `#[test]` (Python verification scripts: `test_make_pkg.py`, `same.py`)
   - **Total Rust test count across all FMS and MFD crates:** 236 tests.

## 6. FCOM use

Vihaan's port relied primarily on FlyByWire's upstream implementation and QuickJS golden recordings as its primary authority for the FMS and MFD, citing Airbus FCOM documents in only a few specific instances:

| Document & Section | Purpose / Used For | Citation |
|---|---|---|
| `FCOM LIM-13` (Minimum control speeds) | Setting minimum control speeds in approach and landing: `VMCL = 120.0 kt` and `VMCL2 = 145.0 kt` (used as the VLS floor and flap retraction speed baseline, correcting FBW's upstream values of 123 kt / 147 kt) | `Other-A380-Conversion/crates/fms_perf/src/constants.rs:10`, `Other-A380-Conversion/docs/fbw-differences.md:12` |
| `FCOM PER-IFT-*` (In-Flight Performance) | Verifying cruise, climb, and descent speed laws (turbulence speed 260/300/M0.85, ECON rules); noted that this section does not publish detailed N1 / fuel flow tables per flight level for fuel flow comparisons | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-flight-model.md:28` |
| `FCOM Engine-Out VMCG / VMCA` | Reference for engine-out minimum control ground and air speeds; noted that FCOM lists flight-test values which are not cockpit-displayed | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-flight-model.md:44` |
| `FCOM DSC-31-20-40-10` & `DSC-31-20-40-20` | Vertical Display (VD) terrain rendering parameters: cut width (2 x TAWS RNP, max 10 NM) and display of grey area beyond turns | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-nd-terrain.md:68-69` |
| `FCOM DSC/LIM/ECAM/SOP/FMS` | General catalogue entry classifying the operator FCOM as reference data | `Other-A380-Conversion/docs/sources/a380-reference-documents.md:17` |

## 7. State and gaps

Documented status across `Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md` and related development plans:

### LNAV (Lateral Navigation)
- **Done:** ARINC 424 legs `AF`, `CA`, `CD`, `CF`, `CI`, `CR`, `DF`, `FA`, `FC`, `FD`, `FM`, `HA`, `HF`, `HM`, `IF`, `PI`, `RF`, `TF`, `VM`; Transitions: fixed radius, path capture, course capture, direct-to, hold entry (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:29,32`).
- **Partial:**
  - `VI`, `VR` legs: built as CI/CR (course, not heading; `GeometryFactory.ts:304,312`) (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:30`).
  - `VA`, `VD`, `VM` leg naming (`FlightPlanLegNaming.ts` TODOs) (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:31`).
  - DME arc transitions: approximated (`TransitionPicker.ts:173-178`, `DmeArcTransition.ts` HAX) (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:33`).
  - Holds: IMM EXIT during teardrop/parallel entry, HF/HA entry, PPOS hold unsupported (`HX.ts:44-447`, `FplnRevisionsMenu.tsx:110`) (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:34`).
  - `VM` leg wind correction (`VM.ts:21-67`) (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:38`).
- **Missing:**
  - Lateral OFFSET: no offset in flight plan or guidance (MFD displays "(N/A) OFFSET") (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:35`).
  - FM position blending (GPIRS/IRS/radio blend), ANP vs RNP, NAV ACCUR DOWNGRAD: LNAV uses true aircraft position (`LnavDriver.ts:125,617`, `GuidanceController.ts:291`) (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:36`).
  - RNP / RNP AR display messages to ND (`FlightManagementComputer.ts:1753`) (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:37`).
  - FLS (FMS Landing System, F-LOC / F-G/S beams for non-ILS approaches): absent (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:39`).
  - GLS approaches (`landingsystem.ts:15`) (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:40`).
  - LOC back-course approaches: filtered out (`MfdFmsFplnArr.tsx:141`) (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:41`).

### VNAV (Vertical Navigation and Predictions)
- **Done:** Climb, cruise, descent, and approach path builders; Top of Descent (TOD); tactical descent; altitude/speed constraints; step climbs (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:47`).
- **Partial:**
  - Climb speed limit (SPD LIM 250/FL100) in speed profile (`SpeedProfile.ts:204`) (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:48`).
  - Per-leg wind in predictions: uses current wind only (`Predictions.ts:842`, `VnavDriver.ts:582`) (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:53`).
  - Cost-index speeds: A320-style ("needs rework", `fmgc.ts:331`) (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:54`).
  - Speed-constraint deceleration: temporary approximation (`FmcAircraftInterface.ts:1103,1671-1690`) (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:57`).
- **Missing:**
  - Descent path intercept: "we never compute an intercept" (`VnavDriver.ts:227`); capture early/late on path is approximate (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:49`).
  - Takeoff and go-around vertical profiles (`VerticalProfileManager.ts:305`) (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:50`).
  - Cruise acceleration step reaching past T/D (`CruisePathBuilder.ts:132`) (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:51`).
  - Fuel flow model: uses A320 polynomial scaled by 2.8 (`EngineModel.ts:106`), not Trent 900 / GP7200 physics (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:52`).
  - Time constraints / RTA (Required Time of Arrival): only FM message text present (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:55`).
  - Engine-out / drift-down pseudo-waypoint (`FlightManagementComputer.ts:1690`) (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:56`).

### FMC Architecture
- **Missing:**
  - Triple FMC redundancy: single FMC implemented; no master/slave/standby reversion (`FmcService.ts:99`, `FlightManagementComputer.ts:310`) (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:16-18,63`).
  - SEC flight plan predictions: returns null (`FlightManagementComputer.ts:614,703-765`) (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:64`).
  - Alternate fuel estimate (`fmgc.ts:471`) (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:65`).
  - Performance factor (`fmgc.ts:511`) (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:66`).
  - Company route / alternate route uplink request (`MfdFmsInit.tsx:88-90`) (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:68`).
- **Partial:**
  - Landing CG calculation (`FmcAircraftInterface.ts:1385`) (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:67`).

### MFD Pages
- **Missing (Greyed out in menus):**
  - POSITION/REPORT, GNSS, and TIME (no layout reference) (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:75`).
  - DATA/ROUTE, PRINTER (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:77`).
  - F-PLN revisions OFFSET and CMS (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:77-78`).
  - ATCCOM REPORT-MODIFY, EMER (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:78`).
- **Pages with Gaps:**
  - `F-PLN`: SEC/TMPY predictions, RNP and time columns, DIR TO ETA, PPOS hold, runway-only approaches (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:80`).
  - `INIT`: CPNY/ALTN route, disabled buttons (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:81`).
  - `FUEL & LOAD`: SEC predictions (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:81-82`).
  - `PERF`: speed-limit labels and predictions (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:82`).
  - `POSITION/MONITOR`: FMS2, radio position, GNSS2, GPS deselect (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:82-83`).
  - `POSITION/NAVAIDS`: deselect (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:83`).
  - `DATA/STATUS`: MODIFY (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:83`).
  - `SEC INDEX` (`Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md:83`).

### Native Rust Engine / Display Integration Gaps
- **Layout engine in C++ displays (`DomDisplay`):** CSS grid fractional tracks (`1fr`) and auto row tracks not yet fully resolved in `core/src/layout.cpp`; outer SVG sizes without explicit CSS width/height collapse (`Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-native-assembly.md:35-37`).
- **Right MFD side:** Built by cloning captured left DOM structure rather than evaluating its own independent `ShellModel` and page model (`Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-native-assembly.md:42`).
- **Interaction state:** Dynamic UI interaction state (active focus, caret positions, open dropdowns, scroll offsets `data-st`/`data-sl`) still being migrated from browser state to native state (`Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-native-assembly.md:44-45`).

## Extra findings

1. **Dual-runtime shadow architecture:**
   Before cutting over from the CEF/QuickJS instruments to the native Rust/C++ displays, Vihaan implemented an in-flight shadow comparator (`Other-A380-Conversion/src/native_fms_shadow.rs:1-11`). On every flight loop tick, `native_fms_shadow` passes the exact aircraft state (`Inputs::from_vars`) to the Rust native `FmsHost` worker thread, compares every output L:var against what FlyByWire's JavaScript FMS wrote, and logs discrepancies (`native shadow: fms <var> native=<x> fbw=<y>`).
2. **Background thread MFD HTML document rendering:**
   Because running CSS cascade resolution and DOM tree generation (`mfd_native::Native::document`) on the full dual-screen MFD takes 15–50 ms in release mode (exceeding the flight loop budget), `Other-A380-Conversion/src/mfd_native_host.rs:169-192` delegates document generation to a dedicated background worker thread (`fbw-mfd-doc`), publishing updated HTML documents to `a380.mfd.dom` asynchronously whenever page state changes.
3. **Deliberate bug fixes against FlyByWire:**
   Vihaan's port documented and fixed multiple upstream FBW bugs behind configuration flags:
   - Upstream A380 climb winds are stored highest-to-lowest, but FBW's `WindProfile.getClimbWindForecast` assumed index 0 was lowest, scaling that entry down to zero at origin and ignoring all lower climb winds; fixed in `crates/fms_vnav/src/wind.rs:91-92` behind `WindFixes::climb_lowest_entry` (`Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-vnav.md:92,104`).
   - `WindUtils.interpolateWindVector` linearly interpolated radians without shortest-arc wrapping (averaging 350° and 010° to 180°); fixed behind `WindFixes::shortest_arc_direction` (`Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-vnav.md:94`).
   - `CommonGeometry.ts` arc guidance expected ground speed in m/s, but upstream MSFS oracle fed knots without conversion; fixed in oracle recorder (`Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-lnav.md:34`).

## Commands used

```
rg -c '#\[test\]' Other-A380-Conversion/crates/fms
rg -c '#\[test\]' Other-A380-Conversion/crates/fms_lnav
rg -c '#\[test\]' Other-A380-Conversion/crates/fms_vnav
rg -c '#\[test\]' Other-A380-Conversion/crates/fms_perf
rg -c '#\[test\]' Other-A380-Conversion/crates/fms_data
rg -c '#\[test\]' Other-A380-Conversion/crates/fms_host
rg -c '#\[test\]' Other-A380-Conversion/crates/mfd_host
rg -c '#\[test\]' Other-A380-Conversion/crates/mfd_native
rg -c '#\[test\]' Other-A380-Conversion/crates/mfd_tree
rg -c '#\[test\]' Other-A380-Conversion/crates/mfd_pages_a
rg -c '#\[test\]' Other-A380-Conversion/crates/mfd_pages_b
rg -c '#\[test\]' Other-A380-Conversion/crates/mfd_pages_c
rg -c '#\[test\]' Other-A380-Conversion/crates/mfd_pages_d
rg -c '#\[test\]' Other-A380-Conversion/tools/fms_oracle
rg --files --no-ignore Other-A380-Conversion/tools/fms_oracle
rg -n -o '[A-Za-z0-9_./-]+\.(?:tsx?|cpp)' Other-A380-Conversion/crates/fms Other-A380-Conversion/crates/fms_* Other-A380-Conversion/crates/mfd_* Other-A380-Conversion/tools/fms_oracle
rg -n '\.tsx?' Other-A380-Conversion/crates/fms
rg -n -o '[A-Za-z0-9_./-]+\.(?:tsx?|cpp)' Other-A380-Conversion/docs/superpowers/ Other-A380-Conversion/docs/analysis/
rg -n -o '[A-Za-z0-9_./-]+\.(?:tsx?|cpp)' Other-A380-Conversion/docs/superpowers/plans/2026-10-21-native-fms-mfd.md
rg -n -o '[A-Za-z0-9_./-]+\.(?:tsx?|cpp)' Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-lnav.md
rg -n -o '[A-Za-z0-9_./-]+\.(?:tsx?|cpp)' Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-vnav.md
rg -i '\.ts' Other-A380-Conversion/crates/fms_lnav
rg -i '\.ts' Other-A380-Conversion/crates/fms_perf
rg -i '\.ts' Other-A380-Conversion/crates/fms_data
rg -i '\.ts' Other-A380-Conversion/crates/fms_host
rg -i '\.ts' Other-A380-Conversion/crates/mfd_host
rg -i '\.tsx?' Other-A380-Conversion/crates/mfd_pages_b
rg -i '\.tsx?' Other-A380-Conversion/crates/mfd_pages_c
rg -i '\.tsx?' Other-A380-Conversion/crates/mfd_pages_d
rg -i '\.tsx?' Other-A380-Conversion/crates/mfd_pages_a
rg -n -o '([A-Za-z0-9_./-]+\.(?:tsx?|cpp))' Other-A380-Conversion/crates/fms_vnav/src/ Other-A380-Conversion/docs/superpowers/specs/2026-10-21-native-fms-mfd-design.md Other-A380-Conversion/docs/superpowers/plans/2026-10-21-native-fms-mfd.md Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-lnav.md Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-vnav.md Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-perf.md Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-phase2.md Other-A380-Conversion/docs/superpowers/plans/2026-10-22-fms-data.md Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-native-assembly.md Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-a.md Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-b.md Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-c.md Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-d.md Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md
rg --files --no-ignore fbw-aircraft/ -g 'FlightManagementComputer.ts'
rg -n '\.cpp' Other-A380-Conversion/docs/superpowers/specs/2026-10-21-native-fms-mfd-design.md Other-A380-Conversion/docs/superpowers/plans/2026-10-21-native-fms-mfd.md Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-lnav.md Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-vnav.md Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-perf.md Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-phase2.md Other-A380-Conversion/docs/superpowers/plans/2026-10-22-fms-data.md Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-native-assembly.md Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-a.md Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-b.md Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-c.md Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-d.md Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md
rg --files --no-ignore fbw-aircraft/ -g 'dom.cpp' -g 'layout.cpp'
rg --files --no-ignore fbw-aircraft/ | grep -E '(FlightModel|EngineModel|WindProfile|FlightPlanTrackProfile|WindObserver|ConstraintReader|TakeoffPathBuilder|VnavDriver|ApproachPathBuilder|BisectionMethod|CruisePathBuilder|CostIndex|fmgc|CruiseToDescentCoordinator|ProfileInterceptCalculator|AircraftToProfileRelation|SpeedMargin|TodGuidance|DescentGuidance|LatchedDescentGuidance|Predictions|VerticalProfileManager|DescentStrategy|IdlePathBuilder|GeometricPathPlanner|GeometricPathBuilder|DescentPathBuilder|TemporaryCheckpointSequence|ClimbPathBuilder|A380AircraftConfig|TacticalDescentPathBuilder|ClimbStrategy|BaseGeometryProfile|NavGeometryProfile|VerticalProfileComputationParameters|SpeedProfile)\.ts'
rg --files --no-ignore fbw-aircraft/ -g '*common.ts'
rg --files --no-ignore fbw-aircraft/ -g '*autopilot.ts'
rg --files --no-ignore fbw-aircraft/ -g '*wtsdk.ts'
rg --files --no-ignore fbw-aircraft/ | grep -E '(IF|TF|DF|CF|RF|XF|Leg|FixedRadiusTransition|PathCaptureTransition|CourseChange|TransitionPicker|Geometry|CommonGeometry|PathVector|LnavDriver|HpathLaw|CI|CourseCaptureTransition|FA|FC|FM|CA|CR|GuidanceController|GeometryFactory)\.ts'
rg --files --no-ignore fbw-aircraft/ | grep -E '(FlightPlan|BaseFlightPlan|FlightPlanLeg|FlightPlanService|FlightPlanManager|SimBriefUplinkAdapter|A380FlightPlanPerformanceData|FlightPlanPerformanceData|WindUtils|FlightPlanLegNaming|DmeArcTransition|HX|VM|landingsystem|FmcService|FmcAircraftInterface)\.ts'
rg --files --no-ignore fbw-aircraft/ -g '*wind.ts'
rg --files --no-ignore fbw-aircraft/ | grep -E '(OperatingSpeeds|PerformanceConstants|OperatingAltitudes|flightphase|FlightPhaseManager|Phase)\.(ts|tsx)'
rg --files --no-ignore fbw-aircraft/ | grep -E '(MFD|AbstractHeader|FmsHeader|Footer|FmsPage|ActivePageTitleBar|Button|DropdownMenu|PageSelectorDropdownMenu|InputField|IconButton|ContextMenu|ConditionalComponent|MouseCursor|shapes|MfdMsgList|MfdFmsPageNotAvail|MfdFmsFpln|DestinationWindow|InsertNextWptFrom|FplnRevisionsMenu|MfdFmsFplnDuplicateNames|CpnyFplnButtonUtils|CpnyWindButtonUtils|MfdFmsFuelLoad|MfdFmsPerf|DataEntryFormats|FmsFlightPlanPage|MfdFmsInit|MfdFmsFplnVertRev|MfdFmsFplnArr|MfdAtccomConnect|MfdAtccomRequest|MfdAtccomMsgRecord|MfdAtccomDAtis|DAtisBlock|MfdAtccomFooter|NewAtisIcon|AutoUpdateIcon|AutoPrintIcon|MfdSurvControls|MfdSurvStatusSwitching|MfdFcuBkupAfs|MfdFcuBkupEfis|FcuBkupWidgets|AdscButton|SurvButton|SurvStatusButton|SurvStatusItem|RadioButtonGroup|ConfirmationDialog|RequestMenuButton|MfdPageDirectory)\.(ts|tsx)'
rg --files --no-ignore fbw-aircraft/ -g '*CpnyWindButtonUtils*'
rg --files --no-ignore fbw-aircraft/ | grep -i 'CpnyWind'
rg --files --no-ignore fbw-aircraft/ | grep -E '(MfdFcuBkupAfs|MfdFcuBkupEfis|FcuBkupWidgets|RequestMenuButton)'
rg --files --no-ignore fbw-aircraft/ | grep -i 'fcubkup'
rg --files --no-ignore fbw-aircraft/ | grep -i 'RequestMenuButton'
rg --files --no-ignore fbw-aircraft/ | grep -i 'FmsFlightPlanPage'
rg --files --no-ignore fbw-aircraft/ | grep -i 'FlightPlanPage'
rg --files --no-ignore fbw-aircraft/ -g '*manifest.ts*'
rg --files --no-ignore fbw-aircraft/ -g '*MfdAtccomRequest*'
rg --files --no-ignore fbw-aircraft/fbw-a380x/src/systems/instruments/src/MFD/pages/ATCCOM
rg --files --no-ignore Other-A380-Conversion/src/navdata
rg -n 'struct Sources' Other-A380-Conversion/src/navdata/
rg -n 'L:A3' Other-A380-Conversion/crates/fms_vnav/src/guidance.rs
rg --files --no-ignore Other-A380-Conversion/crates/fms_host/src
rg -n 'sink\.set' Other-A380-Conversion/crates/fms_host/src/
rg -n 'sink\.gd|sink\.bus' Other-A380-Conversion/crates/fms_host/src/
rg -n 'fbw/fms' Other-A380-Conversion/src/
rg -n 'fms' Other-A380-Conversion/src/lib.rs
rg --files --no-ignore Other-A380-Conversion/crates/ | grep -E 'fixtures|golden'
rg -n 'FCOM|DSC-[A-Za-z0-9_-]+' Other-A380-Conversion/docs/ Other-A380-Conversion/crates/fms* Other-A380-Conversion/crates/mfd* Other-A380-Conversion/tools/fms_oracle
rg -n -i 'fcom|dsc-[0-9]|lim-[0-9]|pro-nor' Other-A380-Conversion/crates/fms* Other-A380-Conversion/crates/mfd* Other-A380-Conversion/docs/superpowers/specs/2026-10-21-native-fms-mfd-design.md Other-A380-Conversion/docs/superpowers/plans/2026-10-21-native-fms-mfd.md Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-lnav.md Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-vnav.md Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-perf.md Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-fms-phase2.md Other-A380-Conversion/docs/superpowers/plans/2026-10-22-fms-data.md Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-native-assembly.md Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-a.md Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-b.md Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-c.md Other-A380-Conversion/docs/superpowers/plans/2026-10-22-mfd-pages-d.md Other-A380-Conversion/docs/analysis/2026-10-20-fms-and-flying-audit.md
rg -n -i 'fms|mfd' Other-A380-Conversion/docs/sources/a380-reference-documents.md
rg -n 'FCOM' Other-A380-Conversion/crates/fms* Other-A380-Conversion/crates/mfd* Other-A380-Conversion/docs/superpowers/specs/ Other-A380-Conversion/docs/superpowers/plans/ Other-A380-Conversion/docs/analysis/
ls -lh orchestration/reports/018b-vihaan-fms-mfd.md
tail -n 30 orchestration/reports/018b-vihaan-fms-mfd.md
sed -n '730,765p' orchestration/reports/018b-vihaan-fms-mfd.md
wc -l orchestration/reports/018b-vihaan-fms-mfd.md
sed -n '480,522p' orchestration/reports/018b-vihaan-fms-mfd.md
ls -la orchestration/reports/
```

## Could not do / open issues

1. **Closed paths preserved (Rule 16):**
   In accordance with PROTOCOL rule 16, closed paths (`src/js/`, `src/radios.rs`, `tools/reference/`, `msfs/`, `xp-ui/lib/gate_all.json`, `xp-ui/tools/gate-*`, `fbw/`, `html_ui/`, and `xp-ui/`) were never opened or inspected.
2. **External golden directories:**
   Recorded full JSON snapshots referenced by development scripts and tests live in external folders outside git (`E:/fbw-build/fms-oracle/*.json` and `E:/fbw-build/mfd-pages-*/`). The repository contains the test runner scripts (`tools/fms_oracle/*.py`), the 21 scenario definitions (`tools/fms_oracle/scenarios/*.json`), and static unit test fixtures (`crates/fms/tests/fixtures/navdb.json`).
3. **No web access:**
   No network requests or web fetches were performed (Rule 3).
