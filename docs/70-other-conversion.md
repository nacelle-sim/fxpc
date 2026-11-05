# 70 — Vihaan's port, compared with FXPC

Status: **draft 1, 2026-11-04** (Claude). §1–3 come from Claude's read-only survey of the clone on
2026-11-04 **[measured]** unless tagged otherwise. §5 collects notes per work item from agy briefs 018a–d
after Claude's review (all four reviewed 2026-11-04). Licensing rules for using the port: `docs/10` §7.

Paths in §1–2 are relative to `Other-A380-Conversion/` (HEAD `98d4279`, 2026-11-02; `docs/sources.md`).

## 1. What it is

"A380 for X-Plane 12 (Ported from FBW A380)" by Vihaan2012-cmyk: a free, non-commercial conversion of
FBW's A380X to X-Plane 12, released as v1.0.0–v1.0.4 from 2026-10-29 (`README.md:1-3`; `git tag`).

| Part | What it does | Evidence |
|---|---|---|
| Size | About 480k lines of Rust: plugin `src/` 287,701; `crates/` 142,618; converter `msfs2xp-aircraft/src/` 20,077; `Converter/src/` 22,668; `emulator/src/` 8,082; installer engine 2,698. Also 44,290 lines of TS/JS outside FBW's tree, and an edited FBW tree `fbw/xplane` (118 MB, 3,430 files) | `wc -l --files0-from`, `du -sh` (2026-11-04) |
| How it was written | By AI agent teams working through "workstreams" and written plans | `docs/team.md:1-60`; 57 plans in `docs/superpowers/plans/` |
| FBW base | Effectively our pin: `fbw-common/src/wasm/systems/systems/src/lib.rs` is identical to `0a808f0`, and `fbw-a380x/src/wasm/systems/a380_systems/src/lib.rs` differs by 1 line | `cmp`, `diff` against `fbw-aircraft/` |
| Systems plugin | One Rust flight loop: FBW's Rust systems (patched), FBW's C++ fly-by-wire/PRIM/autothrust through shims, their own FADEC and physical engines, their own physics (fuel network, bleed, ADIRS, tyres, damage and wear), failures, breakers, MEL, persistence | `docs/SPECIFICATIONS.md:88-107` |
| Patches to FBW's Rust | 40 patch files: fixes (`apu-start-fix`, `pneumatic-zero-mass-nan`, `power-path-*`, …) and added models (degradation, leaks, thermal) | `ls patches/fbw-rust/` |
| Native crates | FMS (`fms`, `fms_lnav`, `fms_vnav`, `fms_perf`, `fms_data`, `fms_host`), FWS/ECL, GPWS, TCAS, OANS, RMP, MFD/OIT/EFB pages, CIDS/FAP, datalink, WXR, terrain map | `ls crates/` |
| Displays | FBW's own TypeScript instruments, built by FBW's build and moved onto **xp-ui**, a library that "implements the programming interface FlyByWire's instruments use", running in Chromium | `README.md:7-15`; `distribution/THIRD_PARTY_NOTICES.txt:23-30` |
| Earlier displays | Early 1.0.x releases ran on **xp-kit**, which their own October check found "reproduces parts of" Microsoft's framework; it was withdrawn | `THIRD_PARTY_NOTICES.txt:23-27`; `docs/superpowers/plans/2026-10-26-licence-clean-js-displays.md:12` |
| Converter | Reads FBW's *built MSFS package*. Writes LOD0 OBJ8 files (one per texture set) with keyframe animations, DDS textures, NML/MAT maps, a click OBJ, a lights OBJ, a generated **SASL 3** module, liveries, and an `.acf` from a Plane Maker template | `msfs2xp-aircraft/src/main.rs:1-20` |
| Flight model | The `.acf` is built at install time from the user's own A330, with FBW's `flight_model.cfg` values and calibration applied | `docs/flight-model.md:1-30`; `README.md:28` |
| Installer | Electron, derived from FBW's installer. At install time it downloads SASL (1-sim), FTSiM+'s A380RR demo sound pack and FBW's FCU font | `README.md:28`; `THIRD_PARTY_NOTICES.txt` §7, §9 |
| Platforms | Packaging copies only `win.xpl`. 48 `cfg(windows)` sites and the `windows` crate. Linux was built and unit-tested in WSL; "No in-sim Linux test" | `tools/install.sh:43`; `Cargo.toml:66`; `rg -c 'cfg(windows)' src`; `docs/superpowers/plans/2026-10-22-linux.md:3` |

