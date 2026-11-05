# Sources

Every external repo, tool and document this project relies on, with the exact version used. Update a
row when a pin changes, and keep the old pin in git history. Unless noted, rows were recorded
2026-10-07 by Claude from command output **[measured]** (commands at the end).

## Source repositories

| Name | URL | Pinned commit (date, subject) | Version / tag | License (evidence) | Local path | Notes |
|---|---|---|---|---|---|---|
| FlyByWire aircraft (upstream) | https://github.com/flybywiresim/aircraft | `0a808f087932b8c46a022b9d98d35f04151a12a4` (2026-09-16, "refactor(fbw): use printf instead of cout (#10935)") | none in the depth-1 clone (default-branch tip, **not** a release tag) | GPLv3 (`fbw-aircraft/LICENSE:1-2`); README statement `fbw-aircraft/README.md:114-126` | `fbw-aircraft/` (read-only; gitignored) | Same pin as 2026-09-19 (`docs/archive/01-upstream-findings.md:12-15`). Tracked license-ish files: `LICENSE`; `fbw-a32nx/…/FlyByWire_A320_NEO/Notice.txt`; `fbw-common/src/wasm/cpp-msfs-framework/lib/fmt/LICENSE`; `fbw-common/src/wasm/cpp-msfs-framework/lib/tinyxml2/LICENSE.txt`. Full audit: brief 001. |
| aircraft-large-files (submodule) | https://github.com/flybywiresim/aircraft-large-files (`fbw-aircraft/.gitmodules:3`) | `5f07408bfec09c66dd6b5c5e484027f64664fb43` (2026-06-27, "feat(a380x): model update and restructuring for 2024 native (#23)") | — | Has its own `LICENSE` file (contents not yet read: brief 001) | `fbw-aircraft/large-files/` | Matches the pointer recorded by the main repo (`git submodule status` shows no `+`). |
| msfs2blend | https://github.com/bestdani/msfs2blend | `296246a5158766a2f85277c43d87dde35400a36e` (2022-07-10, "Update README.md") | `v0.4-1-g296246a`; tags v0.1.1, v0.2, v0.3, v0.4, v0.4(exp) | Apache-2.0 (`helpful-repos/msfs2blend/LICENSE:1-2`) | `helpful-repos/msfs2blend/` | Last commit over 4 years ago. `README.md:5` still points to v0.1.1 as "Latest Release". FS2020 importer for livery painting (`README.md:41-45`). Brief 003a. |
| msfs-avionics-mirror | https://github.com/microsoft/msfs-avionics-mirror/ | `366be5056166c639a2189e09e5af7143174fd910` (2026-04-30, "Update README") | `framework-v2.4.3` (HEAD is exactly at this tag) | MIT **plus an addendum restricting the Software and derivative works to use in Microsoft Flight Simulator** (`helpful-repos/msfs-avionics-mirror/LICENSE:1-6`) | `helpful-repos/msfs-avionics-mirror/` | **Clean room:** read only what a brief allows. MSFS 2024 (V2) source on this branch; V1 on branch `v1` (`README.md:3,15`). Docs site: https://microsoft.github.io/msfs-avionics-mirror/2024/ (`README.md:19`). Brief 003b. |
| XPlane2Blender | https://github.com/X-Plane/XPlane2Blender | `ee03ed6a96601199d7bccf3d65fb1378664e828e` (2026-05-27, "Start 4.5.0 development") | `v4.4.0-rc-1-3-gee03ed6a`: the newest tag in the clone is `v4.4.0-rc-1`, and there is no `v4.4.0` tag | GPLv3 (`helpful-repos/XPlane2Blender/LICENSE:1-2`) | `helpful-repos/XPlane2Blender/` | HEAD is a development commit, not a release. **GitHub's "Latest" release is "XPlane2Blender v4.4.0-rc-1", 2025-07-01T12:29:53Z** (`gh release list -R X-Plane/XPlane2Blender`, 2026-10-07; not marked pre-release). So the "4.4.0" cited in `docs/archive/01-upstream-findings.md:370-372` is most likely this rc-1 [inferred]; brief 003c confirms. Manual: https://xp2b-docs.gitbook.io/xplane2blender-docs (`README.md:34`). |
| "A380 for X-Plane 12 (Ported from FBW A380)", Vihaan2012-cmyk (another FBW A380X conversion) | https://github.com/Vihaan2012-cmyk/A380-For-X-Plane-12-Based-on-The-FBW-A380 | `98d4279f32894408f5917ca7157d05c42c35f8d3` (2026-11-02, "fix(spawn): every start gets FlyByWire's flight-file cockpit, and logs a start check") | tags `v1.0.0`–`v1.0.4` (1.0.0 source commit `cd03399`, 2026-10-29); 28 commits | Code GPLv3 (`Other-A380-Conversion/LICENSE:1-2`); models CC BY-NC 4.0, not in the repo, shipped with releases (`README.md`, "License"); `Converter/` MIT; openSAM fork LGPL 2.1; notices `THIRD_PARTY_NOTICES.txt`, newer copy `distribution/THIRD_PARTY_NOTICES.txt` | `Other-A380-Conversion/` (cloned by nacelle-sim 2026-11-04; gitignored) | **Reference only** (nacelle-sim, 2026-11-04; `docs/10` §7, PROTOCOL rule 16): read and cited, never copied. Survey and comparison: `docs/70`. Its FBW tree (`fbw/xplane`) matches our pin closely: `systems/src/lib.rs` identical, `a380_systems/src/lib.rs` 1 line apart (`cmp`/`diff`, 2026-11-04) [measured]. |
| X-Plane Plugin SDK | https://developer.x-plane.com/sdk/ (`xplane-sdk/README.txt:7`) | n/a (zip download) | **4.3.0** ("X-Plane SDK Release 4.3.0 2/21/2026", requires X-Plane 12.4.0+; `xplane-sdk/README.txt`, RELEASE NOTES section); files dated 2026-02-24 | BSD-style: "Copyright (c) 2008, Sandy Barbour and Ben Supnik", redistribution keeps the notice, no endorsement (`xplane-sdk/license.txt`) | `xplane-sdk/` (gitignored; downloaded by nacelle-sim 2026-10-07) | 16 XPLM headers, plus Widgets and Wrappers. The README notes an erratum: 4.3.0 identified itself as "421" in X-Plane 12.4.0, corrected to 430 as of 12.4.1. It predates the 12.4.4 betas. Brief 004. |

