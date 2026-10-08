# 001 — Upstream license inventory (FBW aircraft repo, A380X-relevant parts)

| | |
|---|---|
| Revision | 3 (2026-10-07) |
| Suggested model | gemini-3.1-pro-high |
| Rough runtime | 10–30 min [guess] |
| Extra flags | none |
| Output | `orchestration/reports/001-upstream-license-inventory.md` |

## Goal

Produce a complete, cited inventory of every license statement, copyright/SPDX header, asset set and
third-party package that applies to the A380X-relevant parts of the upstream clone at its current
commit. **Facts only.** Claude classifies each component (PORTABLE / REIMPLEMENT / EXCLUDED) later in
`docs/10-licensing-audit.md`. You must not classify anything.

## Inputs

All paths are relative to `/mnt/data/fxpc`.

1. Upstream root files: `fbw-aircraft/LICENSE`, `fbw-aircraft/README.md` (its "License" section is
   at lines 114–126 at the time of writing), `.gitmodules`, `package.json`, `pnpm-lock.yaml`,
   `pnpm-workspace.yaml`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `igniter.config.mjs`
   (all under `fbw-aircraft/`). Also any root file named like `LICENSE*`, `COPYING*`, `NOTICE*` or
   `*THIRD*PARTY*`.
2. `fbw-aircraft/fbw-a380x/`: the whole tree.
3. `fbw-aircraft/fbw-common/`: the whole tree (the A380X build uses it).
4. `fbw-aircraft/large-files/`:
   - license-ish and readme files at its root (`LICENSE*`, `README*`, `NOTICE*`);
   - every `LICENSE*`, `README*`, `NOTICE*`, `*.txt` or `*.md` file anywhere under
     `large-files/fbw-a380x/`;
   - a listing of `large-files/fbw-a380x/`, **aggregated** by directory and file extension (counts
     and total sizes, with no per-file list).
5. Pins, recorded by Claude on 2026-10-07 (do not re-derive; agy runs no git):
   - upstream `fbw-aircraft` HEAD `0a808f087932b8c46a022b9d98d35f04151a12a4` (2026-09-16); the clone
     is shallow (depth 1), so there is no history to inspect;
   - `fbw-aircraft/large-files` HEAD `5f07408bfec09c66dd6b5c5e484027f64664fb43` (2026-06-27),
     matching the pointer the main repo records;
   - tracked license-ish files (`git ls-files` + filter): `fbw-aircraft/LICENSE`,
     `fbw-aircraft/fbw-a32nx/src/base/flybywire-aircraft-a320-neo/SimObjects/AirPlanes/FlyByWire_A320_NEO/Notice.txt`,
     `fbw-aircraft/fbw-common/src/wasm/cpp-msfs-framework/lib/fmt/LICENSE`,
     `fbw-aircraft/fbw-common/src/wasm/cpp-msfs-framework/lib/tinyxml2/LICENSE.txt`, and
     `fbw-aircraft/large-files/LICENSE`. Your own search may find more (e.g. untracked or
     differently named files); report any extra ones.

## Exclusions

- `fbw-aircraft/fbw-a32nx/`, with one exception: list every path in it that A380X build or config
  files reference. Search `fbw-a380x/`, `fbw-common/`, `igniter.config.mjs` and the root
  `package.json` for `fbw-a32nx`, and give the referencing path:line.
- `fbw-aircraft/fbw-ingamepanels-checklist-fix/`, `scripts/`, `tools/` and `.github/`: list any
  license-ish files directly inside them, but do not read further.
- `node_modules/`, `out/`, `build/` and `target/`: report whether they exist; do not read them.
- The contents of binary assets (rule 9).

## Method notes

- Use only the commands in PROTOCOL rule 2 (no `find`, no `git`).
- License-ish files: `rg --files --no-ignore <tree> | grep -iE '(^|/)(licen[cs]e|copying|notice|[^/]*third[^/]*party)[^/]*$'`.
- Header census: `rg --no-ignore -l 'SPDX-License-Identifier'` and `rg --no-ignore -n -i 'copyright'`
  (or `grep -rIl` / `grep -rIin`) over source files (`*.ts *.tsx *.js *.mjs *.jsx *.rs *.cpp *.c *.h *.hpp *.css *.scss *.html *.xml *.py *.sh
  *.cmake CMakeLists.txt`) in `fbw-a380x/` and `fbw-common/`. Group by distinct SPDX identifier and
  by distinct copyright holder text.
