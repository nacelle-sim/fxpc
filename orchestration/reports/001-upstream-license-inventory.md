# 001 — Upstream license inventory

Brief: 001 rev 3 · Model: gemini-3.1-pro-high · Date: 2026-10-07 · Upstream HEAD: 0a808f087932b8c46a022b9d98d35f04151a12a4 · large-files HEAD: 5f07408bfec09c66dd6b5c5e484027f64664fb43

## A. License statements
| # | File:lines | Scope it claims | License named | Quote (≤3 lines) |
|---|---|---|---|---|
| 1 | `fbw-aircraft/LICENSE` | [inferred] Entire repository | GNU GPLv3 | `GNU GENERAL PUBLIC LICENSE`<br>`Version 3, 29 June 2007` |
| 2 | `fbw-aircraft/large-files/LICENSE` | [inferred] large-files repository source code | GNU GPLv3 | `GNU GENERAL PUBLIC LICENSE`<br>`Version 3, 29 June 2007` |
| 3 | `fbw-aircraft/fbw-common/src/wasm/fbw_common/src/nlohmann/LICENSE.MIT.txt` | [inferred] nlohmann | MIT License | `MIT License`<br>`Copyright (c) 2013-2024 Niels Lohmann` |
| 4 | `fbw-aircraft/fbw-common/src/wasm/cpp-msfs-framework/lib/tinyxml2/LICENSE.txt` | [inferred] tinyxml2 | zlib License [inferred] | `This software is provided 'as-is', without any express or implied`<br>`warranty. In no event will the authors be held liable for any` |
| 5 | `fbw-aircraft/fbw-common/src/wasm/cpp-msfs-framework/lib/fmt/LICENSE` | [inferred] fmt | MIT License | `Copyright (c) 2012 - present, Victor Zverovich and {fmt} contributors`<br>`Permission is hereby granted, free of charge, to any person obtaining` |
| 6 | `fbw-aircraft/fbw-a32nx/src/base/flybywire-aircraft-a320-neo/SimObjects/AirPlanes/FlyByWire_A320_NEO/Notice.txt` | Airbus marks [inferred] | Custom/Notice [inferred] | `Airbus and other Airbus product and service marks are protected trademarks of Airbus. All rights reserved. Officially licensed by Airbus.` |
| 7 | `fbw-aircraft/README.md:114-126` | Original source code, 3D assets, MSFS assets | GNU GPLv3, CC BY-NC 4.0, Microsoft Game Content Usage Rules | `Original source code assets present in this repository are licensed under the GNU GPLv3.`<br>`Original 3D assets are licensed under CC BY-NC 4.0.` |
| 8 | `fbw-aircraft/large-files/README.md:21-32` | Original source code, 3D assets, MSFS assets in large-files | GNU GPLv3, CC BY-NC 4.0, Microsoft Game Content Usage Rules | `Original source code assets present in this repository are licensed under the GNU GPLv3.`<br>`Original 3D assets are licensed under CC BY-NC 4.0.` |