**Display routes they tried, in about five weeks:**
1. QuickJS with an emulated DOM (`docs/team.md:11`).
2. Chromium in an external XPHFBW.exe (`docs/superpowers/plans/2026-10-15-native-glass.md:12`).
3. "Native glass" (same plan).
4. Native C++/Skia in a separate `a380-displays` repo (`docs/superpowers/plans/2026-10-23-laminar-style-displays.md:14`).
5. X-Plane's own Chromium 117 through a hand-written CEF binding (`docs/superpowers/plans/2026-11-01-chromium-displays.md:7`).
6. X-Plane's browser avionics devices, which they call experimental (`docs/browser-screens.md:1-5`).

**Costs they measured, which support FXPC's native Panel Graphics route:**
- Chromium in XPHFBW: 30 processes and 1,830 MB of private memory; "fps 43 to 23, when the PFDs came alive"
  (`2026-10-15-native-glass.md:16-25`).
- Their threaded Skia renderer: the PFD took 8.9 ms a frame in the sim, against 1.4 ms offline. They put the
  difference down to contention with X-Plane, not drawing (`2026-10-23-laminar-style-displays.md:15`).

## 2. Side by side

| Area | FXPC | Theirs |
|---|---|---|
| Status | Factory phase. PFD and EWD done; SD frame, ENG and APU pages done | v1.0.4 released; every screen device runs |
| Platform | Native Linux, built and run here | Windows only; Linux untested in the sim |
| Input | FBW's source repo at the pinned SHA | FBW's built MSFS package and an edited FBW tree |
| Model conversion | Python factory: LODs, glass/decal objects, gates (clicks, winding, overrides, texture budget) | Rust converter: LOD0, AO bake, 1K–8K textures |
| Cockpit scripting | XLua (open source) | SASL 3 (closed, not redistributable, downloaded at install) |
| Systems | FBW's Rust crates via `bridge/` (12,451 lines), 1,889 L:vars | FBW's Rust + 40 patches + their own physics |
| FBW's C++ control laws | Not yet | Running through shims |
| Displays | Native Rust on Panel Graphics, rebuilt from the QTR/KAL FCOMs and BRIEF with FBW's values; bench and goldens | FBW's code on xp-ui in Chromium |
| FMS, MFD | None yet | Native Rust FMS; MFD both native and in Chromium |
| Sounds, fonts | None; B612 | FTSiM+ demo, adapted at install; FBW's fonts |
| Flight model | Local A330 test shell | `.acf` built at install, with calibration |
| Distribution | None (private repo) | Installer and release pipeline |
| Licence process | Accepted audit before conversion; the factory takes PORTABLE files only | Self-audited after shipping; Asobo-derived shims still in the tree |
| Testing | `./fxpc check` gate, display bench, goldens, `./fxpc shot` | Emulator, oracles recorded in MSFS, per-crate tests |

## 3. How FXPC uses it (nacelle-sim, 2026-11-04)

- **The port is a reference, never a source.** We read it for approaches, values and X-Plane findings,
  cite it by path:line, and write FXPC's code ourselves. FBW's code comes only from our upstream. Closed
  and unused paths are listed in `docs/10` §7 and PROTOCOL rule 16.
- **What FXPC builds itself**, using the port as a map:
  - the flight model and `.acf` builder;
  - the hosting of FBW's C++ control laws;
  - fixes for the FBW Rust bugs their patches point to;
  - an FMS.

  Each is cross-checked against the FCOM (QTR → KAL → BRIEF), and the FCOM wins on a conflict.
- **What stays as it is in FXPC:**
  - native displays from the FCOM (row 13 is unchanged);
  - B612, XLua and the factory;
  - scope: FBW's aircraft only.
- **New in FXPC:**
  - a comparison of the factory's output with their v1.0.4 release (§6);
  - a local converter for users' own MSFS liveries.
- **Sounds:** nacelle-sim asks FTSiM+ first.

## 4. Keeping the code our own

