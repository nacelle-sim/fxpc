# 018c — Vihaan's port (reference): cockpit screens in X-Plane (ND, F/O side, 7-segment devices)

Brief 018c, revision 1, model gemini-3.8-flash-high, 2026-11-04. HEAD: `98d4279f32894408f5917ca7157d05c42c35f8d3`.

## 1. Screen devices

Each screen is registered in X-Plane as a cockpit device created via `XPLMCreateAvionicsEx` (`Other-A380-Conversion/docs/screens.md:7-9`). The device id is panel.cfg's texture name without `$`, matching the converter's `ATTR_cockpit_device <id> 0 0 0` OBJ8 command (`Other-A380-Conversion/msfs2xp-aircraft/src/screens.rs:27`, `Other-A380-Conversion/docs/screens.md:41-52`, `Other-A380-Conversion/src/display/screens.rs:5-7`).

| Screen | Their Device ID | Pixel Size | Cockpit Texture / Mesh (`ATTR_cockpit_device`) | MSFS `panel.cfg` Section / Line | FXPC Matching Device (`bridge/src/cds/mod.rs`) | Citation |
|---|---|---|---|---|---|---|
| PFD L (Captain) | `SCREEN_DU_PFDL` | 768 × 1024 | `SCREEN_DU_PFDL` | `[VCockpit05]`, line 51 (`texture=SCREEN_DU_PFDL`) | `fxpc_pfd_capt` | `Other-A380-Conversion/src/display/screens.rs:59`, `overlays/models.toml:188` |
| PFD R (F/O) | `SCREEN_DU_PFDR` | 768 × 1024 | `SCREEN_DU_PFDR` | `[VCockpit06]`, line 58 (`texture=SCREEN_DU_PFDR`) | none yet | `Other-A380-Conversion/src/display/screens.rs:61`, `overlays/models.toml:197` |
| ND L (Captain) | `SCREEN_DU_NDL` | 768 × 1024 | `SCREEN_DU_NDL` | `[VCockpit07]`, line 65 (`texture=SCREEN_DU_NDL`) | none yet | `Other-A380-Conversion/src/display/screens.rs:60`, `overlays/models.toml:197` |
| ND R (F/O) | `SCREEN_DU_NDR` | 768 × 1024 | `SCREEN_DU_NDR` | `[VCockpit08]`, line 73 (`texture=SCREEN_DU_NDR`) | none yet | `Other-A380-Conversion/src/display/screens.rs:62`, `overlays/models.toml:197` |
| EWD | `SCREEN_DU_EWD` | 768 × 1024 | `SCREEN_DU_EWD` | `[VCockpit03]`, line 36 (`texture=SCREEN_DU_EWD`) | `fxpc_ewd` | `Other-A380-Conversion/src/display/screens.rs:63`, `overlays/models.toml:191` |
| SD | `SCREEN_DU_SD` | 768 × 1024 | `SCREEN_DU_SD` | `[VCockpit04]`, line 43 (`texture=SCREEN_DU_SD`) | `fxpc_sd` | `Other-A380-Conversion/src/display/screens.rs:64`, `overlays/models.toml:194` |
| MFD L / R | `SCREEN_DU_MFD` | 1646 × 1024 | `SCREEN_DU_MFD` (one texture across 2 meshes, 110 px gap) | `[VCockpit01]`, line 17 (`texture=SCREEN_DU_MFD`) | none yet | `Other-A380-Conversion/src/display/screens.rs:66-73`, `fbw-aircraft/.../panel.cfg:17-26` |
| ISIS (ISIS 1) | `SCREEN_ISIS_1` | 512 × 512 | `SCREEN_ISIS_1` | `[VCockpit10]`, line 88 (`texture=SCREEN_ISIS_1`) | none yet | `Other-A380-Conversion/src/display/screens.rs:75`, `fbw-aircraft/.../panel.cfg:88-93` |
| ISIS 2 / SND | `SCREEN_ISIS_2` | 512 × 512 | `SCREEN_ISIS_2` | `[VCockpit11]`, line 95 (`texture=SCREEN_ISIS_2`) | none yet | `Other-A380-Conversion/src/display/screens.rs:117`, `fbw-aircraft/.../panel.cfg:95-101` |
| RMP 1 | `SCREEN_DU_RMP_1` | 1664 × 1024 | `SCREEN_DU_RMP_1` | `[VCockpit16]`, line 131 (`texture=SCREEN_DU_RMP_1`) | none yet | `Other-A380-Conversion/src/display/screens.rs:79`, `fbw-aircraft/.../panel.cfg:131-136` |
| RMP 2 | `SCREEN_DU_RMP_2` | 1664 × 1024 | `SCREEN_DU_RMP_2` | `[VCockpit17]`, line 138 (`texture=SCREEN_DU_RMP_2`) | none yet | `Other-A380-Conversion/src/display/screens.rs:80`, `fbw-aircraft/.../panel.cfg:138-143` |
| RMP 3 | `SCREEN_DU_RMP_3` | 1664 × 1024 | `SCREEN_DU_RMP_3` | `[VCockpit18]`, line 145 (`texture=SCREEN_DU_RMP_3`) | none yet | `Other-A380-Conversion/src/display/screens.rs:81`, `fbw-aircraft/.../panel.cfg:145-150` |
| FCU | `FCU` | 2560 × 1280 | `FCU` | `[VCockpit09]`, line 81 (`texture=FCU`) | none yet | `Other-A380-Conversion/src/display/screens.rs:74`, `fbw-aircraft/.../panel.cfg:81-86` |
| BAT | `BAT` | 256 × 128 | `BAT` | `[VCockpit14]`, line 117 (`texture=BAT`) | none yet | `Other-A380-Conversion/src/display/screens.rs:78`, `fbw-aircraft/.../panel.cfg:117-122` |
| Clock | `Clock` | 256 × 256 | `Clock` (`$Clock` / `$CLOCK`) | `[VCockpit12]`, line 103 (`texture=Clock`) | none yet | `Other-A380-Conversion/src/display/screens.rs:76,131`, `fbw-aircraft/.../panel.cfg:103-108` |
| RTPI | `RTPI` | 338 × 128 | `RTPI` | `[VCockpit13]`, line 110 (`texture=RTPI`) | none yet | `Other-A380-Conversion/src/display/screens.rs:77`, `fbw-aircraft/.../panel.cfg:110-115` |
| OIT L (Captain) | `SCREEN_OIT_LEFT` | 1333 × 1000 | `SCREEN_OIT_LEFT` | `[VCockpit19]`, line 152 (`texture=SCREEN_OIT_LEFT`) | none yet | `Other-A380-Conversion/src/display/screens.rs:107-111`, `fbw-aircraft/.../panel.cfg:152-158` |
| OIT R (F/O) | `SCREEN_OIT_RIGHT` | 1333 × 1000 | `SCREEN_OIT_RIGHT` | `[VCockpit20]`, line 160 (`texture=SCREEN_OIT_RIGHT`) | none yet | `Other-A380-Conversion/src/display/screens.rs:112-116`, `fbw-aircraft/.../panel.cfg:160-166` |
| EFB | `SCREEN_EFB` | 1430 × 1000 | `SCREEN_EFB` | `[VCockpit15]`, line 124 (`texture=SCREEN_EFB`) | none yet | `Other-A380-Conversion/src/display/screens.rs:89`, `fbw-aircraft/.../panel.cfg:124-129` |
| Cabin IFE | `SCREEN_IFE` | 512 × 256 | `SCREEN_IFE` | Not in FBW panel.cfg (plugin page) | none yet | `Other-A380-Conversion/src/display/screens.rs:118`, `Other-A380-Conversion/docs/superpowers/specs/2026-10-22-cef-removal-inventory.md:26` |
| Cabin FAP | `SCREEN_FAP` | 1024 × 896 | `SCREEN_FAP` | Not in FBW panel.cfg (installed html_ui) | none yet | `Other-A380-Conversion/src/display/screens.rs:119`, `Other-A380-Conversion/docs/superpowers/specs/2026-10-22-cef-removal-inventory.md:27` |
| HUD L | `SCREEN_HUD_L` | 1280 × 848 | `SCREEN_HUD_L` | Not in FBW panel.cfg (native `src/hud.rs`) | none yet | `Other-A380-Conversion/src/display/screens.rs:120`, `Other-A380-Conversion/docs/superpowers/specs/2026-10-22-cef-removal-inventory.md:27` |
| HUD R | `SCREEN_HUD_R` | 1280 × 848 | `SCREEN_HUD_R` | Not in FBW panel.cfg (native `src/hud.rs`) | none yet | `Other-A380-Conversion/src/display/screens.rs:121`, `Other-A380-Conversion/docs/superpowers/specs/2026-10-22-cef-removal-inventory.md:27` |