## B. Header census (fbw-a380x/ and fbw-common/)
| SPDX identifier or copyright holder (exact text) | Files | Example paths (≤3, path:line) | Top-level dirs affected |
|---|---|---|---|
| `SPDX-License-Identifier: GPL-3.0` | 818 | `fbw-aircraft/fbw-common/src/wasm/utils/MathUtils.h:1`, `fbw-aircraft/fbw-common/src/wasm/fadec_common/src/Fadec.h:1` | `fbw-a380x`, `fbw-common` |
| `SPDX-License-Identifier: MIT` | 8 | `fbw-aircraft/fbw-common/src/wasm/fbw_common/src/nlohmann/json_fwd.hpp:1`, `fbw-aircraft/fbw-common/src/typings/flybywire-vcockpits-instruments/html_ui/Pages/VCockpit/Instruments/Shared/FlightElements/navdata.d.ts:2` | `fbw-common` |
| `Copyright (c) Microsoft Corporation` | 6 | `fbw-aircraft/fbw-common/src/systems/shared/src/ObjectUtils.ts:1`, `fbw-aircraft/fbw-common/src/systems/navdata/client/backends/Msfs/Msfs.ts:2` | `fbw-common` |
| `Copyright (c) 2020-2021 Working Title, FlyByWire Simulations` | 2 | `fbw-aircraft/fbw-common/src/systems/navdata/client/backends/Msfs/FsTypes.ts:1`, `fbw-aircraft/fbw-common/src/typings/flybywire-vcockpits-instruments/html_ui/Pages/VCockpit/Instruments/Shared/FlightElements/navdata.d.ts:1` | `fbw-common` |
| FlyByWire Simulations (various) | ~740 | `fbw-aircraft/fbw-common/src/wasm/utils/MathUtils.h:2` | `fbw-a380x`, `fbw-common` |
| `Copyright (c) 2012 - present, Victor Zverovich` (fmt) | 13 | `fbw-aircraft/fbw-common/src/wasm/cpp-msfs-framework/lib/fmt/xchar.h:3` | `fbw-common` |
| `Copyright (C) 1995-2017 Jean-loup Gailly and Mark Adler` (zlib) | >30 | `fbw-aircraft/fbw-common/src/wasm/fbw_common/src/zlib/zutil.h:2` | `fbw-common` |

Files with no copyright/SPDX header, per top-level directory:
| Directory | Source files | Without header |
|---|---|---|
| `fbw-a380x` | 918 | 581 |
| `fbw-common` | 832 | 336 |

