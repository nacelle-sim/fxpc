# 002 — Microsoft / MSFS coupling in A380X-relevant code

| | |
|---|---|
| Revision | 3 (2026-10-07) |
| Suggested model | gemini-3.1-pro-high |
| Rough runtime | 10–30 min [guess] |
| Extra flags | none |
| Output | `orchestration/reports/002-microsoft-coupling.md` |

## Goal

Find out concretely which A380X-relevant code depends on packages, runtime files or SDK headers
supplied by Microsoft, Asobo or Working Title, and how. This feeds the licensing call (Claude's job,
not yours): the msfs-avionics-mirror license restricts that code and its derivative works to
Microsoft Flight Simulator.

It also tests one hypothesis **[inferred]**: FBW's Rust systems may sit behind a
simulator-abstraction layer, so that only an MSFS "bridge" crate would need replacing.

**Metadata only** (rule 8): import, include and dependency lines, symbol names, file paths and counts.
Never describe what the code does internally.

## Inputs

All paths are relative to `/mnt/data/fxpc`.

- Manifests: `fbw-aircraft/package.json`, `pnpm-lock.yaml`, `pnpm-workspace.yaml`, `Cargo.toml`,
  `Cargo.lock` (all under `fbw-aircraft/`); every `package.json`, `tsconfig*.json`, `Cargo.toml` and
  `CMakeLists.txt` under `fbw-aircraft/fbw-a380x/` and `fbw-aircraft/fbw-common/`; any root CMake
  file.
- Build registration: `fbw-aircraft/fbw-a380x/mach.config.js` (instruments are registered at lines
  30–48) and `fbw-aircraft/igniter.config.mjs`.
- Source under `fbw-aircraft/fbw-a380x/src/` and `fbw-aircraft/fbw-common/src/`:
  - TypeScript/JavaScript: `*.ts *.tsx *.js *.mjs *.jsx`
  - Rust: `*.rs`
  - C/C++: `*.cpp *.c *.h *.hpp`
  - model behaviours: `*.xml`, plus behaviour XML under `fbw-aircraft/large-files/fbw-a380x/`
- The four Rust workspace crates (`fbw-aircraft/Cargo.toml:4-12`):
  - `fbw-aircraft/fbw-a380x/src/wasm/systems/a380_systems`
  - `fbw-aircraft/fbw-a380x/src/wasm/systems/a380_systems_wasm`
  - `fbw-aircraft/fbw-common/src/wasm/systems/systems`
  - `fbw-aircraft/fbw-common/src/wasm/systems/systems_wasm`

## Exclusions

- `fbw-aircraft/fbw-a32nx/`, except to note A380X imports that resolve into it.
- `node_modules/`: if it exists, read only the `name`, `version` and `license` fields of the
  `package.json` of `@microsoft/*` packages. **Do not open their source files** (clean room).
- Tests may be counted but report them separately (`*.spec.*`, `*.test.*`).

## Method notes

- Use only the commands in PROTOCOL rule 2 (no `find`, no `git`). The upstream HEAD is
  `0a808f087932b8c46a022b9d98d35f04151a12a4` (shallow clone, recorded by Claude 2026-10-07).
- `rg --no-ignore` for every search (the tree is gitignored in this repo), for example
  `rg --no-ignore -l "from '@microsoft/msfs-sdk'" fbw-aircraft/fbw-a380x/src -g '*.ts' -g '*.tsx'`,
  and `rg --files --no-ignore <dir> | wc -l` for file counts.

## Questions

**Q1. Declarations.** Every `package.json` that declares a `@microsoft/*` package, or any other
Microsoft, Asobo or Working Title package: name, version range, locked version from
`pnpm-lock.yaml`, path:line.

**Q2. msfs-sdk import census.** For each directory under
`fbw-a380x/src/systems/instruments/src/` and `fbw-common/src/systems/instruments/src/`, and each other
top-level directory under `fbw-a380x/src/systems/` and `fbw-common/src/systems/`:
- the number of source files;
- the number of files importing `@microsoft/msfs-sdk` (or any other `@microsoft/*` package);
- the 15 most-imported symbols, with counts;
- for instruments, the registration helper in `fbw-a380x/mach.config.js` (`msfsAvionicsInstrument`
  or `reactInstrument`), with its line.

**Q3. Indirect coupling.** List FBW's own shared packages and path aliases: `@flybywiresim/*`,
`@shared/*`, `@instruments/*`, plus whatever else the tsconfig `paths` define (with path:line). For
each, give its file count and how many of those files import `@microsoft/*`.