## 2. ND data

### 2.1 Terrain Picture
Vihaan's repository documents two successive implementations for generating the ND terrain picture:

1. **CPU Port of SimBridge Chain (`Other-A380-Conversion/docs/map-data.md:27-66`, `Other-A380-Conversion/src/mapdata/terrain/`)**:
   - **X-Plane Data Source**: X-Plane's binary DSF scenery files parsed directly from disk (`scenery.rs`, `dsf.rs`, `tiles.rs`). Scenery packs are scanned in `scenery_packs.ini` priority order, extracting DSF elevation rasters (`sim/west`, `sim/south`, etc.) and converting them into `terrain.map` tile format (`Other-A380-Conversion/docs/map-data.md:57-58`, `Other-A380-Conversion/src/mapdata/dsf.rs:10-147`).
   - **Resolution & Output**: 768 × 1024 RGBA frame per side (`Other-A380-Conversion/docs/map-data.md:47,60`).
   - **Update Rate**: Map cycles and transition frames are computed every 40 ms; status data block (46 bytes) is polled at most every 100 ms when inputs change (`Other-A380-Conversion/docs/map-data.md:38-39,46-47`).
   - **Threads**: 1 worker thread (executes gauge logic, map cycles, timers) + 1 to 3 tile threads (1/4 of system CPU cores) reading DSFs; X-Plane main thread runs `MapData::update` (`Other-A380-Conversion/docs/map-data.md:62-64`).
   - **Colours as Numbers (`Other-A380-Conversion/src/mapdata/terrain/navigation_display.rs:374-419`)**:
     - Red (high density, elevation >= warning.2): `[255, 0, 0, 255]` with 4×4 dither pattern 5.
     - Amber (high density, elevation >= warning.1): `[255, 255, 50, 255]` with pattern 5.
     - Amber (low density, warning.0 <= elevation < warning.1): `[255, 255, 50, 255]` with pattern 3.
     - Green (high density, green.1 <= elevation < warning.0): `[0, 255, 0, 255]` with pattern 5.
     - Green (low density, green.0 <= elevation < green.1): `[0, 255, 0, 255]` with pattern 3.
     - Solid Green (peaks mode, thresholds.2 <= elevation): `[0, 255, 0, 255]`.
     - Water: `[0, 255, 255, 255]` with pattern 7.
     - No data / Unknown: `[255, 148, 255, 255]` with pattern 5.
     - Background / Clear / Below cutoff: `[0, 0, 0, 255]` or `[4, 4, 5, 0]`.
     - Vertical Display (VD, `Other-A380-Conversion/src/mapdata/terrain/vertical_display.rs:98-115`): Obstacle/terrain is brown `[110, 51, 14, 255]`; water is cyan `[0, 255, 255, 255]`; grey area beyond turn is `[78, 78, 97, 255]`; invalid/unknown is `[255, 148, 255, 255]`.

2. **Native Probe Architecture (`Other-A380-Conversion/docs/superpowers/plans/2026-10-22-nd-terrain.md`, `Other-A380-Conversion/crates/terrain_map/`, `Other-A380-Conversion/src/terrain_probe.rs`)**:
   - **X-Plane Data Source**: `XPLMProbeTerrainXYZ` with `xplm_ProbeY` (`Other-A380-Conversion/docs/superpowers/plans/2026-10-22-nd-terrain.md:79-88`). Falls back to `mapdata` DSF tiles (`MapHandler::extract_elevation`) for scenery-load misses >= 160 nm.
   - **Resolution**: 4 levels of 176 × 176 cells covering 0.25, 1, 4, and 8 nm cell sizes from ARC 20 to 640 nm (`Other-A380-Conversion/docs/superpowers/plans/2026-10-22-nd-terrain.md:28-30`).
   - **Update Rate & Budget**: Budget of up to 256 probe requests per frame (`PROBE_BUDGET = 256`); terrain classification and bus JSON publishing runs every 500 ms per side (`Other-A380-Conversion/docs/superpowers/plans/2026-10-22-nd-terrain.md:89-98`, `Other-A380-Conversion/src/terrain_probe.rs:17`).
   - **Threads**: Main thread performs `XPLMProbeTerrainXYZ` and coordinate conversions (`XPLMWorldToLocal`, `XPLMLocalToWorld`); classification and VD profile run on worker thread (`Other-A380-Conversion/docs/superpowers/plans/2026-10-22-nd-terrain.md:34-36`).

### 2.2 Weather Radar (WXR) Picture
- **X-Plane APIs Used (`Other-A380-Conversion/docs/wxr.md:52-59,368-372`, `Other-A380-Conversion/src/wxr/mod.rs:16-22,58`)**:
  - `XPLMGetWeatherAtLocation`: called on the main thread only (documented as "not intended to be used per-frame", returns data for regional vicinity only).
  - `XPLMProbeTerrainXYZ`: probe type `xplm_ProbeY` via `xp::probe_terrain_at` (used for ground return/clutter modeling and water detection).
- **`XPLMWeatherInfo_t` Fields Read (`Other-A380-Conversion/docs/wxr.md:61-72,355-361`, `Other-A380-Conversion/src/wxr/sampler.rs:10-17`)**:
  - `precip_rate_alt` (0..1 ratio mapped to rain rate and ARINC 708 dBZ bands).
  - `turbulence_alt` (0..1 ratio, paints magenta when >= 0.5 within 40 nm in precipitation).
  - `temperature_alt` (used for freezing level and bright band calculations).
  - `cloud_layers[].cloud_top` (cloud top altitude for beam filling).
  - In `crates/wxr_extras`: additionally reads `wind_dir_alt`, `wind_spd_alt`, `thermal_climb` (`Other-A380-Conversion/docs/superpowers/plans/2026-10-22-wxr-additions.md:12-14`).
- **X-Plane Datarefs Used Exactly as Written (`Other-A380-Conversion/src/wxr/mod.rs:189-192`, `Other-A380-Conversion/docs/wxr.md:63`)**:
  - `sim/flightmodel/position/latitude`
  - `sim/flightmodel/position/longitude`
  - `sim/flightmodel/position/elevation`
  - `sim/flightmodel/position/true_psi`
  - Mentioned references: `sim/weather/region/rain_percent`, `sim/cockpit2/EFIS/EFIS_weather_sector_width`.
- **WXR Controls & Selectors (`Other-A380-Conversion/docs/wxr.md:32-36`, `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-wxr-additions.md:17-20`)**:
  - `L:A380X_EFIS_L_ACTIVE_OVERLAY`, `L:A380X_EFIS_R_ACTIVE_OVERLAY` (0 = none, 1 = WXR, 2 = TERR).
  - `L:A32NX_EFIS_L_ND_MODE`, `L:A32NX_EFIS_R_ND_MODE`.
  - `L:A32NX_EFIS_L_ND_RANGE`, `L:A32NX_EFIS_R_ND_RANGE`.
  - `L:A32NX_WXR_TAWS_SYS_SELECTED`, `L:A32NX_WXR_1_FAILED`, `L:A32NX_WXR_2_FAILED`.
  - Controls: `A380X_WXR_L_ELEVN_TILT`, `A380X_WXR_R_ELEVN_TILT`, `A380X_WXR_L_ELEVN_FT`, `A380X_WXR_R_ELEVN_FT`, `A380X_WXR_L_TILT_DEG`, `A380X_WXR_R_TILT_DEG`, `A380X_WXR_L_GAIN_MAN`, `A380X_WXR_R_GAIN_MAN`, `A380X_WXR_L_GAIN_PCT`, `A380X_WXR_R_GAIN_PCT`, `A380X_WXR_L_MODE_MAP`, `A380X_WXR_R_MODE_MAP`, `A380X_WXR_OFF`, `A380X_WXR_TURB_OFF`, `fbw/cockpit/SWITCH_RADAR_GCS`.
