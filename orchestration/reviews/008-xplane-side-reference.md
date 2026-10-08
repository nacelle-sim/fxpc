# Review 008 — X-Plane side: A330-300 and manuals

## Revision 1 (run 2026-10-07 ~22:40, gemini-3.1-pro-high, `--add-dir '/mnt/data/X-Plane 12'`)

**Verdict: accepted.** Conversation `537ed68f-a380-4bf0-8f74-77d9d3a27c11`, 361 s, 293k tokens, no
denials, nothing changed in the X-Plane install (writes there are denied by agy's settings).

| Claim | Check by Claude | Result |
|---|---|---|
| `A330.acf`: 41,402 `P` keys, 27,046 `_wing`, 560 `_obja` | `rg -c` | ✓ |
| 2 engines, `JET_2SPOOL` | `rg '^P _engn/[0-9]+/_type '` | ✓ |
| Manual on the flight model: wing broken into pieces, forces summed (`Plane Maker Manual.html:1355`), author supplies physical specs (`:765`) | `sed` | ✓ (the quotes span the sentence starting on those lines) |
| Cockpit object (`:2452`), misc objects in `objects/` (`:3313`), FMOD for sound (`:2844`) | `sed` | ✓ |
| 814 failure datarefs | `rg -c '^sim/operation/failures/'` = 813 | ≈ (the report counted lines containing the prefix) |
| CIFP: 15,911 default, 14,965 custom | `ls \| wc -l` | ✓ |
| A330 systems in XLua scripts (`A333.electrical`, `.hydraulics`, `.ecam_fws`, …) | `ls plugins/xlua/scripts` | ✓ |
| `fmod/`: `Master Bank.bank` 16.6 MB, `A330.snd` 318 KB, `GUIDS.txt` | `ls -la` | ✓ |
