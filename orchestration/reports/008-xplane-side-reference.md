# 008 — X-Plane side: A330-300 and manuals

Brief: 008 rev 1 · Model: Gemini 3.1 Pro (High) · Date: 2026-10-07 · X-Plane 12.4.4-b4

## 1. .acf structure
The `A330.acf` file has a short text header (e.g. `I`, `1200 Version`, `ACF`, `PROPERTIES_BEGIN`), followed by lines in the pattern `P <key> <value>`.
There are 41,402 `P ` keys. Keys starting with `_wing` hold per-section wing geometry (e.g., `_Croot`, `_Ctip`, `_afl_file_1`), while `acf/` keys hold aircraft-wide numbers (e.g., `_APU_cooldown_time`, `_AShi_alpha_k`).

| Key prefix | Count | Meaning (from manual or key names) | Example path:line |
|---|---|---|---|
| `_wing` | 27046 | Wing geometry and elements | `Aircraft/Laminar Research/Airbus A330-300/A330.acf:5900` |
| `_body` | 5885 | Fuselage / body shaping | [inferred] |
| `_blad` | 3607 | Propeller/rotor blades | [inferred] |
| `acf` | 3520 | Aircraft-wide parameters | `Aircraft/Laminar Research/Airbus A330-300/A330.acf:46` |
| `_obja` | 560 | Attached objects | [inferred] |
| `_sbrk` | 481 | Speedbrakes | [inferred] |
| `_gear` | 104 | Landing gear | [inferred] |
| `_slid` | 73 | Sliders/animations | [inferred] |
| `_lite` | 41 | Lights | [inferred] |
| `_prop` | 39 | Propellers | [inferred] |
| `_engn` | 39 | Engines | [inferred] |
| `_lite_equip` | 2 | Light equipment | [inferred] |
| `_wpna` | 1 | Weapons | [inferred] |
| `_strut_t2`, `_t1`, `_s2`, `_s1` | 1 each | Struts | [inferred] |
## 2. Flight model
The Plane Maker Manual explains the flight model calculation (blade-element theory equivalent):
> The simulation works by breaking the wing into pieces, calculating the forces on those pieces, and summing the forces on all the pieces in order to move the aircraft as a whole. (`Instructions/Plane Maker Manual.html:1355`)

To do this, the author must supply physical specifications:
> Once all the physical specifications of the airplane have been entered (e.g., weight, wing span, control deflections, engine power, airfoil sections, etc.), the X-Plane simulator will predict how that plane will fly in the real world (`Instructions/Plane Maker Manual.html:765`)

The A330 uses the following airfoils (from `A330.acf` `_afl_file_*` keys):
- `Airbus Root (high subsonic).afl`
- `Airbus Mid (high subsonic).afl`
- `Airbus Tip (high subsonic).afl`
- `Clark-Y (good propeller).afl`
- `NACA 0009 (symmetrical).afl`
## 3. Engines
- **Count & Type**: 2 engines of type `JET_2SPOOL`, defined by keys like `P _engn/0/_type JET_2SPOOL` (`Aircraft/Laminar Research/Airbus A330-300/A330.acf`).
- **Thrust**: Max thrust is defined per engine using `P _engn/0/_thrust_max_limit 1.029E5` (`Aircraft/Laminar Research/Airbus A330-300/A330.acf`).
- **Fuel Flow**: Jet Engine fuel flow is calculated using TSFC (thrust specific fuel consumption, `Instructions/Plane Maker Manual.html:1797`). In the `.acf`, this uses keys like `P acf/_jet_SFC_takeoff 0.419999987` and `P acf/_jet_SFC_climb 0.439999998` (`Aircraft/Laminar Research/Airbus A330-300/A330.acf`).
## 4. Systems
- **.acf**: Contains basic infrastructure keys (e.g., `acf/_bus_bat_is_on` arrays) and assigns stock datarefs for indicators (e.g., `sim/cockpit2/hydraulics/indicators/hydraulic_fluid_ratio_1`).
- **plugins/xlua/scripts/**: Holds deep custom logic in `.lua` script directories (e.g., `A333.electrical`, `A333.hydraulics`, `A333.systems`, `A333.ecam_fws`). Sizes range from a few KB up to 300+ KB (e.g. `A333.systems.lua`, `A333.switches.lua`).
- **A330_config.txt**: Maps custom switches and knobs to X-Plane commands using `CMND_PRED` (e.g., tying `laminar/A333/autopilot/knobs/speed_push_pos` to `laminar/A333/autopilot/speed_knob_pull`).
## 5. Sound
- **fmod/ layout**: Contains `Master Bank.bank` (16M), `A330.snd` (311K), `A330_AI.snd` (311K), and `GUIDS.txt` (23K).
- **Binding**: Sounds are tied to datarefs or events via conditional blocks. Example from `A330.snd`:
  ```
  	SNAPSHOT_NAME /ducker
  	EVENT_START_COND sim/time/total_flight_time_sec > 0
  	EVENT_END_COND sim/time/total_flight_time_sec > 5
  ```
- **Manual**: The Plane Maker Manual says you should use FMOD: "In this case, you should use the FMOD round engine. On the X-Plane Developer site you can download the required FMOD starter project and learn more about tying FMOD sounds to your aircraft." (`Instructions/Plane Maker Manual.html:2844`)
## 6. Failures
There are 814 entries under `sim/operation/failures/` in `DataRefs.txt` (e.g. `sim/operation/failures/rel_conlock`, `sim/operation/failures/rel_door_open`, `sim/operation/failures/rel_ex_power_on`, `sim/operation/failures/rel_pass_o2_on`, `sim/operation/failures/rel_fuelcap`).
The Plane Maker Manual discusses how the aircraft *responds* to a failure (e.g. maximum throttle with an engine out, gear behavior on hydraulic failure) but does not describe the list of failures themselves.
## 7. Navigation data
## 8. Objects
## Commands used
## Could not do / open issues