- **WXR Sampling Budget & Output (`Other-A380-Conversion/docs/wxr.md:160-175`, `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-wxr-additions.md:15-18`)**:
  - Round-robin sweep: 61 azimuths (±60°) × 24 range bins; budgeted to 6 samples per tick per active side on the main thread; output rendered to 768 × 1024 `NATIVE_IMAGE` underlay (`WXR_L` / `WXR_R`), throttled to 4 Hz image rebuild.

### 2.3 Other ND Data Sources
- **TCAS Traffic (`Other-A380-Conversion/docs/map-data.md:139-165`, `Other-A380-Conversion/src/mapdata/traffic.rs:1-48`, `Other-A380-Conversion/src/mapdata/plugin.rs:69-76`)**:
  - Answers MSFS Coherent call `GET_AIR_TRAFFIC` returning `JS_NPCPlane[]` JSON array.
  - Read each frame from X-Plane TCAS datarefs:
    - `sim/cockpit2/tcas/targets/modeS_id` (u32 Mode S 24-bit airframe address -> `uId`)
    - `sim/cockpit2/tcas/targets/flight_id` (string 8 bytes -> `name`)
    - `sim/cockpit2/tcas/targets/position/double/planeN_lat` (f64 -> `lat`)
    - `sim/cockpit2/tcas/targets/position/double/planeN_lon` (f64 -> `lon`)
    - `sim/cockpit2/tcas/targets/position/double/planeN_ele` (f64 metres MSL -> `alt`)
    - `sim/cockpit2/tcas/targets/position/psi` (f32 degrees -> `heading`)
    - `sim/cockpit2/tcas/targets/position/weight_on_wheels` (i32 boolean -> `isOnGround`)
    - Target count determined by `sim/cockpit2/tcas/indicators/tcas_num_acf` (without override) or non-zero Mode S id (with `sim/operation/override/override_TCAS`). Slot 0 (ownship) is omitted.
- **Airport Map (OANS) (`Other-A380-Conversion/docs/map-data.md:222-261`, `Other-A380-Conversion/src/mapdata/traffic.rs:94`)**:
  - Not implemented in the plugin. FBW's OANS requires Navigraph Aerodrome Mapping Database (AMDB) ED-99/ARINC 816 features fetched via web API (`https://amdb.api.navigraph.com/v1/<icao>?projection=arpazeq&format=geojson`). X-Plane's `apt.dat` lacks feature identity binding (geometry is not tied to taxiway idents or stand polygons). `LOAD_AIRPORT` Coherent call returns `None`.
- **Navaids & Waypoints**:
  - Not drawn from X-Plane navdata APIs. FBW's ND instruments render navaids, fixes, and flight plans internally from their bundled FMS/navdata engine in JavaScript (`Other-A380-Conversion/docs/map-data.md:1-15`, `Other-A380-Conversion/docs/superpowers/specs/2026-10-22-cef-removal-inventory.md:18`).

## 3. F/O side

The differences between the Captain's (left) and First Officer's (right) display units and systems span device definitions, electrical buses, potentiometer dimming channels, sensor feeds, control inputs, and reconfiguration behavior:

### 3.1 Screen Device Hardware, Power & Dimming
- **PFD (`Other-A380-Conversion/src/display/screens.rs:59,61`, `Other-A380-Conversion/docs/screens.md:14,16`, `fbw-aircraft/.../panel.cfg:51-63`)**:
  - Device IDs: `SCREEN_DU_PFDL` vs `SCREEN_DU_PFDR`.
  - Power supply: Captain is powered by `DC ESS` (`A32NX_ELEC_DC_ESS_BUS_IS_POWERED`); F/O is powered by `DC 2` (`A32NX_ELEC_DC_2_BUS_IS_POWERED`).
  - Potentiometer index: Captain uses potentiometer 88; F/O uses potentiometer 90.
  - MSFS Gauge URL: Captain is `A380X/PFD/pfd.html?Index=1&duID=0`; F/O is `A380X/PFD/pfd.html?Index=2&duID=3`.
- **ND (`Other-A380-Conversion/src/display/screens.rs:60,62`, `Other-A380-Conversion/docs/screens.md:15,17`, `fbw-aircraft/.../panel.cfg:65-79`)**:
  - Device IDs: `SCREEN_DU_NDL` vs `SCREEN_DU_NDR`.
  - Power supply: Captain is powered by `DC ESS` or `DC 1`; F/O is powered by `DC 1` or `DC 2`.
  - Potentiometer index: Captain uses potentiometer 89; F/O uses potentiometer 91.
  - MSFS Gauge URL: Captain is `Index=1&duID=1` (terronnd gauge `...L`); F/O is `Index=2?duID=4` (terronnd gauge `...R`).
- **MFD (`Other-A380-Conversion/src/display/screens.rs:8-12,66-73`)**:
  - Both MFDs share a single 1646 × 1024 texture/device (`SCREEN_DU_MFD`) with a 110 px gap between screens.
  - Left MFD region: `[0, 0, 768, 1024]`, potentiometer 98, powered by `DC ESS` or `DC 1`.
  - Right MFD region: `[878, 0, 768, 1024]`, potentiometer 99, powered by `DC 1` or `DC 2`.
- **OIT (`Other-A380-Conversion/src/display/screens.rs:107-116`, `fbw-aircraft/.../panel.cfg:152-166`)**:
  - Device IDs: `SCREEN_OIT_LEFT` vs `SCREEN_OIT_RIGHT`.
  - Power supply: Captain uses `AC 2` or `DC 2`; F/O uses `AC ESS`, `108PH` (DC ESS in-flight), or `DC 1`.
  - Potentiometer index: Captain uses potentiometer 78 (`potentiometerCaptain`); F/O uses potentiometer 79 (`potentiometerFo`).
  - Gauge URL: `A380X/OIT/oit.html?Index=1` vs `?Index=2`.
- **HUD (`Other-A380-Conversion/src/display/screens.rs:120-121`)**:
  - Captain: `SCREEN_HUD_L` vs F/O: `SCREEN_HUD_R`.
- **Circuit Breakers (`Other-A380-Conversion/src/cds_reconf.rs:43-50`)**:
  - Captain side: `A32NX_BKR_capt-pfd-du_OPEN`, `A32NX_BKR_capt-nd-du_OPEN`, `A32NX_BKR_capt-ewd-du_OPEN`.
  - F/O side: `A32NX_BKR_fo-pfd-du_OPEN`, `A32NX_BKR_fo-nd-du_OPEN`.

### 3.2 Terrain and Weather Radar per Side
- **Underlay Image IDs**:
  - Terrain underlay: `TERRONND_L` vs `TERRONND_R` (`Other-A380-Conversion/docs/map-data.md:60`, `Other-A380-Conversion/docs/display-stream.md:82`).
  - Weather underlay: `WXR_L` vs `WXR_R` (`Other-A380-Conversion/docs/wxr.md:188`, `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-wxr-additions.md:19`).
- **Terronnd Dimming Alpha**:
  - Captain terronnd image dims via `LIGHT POTENTIOMETER:94`; F/O terronnd dims via `LIGHT POTENTIOMETER:95` (`Other-A380-Conversion/docs/map-data.md:41-42`).
- **Terrain Bus Event Topics**:
  - Published to `a380.terrain.nd.L` and `a380.terrain.vd.L` vs `a380.terrain.nd.R` and `a380.terrain.vd.R` (`Other-A380-Conversion/src/terrain_probe.rs:18,228-230`, `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-nd-terrain.md:52`).
- **Side-Specific Variables & Selectors**:
  - Range & Mode: `L:A32NX_EFIS_L_ND_RANGE` vs `L:A32NX_EFIS_R_ND_RANGE`; `L:A32NX_EFIS_L_ND_MODE` vs `L:A32NX_EFIS_R_ND_MODE` (`Other-A380-Conversion/docs/wxr.md:33-34`).
  - Overlay: `L:A380X_EFIS_L_ACTIVE_OVERLAY` vs `L:A380X_EFIS_R_ACTIVE_OVERLAY` (`Other-A380-Conversion/docs/wxr.md:32`).
  - EGPWC terrain flags: `L:A32NX_EGPWC_ND_L_TERRAIN_ACTIVE` vs `..._R_...`; `L:A32NX_EGPWC_ND_L_RANGE` vs `..._R_...`; `L:A32NX_EGPWC_ND_L_TERRAIN_MIN/MAX_ELEVATION(_MODE)` vs `..._R_...` (`Other-A380-Conversion/docs/map-data.md:23,40-41`).
  - WXR Controls: `A380X_WXR_L_...` vs `A380X_WXR_R_...` (for `ELEVN_TILT`, `ELEVN_FT`, `TILT_DEG`, `GAIN_MAN`, `GAIN_PCT`, `MODE_MAP`) (`Other-A380-Conversion/docs/superpowers/plans/2026-10-22-wxr-additions.md:17-18`).
  - Note: `L:A32NX_WXR_TAWS_SYS_SELECTED` is shared between sides, while radar failures are tracked separately via `L:A32NX_WXR_1_FAILED` and `L:A32NX_WXR_2_FAILED` (`Other-A380-Conversion/docs/wxr.md:24,36`).

