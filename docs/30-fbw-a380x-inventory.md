# 30 — FBW A380X inventory

Status: **draft 1, 2026-10-07.** What the A380X consists of, with each component's size, license
class (`docs/10`), MSFS coupling, and candidate X-Plane strategy.

Upstream: `0a808f087932b8c46a022b9d98d35f04151a12a4` (large-files `5f07408…`). Line counts are raw
lines (`cat | wc -l`) over the listed globs, measured by Claude on 2026-10-07 with
`rg --files --no-ignore <dir> -g <glob>` [measured]. The X-Plane strategies are proposals for
`docs/60` [inferred].

## 1. Overview

| Layer | Size | Main language | Portable? |
|---|---|---|---|
| 3D models | 24 glTF, ~480 MB with buffers | glTF + bin | Yes (CC BY-NC 4.0) |
| Textures | 410 KTX2, 5.0 GB | KTX2 | Yes (default) |
| Cockpit behaviour | 67 XML files, 19,399 lines | MSFS model-behaviour XML | Yes (FBW templates); the Asobo templates are not available |
| Rust systems | 165 files, ~128k lines | Rust | Core yes; MSFS bridges replaced |
| C++ modules | ~245 files, ~118k lines | C++ (generated control laws + glue) | Logic yes; MSFS glue replaced |
| TypeScript systems and instruments | A380X 552 files / 124k lines; shared 525 / 80k; A32NX FMS 231 / 49k | TypeScript (FSComponent and React) | Split: msfs-sdk parts rebuilt |
| Sounds | 3 Wwise banks, 204 MB | Wwise | No (default) |
| Fonts | 56 files, 75.5 MB | TTF/OTF | FBW fonts no (default); open fonts from upstream |
| Flight model and config | 53 `.cfg`, 8 `.flt` | MSFS cfg | Reference data |

## 2. Components