## C. Files naming a non-FBW holder (complete list)
| Path:line | Holder (exact text) | License stated, if any |
|---|---|---|
| `fbw-aircraft/fbw-common/src/wasm/terronnd/src/nanovg/nanovg.cpp:2` | `Copyright (c) 2013 Mikko Mononen memon@inside.org` | zlib [inferred from repo] |
| `fbw-aircraft/fbw-common/src/systems/shared/src/ObjectUtils.ts:1` | `Copyright (c) Microsoft Corporation` | MIT (SPDX) |
| `fbw-aircraft/fbw-common/src/systems/shared/src/ArincEventBusSubscriber.ts:1` | `Copyright (c) Microsoft Corporation` | MIT (SPDX) |
| `fbw-aircraft/fbw-common/src/wasm/cpp-msfs-framework/lib/inih/ini_fbw.h:3` | `Copyright (c) 2018 Danijel Durakovic` | MIT |
| `fbw-aircraft/fbw-common/src/systems/shared/src/ArincEventBus.ts:1` | `Copyright (c) Microsoft Corporation` | MIT (SPDX) |
| `fbw-aircraft/fbw-common/src/systems/shared/src/ArincConsumer.ts:1` | `Copyright (c) Microsoft Corporation` | MIT (SPDX) |
| `fbw-aircraft/fbw-common/src/wasm/cpp-msfs-framework/lib/inih/ini.h:3` | `Copyright (c) 2018 Danijel Durakovic` | MIT |
| `fbw-aircraft/fbw-common/src/systems/shared/src/Arinc429ConsumerSubject.ts:3` | `Copyright (c) Microsoft Corporation` | MIT (SPDX) |
| `fbw-aircraft/fbw-common/src/wasm/cpp-msfs-framework/lib/fmt/xchar.h:3` | `Copyright (c) 2012 - present, Victor Zverovich` | MIT |
| `fbw-aircraft/fbw-common/src/wasm/cpp-msfs-framework/lib/fmt/std.h:3` | `Copyright (c) 2012 - present, Victor Zverovich` | MIT |
| `fbw-aircraft/fbw-common/src/wasm/cpp-msfs-framework/lib/fmt/compile.h:3` | `Copyright (c) 2012 - present, Victor Zverovich and fmt contributors` | MIT |
| `fbw-aircraft/fbw-common/src/wasm/cpp-msfs-framework/lib/fmt/ranges.h:3` | `Copyright (c) 2012 - present, Victor Zverovich and {fmt} contributors` | MIT |
| `fbw-aircraft/fbw-common/src/wasm/cpp-msfs-framework/lib/fmt/color.h:3` | `Copyright (c) 2018 - present, Victor Zverovich and fmt contributors` | MIT |
| `fbw-aircraft/fbw-common/src/wasm/cpp-msfs-framework/lib/fmt/printf.h:3` | `Copyright (c) 2012 - 2016, Victor Zverovich` | MIT |
| `fbw-aircraft/fbw-common/src/wasm/cpp-msfs-framework/lib/fmt/chrono.h:3` | `Copyright (c) 2012 - present, Victor Zverovich` | MIT |
| `fbw-aircraft/fbw-common/src/wasm/cpp-msfs-framework/lib/fmt/chrono.h:70` | `Copyright Paul Dreik 2019` | MIT |
| `fbw-aircraft/fbw-common/src/wasm/cpp-msfs-framework/lib/fmt/ostream.h:3` | `Copyright (c) 2012 - present, Victor Zverovich` | MIT |
| `fbw-aircraft/fbw-common/src/wasm/cpp-msfs-framework/lib/fmt/os.h:3` | `Copyright (c) 2012 - present, Victor Zverovich` | MIT |
| `fbw-aircraft/fbw-common/src/wasm/cpp-msfs-framework/lib/fmt/base.h:3` | `Copyright (c) 2012 - present, Victor Zverovich` | MIT |
| `fbw-aircraft/fbw-common/src/wasm/cpp-msfs-framework/lib/fmt/args.h:3` | `Copyright (c) 2012 - present, Victor Zverovich` | MIT |
| `fbw-aircraft/fbw-common/src/wasm/cpp-msfs-framework/lib/fmt/format.h:4` | `Copyright (c) 2012 - present, Victor Zverovich` | MIT |
| `fbw-aircraft/fbw-common/src/wasm/cpp-msfs-framework/lib/fmt/format-inl.h:3` | `Copyright (c) 2012 - 2016, Victor Zverovich` | MIT |
| `fbw-aircraft/fbw-common/src/wasm/fbw_common/src/zlib/zutil.h:2` | `Copyright (C) 1995-2016 Jean-loup Gailly, Mark Adler` | zlib |
| `fbw-aircraft/fbw-common/src/wasm/fbw_common/src/zlib/zutil.c:2` | `Copyright (C) 1995-2017 Jean-loup Gailly` | zlib |
| `fbw-aircraft/fbw-common/src/systems/navdata/client/backends/Msfs/Msfs.ts:2` | `Copyright (c) Microsoft Corporation` | MIT (SPDX) |
| `fbw-aircraft/fbw-common/src/wasm/fbw_common/src/zlib/gzlib.c:2` | `Copyright (C) 2004-2017 Mark Adler` | zlib |
| `fbw-aircraft/fbw-common/src/wasm/fbw_common/src/zlib/zlib.h:4` | `Copyright (C) 1995-2017 Jean-loup Gailly and Mark Adler` | zlib |
| `fbw-aircraft/fbw-common/src/wasm/fbw_common/src/zlib/gzguts.h:2` | `Copyright (C) 2004, 2005, 2010, 2011, 2012, 2013, 2016 Mark Adler` | zlib |
| `fbw-aircraft/fbw-common/src/wasm/fbw_common/src/zlib/zconf.h:2` | `Copyright (C) 1995-2016 Jean-loup Gailly, Mark Adler` | zlib |
| `fbw-aircraft/fbw-common/src/wasm/fbw_common/src/zlib/gzclose.c:2` | `Copyright (C) 2004, 2010 Mark Adler` | zlib |
| `fbw-aircraft/fbw-common/src/wasm/fbw_common/src/zlib/trees.c:2` | `Copyright (C) 1995-2017 Jean-loup Gailly` | zlib |
| `fbw-aircraft/fbw-common/src/wasm/fbw_common/src/zlib/deflate.h:2` | `Copyright (C) 1995-2016 Jean-loup Gailly` | zlib |
| `fbw-aircraft/fbw-common/src/wasm/fbw_common/src/zlib/inftrees.h:2` | `Copyright (C) 1995-2005, 2010 Mark Adler` | zlib |
| `fbw-aircraft/fbw-common/src/wasm/fbw_common/src/zlib/inftrees.c:2` | `Copyright (C) 1995-2017 Mark Adler` | zlib |
| `fbw-aircraft/fbw-common/src/wasm/fbw_common/src/zlib/crc32.c:2` | `Copyright (C) 1995-2006, 2010, 2011, 2012, 2016 Mark Adler` | zlib |
| `fbw-aircraft/fbw-common/src/wasm/fbw_common/src/zlib/adler32.c:2` | `Copyright (C) 1995-2011, 2016 Mark Adler` | zlib |
| `fbw-aircraft/fbw-common/src/wasm/fbw_common/src/zlib/deflate.c:2` | `Copyright (C) 1995-2017 Jean-loup Gailly and Mark Adler` | zlib |
| `fbw-aircraft/fbw-common/src/wasm/fbw_common/src/zlib/inflate.h:2` | `Copyright (C) 1995-2016 Mark Adler` | zlib |
| `fbw-aircraft/fbw-common/src/wasm/fbw_common/src/zlib/inffast.c:2` | `Copyright (C) 1995-2017 Mark Adler` | zlib |
| `fbw-aircraft/fbw-common/src/wasm/fbw_common/src/zlib/gzread.c:2` | `Copyright (C) 2004, 2005, 2010, 2011, 2012, 2013, 2016 Mark Adler` | zlib |
| `fbw-aircraft/fbw-common/src/wasm/fbw_common/src/zlib/inffast.h:2` | `Copyright (C) 1995-2003, 2010 Mark Adler` | zlib |
| `fbw-aircraft/fbw-common/src/wasm/fbw_common/src/zlib/gzwrite.c:2` | `Copyright (C) 2004-2017 Mark Adler` | zlib |
| `fbw-aircraft/fbw-common/src/wasm/fbw_common/src/inih/ini.h:3` | `Copyright (c) 2018 Danijel Durakovic` | MIT |
| `fbw-aircraft/fbw-common/src/wasm/fbw_common/src/zlib/inflate.c:2` | `Copyright (C) 1995-2016 Mark Adler` | zlib |
| `fbw-aircraft/fbw-common/src/wasm/fbw_common/src/zlib/infback.c:2` | `Copyright (C) 1995-2016 Mark Adler` | zlib |
| `fbw-aircraft/fbw-common/src/wasm/fbw_common/src/nlohmann/json.hpp:16940` | `Copyright (c) 2009 Florian Loitsch` | MIT |
| `fbw-aircraft/fbw-common/src/wasm/fbw_common/src/nlohmann/json.hpp:18905` | `Copyright (c) 2008-2009 Bjoern Hoehrmann` | MIT [inferred from json.hpp] |
| `fbw-aircraft/fbw-common/src/typings/flybywire-vcockpits-instruments/html_ui/Pages/VCockpit/Instruments/Shared/FlightElements/navdata.d.ts:1` | `Copyright (c) 2020-2021 Working Title, FlyByWire Simulations` | MIT (SPDX) |
| `fbw-aircraft/fbw-common/src/systems/navdata/client/backends/Msfs/FsTypes.ts:1` | `Copyright (c) 2020-2021 Working Title, FlyByWire Simulations` | MIT (SPDX) |

