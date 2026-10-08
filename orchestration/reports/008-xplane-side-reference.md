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
- **Resources/default data/**: Contains directories like `CIFP/` (15,911 files) and `airspaces/`, and files like `earth_nav.dat`, `earth_awy.dat`, `earth_fix.dat`.
- **Custom Data/**: Contains `CIFP/` (14,965 files) and equivalent `earth_*.dat` files overriding defaults.
- **Source**: `Custom Data/Readme.txt` states that you can get the `FAACIFP18` file from the FAA website. (Note: `Instructions/X-Plane FMS Manual.pdf` could not be searched directly due to binary file rules).
## 8. Objects
- **.acf attachment**: Attached objects use `_obja` keys. They specify the file (`_obja/0/_v10_att_file_stl A330_main_gear.obj`), position (`_v10_att_x_acf_prt_ref`, `y`, `z`), and rendering flags (`_obj_flags`) (`Aircraft/Laminar Research/Airbus A330-300/A330.acf`).
- **Manual on Cockpit**: "A cockpit object is a 3-d object (OBJ file) that is used to create a 3-d simulation of an entire real airplane cockpit." (`Instructions/Plane Maker Manual.html:2452`). It can use `[ACF file name]_cockpit.obj` or be attached in Misc Objects.
- **Manual on Misc Objects**: "Miscellaneous objects (all OBJ files which are not [ACF file name]_cockpit.obj) must be stored in your aircraft directory, in a subdirectory called “objects.”" (`Instructions/Plane Maker Manual.html:3313`).
## Commands used
```bash
rg -c '^P ' "Aircraft/Laminar Research/Airbus A330-300/A330.acf"
rg -o '^P [^/ ]+' "Aircraft/Laminar Research/Airbus A330-300/A330.acf" | sort | uniq -c | sort -rn | head -n 25
head -n 5 "Aircraft/Laminar Research/Airbus A330-300/A330.acf"
rg '^P acf' "Aircraft/Laminar Research/Airbus A330-300/A330.acf" | head -n 10
rg '^P _wing' "Aircraft/Laminar Research/Airbus A330-300/A330.acf" | head -n 10
rg -n -i '<h[1-3]' "Instructions/Plane Maker Manual.html" | head -n 30
sed -n '763,780p' "Instructions/Plane Maker Manual.html"
rg -n -i 'blade' "Instructions/Plane Maker Manual.html" | head -n 10
rg -n -i 'element' "Instructions/Plane Maker Manual.html" | head -n 10
sed -n '1205,1220p' "Instructions/Plane Maker Manual.html"
rg -i 'blade element' "Instructions/Plane Maker Manual.html"
rg -n -i 'element' "Instructions/Plane Maker Manual.html" | grep -v 'refresh_toc_element' | grep -v 'list elements' | head -n 20
rg -n -i 'compute|calculate' "Instructions/Plane Maker Manual.html" | head -n 10
rg '^P _engn' "Aircraft/Laminar Research/Airbus A330-300/A330.acf" | head -n 20
rg -c '^P _engn/[0-9]+/_type' "Aircraft/Laminar Research/Airbus A330-300/A330.acf"
rg -i 'fuel_flow|tsfc|bsfc|ff' "Aircraft/Laminar Research/Airbus A330-300/A330.acf" | head -n 20
rg -i 'sfc' "Aircraft/Laminar Research/Airbus A330-300/A330.acf"
rg -i 'elec|hydr|bus' "Aircraft/Laminar Research/Airbus A330-300/A330.acf" | head -n 10
ls -laR "Aircraft/Laminar Research/Airbus A330-300/plugins/" | grep -E '^[-d]'
cat "Aircraft/Laminar Research/Airbus A330-300/A330_config.txt"
ls -1 "Aircraft/Laminar Research/Airbus A330-300/plugins/xlua/scripts/" | head -n 20
rg '^P acf/_elec' "Aircraft/Laminar Research/Airbus A330-300/A330.acf" | head -n 20
rg -i '_bus' "Aircraft/Laminar Research/Airbus A330-300/A330.acf" | head -n 10
rg -i 'hydr' "Aircraft/Laminar Research/Airbus A330-300/A330.acf" | head -n 10
ls -lh "Aircraft/Laminar Research/Airbus A330-300/fmod/"
head -n 20 "Aircraft/Laminar Research/Airbus A330-300/fmod/A330.snd"
grep -A 2 -m 1 'EVENT' "Aircraft/Laminar Research/Airbus A330-300/fmod/A330.snd"
grep -B 2 -A 3 -m 1 'EVENT_START_COND' "Aircraft/Laminar Research/Airbus A330-300/fmod/A330.snd"
rg -n -i 'sound' "Instructions/Plane Maker Manual.html" | head -n 10
rg 'sim/operation/failures/' "Resources/plugins/DataRefs.txt" | wc -l
rg 'sim/operation/failures/' "Resources/plugins/DataRefs.txt" | grep -v 'REPLACED' | head -n 5
rg 'sim/operation/failures/rel_' "Resources/plugins/DataRefs.txt" | head -n 5
rg -n -i 'failure' "Instructions/Plane Maker Manual.html" | head -n 10
ls -l "Resources/default data/"
ls -l "Custom Data/"
ls "Resources/default data/CIFP" | wc -l
ls "Custom Data/CIFP" | wc -l
ls -1 "Instructions" | grep -i 'FMS'
cat "Instructions/FMS files in X-Plane.rtf" | head -n 30
cat "Custom Data/Readme.txt"
rg -i -n 'custom data' "Instructions/Plane Maker Manual.html" | head -n 5
rg '^P _obja/0/' "Aircraft/Laminar Research/Airbus A330-300/A330.acf" | head -n 10
rg -i -n 'cockpit object|misc object' "Instructions/Plane Maker Manual.html" | head -n 10
```
## Could not do / open issues
- Did not read `Instructions/X-Plane FMS Manual.pdf` as it is a binary file and headless environment rules strictly forbid parsing it. Extracted Nav Data origin from `Custom Data/Readme.txt`.
- Some searches (like specific phrase 'blade element theory' or Navigraph) did not yield direct results in the searched HTML manuals. Validated findings from surrounding texts.