## Software

| Name | Version | Evidence | License | Notes |
|---|---|---|---|---|
| X-Plane 12 | **12.4.4-b4** (beta) installed | nacelle-sim, 2026-10-07; binary `X-Plane-x86_64` modified 2026-10-06 15:34; `Resources/plugins/DataRefs.txt:1` = `2 1210 Tue Oct  6 15:00:48 2026` | Commercial product of Laminar Research (EULA not reviewed) | `Log.txt:1` still reads `X-Plane 12.4.4-b3-5bfd5a53 (build 124413 Intel 64-bit, Vulkan …)` from the last launch (2026-10-03), because X-Plane has not been launched since the update. Install: `/mnt/data/X-Plane 12/`. Plane Maker and Airfoil Maker binaries share the 2026-10-06 date. |
| Google Antigravity CLI (`agy`) | **1.3.1** | `agy --version` | Google product (terms not reviewed) | It was 1.2.15 earlier the same day, so the version can change between sessions. Flags checked with `agy --help`; the changelog facts used are in `orchestration/PROTOCOL.md`. |
| GitHub CLI (`gh`) | — | `gh auth status` | — | Active account `nacelle-sim` (repo transferred from `Yosh145`, 2026-10-13); used for https://github.com/nacelle-sim/fxpc. |
| Python | 3.14.7 | `python3 --version` | PSF | Pillow and numpy present (`docs/archive/04-xplane-target.md:101`). |
| ImageMagick | — | `command -v magick` | — | Cannot decode KTX2 (`docs/archive/04-xplane-target.md:104-108`). |
| Blender, `basisu` | **absent** | `command -v` | — | Unchanged since 2026-09-20. |
| KTX-Software (`ktx`, `toktx`, …) | **4.4.2** | `ktx --version`; SHA-1 `c6b08c817f8c8dd299deccae4f2fbb8d55e9acd2` matched the release | Apache-2.0 (own files) + others | `toolchain/ktx-4.4.2/` (gitignored); from https://github.com/KhronosGroup/KTX-Software/releases/tag/v4.4.2. Installed 2026-10-07 with nacelle-sim's OK. |
| texture2ddecoder (+ numpy, Pillow) | 1.0.6 | `pip show` | MIT | `toolchain/pyenv/` venv (gitignored). Installed 2026-10-07. |
| Rust toolchain (`cargo`, `rustc`) | 1.99.0 (stable, 2026-08-27) | `cargo --version` | MIT / Apache-2.0 | Builds the systems bridge (`./fxpc systems`, 2026-10-11). FBW pins 1.96.0 for its wasm build (`rust-toolchain.toml`); the native build uses the local stable. |
| crates.io dependencies of FBW's Rust systems | versions from FBW's `Cargo.lock` at `0a808f0` | `out/work/systems/Cargo.lock` (seeded from upstream) | per crate, mostly MIT OR Apache-2.0 | Listed per build, with licences from `cargo metadata`, in `plugins/fxpc_systems/THIRD_PARTY.md` (~100 crates for Linux). Fetched into `~/.cargo/registry` by cargo. |
| GCC | 16.2.1 | `gcc --version` | GPL (compiler) | Compiles the gate's stand-in XPLM host (`tools/fxpc/xplm_host.c`). |
| XLua 2.0 (beta) | **2.0.0-b3** (2026-10-01, pre-release) | `gh api repos/X-Plane/XLua/releases`; asset `xlua2_2.0.0-b3.zip` sha256 `1a665e1f4734b3301f26870381e5069d09c7404ac86bd394399fe8ef7567fccd` (matched GitHub's digest) | MIT/X11 (Laminar) | `toolchain/xlua-2.0.0-b3/` (gitignored), fetched 2026-10-11 for the M1 display tests; used only by `./fxpc variant display`. The main aircraft keeps XLua 1.5 from the A330. |
| X-Plane SDK headers XPLM **440** (12.4.4 beta: Panel Graphics, avionics `contentType`) | from XLua `master` `58360d961d4904054091219eac18c3f4590eb422` (2026-10-01, "Merge pull request #37 from X-Plane/feat_pg_texture_lifetime"), `SDK/CHeaders/XPLM/` | `gh api repos/X-Plane/XLua/commits/master` (2026-10-13); `XPLMDefs.h:405-406` "The current XPLM revision is 4.4.0 (440)" | Laminar's SDK license (`SDK/license.txt`: Sandy Barbour and Ben Supnik, MIT-style) | `xplane-sdk/xlua-master-headers/` (gitignored; `PIN.txt`): `XPLMDisplay.h`, `XPLMPanelGraphics.h`, `XPLMDefs.h`, `XPLMGraphics.h`, `license.txt`. Laminar has not published 440 headers otherwise; `bridge/src/pg.rs` declares from these, and every symbol used is exported by X-Plane 12.4.4-b4's `XPLM_64.so` (`nm -D`). |
| AviTab (TeamAvitab) | **1.1.0** installed (`Resources/plugins/Avitab/`; `Log.txt`: "AviTab version 1.1.0") | https://github.com/TeamAvitab/avitab, release v1.1.0 2026-06-16 (`gh api …/releases`, 2026-10-12) | AGPL-3.0 (GitHub license field; `docs/LICENSING.md`) | Candidate tablet for the EFB (`docs/60` §4). Users install it; FXPC would ship only `AviTab.json` and use its datarefs/commands (wiki "X‐Plane Aircraft Integration"). No third-party app API. Original author's repo `fpw/avitab` is archived. |
| avitab-browser (rswilem) | **1.1.5** installed (`Resources/plugins/avitab-browser/`; `Log.txt`: "Plugin started (version 1.1.5)") | https://github.com/rswilem/avitab-browser, release v1.1.5 2026-10-02 | GPL-3.0 (GitHub license field) | Web browser on AviTab's panel, using X-Plane 12's own CEF. It joins AviTab by drawing its own icon over AviTab's home screen while `avitab/is_in_menu` is 1, then sets `avitab/panel_enabled` 0, draws into the `AviTab.json` panel rectangle at `xplm_Phase_Gauges` and takes over `AviTab/click_left` (`src/include/appstate.cpp:78-127`, `src/main.cpp:150,585-608`, read 2026-10-12). |

## Documentation

| Title | URL | Accessed | Used in | Notes |
|---|---|---|---|---|
| OBJ8 file format specification | https://developer.x-plane.com/article/obj8-file-format-specification/ | 2026-09-20 | `docs/archive/04-xplane-target.md` | Laminar Research developer docs |
| Manipulators | https://developer.x-plane.com/article/manipulators/ | 2026-09-20 | `docs/archive/04-xplane-target.md` | |
| The X-Plane 12 material model | https://developer.x-plane.com/article/the-x-plane-12-material-model/ | 2026-09-20 | `docs/archive/04-xplane-target.md` | |
| X-Plane 12.4.4 release notes (SDK 440 beta, CEF, Panel Graphics, XLua 2.0) | https://www.x-plane.com/kb/x-plane-12-4-4-release-notes/ | 2026-10-07 | docs/40, report 004 | Checked by Claude (`curl`) |
| "What's new in 12.4.4? The SDK Update" (Laminar blog) | https://www.x-plane.com/2026/09/whats-new-in-12-4-4-the-sdk-update/ | 2026-10-07 | docs/40 | Checked by Claude |
| X-Plane Web API | https://developer.x-plane.com/article/x-plane-web-api/ | 2026-10-07 | docs/40, docs/60 | via report 004 |
| Plane Maker Manual (ships with X-Plane) | `/mnt/data/X-Plane 12/Instructions/Plane Maker Manual.html` | 2026-10-07 | docs/20, docs/50 | X-Plane 12.4.4-b4 install |
| A380 Flight Deck and Systems Briefing for Pilots (Airbus Customer Services, STL 945.1380/05 Issue 02, March 2006: before entry into service; 303 landscape slides, images only: no text layer; covers the Trent 900 and the GP7200) | `fcom/A380 Briefing For Pilots.pdf` (provided by nacelle-sim, 2026-10-22; `pdfinfo`, `pdfimages -list`: one 2004 x 1418 image per page); OCR text `fcom/brief/text/`, slide images `fcom/brief/pages/` (`fcom/tools/brief_ocr.sh`, tesseract 5.5.3) | 2026-10-22 | the whole cockpit explained: panels, controls, displays, systems; third in the source order (`docs/10` §2) | Airbus document: local reference only, gitignored; never commit, ship or quote it at length; cite as `BRIEF pNNN`. OCR text can misread characters: values are checked on the slide image |
| A380 Flight Crew Operating Manual, Korean Air fleet (Airbus & KAL; revision 03 NOV 11; 7,156 A5 pages, text layer; Engine Alliance GP7200) | `fcom/Airbus A380 FCOM(KAL).pdf` (provided by nacelle-sim, 2026-10-22; `pdfinfo`); text `fcom/kal/text/`, index `fcom/kal/index/` | 2026-10-22 | second FCOM: cross-checks and alternative figures. Its DSC-70-90 values match the Qatar issue's (745/865/970/1 002/1 022 °C, 111 % N1, 9/10 s pulses) [measured, `grep`] | As the Qatar FCOM: local reference only, gitignored, never committed, shipped or quoted at length; cite by FCOM section and page, naming the issue (KAL) |
| A380 Flight Crew Operating Manual, Qatar Airways fleet (Airbus & QTR; issue 29 JUN 17; 6,860 pages, text layer) | `fcom/A380 FCOM (QTR).pdf` (provided by nacelle-sim, 2026-10-12, as `A380_FCOM.pdf`; renamed 2026-10-22; `pdfinfo`) | 2026-10-12 | clean-room display specs (`docs/60` §4) | Airbus/airline document: local reference only. Gitignored; never commit it, ship it or quote it at length; cite by FCOM section and page. Bulk reading goes to agy briefs |
| Laminar test plugins (SDK 440 usage examples) | `/mnt/data/X-Plane 12/Resources/test_plugins/` (copy in `xplane-sdk/xp1244b4-test_plugins/`, gitignored) | 2026-10-07 | docs/40, report 006 | Laminar's files; not committed |
| Laminar Airbus A330-300 (reference aircraft) | `/mnt/data/X-Plane 12/Aircraft/Laminar Research/Airbus A330-300/` | 2026-09-20 and 2026-10-07 | docs/20, archive/04, report 008 | X-Plane 12.4.4-b4 |
| MSFS avionics framework docs (2024) | https://microsoft.github.io/msfs-avionics-mirror/2024/ | not yet | brief 003b | Table of contents only (clean room) |
| Microsoft "Game Content Usage Rules" ("Last Updated: January 2015") | https://www.xbox.com/en-us/developers/rules (link from nacelle-sim, 2026-10-23) | 2026-10-23 | `docs/10` (FBW's `README.md:119`; open question 2) | Read in full by Claude from the downloaded page [sourced]. A "personal, non-exclusive, non-sublicenseable, non-transferable, revocable, limited license" to use Game Content and make derivative works, "strictly for your personal, noncommercial (except as specifically provided below) use"; a shared Item needs the notice the page gives (game name © Microsoft Corporation, made under the Rules, "not endorsed by or affiliated with Microsoft") and a link to the Rules; "You can't reverse engineer our games to access the assets"; no sale or other compensation (YouTube/Twitch ads and optional donations excepted); later users of an Item are bound too; distributing an Item grants Microsoft a royalty-free, irrevocable, sub-licensable licence to it. Scope: games and Game Content "published and owned by Microsoft Studios"; whether that covers any A380X asset is still `docs/10` question 2, for FBW [unverified]. Not legal advice |

## Fonts

| Name | URL | Pinned commit (date) | License | Notes |
|---|---|---|---|---|
| B612 / B612 Mono | https://github.com/polarsys/b612 | `48ac6ba67ecab8123e8e36d6aa05367db0c7b638` (2019-03-18) | SIL OFL 1.1 / EPL-2.0 / EDL-1.0 (README); `OFL.txt` declares no Reserved Font Name | Airbus-commissioned cockpit display font. "B612" is a trademark of The Eclipse Foundation (`TRADEMARKS.md`). Not downloaded yet. |

## Tools noted but not yet evaluated

| Name | Where it was noted | Version | License | Notes |
|---|---|---|---|---|
| `xplane-ai-mcp` (GitHub user gvitzi) | `docs/archive/01-upstream-findings.md:374-375` | **[unverified]** | **[unverified]** | X-Plane 12 web API MCP server; the old note says dataref/command access needs X-Plane 12.1.1+ and flight start/update needs 12.4.0+ |
| "X-Plane Control" plugin with an MCP server (GitHub user josvisser66) | `docs/archive/01-upstream-findings.md:375` | **[unverified]** | **[unverified]** | URL not recorded |
| Asobo MSFS2024 Blender I/O | the cockpit glTF's `asset.generator` (`docs/archive/01-upstream-findings.md:208-209`) | 6.4.4 (the version that exported the file) | **[unverified]** | Not cloned yet; needed for `docs/50` |

## Communications

| From | To | Date | Channel | Content | Status |
|---|---|---|---|---|---|
| FBW A380X dev team | nacelle-sim | TODO(nacelle-sim) | TODO(nacelle-sim) | Model conversion "would work"; for code, "be quite careful, as some is licensed under terms not compatible with such a conversion e.g. https://github.com/microsoft/msfs-avionics-mirror/blob/main/LICENSE#L4" | Quoted as nacelle-sim relayed it on 2026-10-07 |
| nacelle-sim | FBW A380X dev team | 2026-10-07 | Discord | Follow-up with 4 questions: asset licensing scope; MSFS-derived assets; code built on msfs-sdk; credit and naming | Sent |
| Vihaan2012-cmyk (author of "A380 for X-Plane 12") | public | before 2026-11-04 (date not recorded) | Discord, a public message (no link kept) | "Its public, it can be modified by anyone or build on" [sourced: quoted by nacelle-sim, 2026-11-04]. nacelle-sim does not talk to Vihaan directly. Read as covering their code, docs and release assets; the livery and loading-screen authors' permissions were given to Vihaan only. | Recorded 2026-11-04. FXPC relies on the licences anyway (GPLv3 code read as a reference, CC BY-NC release assets used only for a local comparison), so nothing depends on this statement. |
| FBW A380X dev team | nacelle-sim | 2026-10-07 | Discord | "We also have some code from msfs-sdk in our tree. A lot of the source files have SPDX headers, and some have license files in the directory" | Partial answer to question 3. Brief 001 now hunts for these files. **This was FBW's only answer (nacelle-sim, 2026-10-07); no further reply is expected.** Questions 1, 2, 4 and the rest of 3 fall back to conservative defaults (below). |

### Conservative defaults for the unanswered questions (decided 2026-10-07; input for `docs/10`)

| Question | Default |
|---|---|
| 1. Scope of CC BY-NC 4.0 | Textures and liveries count as "original 3D assets" [inferred]. Sounds and fonts are not assumed covered: keep them only if brief 001 finds a covering license, otherwise replace them. Flight-model `.cfg` files count as GPLv3 source and are used only as reference data. |
| 2. MSFS-derived assets | Any asset brief 001 flags as non-FBW in origin is EXCLUDED and replaced. Everything else is treated as FBW-original. |
| 3. Code built on msfs-sdk | Files with Microsoft or Working Title copyright are EXCLUDED, whatever their SPDX tag says. FBW's own code built on msfs-sdk (the FSComponent instruments) is REIMPLEMENT: clean room, metadata-only reading, displays rebuilt from real-aircraft references. Rust systems, C++ fly-by-wire and models are unaffected unless brief 002 shows otherwise. |
| 4. Credit and naming | Attribution exactly as GPLv3 and CC BY-NC 4.0 require; the name says "unofficial"; no FBW logo. |

## Commands used (2026-10-07, from `/mnt/data/fxpc`)

```bash
for r in msfs2blend msfs-avionics-mirror XPlane2Blender; do git -C helpful-repos/$r remote get-url origin; git -C helpful-repos/$r log -1 --format='%H %cs %s'; git -C helpful-repos/$r describe --tags --always; git -C helpful-repos/$r ls-files | grep -iE '(^|/)(licen[cs]e|copying|notice)(\.[a-z]+)?$'; done
git -C helpful-repos/XPlane2Blender tag --sort=-creatordate | head -5; git -C helpful-repos/msfs2blend tag
git -C fbw-aircraft remote get-url origin; git -C fbw-aircraft log -1 --format='%H %cs %s'; git -C fbw-aircraft describe --tags --always; git -C fbw-aircraft submodule status
git -C fbw-aircraft ls-files | grep -iE '(^|/)(licen[cs]e|copying|notice)(\.[a-z]+)?$'
git -C fbw-aircraft/large-files remote get-url origin; git -C fbw-aircraft/large-files log -1 --format='%H %cs %s'; git -C fbw-aircraft/large-files ls-files | grep -iE '(^|/)(licen[cs]e|copying|notice)(\.[a-z]+)?$'
head -n 3 '/mnt/data/X-Plane 12/Log.txt'; head -n 2 '/mnt/data/X-Plane 12/Resources/plugins/DataRefs.txt'; ls -la '/mnt/data/X-Plane 12'
agy --version; gh auth status; python3 --version
for t in blender ktx toktx basisu python3 magick; do command -v "$t" || echo absent; done
gh release list -R X-Plane/XPlane2Blender -L 3
head -n 30 xplane-sdk/README.txt; sed -n '/RELEASE NOTES/,$p' xplane-sdk/README.txt | head -45; cat xplane-sdk/license.txt; ls xplane-sdk/CHeaders/XPLM
```