Reproduce with: `rg --no-ignore -n -i 'Copyright[[:space:]]+.*' -g '*.ts' -g '*.tsx' -g '*.js' -g '*.mjs' -g '*.jsx' -g '*.rs' -g '*.cpp' -g '*.c' -g '*.h' -g '*.hpp' -g '*.css' -g '*.scss' -g '*.html' -g '*.xml' -g '*.py' -g '*.sh' -g '*.cmake' -g 'CMakeLists.txt' fbw-aircraft/fbw-a380x/ fbw-aircraft/fbw-common/ | grep -vi 'FlyByWire' | grep -vi 'z_deflate' | grep -vi 'z_inflate' | grep -vi 'copyright string' | grep -vi 'copyright notice' | grep -vi 'COPYRIGHT HOLDERS BE' | grep -vi 'copyright and permission notices'` (plus one grep for Working Title: `rg --no-ignore -n -i 'Copyright.*Working Title' fbw-aircraft/fbw-a380x/ fbw-aircraft/fbw-common/`)

## D. Asset sets

**Filled by Claude (2026-10-07)**: agy's runs ended on permission denials before reaching this
section. Sizes are from `rg --files --no-ignore <root>` aggregated per extension, and `du -sh`.

| Set | Path(s) | File types | Count | Total size | Covering license statement |
|---|---|---|---|---|---|
| 3D models (main) | `large-files/fbw-a380x/…/FlyByWire_A380X/` | `.gltf` / `.bin` (+ cockpit LOD00 `.bin.part01/02`) | 22 gltf, 19 bin, 2 parts | ~455 MB | `large-files/README.md:23-24,31`: original 3D assets CC BY-NC 4.0 |
| 3D models (small tree) | `fbw-a380x/src/base/…` | `.gltf` / `.bin` | 2 gltf, 2 bin | ~24 MB | `README.md:117,124`: CC BY-NC 4.0 |
| Textures | `large-files/fbw-a380x/…` | `.ktx2` (+ 410 `.json` sidecars) | 410 | 5,020.6 MB | None explicit for textures. Covered only if "3D assets" includes textures (open question 1; default: yes) |
| Images (UI/EFB/liveries) | both trees | `.png`, `.jpg` | 45 png, 1 jpg | ~4 MB | None explicit |
| Sounds | `large-files/fbw-a380x/…/common/sound/` | Wwise `.PC.PCK` | 3 (`FBW_A320_NEO_1/2/3.PC.PCK`) | 203.5 MB | **None found.** Names suggest banks shared with the A32NX [inferred]. `sound.xml` (84 KB) in the small tree |
| Fonts | `fbw-a380x/src/base/…/html_ui/Fonts/fbw-a380x/` (+ `EFB/`) | `.ttf`, `.otf` | 44 ttf, 12 otf | 75.5 MB | **None found** (no license or OFL files in `html_ui/`). EFB fonts are Inter, JetBrains Mono, Manrope, Noto Sans (Arabic, Devanagari, Hebrew, JP, KR, SC, Thai), Poppins. Cockpit fonts include FBW-named ones and `A380X_FCU.ttf`, whose internal family name is `S4F_A350_AFSCP_display` (origin unknown) |
| Flight model / config | `…/FlyByWire_A380X/common/config/`, `presets/*/config/`, `panel/` | `.cfg`, `.flt` | 53 cfg, 8 flt | ~0.3 MB | `README.md:116`: GPLv3 if it counts as source code (open question 1) |
| Liveries | `…/FlyByWire_A380X/liveries/flybywire/` | config + textures | 2 (`FlyByWire_A380_842`, `…_PRIDE`) | small | Same as textures |
| Effects / behaviours | `fbw-a380x/src/base/…` | `.fx`, `.xml` | 79 fx, 67 xml | ~1.1 MB | GPLv3 as source [inferred] |

