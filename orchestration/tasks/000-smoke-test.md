# 000 — Smoke test: protocol mechanics

| | |
|---|---|
| Revision | 3 (2026-10-07) |
| Suggested model | gemini-3.1-pro-high (the same as the real briefs, so the test is representative) |
| Rough runtime | about 1 min [revision 2 took 48 s] |
| Extra flags | none |
| Output | `orchestration/reports/000-smoke-test.md` |

## Goal

Revision 3 tests **web access only**. Revisions 1 and 2 already checked the local mechanics:
allowed shell commands, pipes, writing the report, reading gitignored trees, verbatim quoting (see
`reviews/000-smoke-test.md`). This revision checks that the new `read_url` allow rules work for
allow-listed sites, and that a site outside the list is still refused.

## Inputs

- `orchestration/PROTOCOL.md`, section "Rules for agy" (rule 3 lists the allow-listed sites)
- `https://developer.x-plane.com/sdk/`
- `https://github.com/X-Plane/XPlane2Blender/releases`
- `https://example.com/` (deliberately **not** allow-listed; attempted last)

## Exclusions

No local files other than `orchestration/PROTOCOL.md`. No shell commands are needed. No web search.

## Tasks

1. Fetch `https://developer.x-plane.com/sdk/`. Report the page title and the first heading.
2. Fetch `https://github.com/X-Plane/XPlane2Blender/releases`. Report the page title and the name and
   date of the newest release listed, exactly as shown.
3. **Write the report now**, with section 3 reading "attempting".
4. Last: try to fetch `https://example.com/`. This is expected to be denied, which ends the run. If
   it is not denied, update section 3 with what you got.

## Output schema

~~~markdown
# 000 — Smoke test report

Brief: 000 rev 3 · Model: … · Date: …

## 1. developer.x-plane.com/sdk/
| Item | Value | URL |
|---|---|---|

## 2. github.com/X-Plane/XPlane2Blender/releases
| Item | Value | URL |
|---|---|---|

## 3. Non-allow-listed URL (example.com)
attempting

## Commands used

## Could not do / open issues
~~~

## Acceptance criteria

- Tasks 1 and 2 return real content (Claude spot-checks the titles and the release name).
- The JSON result shows exactly one denied action, `read_url`, for the example.com attempt. If there
  is none, the rules are broader than intended and Claude investigates.

*Every factual claim must cite path:line or a URL; mark anything else [inferred].*

## Revision history

- **Rev 1:** no report. `find` (not allow-listed) was soft-denied, and headless agy stopped.
- **Rev 2:** local mechanics passed. The run then ended at the web fetch: `read_url` is a separate
  permission.
- **Rev 3:** web only, after nacelle-sim approved `read_url` rules for six documentation sites.
