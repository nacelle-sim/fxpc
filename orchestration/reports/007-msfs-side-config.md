# 007 — MSFS side: A380X configuration

Brief: 007 rev 1 · Model: Gemini 3.1 Pro (High) · Date: 2026-10-07 · Upstream HEAD: 0a808f087932b8c46a022b9d98d35f04151a12a4

## 1. File map
| File | Size | Sections (key count) |
|---|---|---|
| `common/config/ai.cfg` | 1553 | VERSION (~4), TAKEOFF (~5), WAYPOINT (~7), LANDING (~8), SIMPLIFIEDSIM (~19), STICKANDRUDDER (~14), AI_INPUT (~2), TAXI |
| `common/config/aircraft.cfg` | 2460 | VERSION (~4), GENERAL (~16), PILOT (~9), SERVICES (~11), EFFECTS (~35), IKCHAINS |
| `common/config/cameras.cfg` | 33740 | VERSION (~4), VIEWS (~3), CAMERA_RAY_NODE_COLLISION (~6), CAMERADEFINITION.0-41 (~40 keys each) |
| `common/config/cockpit.cfg` | 5848 | 41 sections including FUEL_FLOW, FUEL_QUANTITY, etc. (~8-16 keys each) |
| `common/config/engines.cfg` | 11077 | VERSION (~4), GENERALENGINEDATA (~16), TURBINEENGINEDATA (~82), JET_ENGINE (~3), DISABLED_CONTROLS |
| `common/config/flight_model.cfg` | 91263 | VERSION (~4), WEIGHT_AND_BALANCE (~50), CONTACT_POINTS (~68), FUEL (~3), FUEL_SYSTEM (~449), AIRPLANE_GEOMETRY (~65), AERODYNAMICS (~98), FLIGHT_TUNING (~40), REFERENCE SPEEDS (~22), INTERACTIVE POINTS (~45), STALL PROTECTION (~10), FLAPS.0-2 (~20 keys each) |
| `common/config/gameplay.cfg` | 955 | VERSION (~4), KEYBOARD_RESPONSE (~5), FORCEFEEDBACK |
| `common/config/target_performance.cfg` | 1858 | TARGET_PERFORMANCE (~49), DOUBLE_CHECKS (~11), PERFORMANCE_REPORT |
| `presets/flybywire/.../config/*.cfg` | 28 | MODULAR_MERGE (most files are 28 bytes stubs) |
| `presets/flybywire/.../config/attached_objects.cfg` | 646 | version (~4), sim_attachment.0 (~9), sim_attachment.1 |
| `presets/flybywire/.../config/GSX.cfg` | 1671 | aircraft (~28), exit1-4 (~7 each), service1-2 (~7 each), cargo1-2 (~8 each) |
| `presets/flybywire/.../config/aircraft.cfg` | 825 | FLTSIM.0 |
| `presets/flybywire/.../panel/panel.cfg` | 28 | MODULAR_MERGE |
| `common/sound/sound.xml` | 84761 | XML Format |
| `attachments/.../Part_Interior_Cockpit/panel/panel.cfg` | 4362 | Default View (~6), Color (~5), VCockpit01-24 (~7 keys each) |
| `attachments/.../Part_Interior_Cockpit/sound/sound.xml` | 15580 | XML Format |
| `liveries/flybywire/*/livery.cfg` | 62-85 | version (~4), GENERAL |
| `common/flt/taxi.flt` | 13431 | SimVars, Avionics, Engine Parameters 1-4, FuelSystem, Systems, Payload, LocalVars, Gauges, BleedAir, Switches, AutoPilot, Controls |
| `common/flt/hangar.flt` | 11891 | Similar to taxi.flt (no Payload) |
| `common/flt/Climb.flt` | 10591 | Similar to taxi.flt + SimVarForSpawningInTheAir, Electrical |

## 2. Flight model
Defined in `common/config/flight_model.cfg`:
- **Sections:** `VERSION`, `WEIGHT_AND_BALANCE`, `CONTACT_POINTS`, `FUEL`, `FUEL_SYSTEM`, `AIRPLANE_GEOMETRY`, `AERODYNAMICS`, `FLIGHT_TUNING`, `REFERENCE SPEEDS`, `INTERACTIVE POINTS`, `STALL PROTECTION`, `FLAPS.0`, `FLAPS.1`, `FLAPS.2`.
- **Aerodynamics tables:** Yes, provided as coefficient tables (e.g., `lift_coef_aoa_table`, `pitch_moment_aoa_table`, `roll_moment_aoa_table`, `yaw_moment_aoa_table`).
- **Contact points:** 23 (`max_number_of_points = 23`).