| Component | Path | Language | Size | License class (`docs/10` row) | MSFS coupling | Candidate X-Plane strategy |
|---|---|---|---|---|---|---|
| Exterior, cabin and cockpit models | `large-files/fbw-a380x/…/FlyByWire_A380X/attachments/flybywire/Part_*/model/`; `common/model/` | glTF 2.0 + MSFS extensions | 22 + 2 glTF; cockpit LOD00 alone 4,205 nodes, 1,040 animations, 2.87M triangles | PORTABLE (1) | `MSFT_texture_dds` (required) + ~15 `ASOBO_*` extensions; off-spec vertex packing (`docs/archive/01`) | Factory converts glTF → OBJ8; reduce triangles; split by texture; one interior click object (`docs/archive/04`) |
| Textures and liveries | `large-files/…` | KTX2 + JSON sidecars | 410 files, 5.0 GB; 2 liveries | PORTABLE, default (2) | KTX2 with MSFS flags | Transcode KTX2 → PNG/DDS; repack PBR channels for X-Plane 12 |
| Cockpit behaviour XML | `fbw-a380x/src/base/…/model/` (37 cockpit files + others) | XML | 67 files, 19,399 lines; ~1,064 `UseTemplate` uses | PORTABLE (3); Asobo templates EXCLUDED (4) | 49 distinct `ASOBO_*` templates; `Asobo\*.xml` includes (report 002 Q7) | Translate per template (one rule per FBW template) into OBJ8 animations, manipulators and lamp datarefs |
| Rust systems core | `fbw-common/src/wasm/systems/systems`, `fbw-a380x/src/wasm/systems/a380_systems` | Rust | 102 + 39 files; 78,087 + 45,423 lines | PORTABLE (5) | **None** (no msfs dependency or MSFS-specific code; report 002 Q5) | Compile natively and drive it from an XPLM plugin; reuse the core unchanged |
| Rust MSFS bridges | `…/systems_wasm`, `…/a380_systems_wasm` | Rust | 7 + 17 files; 2,051 + 2,367 lines | NOT NEEDED (6) | msfs-rs (git) | Write a new XPLM bridge of the same shape (L:var/A:var ↔ datarefs and commands) |
| Fly-by-wire control laws | `fbw-a380x/src/wasm/fbw_a380/` (incl. generated `src/model/`, 101 files) | C++ | 143 files, 78,742 lines | PORTABLE (7); glue NOT NEEDED (8) | `SimConnect.h` and `MSFS/*.h` in the interface files only (`FlyByWireInterface.h:4`, `main.cpp`) | Keep the generated model; rewrite `FlyByWireInterface` on XPLM; override X-Plane's control surfaces |
| FADEC (engines) | `fbw-a380x/src/wasm/fadec_a380x/`, `fbw-common/src/wasm/fadec_common/` | C++ | 11 files, 3,125 lines (A380X part) | PORTABLE logic (8) | `MSFS/MSFS.h`, gauges.h in 2 files | Same pattern as the fly-by-wire |
| Extra backend, terrain ND, MSFS framework | `extra-backend-a380x/`, `fbw-common/src/wasm/{extra-backend,terronnd,cpp-msfs-framework,fbw_common}` | C++ | 5 + 20 + 66 files (588 + 5,216 + 30,895 lines), plus others | PORTABLE logic / glue NOT NEEDED (8); bundled libs PORTABLE (9) | Heavy: `cpp-msfs-framework` is MSFS glue; `terronnd` uses `MSFS/Render/nanovg.h` | Mostly replaced; re-implement terrain-ND rendering on Panel Graphics [inferred] |
| Glass instruments on msfs-sdk | `fbw-a380x/src/systems/instruments/src/{Clock,EWD,FCU,MFD,ND,OIT,PFD,RMP,SDv2,popup}` + `MsfsAvionicsCommon` | TypeScript (FSComponent) | 213 files import msfs-sdk across the 10 instruments (MFD 69, OIT 36, SDv2 26, PFD 23, EWD 21, RMP 17, FCU 11, ND 8, Clock 1, popup 1) | REIMPLEMENT (13) | msfs-sdk, Coherent, `BaseInstrument`, `registerInstrument` | Rebuild clean-room on X-Plane's Panel Graphics API (12.4.4 beta) or another native path; behaviour from real-aircraft references |
| React instruments | `…/instruments/src/{BAT,ISISlegacy,RTPI,SD,EFB,OITlegacy}` | TypeScript (React) | SD 86 files, ISISlegacy 20, OITlegacy 3, BAT/RTPI/EFB small (A380X side); shared EFB 155 files | PORTABLE except msfs-sdk files (14) | MSFS runtime globals (`SimVar`, `Coherent`); EFB 1 + 13 shared msfs-sdk files | EFB → CEF (12.4.4 beta) [inferred]. ISIS/SD/BAT/RTPI → port the logic onto a native display path. **The ISIS has already been ported to X-Plane by the outside systems developer (`docs/00`).** |
| TypeScript systems | `fbw-a380x/src/systems/{systems-host,extras-host,shared,failures,…}`, `fbw-common/src/systems/{shared,datalink,navdata,oans,…}` | TypeScript | A380X 552 TS files / 124,341 lines (incl. instruments); shared 525 / 80,482 | Split per file (15); Microsoft and Working Title files EXCLUDED (10–11) | systems-host 23/25 files import msfs-sdk; `ArincEventBus` family (Microsoft) used by 26 A380X + 18 shared files | Separate the msfs-sdk-free logic (port) from the rest (rebuild); replace the event bus with our own |
| Flight management (A32NX tree) | `fbw-a32nx/src/systems/fmgc/` | TypeScript | 231 files, 49,227 lines; imported by 46 A380X files | Split per file (16); 93 files co-© Synaptic Simulations, GPL-3.0 | 57 of 244 files import msfs-sdk; 34 use `SimVar`/`Coherent`/`Facilities` | Port the msfs-sdk-free flight planning and guidance; rebuild the rest; nav data from X-Plane's database |
| Sounds | `large-files/…/common/sound/` + `sound.xml` | Wwise `.PCK` | 3 banks, 204 MB | EXCLUDED, default (17) | Wwise | New FMOD sounds; `sound.xml` tells us which events exist |
| Fonts | `fbw-a380x/src/base/…/html_ui/Fonts/fbw-a380x/` | TTF/OTF | 44 TTF + 12 OTF | FBW fonts EXCLUDED (18–19); open fonts from upstream (20) | — | Cockpit displays: **B612** (Airbus-commissioned cockpit font, OFL 1.1; `docs/10` §3); EFB: the open fonts from their upstream projects |
| Flight model and config | `…/FlyByWire_A380X/common/config/`, `presets/*/config/` | MSFS `.cfg`/`.flt` | 53 + 8 files | PORTABLE as reference (21) | MSFS flight-model tables | Build the `.acf` in Plane Maker from geometry and real-aircraft data; use `.cfg` values as reference |

## 3. Notes

- Cross-tree dependency: the A380X imports the A32NX flight management code (`@fmgc/*`,
  `fbw-a380x/src/systems/tsconfig.json:41`), so a future FBW change there also affects the A380X.
- The behaviour XML files sit in the small tree. `large-files/fbw-a380x` holds no XML; it holds
  models, textures and sounds.
- Largest jobs by size: the TypeScript instruments and systems (~250k lines across trees, a large share of it
  coupled to msfs-sdk [inferred; per-file split pending]), then the C++ (~118k lines, mostly portable logic), then the Rust
  (~128k, almost all portable).