Before committing work in an area where their code was read, run a similarity check. It compares our new
or changed files with their tree, closed paths excluded, using hashed 8-token shingles, both raw and with
identifiers normalised. Any overlap above the boilerplate level gets rewritten, not explained away. The
tool is written before the first such commit (the FMS or the flight model) and recorded here.

## 5. Notes per work item (briefs 018a–d)

Each note is a finding or an approach to test. Each one is re-read in their files and written fresh in FXPC
(§4); none is code to copy. Paths are under `Other-A380-Conversion/` unless they start with `fbw-aircraft/`.

### 5.1 ND, F/O side and 7-segment devices (018c, accepted in part)

018c is a reading guide: its values held in 7 of 8 checks, but its line numbers are often off, so re-read before
use (`orchestration/reviews/018c`).

- **Screens.** Every screen device's id, size and FBW `panel.cfg` section are listed (018c §1). The MFDs share
  one 1646 x 1024 target, two 768-wide halves 110 px apart (`src/display/screens.rs`).
- **Dimming pots.** Each screen dims by its own FBW potentiometer: FCU 87, PFD L 88, ND L 89, PFD R 90, ND R 91,
  EWD 92, SD 93, RMP 1-3 80-82, OIT 78-79, MFD 98 and 99. Their brightness callback returns 1 and draws a black
  quad of 1 − pot over each region (`docs/screens.md:41-52`). Check the numbers against FBW's model and
  `panel.cfg` before use. Clock, RTPI, BAT and ISIS dim in their own drawing (`docs/screens.md:25`).
- **ND terrain.**
  - Colours and dither patterns come from FBW's terronnd: red [255,0,0] and amber [255,255,50] at pattern 5,
    and so on (`src/mapdata/terrain/navigation_display.rs:374-419`). Terronnd is FBW C++, `docs/10` row 8, so
    its values can be taken from our upstream.
  - Their native route probes terrain with `XPLMProbeTerrainXYZ`, 256 probes a frame
    (`crates/terrain_map/src/host.rs:26`), in 4 levels of 176 x 176 cells.
  - It falls back to DSF elevation rasters beyond about 160 nm, where X-Plane has no loaded scenery
    (`docs/superpowers/plans/2026-10-22-nd-terrain.md`).
- **WXR.** `XPLMGetWeatherAtLocation` is point-only, main thread only, regional, and not meant for every frame.
  They build the picture from a budgeted sweep of 61 azimuths x 24 range bins, about 6 samples per tick per
  side (`docs/wxr.md`).
- **TCAS.** They read X-Plane's `sim/cockpit2/tcas/targets/...` datarefs (018c §2.3); verify each name in
  `DataRefs.txt`.
- **OANS.** X-Plane's `apt.dat` lacks the ED-99/ARINC 816 feature identities that FBW's OANS needs, and they
  did not implement it (`docs/map-data.md`). This is a scope question for FXPC's ND.
- **Avionics popouts and VR.**
  - X-Plane's default popout window is a 198 x 1080 sliver; they resize it to the device's aspect
    (`docs/superpowers/plans/2026-10-22-popouts-vr.md:37`). A popout reuses the device texture at no extra
    drawing cost.
  - VR uses `XPLMSetAvionicsMappedToVR`.
  - X-Plane sometimes reports a mouse-up at texel (0, 0).
- **Reconfiguration.** The 8-DU reconfiguration order (captain: MFD, ND, PFD) and the per-side ADIRU
  switching are in `src/cds_reconf.rs` and `src/terrain_probe.rs`. Check them against the FCOM before use.
- **Cost.** Their own measurements (018c §6) support FXPC's native Panel Graphics route:
  - Chromium displays at 22-27 fps in the sim on an RTX 4060;
  - 1.2 GB of VRAM for Chromium, with 10-16 fps spikes when VRAM ran out;
  - their threaded Skia PFD at 8.9 ms a frame in the sim, against 1.4 ms offline.

### 5.2 Model conversion and liveries (018d, accepted)

Items to try in FXPC's factory, each behind a `./fxpc shot` look and the gate:

1. **Normal-map green.** They invert it (DirectX to X-Plane, `Converter/src/texture/mod.rs:959`). FXPC keeps
   FBW's green; that was judged in run 5 on inside-out geometry and is still [unverified] (CLAUDE.md). This is
   the first A/B to rerun with `./fxpc shot`.