```ini
[AERODYNAMICS]
lift_coef_flaps = 1.2694 ; Change in lift due to flaps
lift_coef_spoilers = -0.546875 ; Change in lift due to spoilers
```

## 3. Engines
Defined in `common/config/engines.cfg`:
- **Engine type:** Jet (`engine_type = 1`)
- **Count:** 4 engines (`Engine.0` to `Engine.3`).
- **Main tables/keys:** `[GENERALENGINEDATA]`, `[TURBINEENGINEDATA]`, `[JET_ENGINE]`, `[DISABLED_CONTROLS]`.
- **FADEC/WASM module:** Not directly referenced in `engines.cfg`, but fuel and mixture controls are natively disabled (`DisableFuelValveControls = 1`), and `fadec-a380x.wasm` is loaded separately in `panel.cfg`.

## 4. Systems
Defined in `attachments/.../Part_Interior_Cockpit/config/systems.cfg`:
- **Electrical:** 154 active circuits (`[ELECTRICAL]`)
- **Lights:** 164 light definitions (`[LIGHTS]`)
- **Others:** Hydraulics (3), Pneumatics (3), Pitot Static (2), Vacuum (4), Stall warning (2), Deice (1), Radios (14), Gear warning (4), Autopilot (28).

**Systems left to FBW's code (WASM/JS):**
- **APU:** Comment states: *"The WASM module manages the APU, but until integration of the whole pneumatic and electrical system is finished we still need the sim's APU..."*
## 5. Panels and instruments
| panel.cfg | VCockpit | htmlgauge / wasm | texture | instrument |
|---|---|---|---|---|
| `Part_Interior_Cockpit/panel/panel.cfg` | 01 | `A380X/MFD/mfd.html` | SCREEN_DU_MFD | MFD |
| | 02 | None | NO_TEXTURE | N/A |
| | 03 | `A380X/EWD/ewd.html` | SCREEN_DU_EWD | EWD |
| | 04 | `A380X/SD/sd.html`, `sdv2.html` | SCREEN_DU_SD | SD |
| | 05 | `A380X/PFD/pfd.html` | SCREEN_DU_PFDL | PFD Left |
| | 06 | `A380X/PFD/pfd.html` | SCREEN_DU_PFDR | PFD Right |
| | 07 | `terronnd.wasm`, `A380X/ND/nd.html` | SCREEN_DU_NDL | ND Left |
| | 08 | `terronnd.wasm`, `A380X/ND/nd.html` | SCREEN_DU_NDR | ND Right |
| | 09 | `A380X/FCU/FCU.html` | FCU | FCU |
| | 10 | `A380X/ISISlegacy/isislegacy.html` | SCREEN_ISIS_1 | ISIS 1 |
| | 11 | None | SCREEN_ISIS_2 | N/A |
| | 12 | `A380X/Clock/clock.html` | Clock | Clock |
| | 13 | `A380X/RTPI/rtpi.html` | RTPI | RTPI |
| | 14 | `A380X/BAT/bat.html` | BAT | BAT |
| | 15 | `A380X/EFB/efb.html` | SCREEN_EFB | EFB |
| | 16 | `A380X/RMP/rmp.html` | SCREEN_DU_RMP_1 | RMP 1 |
| | 17 | `A380X/RMP/rmp.html` | SCREEN_DU_RMP_2 | RMP 2 |
| | 18 | `A380X/RMP/rmp.html` | SCREEN_DU_RMP_3 | RMP 3 |
| | 19 | `A380X/OIT/oit.html`, `oitlegacy.html` | SCREEN_OIT_LEFT | OIT Left |
| | 20 | `A380X/OIT/oit.html`, `oitlegacy.html` | SCREEN_OIT_RIGHT | OIT Right |
| | 21 | `systems.wasm`, `fbw.wasm`, `fadec-a380x.wasm`, `extra-backend-a380x.wasm` | NO_TEXTURE | WASM Backends |
| | 22 | `A380X/SystemsHost/systems-host.html` | NO_TEXTURE | Systems Host |
| | 23 | `A380X/ExtrasHost/extras-host.html` | NO_TEXTURE | Extras Host |
| | 24 | `A380X/popup/popup.html` | NO_TEXTURE | Popup |