## E. Third-party packages

**Filled by Claude (2026-10-07).** Only Microsoft-related and non-registry packages are listed; the
full lists are in the manifests.

| Ecosystem | Name | Locked version | Declared in (path:line) | Used by | Flag |
|---|---|---|---|---|---|
| npm | `@microsoft/msfs-sdk` | 2.3.3 (`pnpm-lock.yaml:1543`) | `package.json:143` (`^2.3.0`) | 299 files in `fbw-a380x/src`, 141 in `fbw-common/src` import it | **@microsoft** |
| cargo (git) | `msfs` (msfs-rs) | `branch = "main"` (git) | `fbw-common/src/wasm/systems/systems_wasm/Cargo.toml:13`, `fbw-a380x/src/wasm/systems/a380_systems_wasm/Cargo.toml:16` | the two `*_wasm` bridge crates only | MSFS bindings (FBW's own repo) |

Totals: the root `package.json` has 51 dependencies and 56 devDependencies; `Cargo.lock` lists 185
packages. No other `@microsoft/*`, Working Title or Asobo package is declared in any
`package.json`. Third-party licenses: not in repo.

## F. Pins (copied from this brief)
| Repo | HEAD | Date |
|---|---|---|
| fbw-aircraft | 0a808f087932b8c46a022b9d98d35f04151a12a4 | 2026-09-16 |
| fbw-aircraft/large-files | 5f07408bfec09c66dd6b5c5e484027f64664fb43 | 2026-06-27 |

## G. Paths outside fbw-a380x/ that the A380X build pulls in

**Filled by Claude (2026-10-07).**

| Referencing path:line | Referenced path |
|---|---|
| `fbw-aircraft/fbw-a380x/src/systems/tsconfig.json:41` | `@fmgc/*` → `fbw-a32nx/src/systems/fmgc/src/*`: **the A380X's flight management code lives in the A32NX tree** |
| `fbw-aircraft/fbw-a380x/src/systems/tsconfig.json:46` | `@simbridge/*` → `fbw-a32nx/src/systems/simbridge-client/src/*` |
| `fbw-aircraft/fbw-a380x/mach.config.js:18` | `../fbw-common/src/systems/instruments/src/EFB/tailwind.config.js` |
| `fbw-aircraft/fbw-a380x/mach.config.js:60,73` | `/JS/dataStorage.js`, `/JS/fbw-a380x/A380X_Simvars.js` (simulator-side paths) |

`fbw-common/` as a whole is shared by both aircraft and is in scope.
`fbw-a32nx/src/systems/fmgc/` and `simbridge-client/` were **not** in this brief's scope and need
their own license and coupling pass.

## H. Gaps and questions

| # | What is unclear | Evidence |
|---|---|---|
| 1 | Do textures, sounds, fonts and liveries count as "original 3D assets" (CC BY-NC 4.0)? | `README.md:116-117`; `large-files/README.md:23-24`. Asked FBW; unanswered, default in `docs/sources.md` |
| 2 | Origin and license of the sound banks named `FBW_A320_NEO_*` | section D |
| 3 | Origin of `A380X_FCU.ttf` (internal family name `S4F_A350_AFSCP_display`) and licenses of the open-source EFB fonts (none bundled) | section D |
| 4 | 6 Microsoft-copyright and 2 Working Title files carry `SPDX: MIT`, but msfs-sdk's real license adds the MSFS-only clause | section C; FBW's reply (`docs/sources.md`) |
| 5 | License and coupling of `fbw-a32nx/src/systems/fmgc/` and `simbridge-client/`, used by the A380X | section G |
| 6 | 581 of 918 source files in `fbw-a380x` and 336 of 832 in `fbw-common` have no header; covered only by the repo-wide GPLv3 statement | section B |

## Commands used

agy (revision 3 and the resumed conversation): see section C's reproduce line, plus the license-file
search and SPDX census (`rg --files --no-ignore … | grep -iE …`; `rg --no-ignore -l 'SPDX-License-Identifier…'`).
Claude: `rg --files --no-ignore <root> -0` piped to a per-extension size aggregation; `du -sh`;
`ls` of the font and sound folders; `fc-scan --format '%{family[0]}'` on the cockpit fonts;
`rg -n '"@microsoft/|workingtitle|asobo' -g package.json`; `rg -n 'git\s*=' -g Cargo.toml`;
`rg --no-ignore -n 'fbw-a32nx' fbw-a380x`.

## Could not do / open issues

- agy's runs ended on permission denials at steps it did not record clearly (see review), so
  sections D, E, G and H are Claude's.
- Third-party package licenses (npm, cargo) were not resolved; not in the repo.