**Q4. MSFS runtime globals and files.** Per directory (same grouping as Q2), count the files using:
`SimVar.`, `Coherent.`, `BaseInstrument`, `registerInstrument`, `GetStoredData` / `SetStoredData`,
`RegisterViewListener`, `Simplane`, `Facilities`, `SimConnect`, `GameState`, `LaunchFlowEvent`.
Also list every distinct import of, or reference to, a path starting with `/JS/` or `/Pages/`, with
one example path:line each. Add any other MSFS globals you find and say how you identified them.

**Q5. Rust crates and the abstraction hypothesis.** For each of the four crates:
- its `[dependencies]` (path:line), especially any MSFS binding crate: anything with `msfs` in its
  name, plus its source or git URL;
- which of the four crates depend on which.

Then:
- Do `systems` or `a380_systems` depend on an MSFS binding crate? Do they contain lines with
  `use msfs`, `msfs::`, `extern "C"` or `#[cfg(target_arch = "wasm32")]`? Give counts and up to 10
  path:line examples of each.
- Which items from `systems` / `a380_systems` do `systems_wasm` / `a380_systems_wasm` use? Give
  trait and struct names only: the top 20, with counts.
- Name the traits and types that sit at the boundary (used both in a `*_wasm` crate and in its
  non-wasm counterpart), with the path:line of each definition. Names only.

**Q6. C/C++.** List every directory under `fbw-a380x/src/wasm/` and `fbw-common/src/wasm/` that
contains C/C++ sources. For each:
- the number of C/C++ files;
- the files that include `MSFS/…`, `SimConnect.h` or other MSFS SDK headers, listing each distinct
  include line with one path:line;
- the number of files that include none of them.

Report `fbw-a380x/src/wasm/fbw_a380/src/model/` separately: upstream says it is generated.

**Q7. Behaviour XML coupling.** Under `fbw-a380x/src/base/` and `large-files/fbw-a380x/`:
- every distinct `<Include ModelBehaviorFile=…>` or `<Include Path=…>` value, with its count and one
  path:line;
- the **complete** `UseTemplate` histogram (every template name, its uses, and the number of files),
  split by prefix (`ASOBO_`, `FBW_`, other), with the exact command used.

## Output schema

~~~markdown
# 002 — Microsoft / MSFS coupling

Brief: 002 rev 1 · Model: … · Date: … · Upstream HEAD: <sha>

## Q1 Declarations
| Package | Range | Locked | Declared in (path:line) |
|---|---|---|---|

## Q2 msfs-sdk import census
| Dir | Files | Files importing @microsoft/* | Top symbols (count) | mach.config registration (line) |
|---|---|---|---|---|

## Q3 Indirect coupling
| Alias or package | Defined at (path:line) | Files | Files importing @microsoft/* | Example path:line |
|---|---|---|---|---|

## Q4 MSFS runtime globals and files
| Dir | SimVar | Coherent | BaseInstrument | registerInstrument | Get/SetStoredData | Other (name: count) |
|---|---|---|---|---|---|---|

/JS and /Pages paths:
| Path | Files referencing it | Example path:line |
|---|---|---|

## Q5 Rust crates
### Dependencies
| Crate | Dependency | Version / source | Declared at (path:line) |
|---|---|---|---|

### Abstraction-boundary evidence
| Check | Result | Evidence (path:line or command) |
|---|---|---|

## Q6 C/C++
| Dir | C/C++ files | Files with MSFS/SimConnect includes | Distinct includes (one path:line each) |
|---|---|---|---|

## Q7 Behaviour XML
### Includes
| Include value | Count | Example path:line |
|---|---|---|

### UseTemplate histogram (complete)
| Prefix | Template | Uses | Files |
|---|---|---|---|

## Summary matrix
| Component (dir) | msfs-sdk import | MSFS runtime global | /JS or /Pages file | MSFS/SimConnect header | MSFS Rust binding | ASOBO template | Notes |
|---|---|---|---|---|---|---|---|

## Commands used

## Could not do / open issues
~~~

## Acceptance criteria

- Every count can be reproduced from a command listed under "Commands used".
- Q5 answers the abstraction question with evidence either way. Any conclusion beyond the evidence is
  marked [inferred].
- No implementation logic described; no code quoted beyond import, include and dependency lines.
- Q7's histogram is complete, not a top-N list.

*Every factual claim must cite path:line or a URL; mark anything else [inferred].*

## Revision 2 (2026-10-07)

Revision 1 ended with no report: a command outside the allow-list was denied (001: `xargs`; 002: a heredoc writing a shell script). Body unchanged. Follow PROTOCOL rules 14–15: create the report first and update it after each question, and run one simple allow-listed command at a time (no `xargs`, loops, `$(…)`, heredocs, redirection or scripts).

## Revision 3 (2026-10-07)

Revision 2 wrote a partial report, then a plain `sed 's/…/'` was denied (only `sed -n` is allowed). Use `rg -r`, `cut` or `tr` for text clean-up, and `rg -I` (never `-h`) to drop file names. See PROTOCOL rule 15.