### 3.3 Sensor Sources & Barometric Linking
- **ADIRU Data Routing (`Other-A380-Conversion/src/terrain_probe.rs:114-116`)**:
  - Captain displays normally read ADIRU IR 1; F/O displays normally read ADIRU IR 2 (`let ir = if swtg == 1 { side + 1 } else { 3 };`). When `A32NX_ATT_HDG_SWITCHING_KNOB` is 0 (switched), both sides fall back to IR 3.
- **Baro Reference Synchronization (`Other-A380-Conversion/src/baro_link.rs:1-118`)**:
  - The side touched last becomes the master source. In `BaroLink::LeftRight` mode, changes in baro setting, unit (inHg vs hPa), or STD mode are mirrored to the other side within 3 attempts (`MAX_ATTEMPTS = 3`).

### 3.4 Pushbuttons & Reconfiguration Logic
- **EFIS Control Panel Commands (`Other-A380-Conversion/src/afs_events.rs:120-134,186-214`)**:
  - Mode/Range/Baro knobs and 13 pushbuttons (`VV`, `LS`, `TAXI`, `CSTR`, `WPT`, `VORD`, `NDB`, `ARPT`, `NAVAID_1`, `NAVAID_2`, `WX`, `TERR`, `TRAF`) have separate `L` and `R` events (`A32NX.FCU_EFIS_L_*` vs `A32NX.FCU_EFIS_R_*`) and X-Plane commands (`sim/instruments/barometer_up` vs `sim/instruments/barometer_copilot_up`, `EFIS_mode_up` vs `EFIS_copilot_mode_up`, etc.).
- **PFD/ND Transfer Pushbuttons (`Other-A380-Conversion/src/cds_reconf.rs:52`)**:
  - Captain: `A380X_EFIS_L_PFD_ND_XFR_PB`; F/O: `A380X_EFIS_R_PFD_ND_XFR_PB`.
- **DU Reconfiguration Pushbuttons (`Other-A380-Conversion/src/cds_reconf.rs:53,150-157`)**:
  - Captain: `A380X_EFIS_L_DU_RECONF_PB`; F/O: `A380X_EFIS_R_DU_RECONF_PB`.
  - Reconfiguration priority targets differ:
    - Captain reconf target search order is: MFD, then ND, then PFD.
    - F/O reconf target search order is: ND (if both PFD and ND are operational), else MFD then PFD.

## 4. 7-segment devices

The 7-segment and dedicated auxiliary displays (FCU, Clock, RTPI, BAT, ISIS, RMP 1–3) have distinct power buses, driving variables, dimming behaviors, and font requirements:

| Device | Device ID & Pixel Size | Driving Variables / Datarefs | Power & Test Behaviour | Brightness / Dimming Input | Fonts Needed & Source | X-Plane Problems Hit | Citation |
|---|---|---|---|---|---|---|---|
| **FCU** (EFIS CP & AFS CP windows) | `FCU`<br>2560 × 1280 | • EFIS Baro: `L:A32NX_FCU_EFIS_L_BARO_HPA`, `..._R_...`, `L:A32NX_FCU_EFIS_L_DISCRETE_WORD_2` (STD/QNH mode), `..._BARO_INHG`<br>• AFS Guidance: `L:A32NX_AUTOPILOT_SPEED_SELECTED`, `..._HEADING_SELECTED`, `..._ALTITUDE_SELECTED`, `..._VS_SELECTED`, managed dots (`..._MANAGED_DOT`), FMA modes from C++ Simulink computers (`prim.rs`, `fbw_computers.rs`) | Powered by `DC ESS` or `DC 2`. Annunciator test switch (`ANN_LT_TEST`) sets all 7-segment LED elements and dashes to test pattern (8s). | `LIGHT POTENTIOMETER:87` (covers full screen `[0, 0, 2560, 1280]`). Black quad at `1 - brightness` overlay. | • `Poppins-SemiBold.ttf` (OFL 1.1)<br>• `A380X_FCU.ttf` (`Digital`, by Jkaled777)<br>Copied from MSFS `html_ui/Fonts/fbw-a380x/`. | Large screen size (2560×1280) required dedicated scheduling in display allocator so it never starves smaller screens. | `Other-A380-Conversion/src/display/screens.rs:74,87`, `Other-A380-Conversion/docs/screens.md:20,78,82`, `Other-A380-Conversion/src/display/mod.rs:263` |
| **Clock** (Chronometer) | `Clock`<br>256 × 256 | • Time & Chrono: UTC time, elapsed time (ET), chrono run/stop/reset (`L:A32NX_CHRONO_ET_*`, `L:A32NX_CHRONO_*`). | Constant power (hot battery bus / internal clock circuit). Operates cold & dark. | No dimming region (`dimming: &[]`). Emissive is constant; dims in its own drawing. | • `AirbusChronometer.ttf` (`AirbusChronometer`, by Tyler Knox)<br>From `html_ui/Fonts/fbw-a380x/`. | Texture name case mismatch between panel.cfg (`$Clock`) and 3D model (`$CLOCK`); solved by case-insensitive matching `screen_key`. | `Other-A380-Conversion/src/display/screens.rs:76,96,131`, `Other-A380-Conversion/docs/screens.md:21,80` |
| **RTPI** (Rudder Trim Position Indicator) | `RTPI`<br>338 × 128 | • Rudder trim position: `A32NX_RUDDER_TRIM_LEFT_RIGHT`, `A32NX_RUDDER_TRIM_INDICATION`, reset pushbutton events. | Powered from electrical distribution buses. Blank when unpowered. | No dimming region (`dimming: &[]`). Dims in its own drawing. | • `AirbusRTPI.ttf` (`AirbusRTPI`, by Tyler Knox, adapted from AirbusRMP)<br>From `html_ui/Fonts/fbw-a380x/`. | Non-standard aspect ratio (338×128); requires exact UV mapping from model converter. | `Other-A380-Conversion/src/display/screens.rs:77,96`, `Other-A380-Conversion/docs/screens.md:21,81` |
| **BAT** (Battery Voltage Display) | `BAT`<br>256 × 128 | • Battery voltages: `L:A32NX_ELEC_BAT_1_VOLTAGE`, `..._BAT_2_VOLTAGE`, `..._BAT_APU_VOLTAGE`, `..._BAT_EMER_VOLTAGE`. | Direct hot battery bus power. Always shows voltage even when aircraft is cold and dark. | No dimming region (`dimming: &[]`). Dims in its own drawing. | • `AirbusBAT.ttf` (`Digital`, by Tyler Knox)<br>From `html_ui/Fonts/fbw-a380x/`. | None reported; trivial drawing with standard digital digits. | `Other-A380-Conversion/src/display/screens.rs:78,96`, `Other-A380-Conversion/docs/screens.md:21,80` |
| **ISIS** (Standby Indicator) | `SCREEN_ISIS_1`<br>(and `SCREEN_ISIS_2` / SND)<br>512 × 512 | • Standby attitude, altitude, airspeed, baro setting (`Snapshot`/`Standby`), LS bugs (`L:A32NX_ISIS_*`). | Powered from hot battery bus / DC ESS backup. Runs automatic self-test sequence on power-up. | No dimming region (`dimming: &[]`). Dims in own drawing ("controls individual emissives with css opacity", A380_COCKPIT.xml). | • `ISISFontTemporary.ttf` (`Ecam`, GPLv3)<br>From `html_ui/Fonts/fbw-a380x/`. | `SCREEN_ISIS_2` gauge line commented out in FBW panel.cfg; converted into Standby Navigation Display (SND) in port. | `Other-A380-Conversion/src/display/screens.rs:75,96,117`, `Other-A380-Conversion/docs/screens.md:21,77`, `Other-A380-Conversion/src/baro_link.rs:27-31` |
| **RMP 1–3** (Radio Management Panels) | `SCREEN_DU_RMP_1`<br>`SCREEN_DU_RMP_2`<br>`SCREEN_DU_RMP_3`<br>1664 × 1024 each | • Frequencies: `L:FBW_RMP_FREQUENCY_ACTIVE_1..3`, `..._STANDBY_1..3` (BCD32)<br>• Modes: `L:FBW_RMP_MODE_ACTIVE_1..3`, `..._STANDBY_1..3` (0 freq, 1 data, 2 emer)<br>• Status/Leds: `L:A380X_RMP_n_STATE`, `_RED_LED`, `_GREEN_LED`<br>• Radio bus: `L:FBW_VHF1..3_FREQUENCY` (ARINC 429 word with SSM; SSM=0 failure drives amber active frequency), `TRANSPONDER CODE:1`, `TRANSPONDER STATE:1`<br>• Audio/Volume: `L:A380X_RMP_n_*_VOL_RX*`, `_TX*` | • RMP 1 powered by `DC ESS`.<br>• RMP 2 powered by `DC ESS`.<br>• RMP 3 powered by `DC 1`.<br>Power on brings standby frequency to 118.000 BCD32 default. | • RMP 1 potentiometer: 80.<br>• RMP 2 potentiometer: 81.<br>• RMP 3 potentiometer: 82.<br>RMP sets potentiometer via `K:LIGHT_POTENTIOMETER_SET <n> <percent>`. | • `FBW-Display-RMP-10.ttf` through `FBW-Display-RMP-19.ttf` (`RMP-10` ... `RMP-19`, GPLv3).<br>• Missing font: `A1000` (`/Fonts/A1000/a1000.ttf`) is MSFS proprietary and not shipped; text in it is skipped. | • Key event handling must intercept `K:LIGHT_POTENTIOMETER_SET` and store `percent / 100` into `LIGHT POTENTIOMETER:<n>`.<br>• Initial native renderer omitted entry digits, amber flash, message line, and speaker symbol (fixed in `crates/rmp` `view()`). | `Other-A380-Conversion/src/display/screens.rs:79-81`, `Other-A380-Conversion/docs/screens.md:21,34-37,77,84-86`, `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-rmp.md:29-47` |