2. **MAT.**
   - Gloss on a 2.2 curve, (1 − roughness/255)^2.2, where FXPC's is linear.
   - Metalness scaled by gloss, so that rough "metal" plastics stop glaring like chrome
     (`Converter/src/texture/mod.rs:806-828`).
3. **Textures.**
   - Albedo and night textures as DXT1/DXT5 DDS instead of PNG.
   - Dilation of UV padding, so unmapped texels stop bleeding into mips (white sheen on buttons).
   - Night textures of alpha-tested decals take the albedo's alpha, so there are no white boxes.
4. **Ambient occlusion.**
   - A straight multiply darkened the panels by 30-57 %, so they keep it off (`msfs2xp-aircraft/src/main.rs:333`).
   - Instead, `bake_fbw_ao.py` bakes the local contact shadows (LOCAL 1.0, GLOBAL 0.40, FLOOR 0.22, blur 3 %).
   - Lettering is masked out, so labels stay white (`msfs2xp-aircraft/tools/optimize/bake_fbw_ao.py:24-48,
     75-119`).
5. **Geometry.**
   - Decals lifted along their normals, 0.3 mm inside and 1.5 mm outside, against z-fighting.
   - Exterior nose skin hidden from the flight deck.
   - Interior shadow casting cleared on exterior parts more than 3 m from the eye: their measurement is 2.5M
     triangles a frame saved (`msfs2xp-aircraft/src/acf.rs:80-92`).
   - Hold keys added at 0 and 1, because X-Plane extrapolates an animation past its first and last keys
     (`tools/hold_anim_keys.py`).
6. **LODs and culling.**
   - A 3-level exterior LOD chain (meshoptimizer: 100, 25 and 6 %).
   - Tyres (868k triangles) culled at 1500 m.
   - The cabin swapped for FBW's LOD01 (180k triangles against 5.65M) and culled at 150 m
     (`msfs2xp-aircraft/src/main.rs:2931-2964, 3205-3226, 3360-3447`).
7. **Liveries** (for FXPC's own tool for users' MSFS liveries).
   - Index only the livery's own textures, write those, and let X-Plane fall back to the base aircraft for the
     rest. No `texture.cfg` parsing.
   - An albedo without its COMP is written plain.
   - Lettering textures (FUSE, TAIL, TITLE, REGISTRATION) keep a higher size cap
     (`msfs2xp-aircraft/src/main.rs:1437-1480, 3909-3968`).
8. **For the flight model step.** FBW's `empty_weight_cg_position` puts 16 % of the weight on the nose gear.
   Airbus AC 07-03-00 (WV003) gives 7.77 % (`msfs2xp-aircraft/src/main.rs:61-82`); check it against Airbus's
   document.

### 5.3 FMS and MFD (018b, accepted)

- **What FXPC may port.** Their crates translate 147 FBW files, both PORTABLE and REIMPLEMENT ones
  (`crates/fms_vnav/src/flight_model.rs:1`: "Translated from FlyByWire's fmgc guidance/vnav/FlightModel.ts").
  Classified against FXPC's manifest (`orchestration/reviews/018b`):

  | Class | Files | What FXPC does |
  |---|---|---|
  | PORTABLE: A32NX fmgc (vnav, wind, constraints, cost index, …) | 57 | Ports them itself from our upstream, crediting FBW and Synaptic (`docs/10` row 16) |
  | REIMPLEMENT: the A380X FMC and MFD, built on msfs-sdk | 81 | Rebuilds them from the FCOM, with FBW's values |
  | EXCLUDED | 1 | Nothing |
  | Not in our upstream | 8 | Nothing |

  Their crates are the map of which FBW files the FMS needs.
- **Nav data.** They read X-Plane's own files, which keeps the FMS free of any outside data service:
  - `earth_nav.dat`, `earth_fix.dat`, `earth_awy.dat`, `earth_hold.dat`, `earth_aptmeta.dat` and the users'
    `user_nav`/`user_fix`;
  - per-airport CIFP (ARINC 424);
  - `apt.dat` in `scenery_packs.ini` order;
  - `Custom Data/` overrides `Resources/default data/`, so Navigraph users get their cycle
    (`src/navdata/db.rs:144-216`).

  Their FMS sees the data through one interface (`crates/fms/src/navdb.rs:161-173`), with a JSON-backed copy
  for tests.
