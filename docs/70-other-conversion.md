# 70 — Vihaan's port, compared with FXPC

Status: **draft 1, 2026-11-04** (Claude). §1–3 come from Claude's read-only survey of the clone on
2026-11-04 **[measured]** unless tagged otherwise. §5 collects notes per work item from agy briefs 018a–d
after Claude's review. Licensing rules for using the port: `docs/10` §7.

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

Pending Claude's review of the four reports (`orchestration/LEDGER.md`).

| Work item | Brief |
|---|---|
| ND, F/O side, 7-segment devices: their X-Plane-side findings | 018c |
| Model conversion and liveries | 018d |
| FMS and MFD | 018b |
| Flight model and `.acf`, FBW's C++ control laws, fixes to FBW's Rust | 018a |

## 6. Release comparison

Pending. Their v1.0.4 model and texture assets go into `helpful-repos/vihaan-release-1.0.4/`, as untrusted
data used only for a local comparison (`docs/10` §7). They are compared with `out/FXPC_A380X/objects` on
triangles, LOD use, texture sizes and formats, AO, and NML/MAT maps.
