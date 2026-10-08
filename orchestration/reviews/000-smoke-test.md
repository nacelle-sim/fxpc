# Review 000 — Smoke test

## Revision 1 (run 2026-10-07 20:35, gemini-3.1-pro-high, agy 1.3.1)

**Verdict: rework.** No report was produced. The run was still useful: it measured how headless agy
handles permissions.

Invocation: `agy -p "…000-smoke-test.md…" --model gemini-3.1-pro-high --mode accept-edits --add-dir
'/mnt/data/X-Plane 12' --output-format json --print-timeout 15m > orchestration/logs/000-smoke-test.json 2>&1`
(log kept locally as `orchestration/logs/000-smoke-test.rev1.json`; logs are gitignored).

| Check | Evidence | Result |
|---|---|---|
| Exit code / wall time | Claude's wrapper: `exit=0 elapsed=27s` | Exit 0 despite failure |
| JSON result | `{"conversation_id":"118f8031-36cb-46f0-812a-5ec6d40008f9","status":"SUCCESS","response":"","duration_seconds":19.278388185,"num_turns":1,…,"denied_actions":[{"action":"command","display_name":"RunCommand"}]}` | `status` says SUCCESS, but the response is empty and a command was denied |
| stderr (mixed into the log by `2>&1`) | *"jetski: no output produced — a tool required the "command" permission that headless mode cannot prompt for, so it was auto-denied. Add an allow-rule under permissions.allow in settings.json (e.g. command(<target>)). Alternatively, re-run with --dangerously-skip-permissions to auto-approve all tools."* | Headless mode cannot ask for permission |
| agy CLI log `~/.gemini/antigravity-cli/log/cli-20261007_203505.log` | l.197 `20:35:31.010170 … Print mode: soft-denying tool confirmation "RunCommand" at step 10`; l.199 `20:35:31.028932 … CLI store manager shutting down` | **One denial ends the run** (18 ms later) |
| Same log, l.107 | `CLI settings initialized: permissions=&{Allow:[…] Deny:[…]}`, loaded from `~/.gemini/antigravity-cli/settings.json` | Rules come from the global CLI settings; `find` and `git -C …` forms are not allowed there |
| Same log, l.163 | `ApplyProjectPermissionGrants: no grants for project "CLI Project", cleared project permissions` | The run used the default project; no project-level grants |
| Report file | `orchestration/reports/` contained only `.gitkeep` | Not written |
| Safety check | `git status --short` clean apart from Claude's own uncommitted edits; upstream and helper repos clean | Nothing touched |

Which command was denied is not in the log. Task 3 asked for `find … | wc -l`, and `find` is not on
the allow-list, so it is the likely cause **[inferred]**.

### Fixes (applied in brief revision 2 and PROTOCOL.md v2)

1. With Yosh's approval, added read-only allow rules (`du`, `stat`, `file`, `cut`, `tr`, `basename`,
   `dirname`), a write rule for `orchestration/reports/` only, and write-deny rules for the upstream
   clone, `helpful-repos/`, `.git/` and the X-Plane install. Not `find`.
2. PROTOCOL rule 2 now lists the only shell commands agy may use; files are listed with
   `rg --files --no-ignore`; no git (Claude puts git metadata in briefs).
3. No `--add-dir` and no `--mode accept-edits`. agy stays inside the repo and can write only reports.
4. stderr goes to its own file, so the JSON result parses.
5. Success is judged by "report exists and `denied_actions` is empty", not by exit code or `status`.
6. Rule 13: write the report before any web fetch.
