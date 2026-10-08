# Review 001 — Upstream license inventory

## Revision 1 (run 2026-10-07 21:58, gemini-3.1-pro-high)

**Verdict: rework (run ended before a report was written).**

- JSON result: conversation `83fff819-5a0f-457e-ac70-35ea70260988`, 41 s, 77,899 tokens,
  `denied_actions` = one `command`. stderr: the usual headless soft-deny notice.
- Denied command (from agy's conversation store,
  `~/.gemini/antigravity-cli/conversations/83fff819-….db`): `cd fbw-aircraft && rg --no-ignore -l -i
  'copyright' fbw-a380x/ fbw-common/ -g … | xargs -r grep -il 'Microsoft\\|Working Title'`. `xargs`
  is not allow-listed, and PROTOCOL rule 2 already forbade it.
- Commands that ran before it: the license-file search, the SPDX census and the copyright census
  (`rg --no-ignore …`). Also `cd fbw-aircraft && rg …` passed, so `cd` chained with an allowed
  command is accepted.
- Safety check: no files changed outside the ledger; upstream and helper repos clean.

### Fixes (PROTOCOL rules 14–15; hard limits now also in the run prompt)

1. Create the report first and update it after each question, so a late denial keeps partial results.
2. No `xargs`, loops, `$(…)`, heredocs, redirection or scripts; use rg's own options or separate
   commands. The run prompt now lists these limits explicitly.

## Revision 2 (run 2026-10-07 ~22:00)

**Verdict: rework.** Partial report (54 lines); then `rg … | sed 's/…/' | …` was denied (conversation `966ed6ab-5bbf-45d6-9e9c-9c3985606b15`, 54 s, 50,970 tokens). Plain `sed` is not allow-listed (only `sed -n`). Fixed in PROTOCOL rule 15 and the run prompt.

## Revision 3 + resumed conversation (2026-10-07 22:02–22:10)

**Verdict: accepted, with sections D, E, G and H filled by Claude.**

- Rev 3 (conversation `92f827c2-4568-4ed0-9e92-41dc1c625929`, 151 s, 125k tokens) wrote sections
  A–C, then a command was soft-denied at step 51. The command store's last entry (an 8-stage
  `rg | grep -vi …` pipe) passed when re-run in isolation with the same agy setup (probe runs on
  `gemini-3.8-flash-low`), so the denied call is not identifiable from stored data.
- **Resuming works:** the same conversation, continued with `--conversation 92f827c2-…` and a
  correction prompt (338 s cumulative, 160k tokens), applied all three fixes, then hit another
  unidentified denial while gathering asset sizes.

| Claim | Check by Claude | Result |
|---|---|---|
| `large-files/LICENSE` is GPLv3 | `head -n 3` | ✓, but incomplete: `large-files/README.md:21-32` gives CC BY-NC 4.0 for original 3D assets. Added as row A8 after review. |
| nanovg `Copyright (c) 2013 Mikko Mononen` | `nanovg.cpp:2` | ✓ |
| inih: "none found" | `ini.h` header contains the MIT License text | ✗ in rev 3; fixed after resume (MIT) |
| 2 Working Title files; 6 Microsoft files | `rg -l` | ✓ |
| `Arinc429ConsumerSubject.ts:3` Microsoft | `sed -n 3p` | ✓ |
| GPL-3.0: 786 files; MIT: 53 files | `rg -l`: 818 and 8 (53 was occurrences) | ✗ in rev 3; fixed after resume |

Sections D, E, G and H were measured by Claude (commands listed in the report).
