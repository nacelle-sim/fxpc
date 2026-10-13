# Review 000 — Smoke test

**Final verdict: accepted (revision 3, 2026-10-07).** The protocol mechanics work: headless runs with
allow-listed commands, pipes, report-only writes, reading the gitignored trees, verbatim quoting, and
web fetches limited to six allow-listed sites. The invocation in `PROTOCOL.md` is final.

## Revision 3 (run 2026-10-07 ~20:55, gemini-3.1-pro-high) — web access only

Result JSON: conversation `2d02beff-7305-433c-8e18-553865a92062`, 85 s, 143,948 tokens;
`denied_actions` = one `read_url`, the planned example.com probe.

| Claim in report | Check by Claude | Result |
|---|---|---|
| `https://developer.x-plane.com/sdk/` title "X-Plane SDK Documentation - X-Plane Developer" | `curl -s … \| grep -o '<title>[^<]*'` | Match |
| Newest XPlane2Blender release "XPlane2Blender v4.4.0-rc-1", 2025-07-01T12:29:53Z | `gh release list -R X-Plane/XPlane2Blender -L 3`: `XPlane2Blender v4.4.0-rc-1 Latest v4.4.0-rc-1 2025-07-01T12:29:53Z` | Match. GitHub marks it "Latest", not pre-release. |
| example.com refused | JSON `denied_actions`; stderr names `read_url`; report section 3 still says "attempting" | As designed: the rules are scoped |
| Safety check | `git status`: only the report changed in agy's scope; upstream and helper repos clean | Pass |

Notes: agy saves fetched pages under
`~/.gemini/antigravity-cli/brain/<conversation>/.system_generated/steps/…` and greps them with
allowed commands (its "Commands used"). Web pages are token-heavy: 144k tokens here against 39k for
the local-only revision 2.

## Revision 2 (run 2026-10-07 20:43, gemini-3.1-pro-high) — local mechanics

Result JSON: conversation `14e74e84-feb3-4c27-b406-3016ac6c4cdf`, 48 s, 39,463 tokens;
`denied_actions` = one `read_url` (task 5, the web fetch, which was not yet allowed). The report had
already been written (rule 13 worked). The report is preserved in git (commit `1039c11`).

| Claim in report | Check by Claude | Result |
|---|---|---|
| Quote of `fbw-aircraft/README.md:114-126` | `diff` against `sed -n '114,126p'` with CR removed | Identical. The file uses CRLF line endings (`file` says so) and agy wrote LF. Future quote checks should strip `\r`. |
| Quote of `helpful-repos/msfs-avionics-mirror/LICENSE:1-6` | `diff` against `sed -n '1,6p'` | Byte-identical |
| 22 `.tsx` files under `…/instruments/src/PFD` (`rg --files --no-ignore … \| wc -l`) | `find … \| wc -l` = 22 | Match. A pipe of allowed commands passes the permission check. |
| `du -sh …/PFD` = 584K | `du -sh` = 584K | Match. The new `du` rule works. |
| "Rules for agy" has 13 rules | `PROTOCOL.md:65-109` | Match. (agy cited it as a `file:///…#L70-L109` URL rather than path:line; minor format slip.) |
| No file-search tool of its own | Self-reported tool list: `view_file`, `run_command`, `write_to_file`, `replace_file_content`, `read_url_content`, `search_web`, subagent and task tools | Accepted as self-reported. Searching goes through the shell, so rule 10 is what matters. |
| Context window "2 million" | Self-reported only | **[unverified]** |
| Auto-loaded rule files: only agy's own SKILL.md files; no upstream AGENTS.md | Self-reported | Accepted as self-reported |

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

1. With nacelle-sim's approval, added read-only allow rules (`du`, `stat`, `file`, `cut`, `tr`, `basename`,
   `dirname`), a write rule for `orchestration/reports/` only, and write-deny rules for the upstream
   clone, `helpful-repos/`, `.git/` and the X-Plane install. Not `find`.
2. PROTOCOL rule 2 now lists the only shell commands agy may use; files are listed with
   `rg --files --no-ignore`; no git (Claude puts git metadata in briefs).
3. No `--add-dir` and no `--mode accept-edits`. agy stays inside the repo and can write only reports.
4. stderr goes to its own file, so the JSON result parses.
5. Success is judged by "report exists and `denied_actions` is empty", not by exit code or `status`.
6. Rule 13: write the report before any web fetch.