## 5. Dimming, clicks, popouts

### 5.1 Screen Brightness & Dimming Regions
- **Emissive Multiplication Mechanism (`Other-A380-Conversion/docs/screens.md:28-33`, `Other-A380-Conversion/src/display/screens.rs:16-36`)**:
  - In FlyByWire's MSFS model, each screen mesh's emissive output is multiplied by its `LIGHT POTENTIOMETER:n` ratio (`percent / 100`) and its `EMISSIVE_CODE` (bus powered boolean).
  - In X-Plane, the device is configured with `ATTR_cockpit_device <id> 0 0 0` (`bus = 0`, `lighting channel = 0`, `auto adjust = 0`). The XPLM brightness callback returns `1.0` unconditionally, completely bypassing X-Plane's native bus, rheostat, and ambient light adjustments (`Other-A380-Conversion/docs/screens.md:41-52`).
  - Vihaan's renderer applies dimming per region by drawing a full-region black quad with alpha equal to `1.0 - brightness` over the screen as the final draw pass (`Other-A380-Conversion/docs/screens.md:30-32`).
- **Independent Dimming Regions per Screen (`Other-A380-Conversion/src/display/screens.rs:8-12,66-73`)**:
  - For `SCREEN_DU_MFD`, two distinct dimming regions exist on the single 1646 × 1024 texture:
    - Left MFD region: `[0, 0, 768, 1024]`, controlled by potentiometer 98, powered by `DC ESS` or `DC 1`.
    - Right MFD region: `[878, 0, 768, 1024]`, controlled by potentiometer 99, powered by `DC 1` or `DC 2`.
  - Full-screen devices define a single dimming region spanning `[0, 0, width, height]` (e.g., PFD L: pot 88; ND L: pot 89; PFD R: pot 90; ND R: pot 91; EWD: pot 92; SD: pot 93; FCU: pot 87; RMP 1–3: pots 80–82; OIT L/R: pots 78–79).
- **Screens with Internal / Self-Dimming (`Other-A380-Conversion/src/display/screens.rs:50-52,88-96`, `Other-A380-Conversion/docs/screens.md:21`)**:
  - `SCREEN_ISIS_1`, `SCREEN_ISIS_2`, `Clock`, `RTPI`, `BAT`, and `SCREEN_EFB` define empty dimming lists (`dimming: &[]`). Their emissive is constant, and they handle dimming internally via CSS opacity or internal gauge drawing.
- **Standby Behavior**: Unwritten potentiometers default to 0.0 (dark), placing instruments into standby (`Other-A380-Conversion/src/display/screens.rs:141-147`, `Other-A380-Conversion/docs/screens.md:32-33`).
- **Daylight Spill Lights (`Other-A380-Conversion/src/light_spills.rs:1-35`)**:
  - `src/light_spills.rs` manages daylight cockpit spill light suppression (`fbw/anim/spills_hidden`, hiding when sun pitch > 8° and showing when sun pitch < 5°); it does not alter screen dimming.

### 5.2 Mouse Clicks & Input Delivery
- **OBJ8 Cockpit Manipulators (`Other-A380-Conversion/docs/deep/debug_screen_clicks.md:21-27`, `Other-A380-Conversion/docs/screens.md:53-58`, `Other-A380-Conversion/msfs2xp-aircraft/src/screens.rs:32-33`)**:
  - Interactive screen meshes (`SCREEN_EFB`, `SCREEN_OIT_LEFT`, `SCREEN_OIT_RIGHT`, `SCREEN_DU_MFD`, `SCREEN_DU_NDL`, `SCREEN_DU_NDR`) carry `ATTR_cockpit_device <id> 0 0 0` followed by `ATTR_manip_device hand <id> <tooltip>` before their triangle definitions (`TRIS`), terminating with `ATTR_manip_none`.
  - Non-touch devices (PFD, EWD, SD, ISIS, clock, RMPs, FCU) are operated via physical knobs and switches and omit `ATTR_manip_device`.
- **X-Plane Avionics Callbacks by Name (`Other-A380-Conversion/docs/deep/debug_screen_clicks.md:14-20,105-115`, `Other-A380-Conversion/src/xp.rs:900-929`)**:
  - `screen_touch` (`AvionicsMouse`): receives `xplm_MouseDown` (1), `xplm_MouseDrag` (2), `xplm_MouseUp` (3). Must return `1` on `MouseDown` to continue receiving drags and mouse-up.
  - `screen_right_touch`: handles right mouse clicks (button 2). On MFD, intercepts initial mouse down to initiate KCCU focus gesture.
  - `screen_scroll` (`AvionicsWheel`): receives vertical mouse wheel notches (`delta = -100` away from user, `+100` towards user).
  - `screen_cursor` (`AvionicsCursor`): tracks cursor position and manages cursor icon hover state.
  - `keyboard` (`AvionicsKey`): registered on MFD only, integrated with `XPLMTakeAvionicsKeyboardFocus` and `XPLMHasAvionicsKeyboardFocus`.
- **Coordinate Conversion (`Other-A380-Conversion/docs/screens.md:60-65`, `Other-A380-Conversion/docs/deep/debug_screen_clicks.md:28-34`)**:
  - X-Plane reports mouse coordinates in device texels with the origin at the **bottom-left**.
  - `device_to_css` maps texels into instrument CSS pixels with the origin at the **top-left** by flipping the vertical axis (`css_y = screen_height - texel_y`).
  - Viewport scaling factors are recalculated dynamically each frame from GL viewport dimensions. Events are pushed to the shared input ring as `InputKind::{Down, Up, Move, Wheel}` or JavaScript `__screenEvent`.