- Non-FBW holders: any copyright line that does not name FlyByWire / FlyByWire Simulations. Report
  names exactly as written (for example Microsoft, Asobo, Working Title, MathWorks, Laminar, or anyone
  else). Include joint holders such as "Working Title, FlyByWire Simulations".
- **FBW confirmed (Discord, 2026-10-07) that their tree contains code copied from msfs-sdk**, marked by
  SPDX headers and, in some places, license files in the directory. Claude's quick sweep found 6 files
  with `Copyright (c) Microsoft Corporation` (5 in `fbw-common/src/systems/shared/src/`, 1 in
  `fbw-common/src/systems/navdata/client/backends/Msfs/`) and 2 with "Working Title, FlyByWire
  Simulations", mostly tagged `SPDX-License-Identifier: MIT`. Treat that as a starting point, not
  the answer. Find **every** such file, including:
  - files whose header names Microsoft or Working Title with any SPDX tag, or with none;
  - license files in any directory, under any name (e.g. `LICENSE.MIT.txt`), and which files each
    one covers;
  - near-duplicates of those files elsewhere (same file name in another directory).

  Report the SPDX tag exactly as written. Do not conclude the license from it.
- Files with no copyright or SPDX header at all: count them per top-level directory. Do not list them
  individually.
- Third-party packages: from every `package.json` (dependencies, devDependencies, peerDependencies)
  and `pnpm-lock.yaml`; from every `Cargo.toml` and `Cargo.lock`. Third-party license texts are
  usually not in the repo. Write "not in repo" rather than guessing a license.

## Output schema

~~~markdown
# 001 — Upstream license inventory

Brief: 001 rev 1 · Model: … · Date: … · Upstream HEAD: <sha> · large-files HEAD: <sha>

## A. License statements
| # | File:lines | Scope it claims | License named | Quote (≤3 lines) |
|---|---|---|---|---|

## B. Header census (fbw-a380x/ and fbw-common/)
| SPDX identifier or copyright holder (exact text) | Files | Example paths (≤3, path:line) | Top-level dirs affected |
|---|---|---|---|

Files with no copyright/SPDX header, per top-level directory:
| Directory | Source files | Without header |
|---|---|---|

## C. Files naming a non-FBW holder (complete list)
| Path:line | Holder (exact text) | License stated, if any |
|---|---|---|

Reproduce with: `<exact command>`

## D. Asset sets
| Set | Path(s) | File types | Count | Total size | Covering license statement (path:line) or "none found" |
|---|---|---|---|---|---|

Sets: 3D models · textures · sounds · fonts · flight-model and config `.cfg` files · liveries ·
panel/gauge/effects files · other (name it).

## E. Third-party packages
| Ecosystem | Name | Locked version | Declared in (path:line) | Used by (workspace or crate) | Flag |
|---|---|---|---|---|---|

Flag = `@microsoft/*`, Working Title, Asobo or other Microsoft-related; otherwise blank.
Third-party licenses: "not in repo" unless found in the repo.

## F. Pins (copied from this brief)
| Repo | HEAD | Date |
|---|---|---|

## G. Paths outside fbw-a380x/ that the A380X build pulls in
| Referencing path:line | Referenced path |
|---|---|

## H. Gaps and questions
| # | What is unclear | Evidence (path:line) |
|---|---|---|

## Commands used

## Could not do / open issues
~~~

## Acceptance criteria

- Every row has a path:line, URL or command as its citation.
- Table C is complete and can be reproduced from the stated command (Claude will re-run it).
- Table D covers every asset type present, with "none found" wherever no license statement applies.
- No license classification and no recommendations.
- The pins in F match this brief.

*Every factual claim must cite path:line or a URL; mark anything else [inferred].*

## Revision 2 (2026-10-07)

Revision 1 ended with no report: a command outside the allow-list was denied (001: `xargs`; 002: a heredoc writing a shell script). Body unchanged. Follow PROTOCOL rules 14–15: create the report first and update it after each question, and run one simple allow-listed command at a time (no `xargs`, loops, `$(…)`, heredocs, redirection or scripts).

## Revision 3 (2026-10-07)

Revision 2 wrote a partial report, then a plain `sed 's/…/'` was denied (only `sed -n` is allowed). Use `rg -r`, `cut` or `tr` for text clean-up, and `rg -I` (never `-h`) to drop file names. See PROTOCOL rule 15.
