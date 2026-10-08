# 003b — Helpful repo: msfs-avionics-mirror (clean room)

| | |
|---|---|
| Revision | 1 (2026-10-07) |
| Suggested model | gemini-3.1-pro-high |
| Rough runtime | 5–10 min [guess] |
| Extra flags | none |
| Output | `orchestration/reports/003b-msfs-avionics-mirror.md` |

## Goal

Document what this repository is, its license, and which packages it contains, **without reading any
implementation source**. Its `LICENSE` (lines 4–6) restricts the code and any derivative works to
Microsoft Flight Simulator. Some FBW A380X code may have to be reimplemented clean-room, so nobody
on this project reads this repo's implementation.

## Allowed reads (nothing else)

- `helpful-repos/msfs-avionics-mirror/LICENSE`. This brief allows quoting it in full.
- `README.md`, `SUPPORT.md`, `SECURITY.md` and `CODE_OF_CONDUCT.md` at the repo root.
- Every `package.json` in the repo, but only these fields: `name`, `version`, `license`,
  `description`, `private`. Ignore the rest.
- Directory **names** to depth 3:
  `find helpful-repos/msfs-avionics-mirror -maxdepth 3 -type d -not -path '*/.git*'`. Also file
  counts per top-level directory under `src/`.
- Any file named `LICENSE*`, `NOTICE*` or `COPYING*` anywhere in the repo, to check whether
  sub-packages carry different terms.
- Read-only git metadata: `log -1 --format='%H %cs %s'`, `log --format='%cs %s' -20`, `branch -a`,
  `tag`.
- Web, if reachable:
  - the documentation site named in `README.md` line 19: its navigation and table of contents only
    (page titles and URLs);
  - npm registry metadata for the package names you found (for example
    `https://registry.npmjs.org/@microsoft/msfs-sdk`): the `license`, `dist-tags` and `repository`
    fields only.

## Prohibited

- Opening any `.ts`, `.tsx`, `.js`, `.jsx`, `.mjs`, `.css`, `.scss` or `.html` file, or any file not
  listed above.
- Summarizing how any avionics or framework component works.

## Output schema

~~~markdown
# 003b — msfs-avionics-mirror (clean room)

Brief: 003b rev 1 · Model: … · Date: … · Repo HEAD: <sha>

## 1. License
<full text of LICENSE in a fenced block>

| Line(s) | What it says (plain restatement, no interpretation) |
|---|---|

## 2. Other license-ish files
| Path | First line | Same as the root LICENSE? |
|---|---|---|

## 3. Repository facts
| Field | Value | Citation |
|---|---|---|
(purpose per README, branches, tags, last commit, MSFS 2020 (v1) vs 2024 branches)

## 4. Packages
| package.json path | name | version | license | private | description |
|---|---|---|---|---|---|

## 5. Directory map (names only, depth ≤3; file counts per src/ subdir)

## 6. npm registry metadata (if reachable)
| Package | license field | latest dist-tag | repository URL | Source URL |
|---|---|---|---|---|

## 7. Public documentation contents (titles and URLs only)

## Commands used

## Could not do / open issues
~~~

## Acceptance criteria

- The prohibited list was respected (Claude checks "Commands used" and the content).
- Every `package.json` is listed.
- Any difference between the repo's `LICENSE` and a `license` field (in the repo or on npm) is called
  out explicitly.

*Every factual claim must cite path:line or a URL; mark anything else [inferred].*