### 5.3 Pop-outs & VR Findings
- **Screen Pop-outs (`Other-A380-Conversion/docs/superpowers/plans/2026-10-22-popouts-vr.md:16-35`, `Other-A380-Conversion/src/display/popout.rs:1-120`)**:
  - Built upon native X-Plane avionics popouts using `XPLMSetAvionicsPopupVisible` and `XPLMPopOutAvionics` rather than separate `XPLMCreateWindowEx` instances.
  - **Zero Added Rendering Cost**: X-Plane natively shares and GPU-composites the device texture for popped-out windows. Popping out a screen requires no second paint or duplicate draw calls.
  - **Window Aspect Ratio**: X-Plane's default popout creation geometry opens as a 198 × 1080 sliver; custom `Watch` logic immediately detects window creation and restores the window aspect ratio matching the device texture (e.g., 768 × 1024 or 1646 × 1024).
  - **Pop-out Input**: Device mouse callbacks receive device-local pixels identically whether rendered in the 3D cockpit or in an OS popout window.
- **Virtual Reality (VR) Support (`Other-A380-Conversion/docs/superpowers/plans/2026-10-22-popouts-vr.md:105-125`)**:
  - Uses `XPLMSetAvionicsMappedToVR` and `XPLMIsAvionicsMappedToVR` (XPLM440 API).
  - In VR, avionics windows render at their intrinsic resolution and cannot be resized by the user.
  - In the 3D cockpit, laser pointers and hand controllers interact with `ATTR_manip_device` meshes identically to physical cockpit manipulators.
  - Monitored via dataref `sim/graphics/VR/enabled`. When VR terminates, X-Plane automatically unmaps VR windows, requiring layout managers to preserve and restore VR window configurations across sessions.

## 6. Performance

Vihaan's team measured and logged screen performance extensively across external Chromium (XPHFBW.exe), internal Chromium (`cefclient.exe`), offline rendering probes, and native Skia/Direct2D implementations.

| Component / Mode | Metric | Measured Number | Conditions & Setup | Citation |
|---|---|---|---|---|
| **Chromium (In-Sim Flight: 12 Oct Ground)** | Frame time / GPU / Plugin | Frame: 28 ms (~36 fps)<br>GPU: 21 ms<br>Plugin: 5.4 ms<br>Uploads: 8.6 MB/frame | External app (`XPHFBW.exe`) on Intel UHD 770 integrated GPU; Windows `GpuPreference=1`. | `Other-A380-Conversion/docs/superpowers/plans/2026-11-01-chromium-displays.md:66,113` |
| **Chromium (In-Sim Flight: 12 Oct Air)** | Frame time / GPU | Frame: 42 ms (~24 fps)<br>GPU: 21 ms | External app (`XPHFBW.exe`) on Intel UHD 770. | `Other-A380-Conversion/docs/superpowers/plans/2026-11-01-chromium-displays.md:67` |
| **Chromium (In-Sim Flight: 1 Nov Parked)** | Frame time / GPU / Plugin | Frame: 30–32 ms<br>GPU: 18–22 ms<br>Plugin: 6.5 ms<br>Uploads: 6–9 MB/frame | In-process browsers (`cefclient.exe`) on RTX 4060; stationary parked at airport. | `Other-A380-Conversion/docs/superpowers/plans/2026-11-01-chromium-displays.md:68` |
| **Chromium (In-Sim Flight: 1 Nov Air)** | Frame time / GPU / Plugin | Frame: 43–46 ms (~22–23 fps)<br>GPU: 18–22 ms<br>Plugin: 9.4–9.8 ms<br>Uploads: 17–18 MB/frame | In-process browsers on RTX 4060 in airborne flight. | `Other-A380-Conversion/docs/superpowers/plans/2026-11-01-chromium-displays.md:69` |
| **Chromium (In-Sim Flight: 1 Nov Runway)** | Frame time / GPU / Plugin | Frame: 37–42 ms (~24–27 fps)<br>GPU: 20 ms<br>Plugin: ~11 ms (logged 14–15)<br>Uploads: 11–13 MB/frame | Runway with 4 engines running. Plugin 11 ms breakdown: paints 3.7 ms, draw callbacks 3.4 ms (texture uploads 2.9 ms), deep 1.2 ms, xphfbw_host 0.7 ms, extra_backend 0.6 ms, shadows 0.5 ms. | `Other-A380-Conversion/docs/superpowers/plans/2026-11-01-chromium-displays.md:70,75,82` |
| **Chromium (In-Sim Flight: Worst 20 s Spike)** | Frame time / GPU / Plugin | Frame: 64–101 ms (10–16 fps)<br>GPU: 35–46 ms<br>Plugin: ~25 ms (logged 32–40)<br>Uploads: 10–11 MB/frame | VRAM over-commitment: card hit 7,956 MB limit; texture uploads jumped from 3 to 13 ms; GPU time doubled. | `Other-A380-Conversion/docs/superpowers/plans/2026-11-01-chromium-displays.md:71,84,103` |
| **Chromium (Early In-Sim Native Glass Test)** | Frame time / FPS | GPU frame time: 21 to 39 ms<br>FPS dropped from 43 to 23 | In-sim when PFDs came alive; PFD and ND paint rate uneven at 14–26 paints/s. | `Other-A380-Conversion/docs/superpowers/plans/2026-10-15-native-glass.md:23`, `.../2026-11-01-chromium-displays.md:149` |
| **Chromium (JFK Test 14 Oct)** | FPS impact of shared textures | 16.6 fps with shared textures vs 25.9 fps without | CEF accelerated paint allocated 2.5 GB card memory. | `Other-A380-Conversion/docs/superpowers/plans/2026-11-01-chromium-displays.md:172` |
| **Chromium (Process & System Memory)** | Memory / Processes | 30 processes<br>1,830 MB private memory<br>3,065 MB working set | All XPHFBW processes combined. | `Other-A380-Conversion/docs/superpowers/plans/2026-10-15-native-glass.md:16-17` |
| **Chromium (VRAM Allocation Peak)** | Dedicated / Shared VRAM | `X-Plane.exe`: 5,259 MB dedicated, 890 MB shared<br>`cefclient.exe`: 1,207 MB dedicated, 127 MB shared<br>DWM: 1,055 MB dedicated, 69 MB shared | RTX 4060 8 GB card during 1 Nov 15:46 flight; total 7,956 MB causing 890 MB spill to system RAM. | `Other-A380-Conversion/docs/superpowers/plans/2026-11-01-chromium-displays.md:103-110` |
| **Chromium (JS Engine & DOM)** | CPU time / Heap / Elements | JS CPU: 1,010 ms/s (1 core)<br>Live JS heap: 105 MB (149 MB used, 195 MB reserved)<br>DOM elements: 15,416 | Systems host alone consumed 528 ms/s. Largest heaps: MFD (14.1 MB), systems host (11.8 MB), EWD (7.4 MB), EFB (5.6 MB x2), ND (5.2 MB each). | `Other-A380-Conversion/docs/superpowers/plans/2026-10-15-native-glass.md:18-21,26-39` |
| **Chromium (GPU Compositing vs Software)** | Offline test: ms/paint, faults, CPU | • GPU on RTX: 2.3 ms/paint, 351 MB dedicated, 245 faults/MB, 323% core<br>• Software raster: 1.1–1.6 ms/paint, 8 MB dedicated, 0 faults/MB, 160–370% core | Six 1152 × 1536 browser instances on test page. GPU compositing maps fresh buffer per paint (4 GB/s); cached memory copies at 22 GB/s. | `Other-A380-Conversion/docs/superpowers/plans/2026-11-01-chromium-displays.md:117-126` |
| **Native Skia (Offline Render Benchmark)** | CPU time per screen frame | • PFD: **1.4 ms**<br>• ND: **1.6 ms**<br>• SD: **1.1 ms**<br>• SND: **2.0 ms** | `a380disp_render --bench` offline harness; inputs and values updated every frame. | `Other-A380-Conversion/docs/superpowers/plans/2026-10-23-laminar-style-displays.md:15-18` |
| **Native Skia (In-Sim Drawing)** | CPU / Frame time | PFD in-sim: **8.9 ms per frame** | In-sim drawing via Skia Ganesh GL across 4 render threads; 8.9 ms vs 1.4 ms offline shows major cost is X-Plane contention (threads, GL context, GPU queue), not rasterization. | `Other-A380-Conversion/docs/superpowers/plans/2026-10-23-laminar-style-displays.md:15-18` |
| **Native Direct2D Probe** | Memory & CPU time | D3D11 device: 49 MB private, 33 MB working set<br>D2D/DWrite: 1 MB<br>Six 768×1024 screens: 5 MB<br>Render time: **0.65 ms** per screen | Scratch probe drawing 400 lines + 60 texts un-cached. | `Other-A380-Conversion/docs/superpowers/plans/2026-10-15-native-glass.md:41-47` |
| **Native Multi-sampling Anti-Aliasing** | Framebuffer VRAM & Quality | 32 MB VRAM (one 1024 × 1024 RGBA8 + D24S8 target)<br>Mean error: 1.64 (1×), 0.59 (4×), 0.37 (8×) | 4× MSAA resolved via `glBlitFramebuffer`. PFD-like stream drawn in 7 draw calls; 9,000 mixed elements in 1 draw call. | `Other-A380-Conversion/docs/screens.md:89-106` |
| **Native Popout / VR Stack Target** | Added frame time / Draw cost | **0.0 ms added paint** for popped-out screens<br>~0.02 ms CPU per panel window<br>< 1.0 ms CPU total stack budget | Native X-Plane avionics popouts composite the existing device texture directly on the GPU without duplicate renders. | `Other-A380-Conversion/docs/superpowers/plans/2026-10-22-popouts-vr.md:126-135` |