*Note: The `presets/.../panel/panel.cfg` files only contain `[MODULAR_MERGE]` and inherit from this configuration.*

## 6. Sound
Defined primarily in `common/sound/sound.xml` and `attachments/.../sound/sound.xml`.
- **Event count:** 416 (`WwiseEvent` occurrences across both XML files: 273 in common, 143 in attachments).
- **Triggers:** Driven by `SimVar` (e.g., `ROTATION VELOCITY BODY X`, `WHEEL RPM`) and `LocalVar` (e.g., `A32NX_IS_SLATS_MOVING`, `A32NX_APU_N_RAW`).
- **Wwise Packages referenced:** `Asobo_A320_NEO`, `FBW_A320_NEO_1`, `FBW_A320_NEO_2`, `FBW_A320_NEO_3`.
- **Example events:** `rattle_kinematic`, `YOKE_MOVEMENT`, `slats380`, `flaps380`, `apuwhine`.

## 7. Variations
Declared in `presets/.../config/aircraft.cfg` and `liveries/.../livery.cfg`.
- **Presets:** Two preset versions provided, each with a `[FLTSIM.0]` entry:
  - `FlyByWire A380X (A380-842)`
  - `FlyByWire A380X (A380-842) No Cabin`
- **Liveries:** Liveries like `FlyByWire_A380_842` and `FlyByWire_A380_842_PRIDE` contain a `livery.cfg` with a `[GENERAL]` section defining `Name` (e.g., `"FlyByWire Simulations House Livery"`).

## Commands used
- `rg --files --no-ignore /mnt/data/fxpc/fbw-aircraft/fbw-a380x/... | rg '\.(cfg|flt|xml)$'`
- `rg -n '^\[' /mnt/data/fxpc/fbw-aircraft/.../common/config/`
- `du -b /mnt/data/fxpc/fbw-aircraft/fbw-a380x/.../common/config/*.cfg ...`
- `rg -g '*.flt' --files --no-ignore /mnt/data/fxpc/fbw-aircraft/fbw-a380x/`
- `du -b /mnt/data/fxpc/fbw-aircraft/fbw-a380x/.../common/flt/*.flt`
- `rg -n '^\[' /mnt/data/fxpc/fbw-aircraft/.../presets/.../config/*.cfg ...`
- `rg -A 10 -B 1 '\[AERODYNAMICS\]' /mnt/data/fxpc/.../flight_model.cfg`
- `rg -A 5 -B 1 '\[CONTACT_POINTS\]' /mnt/data/fxpc/.../flight_model.cfg`
- `rg -c '^point\.' /mnt/data/fxpc/.../flight_model.cfg`
- `rg 'table' /mnt/data/fxpc/.../flight_model.cfg`
- `cat /mnt/data/fxpc/.../engines.cfg | head -n 40`
- `rg -i 'wasm|fadec' /mnt/data/fxpc/.../engines.cfg`
- `cat /mnt/data/fxpc/.../systems.cfg`
- `rg '^\[' /mnt/data/fxpc/.../systems.cfg`
- `grep -c '^circuit\.' /mnt/data/fxpc/.../systems.cfg`
- `grep -c '^;circuit\.' /mnt/data/fxpc/.../systems.cfg`
- `grep -c '^lightdef\.' /mnt/data/fxpc/.../systems.cfg`
- `rg -A 10 '\[DISABLED_CONTROLS\]' /mnt/data/fxpc/.../engines.cfg`
- `rg -e '^\[VCockpit' -e '^texture' -e '^htmlgauge' -i /mnt/data/fxpc/.../panel.cfg`
- `cat /mnt/data/fxpc/.../common/sound/sound.xml | head -n 30`
- `grep -c 'WwiseEvent=' /mnt/data/fxpc/.../common/sound/sound.xml`
- `grep -c 'WwiseEvent=' /mnt/data/fxpc/.../attachments/.../sound.xml`
- `rg 'SimVar|LocalVar' /mnt/data/fxpc/.../sound.xml | head -n 10`
- `cat /mnt/data/fxpc/.../aircraft.cfg`
- `cat /mnt/data/fxpc/.../livery.cfg`

## Could not do / open issues
None. All data successfully extracted and reviewed using simple text search and counting.
