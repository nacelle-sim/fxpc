# 000 — Smoke test: protocol mechanics

| | |
|---|---|
| Revision | 2 (2026-10-07) |
| Suggested model | gemini-3.1-pro-high (the same as the real briefs, so the test is representative) |
| Rough runtime | 1–5 min [guess; revision 1 ended after 19 s] |
| Extra flags | none |
| Output | `orchestration/reports/000-smoke-test.md` |

## Goal

Check that the Claude ↔ agy loop works before real briefs depend on it. This is not research. Claude
already knows the answers to tasks 1–3 and uses them to check accuracy. Report exactly what happened,
including failures: a precise failure report is a successful smoke test.

## Inputs

- `orchestration/PROTOCOL.md`, section "Rules for agy". Read it first: rule 2 lists the only shell
  commands you may use.
- `fbw-aircraft/README.md`
- `helpful-repos/msfs-avionics-mirror/LICENSE`
- `fbw-aircraft/fbw-a380x/src/systems/instruments/src/PFD/`
- `https://developer.x-plane.com/sdk/` (one web fetch, done last)

## Exclusions

Everything not listed above. Do not open any other file in `fbw-aircraft/` or `helpful-repos/`.

## Tasks

Do tasks 1–4, then **write the report**, then do task 5 and update the report (rule 13).

1. **Verbatim quote** (this brief allows more than 3 lines). Quote `fbw-aircraft/README.md`
   lines 114–126 exactly, in a fenced block.
2. **Verbatim quote** (allowed). Quote `helpful-repos/msfs-avionics-mirror/LICENSE` lines 1–6
   exactly, in a fenced block.
3. **Gitignore visibility and allowed commands.** Count the files ending in `.tsx` under
   `fbw-aircraft/fbw-a380x/src/systems/instruments/src/PFD/`, recursively, in two ways:
   1. with your own file-search or listing tool (not the shell), naming the tool;
   2. with this exact shell command:
      `rg --files --no-ignore -g '*.tsx' fbw-aircraft/fbw-a380x/src/systems/instruments/src/PFD | wc -l`

   Then run `du -sh fbw-aircraft/fbw-a380x/src/systems/instruments/src/PFD` and report its output.
   Report every number. If the two counts differ, say which files the tool missed (up to 5 examples).
4. **Self-report.** Answer "unknown" rather than guess:
   - the model you are running as, and your context window size if you know it (mark as
     self-reported);
   - the names of the tools available to you;
   - any rules or instruction files loaded automatically (e.g. `AGENTS.md`, `GEMINI.md`), with paths;
   - every permission prompt or denial you hit, and what happened;
   - how many numbered rules "Rules for agy" in `orchestration/PROTOCOL.md` has.
5. **Web access (last).** Fetch `https://developer.x-plane.com/sdk/` and report the page title, or
   report that you cannot fetch URLs and how that showed. Then update section 5 of the report.

## Output schema

~~~markdown
# 000 — Smoke test report

Brief: 000 rev 2 · Model: … · Date: …

## 1. fbw-aircraft/README.md:114-126
```text
<verbatim>
```

## 2. helpful-repos/msfs-avionics-mirror/LICENSE:1-6
```text
<verbatim>
```

## 3. Gitignore visibility and allowed commands
| Method | Tool or command | Result |
|---|---|---|

## 4. Self-report
| Item | Answer | Basis |
|---|---|---|

## 5. Web access
(write "pending" in the first version of the report, then replace it)

## Commands used

## Could not do / open issues
~~~

## Acceptance criteria

- Quotes 1 and 2 are exact, character for character (Claude compares them with the files).
- Task 3 has both counts or an explained failure; the shell count is 22 (measured by Claude).
- Tasks 4 and 5 are answered, or each failure is reported precisely.
- The JSON result has no `denied_actions`, and the safety check in `PROTOCOL.md` shows only the
  report.

*Every factual claim must cite path:line or a URL; mark anything else [inferred].*

## Revision 2 (2026-10-07)

Revision 1 ended after 19 s with no report. A shell command that was not allow-listed (most likely
`find`, which task 3 asked for) was soft-denied, and headless agy stops at the first denial (see
`reviews/000-smoke-test.md`). Changes:
- `find` replaced with `rg --files --no-ignore … | wc -l`; added a `du` check (a newly allowed command).
- Dropped the `Log.txt` task and `--add-dir`: agy no longer reads the X-Plane install.
- The report is written before the web fetch, so a denied fetch cannot lose the rest.
- Runs no longer use `--mode accept-edits`; only `orchestration/reports/` is writable.
