# 001 — Upstream license inventory (FBW aircraft repo, A380X-relevant parts)

| | |
|---|---|
| Revision | 1 (2026-10-07) |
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
5. Read-only git metadata: `git -C fbw-aircraft rev-parse HEAD`, `git -C fbw-aircraft submodule
   status`, `git -C fbw-aircraft/large-files rev-parse HEAD`.

## Exclusions

- `fbw-aircraft/fbw-a32nx/`, with one exception: list every path in it that A380X build or config
  files reference. Search `fbw-a380x/`, `fbw-common/`, `igniter.config.mjs` and the root
  `package.json` for `fbw-a32nx`, and give the referencing path:line.
- `fbw-aircraft/fbw-ingamepanels-checklist-fix/`, `scripts/`, `tools/` and `.github/`: list any
  license-ish files directly inside them, but do not read further.
- `node_modules/`, `out/`, `build/` and `target/`: report whether they exist; do not read them.
- The contents of binary assets (rule 9).

## Method notes

- License-ish files: `find <tree> \( -iname 'licen*' -o -iname 'copying*' -o -iname 'notice*' -o -iname '*third*party*' \) -not -path '*/.git/*'`.
- Header census: `grep -rIl 'SPDX-License-Identifier'` and `grep -rIin 'copyright'` over source
  files (`*.ts *.tsx *.js *.mjs *.jsx *.rs *.cpp *.c *.h *.hpp *.css *.scss *.html *.xml *.py *.sh
  *.cmake CMakeLists.txt`) in `fbw-a380x/` and `fbw-common/`. Group by distinct SPDX identifier and
  by distinct copyright holder text.
- Non-FBW holders: any copyright line that does not name FlyByWire / FlyByWire Simulations. Report
  names exactly as written (for example Microsoft, Asobo, Working Title, MathWorks, Laminar, or anyone
  else).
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

## F. Pins
| Repo | Command | Output |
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
- Table C is complete and can be reproduced from the stated command (Claude will have Yosh re-run it).
- Table D covers every asset type present, with "none found" wherever no license statement applies.
- No license classification and no recommendations.
- The pins in F match what Yosh gets from `git -C fbw-aircraft rev-parse HEAD`.

*Every factual claim must cite path:line or a URL; mark anything else [inferred].*