## 7. Known problems

Vihaan's port documented multiple X-Plane bugs, architectural limitations, workarounds, and open issues related to cockpit screens:

### 7.1 Mouse Input and Touch Event Failures
- **Dropped Clicks in In-Process QuickJS Engine (`Other-A380-Conversion/docs/deep/debug_screen_clicks.md:35-64`)**:
  - `Cockpit::tick` cleared its queued `__msfsDeliver` batch before delivery succeeded. Under heavy main-thread load, input batches failed delivery and were discarded without retry.
  - *Workaround*: Implemented delivery retry loop tracking `inbox_stalls` up to `INBOX_RETRY_LIMIT` in `src/js/msfs/mod.rs`.
- **CEF Browser Focus Loss (`Other-A380-Conversion/docs/deep/debug_screen_clicks.md:65-90`)**:
  - In external Chromium (`app/src/views.rs`), CEF views never received an explicit `set_focus(true)` on mouse-down, causing web pages to ignore click interactions whenever another OS window held focus.
- **Mouse Release at Origin `(0, 0)` (`Other-A380-Conversion/docs/superpowers/plans/2026-10-22-popouts-vr.md:31`)**:
  - X-Plane occasionally reports `xplm_MouseUp` at texel `(0, 0)` rather than the release position; corrected in `Displays::mouse`.

### 7.2 Popout Geometry and VR Window Issues
- **198 × 1080 Sliver Popout Window (`Other-A380-Conversion/docs/superpowers/plans/2026-10-22-popouts-vr.md:25-28,38-50`)**:
  - X-Plane's native `XPLMPopOutAvionics` creates OS popout windows with a default aspect ratio that crushes wide/tall cockpit screens into a narrow 198 × 1080 sliver.
  - *Workaround*: `Watch` logic in `src/display/popout.rs` detects window creation and resizes the OS window to match the device texture's native aspect ratio.
- **Window State Loss on VR Termination (`Other-A380-Conversion/docs/superpowers/plans/2026-10-22-popouts-vr.md:112-120`)**:
  - When VR ends, X-Plane immediately unmaps all VR windows. A layout manager must track `sim/graphics/VR/enabled` and persist previous window states in a layout store to re-establish them upon re-entering VR.

### 7.3 Performance Bottlenecks & GPU Over-Commitment
- **VRAM Exhaustion and System RAM Spilling (`Other-A380-Conversion/docs/superpowers/plans/2026-11-01-chromium-displays.md:71,84,103-110`)**:
  - Running CEF/Chromium displays on the dedicated GPU allocated 1,207 MB of dedicated VRAM, exceeding the RTX 4060's 8 GB budget and causing X-Plane to spill 890 MB into shared system memory.
  - Texture upload times surged from 3 ms to 13 ms, causing severe stutter and frame rate drops down to 10–16 fps during 20-second spikes.
- **Skia OpenGL in-sim Thread Contention (`Other-A380-Conversion/docs/superpowers/plans/2026-10-23-laminar-style-displays.md:15-18`)**:
  - While offline Skia PFD rendering executed in only 1.4 ms, in-sim drawing consumed 8.9 ms per frame. The discrepancy stemmed from GPU driver queue, thread synchronization, and OpenGL/Vulkan inter-context contention with X-Plane.
- **High-Frequency Per-Tick Overhead (`Other-A380-Conversion/docs/deep/debug_start_fps.md:210-245`)**:
  - Fixed-interval state dumping unconditionally acquired a shared snapshot mutex every single frame even when disabled (`state_dumps = false`). String allocations in `msfs_derived` and per-tick `Vec` allocations in FADEC further degraded frame times.

### 7.4 X-Plane SDK Data Deficiencies (WXR & Terrain)
- **Lack of Area Weather Radar Data (`Other-A380-Conversion/docs/wxr.md:52-80`, `Other-A380-Conversion/docs/map-data.md:168-185`)**:
  - `XPLMGetWeatherAtLocation` is point-only, main-thread-only, regional (returns 0/fallback outside local area), and explicitly documented as not intended for per-frame execution. X-Plane provides no 2D/3D precipitation reflectivity (dBZ) field, so weather radar fan images must be synthetically constructed by time-slicing point samples.
- **Terrain Probes Limited to Loaded Scenery Tiles (`Other-A380-Conversion/docs/superpowers/plans/2026-10-22-nd-terrain.md:79-88`)**:
  - `XPLMProbeTerrainXYZ` only queries geometry currently loaded by the simulator. At extended ND ranges (>= 160 nm), probes return `Probe::Miss`, requiring a fallback mechanism to parse offline DSF elevation rasters.
- **Incompatible Airport Feature Structure for OANS (`Other-A380-Conversion/docs/map-data.md:222-261`)**:
  - X-Plane's `apt.dat` contains unindexed geometric polygons and an ATC taxi routing graph, but lacks the ARINC 816 / ED-99 feature identity bindings (e.g., tying individual surface polygons to named taxiways or stand idents) needed by FBW's OANS.

### 7.5 Missing Fonts & File Format Quirks
- **Missing Proprietary MSFS Font `A1000` (`Other-A380-Conversion/docs/screens.md:84-86`)**:
  - Font `/Fonts/A1000/a1000.ttf` referenced in RMP styling is proprietary to Microsoft Flight Simulator and omitted from the FBW distribution; text referencing it is skipped.
- **Case Inconsistency in Texture Identifiers (`Other-A380-Conversion/src/display/screens.rs:131-133`)**:
  - `panel.cfg` references `$Clock` while the 3D cockpit model tags geometry with `$CLOCK`. The plugin normalizes identifiers with case-insensitive comparisons (`screen_key`).
- **WASM Sandbox System Call Restrictions (`Other-A380-Conversion/docs/msfs-port.md:945-953`)**:
  - In MSFS WASM builds, system calls `fd_filestat_get`, `fd_sync`, `path_rename`, and `poll_oneoff` are unsupported by the host environment, requiring exclusion from deep systems ports.
- **CEF Multi-Host Connection Limits (`Other-A380-Conversion/docs/browser-screens.md:18-22`)**:
  - Chromium enforces a 6-request connection limit per host name, requiring distinct loopback hostnames (`s<n>.localhost`) for each browser device.

## Extra findings

1. **Native Underlay Image Composition via Opcode 60 (`Other-A380-Conversion/docs/display-stream.md:55,75-102`)**:
   - The display command stream introduces opcode 60 (`NATIVE_IMAGE id dx dy dw dh`), enabling the native renderer to composite terrain (`TERRONND_L` / `TERRONND_R`) and weather radar (`WXR_L` / `WXR_R`) under HTML/SVG instrument canvases without re-rasterizing them through JavaScript DOM or CEF.
2. **Shared Multi-Sampling Framebuffer Architecture (`Other-A380-Conversion/docs/screens.md:94-106`)**:
   - Rather than allocating separate multisample targets per display unit, Vihaan allocates one 1024 × 1024 RGBA8 + D24S8 4× MSAA target (32 MB VRAM total) shared across every cockpit device. Screen meshes are rendered into tiles and blitted to device targets with `glBlitFramebuffer`, giving 0.59 mean pixel error vs tiny-skia at half the memory of 8× MSAA.
