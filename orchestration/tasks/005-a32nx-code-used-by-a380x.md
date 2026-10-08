# 005 — A32NX-tree code used by the A380X: license and Microsoft coupling

| | |
|---|---|
| Revision | 1 (2026-10-07) |
| Suggested model | gemini-3.1-pro-high |
| Rough runtime | 3–8 min [guess; brief 002 took 6 min for a larger tree] |
| Extra flags | none |
| Output | `orchestration/reports/005-a32nx-code-used-by-a380x.md` |

## Goal

The A380X imports code that lives in the A32NX tree. `fbw-aircraft/fbw-a380x/src/systems/tsconfig.json:41`
maps `@fmgc/*` to `fbw-a32nx/src/systems/fmgc/src/*` (the flight management code), and line 46 maps
`@simbridge/*` to `fbw-a32nx/src/systems/simbridge-client/src/*`. Briefs 001 and 002 did not cover
these trees. Produce the same facts for them: license and copyright headers, non-FBW holders, and
Microsoft / Working Title / MSFS coupling. Also measure how much A380X code depends on them.

**Facts only, metadata only** (PROTOCOL rules 6–8): paths, counts, header lines, import lines, symbol
names. Never describe what the code does internally.

## Inputs

All paths are relative to `/mnt/data/fxpc`. Upstream HEAD `0a808f087932b8c46a022b9d98d35f04151a12a4`
(shallow clone; agy runs no git).

- `fbw-aircraft/fbw-a32nx/src/systems/fmgc/` (231 files, 2.2 MB, measured by Claude). Top-level
  entries include `components/`, `efis/`, `events/`, `flightphase/`, `flightplanning/`, `guidance/`,
  `modules/`, `navigation/`, `utils/`, `wind/`, `Fms.ts`, `FmsError.ts`, `NavigationDatabase.ts`,
  `wtsdk.ts`.
- `fbw-aircraft/fbw-a32nx/src/systems/simbridge-client/` (14 files).
- To measure use: `fbw-aircraft/fbw-a380x/src/` and `fbw-aircraft/fbw-common/src/` (search for
  `@fmgc/` and `@simbridge/` imports only).
- Any `tsconfig*.json` or `package.json` inside the two trees.

## Exclusions

- The rest of `fbw-a32nx/`.
- `node_modules/`, if present.
- Implementation logic of any file (rule 8).

## Questions

1. **Headers.** For both trees: the count of files per distinct `SPDX-License-Identifier` value and per
   distinct copyright holder (exact text). List **every** file whose header names a holder other than
   FlyByWire (e.g. Microsoft, Working Title, Asobo, Laminar, individuals), with path:line and the SPDX
   tag as written. Count the files with no header at all.
2. **License files.** Any license-ish file (any name) inside the two trees, and what it covers.
3. **`wtsdk.ts`.** Its header lines (≤3 quoted), its imports, and the names it exports. Count how many
   files in `fmgc/` import it, with up to 10 example path:line.
4. **Microsoft coupling.** Files importing `@microsoft/*`, the top 15 imported symbols, and the MSFS
   runtime globals used (`SimVar.`, `Coherent.`, `GetStoredData`/`SetStoredData`, `Facilities`,
   `SimConnect`, `/JS/` or `/Pages/` paths). Give counts per top-level directory of `fmgc/src/`.
5. **Use by the A380X.** How many files in `fbw-a380x/src` and in `fbw-common/src` import from
   `@fmgc/` and from `@simbridge/`? List the 15 most-imported `@fmgc/` module paths with counts.
6. **Other cross-tree aliases.** Any other alias in `fbw-a380x/src/systems/tsconfig.json` or in
   `fbw-common/src/systems/tsconfig.json` that resolves into `fbw-a32nx/`, with path:line.

## Method notes

- Use only PROTOCOL rule 2 commands, one simple command at a time; see rule 15. For example
  `rg --no-ignore -n 'SPDX-License-Identifier' fbw-aircraft/fbw-a32nx/src/systems/fmgc`,
  `rg --no-ignore -I -o 'SPDX-License-Identifier:.*' <dir> | sort | uniq -c`, and
  `rg --no-ignore -l "from '@fmgc/" fbw-aircraft/fbw-a380x/src | wc -l`.
- Create the report first and update it after each question (rule 14).

## Output schema

~~~markdown
# 005 — A32NX-tree code used by the A380X

Brief: 005 rev 1 · Model: … · Date: … · Upstream HEAD: 0a808f087932b8c46a022b9d98d35f04151a12a4

## 1. Headers
| Tree | SPDX value or holder (exact) | Files | Example path:line |
|---|---|---|---|

Non-FBW holders (complete):
| Path:line | Holder (exact) | SPDX tag as written |
|---|---|---|

Files without any header: | Tree | Source files | Without header |

## 2. License files
| Path | First line | Covers |
|---|---|---|

## 3. wtsdk.ts
| Item | Value | Citation |
|---|---|---|

## 4. Microsoft coupling
| Dir (fmgc/src/<x>) | Files | Importing @microsoft/* | Runtime globals (name: files) |
|---|---|---|---|
Top 15 @microsoft symbols: …

## 5. Use by the A380X
| Alias | Files in fbw-a380x/src | Files in fbw-common/src |
|---|---|---|
Top 15 @fmgc/ module paths: | Module path | Imports |

## 6. Other cross-tree aliases
| Alias | Target | Defined at |
|---|---|---|

## Commands used

## Could not do / open issues
~~~

## Acceptance criteria

- The non-FBW holder list is complete and reproducible from a listed command.
- Every count can be reproduced from "Commands used".
- No implementation logic described; quotes limited to header, import and export lines.

*Every factual claim must cite path:line or a URL; mark anything else [inferred].*
