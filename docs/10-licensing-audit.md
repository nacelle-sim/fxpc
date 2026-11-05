# 10 — Licensing audit

Status: **accepted by nacelle-sim 2026-10-08** (draft 1 of 2026-10-07); **REIMPLEMENT amended by
nacelle-sim 2026-10-20** (§2); **§7 (Vihaan's port, reference only) added by nacelle-sim's decision
2026-11-04**. Encoded as rules in `overlays/classes.toml`. Built from accepted briefs 001, 002 and 005 (`orchestration/reports/`),
FBW's one reply, and the conservative defaults recorded in `docs/sources.md`. Brief 005 covers
the A32NX flight management code used by the A380X.

> **Not legal advice.** This is an engineering reading of the license texts, written by Claude and
> reviewed by nacelle-sim. Where a text is unclear, the conservative reading is used and the question is
> listed in section 6.

Tags: **[measured]** from files (path:line) or commands; **[sourced]** from cited text;
**[inferred]**; **[unverified]**.

## 1. The license texts

| Source | What it says | Evidence |
|---|---|---|
| FBW main repo | Original source code: **GPLv3**. Original 3D assets: **CC BY-NC 4.0**. Assets made under Microsoft's "Game Content Usage Rules" (sentence names the A32NX): under those rules. | `fbw-aircraft/README.md:114-125` [measured]; full GPLv3 text in `fbw-aircraft/LICENSE` |
| FBW large-files repo (models, textures, sounds) | Same split as above. Its `LICENSE` file is GPLv3, but the README assigns **CC BY-NC 4.0 to original 3D assets**. | `fbw-aircraft/large-files/README.md:21-32`, `large-files/LICENSE:1-2` [measured] |
| msfs-avionics-mirror (`@microsoft/msfs-sdk`) | MIT **plus an addendum**: the Software "and any derivative works thereof are licensed only for usage in Microsoft Flight Simulator. Licensing is strictly prohibited otherwise." | `helpful-repos/msfs-avionics-mirror/LICENSE:1-6` [measured] |
| FBW A380X dev team | Model conversion "would work"; some code is under incompatible terms (pointed to the mirror's LICENSE); "We also have some code from msfs-sdk in our tree", marked by SPDX headers and directory license files. | `docs/sources.md`, Communications [sourced: Discord via nacelle-sim] |
| Bundled third-party code | fmt (MIT), tinyxml2 (zlib), nlohmann/json (MIT), inih (MIT), zlib (zlib), nanovg (zlib) | report 001 §A and §C [measured] |

## 2. Classes

- **PORTABLE**: may be converted or translated. Our derived work carries the same license and its
  obligations (section 4).
- **REIMPLEMENT**: may not be translated. Rebuild from public or real-aircraft sources (for the
  displays, the A380 FCOM), or observed sim behaviour; our code is written fresh, in the source's
  own structure. **Amended 2026-10-20 (nacelle-sim):** FBW's A380X rests on real-world A380 data
  and FBW is not a registered Airbus product, so FBW's REIMPLEMENT code may be **read as a
  reference and its values used**: limits, thresholds, timings, scale ranges, message and memo
  texts, colour-change points, formula constants. Order of sources: the FCOM (and its figures, for
  geometry and colours), then FBW's values to cross-check and fill gaps, then [inferred]. When they
  disagree, the FCOM wins and both citations are noted. Every FBW value is cited by path:line.
  Unchanged: Microsoft's own code stays closed: `helpful-repos/msfs-avionics-mirror`
  (`LICENSE:4-6`, the restriction FBW's team pointed to), plus the msfs-sdk and Working Title files
  copied into FBW's tree (EXCLUDED rows 10–11). The factory still converts only PORTABLE files. Displays built this way are "independent implementations from the FCOM, using
  FBW's values", not strict clean-room. (Until 2026-10-20: "read the original only as metadata".)
  **2026-10-22 (nacelle-sim):** the Airbus sources are three: the Qatar Airways FCOM (2017), the Korean
  Air FCOM (2011) and the Flight Deck and Systems Briefing for Pilots (`docs/sources.md`). The order is
  QTR → KAL → Briefing → FBW's values → [inferred]; FBW's code is also read to check whether FBW's
  implementation matches them. Engine-specific values are FBW's, because the engine is FBW's Trent 900
  and both FCOMs describe GP7200 fleets. The three documents are Airbus copyright: local references only,
  never committed, shipped or quoted at length.
- **EXCLUDED**: not used at all; replaced or omitted.
- **NOT NEEDED**: allowed, but MSFS-specific, so the X-Plane build replaces it with new code.

## 3. Component classification

| # | Component | Where | License evidence | Class | Notes |
|---|---|---|---|---|---|
| 1 | 3D models (glTF/bin), cockpit, cabin, exterior | `large-files/fbw-a380x/…` (22 gltf, ~455 MB); `fbw-a380x/src/base/…` (2 gltf) | CC BY-NC 4.0 (§1) | **PORTABLE** | Non-commercial; attribution; state changes. Exported with Asobo's Blender tool, which does not make them Asobo's [inferred]. |
| 2 | Textures (410 KTX2, 5.0 GB) and the 2 liveries | `large-files/fbw-a380x/…` | Not named explicitly | **PORTABLE (default)** | Default: textures are part of "original 3D assets" [inferred; FBW did not answer]. |
| 3 | FBW behaviour XML (`FBW_*` templates, cockpit behaviour files) | `fbw-a380x/src/base/…/model/` | GPLv3 (source) | **PORTABLE** | The factory reads template parameters only. |
| 4 | Asobo templates and includes (`ASOBO_*`, `Asobo\*.xml`) | not in the repo; part of MSFS | MSFS SDK / game content | **EXCLUDED** | Never available to us; convert semantically from parameters. 49 distinct ASOBO templates are referenced (report 002 Q7). |
| 5 | Rust systems core: `systems`, `a380_systems` | `fbw-common/src/wasm/systems/systems`, `fbw-a380x/src/wasm/systems/a380_systems` | GPLv3 (SPDX) | **PORTABLE** | No MSFS dependency or MSFS-specific code (report 002 Q5, verified). Port with a new X-Plane bridge. |
| 6 | Rust MSFS bridges: `systems_wasm`, `a380_systems_wasm`, msfs-rs | `…/systems_wasm`, `…/a380_systems_wasm` | GPLv3 | **NOT NEEDED** | Replaced by an XPLM bridge, new code. |
| 7 | C++ fly-by-wire control laws (generated `model/`, 101 files) | `fbw-a380x/src/wasm/fbw_a380/src/model/` | GPLv3 | **PORTABLE** | No MSFS includes (verified). |
| 8 | C++ MSFS interface code (files including `SimConnect.h`, `MSFS/*.h`) | `fbw_a380/src/FlyByWireInterface.*`, `main.cpp`, `cpp-msfs-framework/`, `fadec_a380x/`, `extra-backend*/`, `terronnd/`, `fbw_common/` (report 002 Q6) | GPLv3 for FBW's code; the MSFS SDK headers are not in the repo | **PORTABLE (logic) / NOT NEEDED (glue)** | FBW's logic may be ported. The SimConnect/MSFS glue is replaced by XPLM calls. The MSFS headers themselves are never used. |
| 9 | Bundled C/C++ libraries: fmt, tinyxml2, nlohmann, inih, zlib, nanovg | `fbw-common/src/wasm/…` | MIT / zlib (§1) | **PORTABLE** | Keep their notices (section 4). |
| 10 | **Microsoft-copyright files** (6): `ArincEventBus.ts`, `ArincConsumer.ts`, `Arinc429ConsumerSubject.ts`, `ArincEventBusSubscriber.ts`, `ObjectUtils.ts`, `navdata/…/Msfs/Msfs.ts` | `fbw-common/src/systems/shared/src/`, `…/navdata/client/backends/Msfs/` | Tagged `SPDX: MIT`, but copied from msfs-sdk, whose license adds the MSFS-only clause | **EXCLUDED** | Used by 26 A380X files and 18 shared files (review 002). The A380X files that depend on them need replacements. |
| 11 | **Working Title files** (4): `FsTypes.ts`, `navdata.d.ts` (fbw-common); `wtsdk.ts`, `utils/LzUtf8.js` (A32NX fmgc) | `fbw-common/src/systems/navdata/…/Msfs/`, `fbw-common/src/typings/…`, `fbw-a32nx/src/systems/fmgc/src/` | "Working Title, FlyByWire Simulations" (2020–2021). The fbw-common pair are tagged `SPDX: MIT`; the fmgc pair carry full MIT License text. **None contains the MSFS-only clause** (checked by Claude). | **EXCLUDED (default; may be relaxable)** | Plain MIT from 2020–2021 may genuinely be MIT, which would make them PORTABLE with the MIT notice [unverified]. Small impact: `wtsdk.ts` has 6 importers in fmgc; `LzUtf8.js` has none. |
| 12 | `@microsoft/msfs-sdk` itself (2.3.3) | npm, `package.json:143` | §1 addendum. Note: the npm package (2.3.3) and the mirror's own `src/sdk/package.json` declare plain `MIT`, and the npm tarball ships no LICENSE file (report 003b §6). | **EXCLUDED** | Kept excluded despite the npm metadata: FBW pointed to the MSFS-only clause, and the mirror's LICENSE covers the source and derivative works. Open question 7. |
| 13 | FBW instruments built on msfs-sdk (FSComponent): Clock, EWD, FCU, MFD, ND, OIT, PFD, RMP, SDv2, popup, plus `MsfsAvionicsCommon` and the msfs-sdk-importing parts of `fbw-common` (ND, OANC, Clock, …) | `fbw-a380x/src/systems/instruments/src/…` (213 files import msfs-sdk across these 10) | GPLv3 for FBW's code, but built on an MSFS-only framework | **REIMPLEMENT** (default) | FBW did not answer whether this is a derivative work. Displays get rebuilt from real-aircraft references; FBW's code is never translated. Since 2026-10-20 it may be read for values (§2 amendment). |
| 14 | FBW React instruments: BAT, ISISlegacy, RTPI, SD (no msfs-sdk imports); EFB and OITlegacy (1 and 2 files import it) | same tree | GPLv3 | **PORTABLE, except files that import msfs-sdk or use rows 10–11** | They still call MSFS runtime APIs (`SimVar`, `Coherent`, …), which need X-Plane replacements. Per-file check needed before porting [inferred]. |
| 15 | Other TypeScript systems: `systems-host`, `extras-host`, `shared`, `datalink`, `navdata`, `oans`, … | `fbw-a380x/src/systems/`, `fbw-common/src/systems/` | GPLv3 | **Split per file** | Files importing msfs-sdk → REIMPLEMENT; files using rows 10–11 → need replacements; the rest → PORTABLE. Counts in report 002 Q2. |
| 16 | A32NX flight management (`@fmgc/*`), used by 46 A380X files; simbridge client (no A380X imports) | `fbw-a32nx/src/systems/fmgc/`, `simbridge-client/` (244 source files) | GPLv3: 203 files tagged; 204 name FlyByWire. **93 files are co-copyrighted by Synaptic Simulations and FlyByWire, all GPL-3.0.** (report 005) | **Split per file** | Files without msfs-sdk imports → PORTABLE; credit Synaptic Simulations as well as FBW. The 57 files importing `@microsoft/*` → REIMPLEMENT (default). The 2 Working Title files → row 11. |
| 17 | Sounds: Wwise banks `FBW_A320_NEO_1/2/3.PC.PCK` (204 MB) + `sound.xml` | `large-files/…/common/sound/` | **None found** | **EXCLUDED** | Origin unknown. **Both `sound.xml` files also reference Asobo's own Wwise package `Asobo_A320_NEO`** (`…/common/sound/sound.xml:9`, `…/Part_Interior_Cockpit/sound/sound.xml:9`; report 007): part of the A380X's sound comes from MSFS game content. Replace everything with new FMOD sounds; `sound.xml`'s 416 events list what is needed. |
| 18 | FBW-named cockpit fonts (FBW-Display-*, Airbus*, NDChrono, …) | `fbw-a380x/src/base/…/html_ui/Fonts/fbw-a380x/` | **None found** | **EXCLUDED** (default) | Fonts are not assumed to be "3D assets". **Replacement: B612** (below). |
| 19 | `A380X_FCU.ttf` (internal family name `S4F_A350_AFSCP_display`) | same | None; origin unclear | **EXCLUDED** | |
| 20 | Open-source EFB fonts (Inter, JetBrains Mono, Manrope, Noto Sans, Poppins) | `…/Fonts/fbw-a380x/EFB/` | No license file bundled | **PORTABLE under their own licenses** [inferred, unverified] | Get each font from its upstream project with its license (typically OFL); don't copy FBW's copies without the license. |
| 21 | Flight model and config `.cfg`/`.flt` (53 + 8) | `…/FlyByWire_A380X/common/config/`, `presets/…` | GPLv3 if source (default) | **PORTABLE (reference data)** | X-Plane builds its flight model from geometry in Plane Maker; values are used as reference. |
| 22 | MSFS runtime files referenced by path (`/JS/dataStorage.js`, `/Pages/VCockpit/Instruments/Shared/Map/MapInstrument.html`) | not in the repo | MSFS | **EXCLUDED** | Not available; replaced. |
| 23 | Airbus names and trademarks | A32NX `Notice.txt`: "Airbus … marks are protected trademarks of Airbus … Officially licensed by Airbus." (report 001 §A6) | Trademark, not copyright | **Open** | That notice is in the A32NX tree; no A380X equivalent was found. Whether FBW's Airbus licence covers a third-party X-Plane conversion is unknown; it almost certainly does not transfer [inferred]. Use "A380" descriptively and avoid Airbus logos. |

### Replacement font: B612

**B612** is "an highly legible open source font family designed and tested to be used on aircraft
cockpit screens", started by Airbus with ENAC and Université de Toulouse III, designed by Intactile
DESIGN [sourced: https://github.com/polarsys/b612 README, commit `48ac6ba6`, 2019-03-18]. It is offered
under **EPL-2.0, EDL-1.0 and SIL OFL 1.1**; `OFL.txt` declares no Reserved Font Name. "PolarSys,
PolarSys B612 and B612 are trademarks of The Eclipse Foundation" (`TRADEMARKS.md`). Use it
**unmodified**, bundle `OFL.txt`, and credit "The B612 Project Authors". It replaces FBW's cockpit
display fonts (rows 18–19). Eight files: B612 and B612 Mono, Regular/Bold/Italic/BoldItalic.

## 4. Obligations for anything PORTABLE

- **GPLv3 code** (rows 3, 5, 7, 8, 14, 15, 21): our derived code is GPLv3; publish its source;
  keep FBW's copyright and SPDX headers; add prominent notices of our changes with dates (GPLv3 §5(a))
  [sourced: `fbw-aircraft/LICENSE`].
- **Co-authors:** GPLv3 code co-copyrighted by Synaptic Simulations (row 16) keeps their notice and
  credit.
- **CC BY-NC 4.0 assets** (rows 1, 2): credit FlyByWire Simulations; link the license; say that the
  assets were modified; no commercial use [sourced: CC BY-NC 4.0 legal code; to cite precisely in the
  final version].
- **MIT / zlib libraries** (row 9): keep their copyright and license notices.
- **Mixing:** each part keeps its own license in one package, as FBW's own packages do
  (`fbw-aircraft/README.md:121-125`).

## 5. What this means for the conversion

- Nothing here blocks the conversion. The cost of the cautious defaults falls on the **displays**
  (row 13), the **sounds** (row 17) and the **cockpit fonts** (rows 18–19), all of which are rebuilt.
- The models, the behaviour logic, the Rust systems core and the C++ control laws are portable.
- Every A380X file that touches rows 10–13 needs a replacement. Report 002 gives the counts; a
  per-file list is a factory input (docs/60).
- FXPC's own licensing (proposal for nacelle-sim): code **GPLv3** (required for anything derived from FBW
  code); converted models and textures **CC BY-NC 4.0** (required); our original docs CC BY 4.0 or
  GPLv3 (nacelle-sim's choice).

## 6. Open questions

Asked to FBW on 2026-10-07; only the msfs-sdk point was answered. The defaults in section 3 apply
until better information arrives.

1. Do textures, sounds, fonts and liveries count as "original 3D assets" (CC BY-NC 4.0)?
2. Is any A380X asset MSFS-derived (Game Content Usage Rules)? The Rules' text (January 2015) was read
   on 2026-10-23 (`docs/sources.md`): a personal, non-commercial licence for derivative works with a
   required notice, and "You can't reverse engineer our games to access the assets" [sourced]. If an A380X
   asset falls under them, those terms would bind the converted asset too; the question stays open.
3. Is FBW's own code built on msfs-sdk a derivative work under the mirror's addendum?
4. Attribution and use of the FlyByWire name and logo.
5. Origin and license of the `FBW_A320_NEO_*` sound banks and of `A380X_FCU.ttf`.
6. Airbus trademark position for a third-party conversion (row 23).
7. msfs-sdk's license: plain MIT (npm metadata, the mirror's package.json) or MIT plus the MSFS-only clause (the mirror's LICENSE)? The conservative reading (with the clause) applies.
8. **Files no row covers (for nacelle-sim, 2026-10-08).** The factory's classifier (`overlays/classes.toml`)
   leaves these UNCLASSIFIED, so they are never converted: MSFS effect files `common/effects/*.fx` (79),
   display artwork `html_ui/Images/fbw-a380x/*` (32), Localazy translation packs
   `src/localization/*` (21), preset thumbnails (8), OANS SVGs (2). Counts from `out/work/classes.md`
   at `0a808f0` [measured]. **nacelle-sim, 2026-10-08: OK, they stay unclassified.**
9. **Found by the classifier:** every file that uses the Microsoft-copyright Arinc classes (row 10) also
   imports msfs-sdk (39 files, all already REIMPLEMENT) [measured]; only 11 PORTABLE files import a row
   10–11 module directly (`out/work/classes.md`). Row 10 therefore costs nothing beyond row 13.

## 7. Vihaan2012-cmyk's port ("A380 for X-Plane 12"): a reference only

Decided by nacelle-sim on 2026-11-04. The repo is recorded in `docs/sources.md`; the survey and comparison
are in `docs/70`.

**What it is.** A second conversion of FBW's A380X to X-Plane 12, released as v1.0.0–v1.0.4 from
2026-10-29, cloned at `Other-A380-Conversion/` (HEAD `98d4279`). Its code is GPLv3
(`Other-A380-Conversion/LICENSE:1-2`); its converted models are CC BY-NC 4.0 and ship only in its releases
(`Other-A380-Conversion/README.md`, "License") [measured]. Vihaan said publicly that others may use the
work (`docs/sources.md`, Communications).

**The rule.** GPLv3 would let FXPC reuse that code. nacelle-sim nonetheless decided that FXPC makes the work
**its own**, so that nobody gets upset: the port is read, never copied.

| Class for FXPC | What | Rule |
|---|---|---|
| **REFERENCE** | Everything in the tree not listed below: their plugin, crates, converter, tools and docs | May be read for approach, values and measured X-Plane findings, cited by path:line (`docs/70`). **Never copied or translated**: FXPC's code is written fresh, in its own structure. Before a commit in an area where their code was read, a similarity check compares our new files with their tree (`docs/70` §4). Ideas taken are credited in `CREDITS.md`. |
| **CLOSED** (never opened) | `src/js/` (their MSFS page environment: their own plan says it was written while reading Asobo's fs-base-ui scripts and is "Not clean", `Other-A380-Conversion/docs/superpowers/plans/2026-10-26-licence-clean-js-displays.md:13`); `src/radios.rs` (cites Asobo's `Avionics.js`, `src/radios.rs:15`); `tools/reference/` (an MSFS host emulation); `msfs/` (modules built for MSFS); `xp-ui/lib/gate_all.json` and `xp-ui/tools/gate-*` (similarity material against Microsoft's and Asobo's code); any file or function whose comments cite fs-base-ui or Microsoft SDK internals (e.g. near `src/lib.rs:1203`) | Same standing as `helpful-repos/msfs-avionics-mirror` (rows 10–12, 22): Microsoft and Asobo material stays closed. |
| **NOT USED** | `fbw/` (their edited copy of FBW's tree); `xp-ui/` and their Chromium display route (FBW's row-13 instruments on a library that "implements the programming interface FlyByWire's instruments use", `distribution/THIRD_PARTY_NOTICES.txt` §2; row 13 stays REIMPLEMENT); `html_ui/`; FBW's display fonts they ship (rows 18–19); SASL (1-sim, closed, no redistribution); FTSiM+'s sounds (until FTSiM+ answers nacelle-sim); liveries and loading screens (permission given to Vihaan only); any release bundle built on xp-kit (their root `THIRD_PARTY_NOTICES.txt` §2: it "reproduces parts of" Microsoft's framework) | FBW's code comes only from our pinned upstream. |
| **LOCAL COMPARISON ONLY** | Their v1.0.4 release assets (converted models and textures, CC BY-NC 4.0) | Downloaded into gitignored `helpful-repos/vihaan-release-1.0.4/` as untrusted data (extracted only, nothing run). Measured against our factory output; never shipped, committed or copied into `out/`. |

FXPC builds its own versions of the four things the port does that FXPC lacks: the flight model and
`.acf` builder, the hosting of FBW's C++ control laws, fixes for the FBW Rust bugs their patches point to,
and an FMS. FBW's PORTABLE files are converted from our upstream (rows 5, 7, 8, 16). REIMPLEMENT parts are
rebuilt from the FCOM and FBW's values (§2), cross-checked QTR → KAL → BRIEF, with the FCOM winning on a
conflict.