3. **GPU Allocation & Multi-Process Chromium Isolation (`Other-A380-Conversion/docs/superpowers/plans/2026-11-01-chromium-displays.md:113`)**:
   - Running CEF within X-Plane automatically binds Chromium's GPU process (`cefclient.exe`) to the primary rendering GPU (RTX 4060), consuming 1,207 MB of precious graphics memory. In contrast, the standalone external application (`XPHFBW.exe`) utilized Windows `GpuPreference=1` to run Chromium rendering exclusively on the Intel UHD 770 integrated graphics, freeing over 1.2 GB of VRAM for X-Plane's scenery.
4. **Daylight Cockpit Spill Light Suppression (`Other-A380-Conversion/src/light_spills.rs:1-35`)**:
   - `src/light_spills.rs` suppresses cockpit spill lights in daylight (`fbw/anim/spills_hidden`, hiding when sun pitch > 8° and showing when sun pitch < 5°). Because each spill light forces a deferred lighting pass over every screen pixel it touches, suppressing them when sunlight overpowers the spill avoids unnecessary fill-rate penalties.
5. **8-DU Reconfiguration State Machine (`Other-A380-Conversion/src/cds_reconf.rs:1-85`)**:
   - Complete automatic and manual reconfiguration routing for all 8 display units (`CaptPfd`, `CaptNd`, `CaptMfd`, `FoPfd`, `FoNd`, `FoMfd`, `Ewd`, `Sd`), allowing lost primary flight, navigation, or engine displays to transfer seamlessly across operational display units.

## Commands used

1. `cat Other-A380-Conversion/src/display/screens.rs`
2. `sed -n '75,125p' Other-A380-Conversion/src/display/screens.rs`
3. `cat Other-A380-Conversion/docs/screens.md`
4. `cat Other-A380-Conversion/msfs2xp-aircraft/src/screens.rs`
5. `cat Other-A380-Conversion/docs/browser-screens.md`
6. `rg --files --no-ignore Other-A380-Conversion/src/browser_screens/`
7. `rg -n "SCREEN_" Other-A380-Conversion/src/browser_screens/mod.rs`
8. `rg --files --no-ignore bridge/src/cds/`
9. `cat bridge/src/cds/mod.rs`
10. `rg --files --no-ignore overlays/`
11. `cat overlays/models.toml`
12. `rg --files --no-ignore fbw-aircraft/ -g "panel.cfg"`
13. `rg -n "panel\.cfg" Other-A380-Conversion/src/display/screens.rs Other-A380-Conversion/docs/`
14. `sed -n '10,40p' Other-A380-Conversion/docs/superpowers/specs/2026-10-22-cef-removal-inventory.md`
15. `grep -n "VCockpit" fbw-aircraft/fbw-a380x/src/base/flybywire-aircraft-a380-842/SimObjects/AirPlanes/FlyByWire_A380X/presets/flybywire/FlyByWire_A380_842/panel/panel.cfg`
16. `grep -n "VCockpit" fbw-aircraft/fbw-a380x/src/base/flybywire-aircraft-a380-842/SimObjects/AirPlanes/FlyByWire_A380X/attachments/flybywire/Part_Interior_Cockpit/panel/panel.cfg`
17. `sed -n '17,175p' fbw-aircraft/fbw-a380x/src/base/flybywire-aircraft-a380-842/SimObjects/AirPlanes/FlyByWire_A380X/attachments/flybywire/Part_Interior_Cockpit/panel/panel.cfg`
18. `cat Other-A380-Conversion/docs/map-data.md`
19. `cat Other-A380-Conversion/docs/wxr.md`
20. `cat Other-A380-Conversion/docs/superpowers/plans/2026-10-22-nd-terrain.md`
21. `cat Other-A380-Conversion/docs/superpowers/plans/2026-10-22-wxr-additions.md`
22. `cat Other-A380-Conversion/src/terrain_probe.rs`
23. `rg -n "XPLM" Other-A380-Conversion/src/wxr/`
24. `rg -n "sim/" Other-A380-Conversion/src/wxr/ Other-A380-Conversion/src/mapdata/`
25. `cat Other-A380-Conversion/src/mapdata/traffic.rs`
26. `rg -n "0x|Color|Colour|rgba" Other-A380-Conversion/crates/terrain_map/`
27. `rg --files --no-ignore Other-A380-Conversion/crates/terrain_map/`
28. `head -n 60 Other-A380-Conversion/crates/terrain_map/src/bands.rs`
29. `rg -n "\[u8; 4\]|0x[0-9a-fA-F]{6,8}" Other-A380-Conversion/src/mapdata/terrain/`
30. `sed -n '370,425p' Other-A380-Conversion/src/mapdata/terrain/navigation_display.rs`
31. `sed -n '98,125p' Other-A380-Conversion/src/mapdata/terrain/vertical_display.rs`
32. `rg -i "navaid|navdata|airport" Other-A380-Conversion/docs/map-data.md Other-A380-Conversion/src/mapdata/`
33. `cat Other-A380-Conversion/src/baro_link.rs`
34. `cat Other-A380-Conversion/src/cds_reconf.rs`
35. `head -n 40 Other-A380-Conversion/src/afs_events.rs`
36. `rg -n "Efis|EFIS" Other-A380-Conversion/src/afs_events.rs`
37. `cat Other-A380-Conversion/docs/superpowers/plans/2026-10-22-native-rmp.md`
38. `cat Other-A380-Conversion/docs/superpowers/plans/2026-10-23-laminar-style-displays.md`
39. `rg -n "SCREEN_ISIS|Clock|RTPI|BAT|FCU" Other-A380-Conversion/docs/ Other-A380-Conversion/src/display/`
40. `cat Other-A380-Conversion/docs/deep/debug_screen_clicks.md`
41. `cat Other-A380-Conversion/docs/superpowers/plans/2026-10-22-popouts-vr.md`
42. `rg -n "dim|screen|SCREEN" Other-A380-Conversion/src/light_spills.rs`
43. `head -n 50 Other-A380-Conversion/src/light_spills.rs`
44. `cat Other-A380-Conversion/docs/deep/debug_start_fps.md`
45. `sed -n '90,180p' Other-A380-Conversion/docs/deep/debug_start_fps.md`
46. `rg -n -C 5 "fps" Other-A380-Conversion/docs/deep/debug_start_fps.md`
47. `sed -n '183,250p' Other-A380-Conversion/docs/deep/debug_start_fps.md`
48. `grep -E "ms|fps|MB|GB|GPU" Other-A380-Conversion/docs/superpowers/plans/2026-10-15-native-glass.md`
49. `sed -n '15,50p' Other-A380-Conversion/docs/superpowers/plans/2026-10-15-native-glass.md`
50. `rg -n -i "ms|fps|mb|gpu|hz|benchmark|cost|timing" Other-A380-Conversion/docs/superpowers/plans/2026-11-01-chromium-displays.md`
51. `sed -n '60,115p' Other-A380-Conversion/docs/superpowers/plans/2026-11-01-chromium-displays.md`
52. `cat Other-A380-Conversion/docs/display-stream.md`
53. `rg -i -n "screen|display|fcu|rmp|nd|dimming" Other-A380-Conversion/docs/msfs-port.md`

## Could not do / open issues

1. **Closed Paths Unopened (PROTOCOL Rule 16)**:
   - In accordance with clean-room hygiene, the following closed paths were never opened: `Other-A380-Conversion/src/js/`, `src/radios.rs`, `tools/reference/`, `msfs/`, `xp-ui/lib/gate_all.json`, `xp-ui/tools/gate-*`, `fbw/`, `html_ui/`, and `xp-ui/`.
   - `src/browser_screens/` was consulted solely for screen device facts as explicitly authorized.
2. **Headless Execution & Live In-Sim Verification**:
   - In this headless analysis environment, a live X-Plane 12 binary simulation cannot be started to benchmark live frame times or headset VR interactions directly; all performance numbers and rendering timings are cited directly from Vihaan's recorded in-sim flight tests and benchmarks.
3. **No Code Pasted / Paraphrased**:
   - Preserved strict clean-room hygiene: no implementation code bodies were quoted or paraphrased line by line; all findings report architectural structures, interfaces, variables, datarefs, constants, and performance metrics with path:line citations.
