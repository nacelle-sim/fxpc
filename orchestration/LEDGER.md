# Task ledger

One row per task. Statuses and procedure: `PROTOCOL.md`.

| id | title | status | model | rev | conversation | updated | notes |
|---|---|---|---|---|---|---|---|
| 000 | Smoke test: protocol mechanics | **accepted** | gemini-3.1-pro-high | 3 | r1 `118f8031-36cb-46f0-812a-5ec6d40008f9`, r2 `14e74e84-feb3-4c27-b406-3016ac6c4cdf`, r3 `2d02beff-7305-433c-8e18-553865a92062` | 2026-10-07 | r1: `find` denied, run died. r2: local mechanics pass (48 s, 39k tokens). r3: web works on allow-listed sites only (85 s, 144k tokens). |
| 001 | Upstream license inventory | running | gemini-3.1-pro-high | 3 | r1 `83fff819-5a0f-457e-ac70-35ea70260988`, r2 `966ed6ab-5bbf-45d6-9e9c-9c3985606b15` | 2026-10-07 | Gate zero, for docs/10. |
| 002 | Microsoft / MSFS coupling in A380X code | running | gemini-3.1-pro-high | 3 | r1 `018be3c4-4ac2-420d-8af0-82acc02862d1`, r2 `b3e97bba-ba4e-4b0b-8728-89b13b95300d` | 2026-10-07 | Gate zero, for docs/10 and docs/30. Metadata only. Tests the Rust abstraction-layer hypothesis. |
| 003a | Helpful repo: msfs2blend | brief | gemini-3.1-pro-high | 1 | — | 2026-10-07 | For docs/50. |
| 003b | Helpful repo: msfs-avionics-mirror (clean room) | brief | gemini-3.1-pro-high | 1 | — | 2026-10-07 | For docs/10 and docs/50. Restricted reads. |
| 003c | Helpful repo: XPlane2Blender | brief | gemini-3.1-pro-high | 1 | — | 2026-10-07 | For docs/50. |
| 004 | X-Plane 12.4 SDK and sim changes | brief | gemini-3.1-pro-high | 1 | — | 2026-10-07 | For docs/40. Local SDK 4.3.0 in `xplane-sdk/` plus web release notes for the 12.4.x betas. X-Plane install facts are in the brief. |
