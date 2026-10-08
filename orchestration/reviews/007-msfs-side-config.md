# Review 007 — MSFS side: A380X configuration

## Revision 1 (run 2026-10-07 ~22:40, gemini-3.1-pro-high)

**Verdict: accepted.** Conversation `5560a58b-6280-45e1-b32f-54557d7dc671`, 289 s, 257k tokens, no
denials, safety check clean.

| Claim | Check by Claude | Result |
|---|---|---|
| `flight_model.cfg` has 14 sections | `grep -c '^\['` = 14 | ✓ |
| 23 contact points | `flight_model.cfg:66` `max_number_of_points = 23` | ✓ |
| Coefficient tables (`lift_coef_aoa_table`, …); `lift_coef_flaps = 1.2694` | `:655`, `:647` | ✓ |
| 273 + 143 `WwiseEvent`s | `grep -c` | ✓ |
| Wwise packages include `Asobo_A320_NEO` | `common/sound/sound.xml:9` and `attachments/…/sound/sound.xml:9` | ✓ **Asobo's sound bank is referenced: MSFS-derived sound** |
| 24 VCockpits; ISIS on `SCREEN_ISIS_1` | `panel.cfg:91,93`; `grep -c` = 24 | ✓ |
| `systems.cfg`: 154 circuits, 164 light definitions; APU comment | `grep -c`; `systems.cfg:575` | ✓ |

Note: the report gives the cockpit `systems.cfg` path under `attachments/…/Part_Interior_Cockpit/config/`.
