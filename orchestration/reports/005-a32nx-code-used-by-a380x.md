# 005 — A32NX-tree code used by the A380X

Brief: 005 rev 1 · **Measured by Claude** (agy's run ended at a denied redirect after 40 s; see the
review) · Date: 2026-10-07 · Upstream HEAD: 0a808f087932b8c46a022b9d98d35f04151a12a4

Trees: `fbw-aircraft/fbw-a32nx/src/systems/fmgc/` and `…/simbridge-client/` (244 TS/JS source files
together). Commands are listed at the end; metadata only.

## 1. Headers

| Tree | SPDX value or holder (exact) | Files | Example path:line |
|---|---|---|---|
| both | `SPDX-License-Identifier: GPL-3.0` | 203 | `fmgc/src/flightplanning/plans/FlightPlan.ts:4` |
| both | `Copyright (c) … FlyByWire Simulations` | 204 | `fmgc/src/flightplanning/plans/FlightPlan.ts:1` |
| fmgc | `Copyright (c) 2021-2022 Synaptic Simulations` | 93 | `fmgc/src/flightplanning/plans/FlightPlan.ts:2` |
| fmgc | `Copyright (c) 2020-2021 Working Title, FlyByWire Simulations` (with full MIT License text, no SPDX tag) | 2 | `fmgc/src/wtsdk.ts:4`, `fmgc/src/utils/LzUtf8.js:4` |

- All 93 Synaptic Simulations files also name FlyByWire Simulations, and all 93 carry
  `SPDX-License-Identifier: GPL-3.0`.
- Neither Working Title file contains the MSFS-only clause (checked in the first 30 lines).
- Files without any copyright or SPDX header: 38 of 244.
- No `@microsoft`/Asobo holders.

## 2. License files

None inside either tree.

## 3. wtsdk.ts

| Item | Value | Citation |
|---|---|---|
| Header | MIT License text; "Copyright (c) 2020-2021 Working Title, FlyByWire Simulations" | `fmgc/src/wtsdk.ts:1-6` |
| Importers inside fmgc | 6 files | `rg -l wtsdk fmgc/src` |
| `utils/LzUtf8.js` importers (fmgc + fbw-a380x) | 0 | `rg -l LzUtf8` |

## 4. Microsoft coupling

| Dir (fmgc/src/<x>) | Files importing @microsoft/* |
|---|---|
| flightplanning | 22 |
| guidance | 16 |
| components | 6 |
| navigation | 4 |
| efis | 3 |
| flightphase | 2 |
| modules | 2 |
| NavigationDatabase.ts | 1 |
| wind | 1 |
| **total** | **57 of 244** |

34 files use `SimVar.`, `Coherent.` or `Facilities.`.

## 5. Use by the A380X

| Alias | Files in fbw-a380x/src | Files in fbw-common/src |
|---|---|---|
| `@fmgc/` | 46 | 2 |
| `@simbridge/` | 0 | 0 |

## 6. Other cross-tree aliases

Only `@fmgc/*` (`fbw-a380x/src/systems/tsconfig.json:41`) and `@simbridge/*` (`:46`) resolve into
`fbw-a32nx/`.

## Commands used (Claude, bash, from `fbw-aircraft/`)

`rg --no-ignore -l 'SPDX-License-Identifier:\s*GPL-3.0' $T | wc -l`;
`rg --no-ignore -I -o -i 'copyright \(c\)[^\n]{0,70}' $T | … | sort | uniq -c`;
`rg --no-ignore -n -i 'copyright.{0,40}(working title|synaptic|microsoft|asobo)' $T`;
`rg --no-ignore -l 'Synaptic Simulations' $T | xargs rg -l 'SPDX-License-Identifier:\s*GPL-3.0'`;
`rg --no-ignore -l "from '@microsoft/" $T`; `rg --no-ignore -l 'SimVar\.|Coherent\.|Facilities\.' $T`;
`rg --no-ignore -l "from '@fmgc/" fbw-a380x/src`; `sed -n '1,30p' <file> | grep -c …` for the
license clauses. (`T` = the two trees.)

## Could not do / open issues

- The top imported `@fmgc/` module paths were not listed (counts only).