- **Values to check in the QTR FCOM's LIM chapter.** They set VMCL 120 kt and VMCL2 145 kt, citing "FCOM
  LIM-13", against FBW's 123 / 147 (`crates/fms_perf/src/constants.rs:10-12`).
- **Testing.**
  - Their oracle runs FBW's whole TypeScript FMS under QuickJS and records JSON goldens; their MFD pages are
    compared with DOM trees captured in MSFS. FXPC cannot copy that setup, because FBW's A380X FMC needs
    msfs-sdk.
  - For FXPC: the PORTABLE fmgc files import no msfs-sdk, so they could run under Node to give goldens for our
    port [inferred, to try].
- **Gaps they list** (`docs/analysis/2026-10-20-fms-and-flying-audit.md`, a scope check for FXPC's FMS):
  - one FMC, without reversion;
  - no SEC flight plan predictions;
  - no alternate fuel or performance factor;
  - several MFD pages missing or partial (POSITION/REPORT, GNSS, TIME, DATA/ROUTE, OFFSET).

### 5.4 Flight model and `.acf`, FBW's C++ control laws, fixes to FBW's Rust (018a, accepted)

- **`.acf` from the user's A330.** Their base is the user's own `A330.acf` (`msfs2xp-aircraft/src/acf.rs`):
  - 2D and 3D panels emptied, and `_custom_autopilot 0`, `_autopilot_logic 0`, `_airbus_FBW 0`, so that
    X-Plane's Airbus logic stays out of the way. X-Plane refuses to load the aircraft if those are set without
    Laminar's MCDU instruments on the panel.
  - The A330's two engine slots cloned to four.
  - Gear taken from the template.
  - `_flap2_cl`/`_cd` kept from the A330, because FBW gives one combined flap figure.
  - FBW's `flight_model.cfg` speeds and flap values set directly (`docs/flight-model.md`).
  - VMO/MMO set from the published 330 kt / M0.89, not from FBW's 390 kt / M0.97, which are structural damage
    limits.
- **Shipping without Laminar's data.**
  - `tools/acf_patch.py` writes a patch in which every property identical to the A330 template becomes a hash.
  - The installer rebuilds `A380.acf` from the user's own A330 and copies its three airfoils
    (`tools/package_release.py:50-70`).
  - This fits FXPC's rule that the A330-based `.acf` stays local; it is an idea for FXPC's own installer.
- **FBW's C++ control laws, platform-neutral.** They compile FBW's Simulink C++ with the `cc` crate. The C++
  covers:
  - PRIM general logic, flight controls, flight envelope and flight guidance with its outer loops;
  - SEC;
  - pitch normal, alternate and direct laws, and lateral normal and direct laws;
  - the FCU and FADEC computers;
  - Simulink utilities;
  - FBW's `prim/`, `sec/` and `fcu/` wrappers.

  How they build it:
  - C++17, `-O2`, with `-fno-exceptions -fno-rtti -ffp-contract=off -fno-builtin-sin -fno-builtin-cos
    -fno-lifetime-dse`, and no C++ standard library linked.
  - A stub `SimConnectInterface.h`.
  - C ABI shims, with struct layouts generated and their sizes checked (`build.rs:35-147`, `src/fbw_cpp/`).
  - Only their optional native displays are Windows-only (`build.rs:216-218`).

  For FXPC (`docs/10` rows 7-8): compile from our upstream with our own glue in `bridge/`.
- **Bugs in FBW's Rust their patches point to.** FXPC writes its own fixes and may report them to FBW.
  - `PidController` divides by dt in its derivative term, so a zero-dt tick gives NaN (`apu-start-fix`). FXPC's
    gate reports "2 non-finite in FBW's own output": check whether our bridge ever ticks with dt = 0.
  - `PneumaticContainer` divides by mass, so a container at zero mass gives NaN.
  - Cabin air starts before the ambient pressure is valid.
  - Brake fans get no bus (`None`) on all four assemblies.
  - The `_BREAKER_CLOSED` polarity is inverted.
  - The green auxiliary pump's fault is hard-coded false.
  - The BSCU has no electrical dependency.
  - The pack flow valve can regulate to 0 while commanded open.
  - Fire bottles use a random extinguish check.

  The other patches add their own models, which are out of FXPC's scope (018a §4).
- **X-Plane findings for the flight model step** (018a §6). Each needs checking before it is used.
  - **Gear.** FBW's nose-gear contact point is compressed past its travel at rest, which collapses the gear at
    spawn; a travel floor is needed, and then the wheel animation must match.
  - **Struts.** Damping scales with √(k·m).
  - **Spawn.** The body and wing gear need levelling, and `_h_eqlbm`/`_the_eqlbm` must be set, or the aircraft
    spawns 1.5 m into the runway.
  - **Wing flex.** It must be reduced, or the outer nacelles strike the ground.
  - **Turning.** Body-wheel steering up to 15° is needed for a 180° turn on a 60 m runway.
  - **Brakes.** Their cooling area is calibrated to the FCOM's cooling time.
  - **Reversers.** They are on the inboard engines only.

### 5.5 Next uses

- **SD pages and ND (now):** §5.1 (screens, dimming, terrain, WXR, TCAS).
- **FMS and MFD:** §5.3.
- **Flight model:** §5.4.
- **Factory and liveries:** §5.2.

## 6. Release comparison (2026-11-04)

**What was downloaded.** v1.0.4 installs as a chain: the full 1.0.0 zip plus the 1.0.2, 1.0.3 and 1.0.4
patches (`manifest.json`, release assets). Claude downloaded the four aircraft zips (1.3 GB) with `gh release
download`; all four matched the manifest's SHA-256. It extracted only `objects/` and three metadata files
into `helpful-repos/vihaan-release-1.0.4/extracted/`, applying the patches in order. All 1,398 `objects/`
files then matched v1.0.4's `tree.json` (SHA-256). The zips were deleted, because they also hold display
bundles that are closed to us.

**Same FBW base.** Their `a380x_build_info.json` says FBW's build ran at "2026-09-16T16:18:08+00:00",
version "a380x-v2024.2.0-unknown.unknown". That is the day of our upstream pin `0a808f0`.

**Their fonts.** Their `PROVENANCE.csv` lists FBW's display fonts as "GPL-3.0". Our audit found no licence
for them (rows 18–19), so FXPC keeps B612.

**Numbers.** Measured with a scratchpad scan of OBJ8 headers and commands and of PNG/DDS headers. FXPC's
side is the default build (`out/FXPC_A380X`, 2026-10-11: fuselage, wings, gear, cockpit). [measured]

| Metric | FXPC | Theirs (v1.0.4) |
|---|---|---|
| Objects | 135 | 735 (cockpit 131, exterior 67, cabin 60, 385 "detach" damage objects, ground vehicles) |
| Cockpit: LOD-0 triangles | 3,518,473 (84 objects) | 3,421,946 (131 objects) |
| Exterior: LOD-0 triangles | 2,909,963 (fuselage, wings, gear: 50 objects) | 3,192,894 (`a380_exterior*`: 67 objects) |
| Cockpit: click manipulators | 1,607 | 1,108 |
| Cockpit: screen batches (`ATTR_cockpit_device`) | 3 (PFD, EWD, SD) | 29 (every screen) |
| Cockpit: animation keys / blocks | 68,074 / 9,138 | 16,383 / 8,047 |
| Exterior: animation keys / blocks | 129,040 / 2,509 | 22,916 / 20,669 |
| LODs | none inside OBJs | one `ATTR_LOD 0 <distance>` per object (646 of 735), as a draw distance |
| Textures | 386 PNG (316 at 2048 px, 37 at 4096); 1.96 G texels | 403 PNG + 162 DXT1 + 68 DXT5 DDS (mostly 256–2048 px, 2 at 8192); 1.59 G texels |
| Normal maps (`TEXTURE_NORMAL`) / `NORMAL_METALNESS` | 6 / 109 | 12 / 10 |

**What to look at, to be rewritten in the factory if it proves better:**
1. Colour textures shipped as DXT1/DXT5 DDS instead of PNG: faster loading, compressed VRAM.
2. Animation keys: theirs carry about 4–6 times fewer keys for the same parts.
3. FBW's ambient occlusion baked into the albedo, with masks for lettering (018d).
4. A texture size choice at install.

Each needs a sim check by nacelle-sim (looks) and the gate (budgets) before it changes the factory.
Briefs 018d (method) and a side-by-side look in X-Plane come next.
