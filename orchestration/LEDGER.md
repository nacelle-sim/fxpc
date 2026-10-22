# Task ledger

One row per task. Statuses and procedure: `PROTOCOL.md`.

| id | title | status | model | rev | conversation | updated | notes |
|---|---|---|---|---|---|---|---|
| 000 | Smoke test: protocol mechanics | **accepted** | gemini-3.1-pro-high | 3 | r1 `118f8031-36cb-46f0-812a-5ec6d40008f9`, r2 `14e74e84-feb3-4c27-b406-3016ac6c4cdf`, r3 `2d02beff-7305-433c-8e18-553865a92062` | 2026-10-07 | r1: `find` denied, run died. r2: local mechanics pass (48 s, 39k tokens). r3: web works on allow-listed sites only (85 s, 144k tokens). |
| 001 | Upstream license inventory | **accepted** | gemini-3.1-pro-high | 3 | r1 `83fff819-5a0f-457e-ac70-35ea70260988`, r2 `966ed6ab-5bbf-45d6-9e9c-9c3985606b15`, r3+resume `92f827c2-4568-4ed0-9e92-41dc1c625929` | 2026-10-07 | Gate zero. Sections A–C by agy; D, E, G, H by Claude after repeated denials. |
| 002 | Microsoft / MSFS coupling in A380X code | **accepted** | gemini-3.1-pro-high | 3 | r1 `018be3c4-4ac2-420d-8af0-82acc02862d1`, r2 `b3e97bba-ba4e-4b0b-8728-89b13b95300d`, r3 `715d93b3-32f4-4aeb-b3d9-0fa0317a6863` | 2026-10-07 | Gate zero. Complete run (380 s, 295k tokens). Abstraction hypothesis confirmed. |
| 003a | Helpful repo: msfs2blend | **accepted** | gemini-3.1-pro-high | 1 | see log | 2026-10-07 | For docs/50. |
| 003b | Helpful repo: msfs-avionics-mirror (clean room) | **accepted** | gemini-3.1-pro-high | 1 | — | 2026-10-07 | For docs/10 and docs/50. Restricted reads. |
| 003c | Helpful repo: XPlane2Blender | **accepted** | gemini-3.1-pro-high | 1 | — | 2026-10-07 | For docs/50. |
| 004 | X-Plane 12.4 SDK and sim changes | **accepted** | gemini-3.1-pro-high | 1 | — | 2026-10-07 | For docs/40. Local SDK 4.3.0 in `xplane-sdk/` plus web release notes for the 12.4.x betas. X-Plane install facts are in the brief. |
| 005 | A32NX-tree code used by the A380X (fmgc, simbridge-client): license + coupling | **accepted** | gemini-3.1-pro-high | 1 | r1 `88bb1829-d12d-4a2a-bf59-10e823a1aa6c` | 2026-10-07 | agy denied on a redirect after 40 s; Claude measured it (small tree). |
| 006 | X-Plane 12.4.4 test plugins: new SDK APIs (Panel Graphics, CEF, ImGui, XLua 2) | **accepted** | gemini-3.1-pro-high | 1 | r1 `72793c9a-20ed-472a-ae30-4b09bfc91e29` (+ resume) | 2026-10-07 | For docs/40. Input: copy of X-Plane Resources/test_plugins in xplane-sdk/. |
| 007 | MSFS side: what FBW A380X config files define | **accepted** | gemini-3.1-pro-high | 1 | `5560a58b-6280-45e1-b32f-54557d7dc671` | 2026-10-07 | For docs/20. |
| 008 | X-Plane side: A330-300 .acf, manuals, sound, failures, nav data | **accepted** | gemini-3.1-pro-high | 1 | `537ed68f-a380-4bf0-8f74-77d9d3a27c11` | 2026-10-07 | For docs/20. Uses --add-dir on the X-Plane install (read-only). |
| 009 | FCOM map: where every topic lives (in `fcom/`) | **accepted in part** | gemini-3.8-flash-high | 1 | A `b5200a93-fe8e-4408-b691-ea6761880bbf`, B `5bfeeca9-bde5-4a28-89d2-d9b22239605e` | 2026-10-13 | Both runs hit the 30 min timeout (~1.1M tokens each); B wrote the report. Section 3 superseded by the generated `fcom/index/` (`fcom/tools/fcom_index.py`); display index corrected in `fcom/reviews/009`. |
| 010 | FCOM reading guide for the PFD (in `fcom/`) | **accepted** | gemini-3.8-flash-high | 1 | `3938c632-c79b-4423-9df9-f46c4ba324b5` | 2026-10-13 | 1,092 s, 800k tokens, no denials. Review `fcom/reviews/010`: 9 of 12 checks ✓; FPD is a HUD symbol (p2765); figure glyph/colour descriptions are unverified. |
| 011 | FCOM reading guide for the EWD engine area and ENG SD page (in `fcom/`) | **accepted** | gemini-3.8-flash-high | 1 | `9e0669ea-0fbe-4490-80d4-ad73a168c370` | 2026-10-20 | 956 s, 532k tokens, no denials, agy 1.4.3. Review `fcom/reviews/011`: 7 of 8 checks ✓, all of p4107–p4134 cited; A.FLOOR's EWD colour is from the figure, not the text |
| 012 | FCOM reading guide for the ECAM warning display and logic (in `fcom/`) | **accepted in part** | gemini-3.8-flash-high | 1 | `19b4ebd4-0c85-4146-8e2a-035a2248acd8` | 2026-10-20 | 1,090 s, 651k tokens, no denials. Review `fcom/reviews/012`: 8 checks ✓; section 4 (flight phases) rejected: the phase table is a figure (p2596), agy's rows were guesses |
| 016a | FBW's EWD values (REIMPLEMENT, values only), compared with the FCOM | running | gemini-3.8-flash-high | 1 | | 2026-10-22 | Unblocked by the PROTOCOL rule 8 amendment (`f9965e2`). |
| 016b | FBW's FWS flight phases, memos, limitations, SD page choice (values only), compared with the FCOM | running | gemini-3.8-flash-high | 1 | | 2026-10-22 | Runs alongside 016a. |
