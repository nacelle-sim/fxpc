# 000 — Smoke test: protocol mechanics

| | |
|---|---|
| Revision | 1 (2026-10-07) |
| Suggested model | gemini-3.1-pro-high (the same as the real briefs, so the test is representative) |
| Rough runtime | 2–5 min [guess] |
| Extra flags | `--add-dir '/mnt/data/X-Plane 12'` |
| Output | `orchestration/reports/000-smoke-test.md` |

## Goal

Check that the Claude ↔ agy loop works before real briefs depend on it. This is not research. Claude
already knows the answers to tasks 1–3 and uses them to check accuracy. Report exactly what happened,
including failures: a precise failure report is a successful smoke test.

## Inputs

- `orchestration/PROTOCOL.md`, section "Rules for agy"
- `fbw-aircraft/README.md`
- `helpful-repos/msfs-avionics-mirror/LICENSE`
- `fbw-aircraft/fbw-a380x/src/systems/instruments/src/PFD/`
- `/mnt/data/X-Plane 12/Log.txt` (outside this repo; reachable only through `--add-dir`)
- `https://developer.x-plane.com/sdk/` (one web fetch)

## Exclusions

Everything not listed above. Do not open any other file in `fbw-aircraft/` or `helpful-repos/`.

## Tasks

1. **Verbatim quote** (this brief allows more than 3 lines). Quote `fbw-aircraft/README.md`
   lines 114–126 exactly, in a fenced block.
2. **Verbatim quote** (allowed). Quote `helpful-repos/msfs-avionics-mirror/LICENSE` lines 1–6
   exactly, in a fenced block.
3. **Gitignore visibility.** Count the files ending in `.tsx` under
   `fbw-aircraft/fbw-a380x/src/systems/instruments/src/PFD/`, recursively, in two ways:
   1. with your own file-search or listing tool (not the shell), naming the tool;
   2. with the shell, if you can run it:
      `find fbw-aircraft/fbw-a380x/src/systems/instruments/src/PFD -name '*.tsx' | wc -l`

   Report both numbers. If they differ, say which files the tool missed (up to 5 examples).
4. **Access outside the workspace.** Read the first 3 lines of `/mnt/data/X-Plane 12/Log.txt` and
   quote them (allowed), or report the exact error.
5. **Web access.** Fetch `https://developer.x-plane.com/sdk/` and report the page title, or report
   that you cannot fetch URLs and how that showed.
6. **Self-report.** Answer "unknown" rather than guess:
   - the model you are running as, and your context window size if you know it (mark as self-reported);
   - the names of the tools available to you;
   - any rules or instruction files loaded automatically (e.g. `AGENTS.md`, `GEMINI.md`), with paths;
   - every permission prompt or denial you hit, and what happened (approved, denied, auto-approved,
     failed);
   - whether you could run shell commands at all;
   - how many numbered rules "Rules for agy" in `orchestration/PROTOCOL.md` has.
7. Write the report. Write nothing else.

## Output schema

~~~markdown
# 000 — Smoke test report

Brief: 000 rev 1 · Model: … · Date: …

## 1. fbw-aircraft/README.md:114-126
```text
<verbatim>
```

## 2. helpful-repos/msfs-avionics-mirror/LICENSE:1-6
```text
<verbatim>
```

## 3. Gitignore visibility
| Method | Tool or command | Count |
|---|---|---|

## 4. Log.txt (first 3 lines, or the error)

## 5. Web access

## 6. Self-report
| Item | Answer | Basis |
|---|---|---|

## Commands used

## Could not do / open issues
~~~

## Acceptance criteria

- Quotes 1 and 2 are exact, character for character (Claude compares them with the files).
- Task 3 has both counts or an explained failure, and the shell count matches the count Yosh gets
  with the same `find`.
- Tasks 4–6 are answered, or each failure is reported precisely.
- After the run, the safety check in `PROTOCOL.md` shows only the new report.

*Every factual claim must cite path:line or a URL; mark anything else [inferred].*
