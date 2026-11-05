# 00 — Charter

Status: **version 1, 2026-10-07.** Replaces `docs/archive/00-project-charter.md`.

## Purpose

FXPC is a free, non-commercial, faithful re-conversion of FlyByWire Simulations' open-source
**A380X** (https://github.com/flybywiresim/aircraft) from Microsoft Flight Simulator to **X-Plane 12**.
All credit for the aircraft belongs to the FlyByWire team. FXPC converts; it does not redesign.

**In scope:** the A380X only: models, animations and cockpit interaction, systems, displays, flight
model (`.acf`), sound, liveries.

**Out of scope:** the A320neo (a study-level one already exists for X-Plane: ToLiss); anything sold;
anything the licensing audit excludes (`docs/10-licensing-audit.md`).

## People and tools

| Who | Role |
|---|---|
| **nacelle-sim** | Owner. Owns every part of the conversion and has the final say. |
| **Claude** (Claude Code) | Writes briefs and docs, reviews agy's reports, makes licensing and architecture calls for nacelle-sim's review, runs commands within the project's scope. |
| **agy** (Google Antigravity CLI, Gemini) | Bulk reading of large trees, through the file protocol in `orchestration/PROTOCOL.md`. |

**Outside work, noted 2026-10-07:** a separate developer, working on systems only, has ported the
A380X's backup PFD (ISIS) to X-Plane. FXPC stays a solo effort and will hand its results to that
developer once they are complete. For the record: the A380X ISIS (`ISISlegacy`) is a React instrument
with no msfs-sdk imports, so it is in the portable group of the audit (`docs/10`, row 14). How that
port was made is not known to us. (*Superseded 2026-11-04: there is no hand-off; nacelle-sim keeps FXPC.*)

**Outside work, noted 2026-11-04:** Vihaan2012-cmyk released "A380 for X-Plane 12 (Ported from FBW A380)"
(v1.0.0–v1.0.4 from 2026-10-29; Windows-only; FBW's instruments in Chromium). FXPC uses it as a
**reference only** and writes its own code (`docs/10` §7, comparison in `docs/70`).

Repo: https://github.com/nacelle-sim/fxpc (private while it is built; source and release go public once
the aircraft is finished; no hand-off: nacelle-sim, 2026-11-04). Platforms: Linux first, Windows later
once a tester is found.

## Ground rules

Full list in `CLAUDE.md`. The essentials:
- Licensing is gate zero (`docs/10`). Nothing upstream is committed.
- The upstream clone is read-only and pinned (`docs/sources.md`).
- Every claim is tagged [measured], [sourced], [inferred] or [unverified]. Nothing is invented.
- Verify against the specs and Laminar's own aircraft before scaling anything.

## Phases

| Phase | Goal | Exit criterion |
|---|---|---|
| **1. Documentation and planning** (closed 2026-10-08) | Understand both simulators, audit licensing, survey tools, plan the factory | Definition of done below |
| **2. Proving tests** | Small hands-on tests that settle the factory's open choices: glTF import routes, one hand-built button, invisible click zones, the Panel Graphics API, a Rust bridge stub | Each test recorded with its result in `docs/` |
| **3. Factory build** | The repeatable pipeline from `docs/60`: ingest → normalise → convert per subsystem → assemble `.acf` → validate in the sim | One cockpit panel converts end-to-end with no per-node special cases |
| **4. Scale-up** | Full cockpit, then exterior, cabin, systems, displays, sound | A flyable aircraft in X-Plane |
| **5. Release** | Public release with `NOTICE.md` and `CREDITS.md` final; Linux first, Windows once a tester is found (2026-11-04) | Licensing review passed; repo public |

## Definition of done for phase 1

All of these exist, are reviewed by nacelle-sim, and cite their sources:

| Doc | Content | State (2026-10-07) |
|---|---|---|
| `docs/00-charter.md` | this file | v1 |
| `docs/10-licensing-audit.md` + `NOTICE.md`, `CREDITS.md` | every component classified; obligations; open questions | draft 1 |
| `docs/20-msfs-vs-xplane.md` | subsystem-by-subsystem comparison and difficulty | draft 1 |
| `docs/30-fbw-a380x-inventory.md` | what the A380X consists of, with license class and X-Plane strategy per component | draft 1 |
| `docs/40-xplane-12.4-sdk.md` | what the SDK offers, versions, beta-only features | draft 1 |
| `docs/50-tooling-survey.md` | tools, fit, tests | draft 1 |
| `docs/60-factory-plan.md` | the conversion pipeline, milestones, risks, upstream re-ingest | draft 1 |
| `docs/sources.md` | every source pinned | current |

Plus: every brief behind these docs is accepted in `orchestration/LEDGER.md`.

## Decisions so far

| Date | Decision | Where |
|---|---|---|
| 2026-10-07 | A380X only; solo; documentation phase first | this charter |
| 2026-10-07 | Private GitHub repo until `docs/10` is final | `CLAUDE.md` |
| 2026-10-07 | Conservative licensing defaults for questions FBW did not answer | `docs/sources.md`, `docs/10` |
| 2026-10-07 | agy runs headless with read-only allow-rules; no `find`; six allow-listed doc sites | `orchestration/PROTOCOL.md` |
| 2026-10-07 | "Python writes OBJ8 directly vs Blender route" reopened; decided in `docs/60` after phase-2 tests | `docs/50` §5 |
| 2026-10-08 | nacelle-sim accepted `docs/10` and `docs/60`; phase 1 closed, factory build started | `CLAUDE.md` |
| 2026-10-08 | Repo stays private: the project is being handed off to someone else | `CLAUDE.md` |
| 2026-10-08 | Sim testing starts when the static readiness gate passes (`docs/60` §10) | `docs/60` |
| 2026-10-08 | Files no `docs/10` row covers stay UNCLASSIFIED (never converted) | `docs/10` §6 Q8 |
| 2026-10-08 | Factory starts on route A (Python writes OBJ8 directly); Blender stays an option if the in-sim checks fail | `docs/60` §4 |
| 2026-10-13 | Displays are tested by Claude and agy on the display bench only (`./fxpc bench`); nacelle-sim does all in-game display testing | `CLAUDE.md`, `docs/60` §4d |
| 2026-10-13 | PFD altitude: FBW's ADR takes its baro setting from X-Plane's pilot-side setting until the FCU/EFIS panel is ported | `docs/60` §4d |
| 2026-10-13 | Display elements with no ported data source yet (targets, FMA, V speeds, protections) are drawn now, driven by bench inputs, and hidden in the sim until their data exists | `docs/60` §4d |
| 2026-10-13 | PFD speed trend: keep the stand-in derived from the ADR airspeed until PRIM data exists | `docs/60` §4d |
| 2026-10-13 | Finish the captain PFD (then the F/O copy) before starting another display (*the F/O part is superseded 2026-10-20*) | `docs/60` §4d |
| 2026-10-20 | Display order: PFD → EWD → SD → ND → F/O translation → 7-segment displays (FCU, clock, RTPI, BAT, ISIS, RMPs) → OIS → EFB; MFDs with the FMS (M7) | `CLAUDE.md`, `docs/60` §4d |
| 2026-10-20 | Every display, ND and OIS included, is ported on the pinned upstream; whether newer upstream streams convert is tested at validation/release (M7) | `docs/60` §6 |
| 2026-10-20 | Finalization fixes to the displays come from nacelle-sim's in-sim flying | `docs/60` §4d |
| 2026-10-20 | **REIMPLEMENT amended:** FBW's code may be read and its values used (FCOM first; FCOM wins on a conflict); the code is never translated; Microsoft's code stays closed | `docs/10` §2, `CLAUDE.md` |
| 2026-10-20 | SD pages rebuilt from the FCOM (FBW's SD trees as the wiring and values reference) | `docs/60` §4d |
| 2026-10-20 | Engine indications follow the FCOM's Engine Alliance GP7270 (N1/N2), not FBW's Trent 972 (*superseded 2026-10-22: Trent 900*) | `docs/60` §4d |
| 2026-10-20 | ECAM: alerts, procedures, memos, checklists and STATUS drawn from bench inputs (hidden in the sim); a minimal ECAM core gives flight phases, SD page selection and the T.O/LDG memos; sensed alerts are a later FWS stream | `docs/60` §4d |
| 2026-10-20 | EWD THR: "the most realistic A380 option": FBW's PORTABLE thrust limits (`ThrustLimits_A380X.hpp`) ported, THR from N1 against the TOGA limit | `docs/60` §4d |
| 2026-10-20 | agy always runs on Gemini 3 (`gemini-3.8-flash-high`), never `gemini-4-argon-*` | `CLAUDE.md` |
| 2026-10-22 | **Three Airbus sources** for the cockpit: the Qatar Airways FCOM (2017), the Korean Air FCOM (2011) and the Flight Deck and Systems Briefing for Pilots (STL 945.1380/05 Issue 02, March 2006). Source order: QTR FCOM → KAL FCOM → Briefing → FBW's values → [inferred]. FBW's code checks whether FBW's implementation matches them, and fills what they leave out | `CLAUDE.md`, `docs/10` §2, `orchestration/PROTOCOL.md` |
| 2026-10-22 | **Engine: Rolls-Royce Trent 900**, as FBW's A380X (A380-842). No Trent FCOM is available (both FCOMs are Engine Alliance GP7200 fleets), so engine-specific values (limits, red lines, N1/N2/N3, start values) come from FBW; how the displays show them stays the FCOMs' | `docs/60` §4d |
| 2026-10-22 | **Taxi camera:** FBW's A380X has none (an MSFS camera limitation); X-Plane's camera system allows one, so FXPC adds it, after the displays | this charter |
| 2026-11-04 | **Vihaan's port is a reference only.** FXPC stays the base. Vihaan2012-cmyk's "A380 for X-Plane 12" is read and cited, never copied, so the work stays FXPC's own; FBW's code comes only from our upstream; Asobo-derived and similarity paths are closed | `docs/10` §7, `docs/70`, `CLAUDE.md` |
| 2026-11-04 | No hand-off: nacelle-sim keeps FXPC. Private while it is built; source and release public once finished. Linux first, Windows once a tester is found | this charter, `CLAUDE.md` |
| 2026-11-04 | Displays stay native from the FCOM (row 13 unchanged; FBW not asked for now); B612 stays; XLua stays; scope stays FBW's aircraft (none of the port's extras) | `docs/10` §7 |
| 2026-11-04 | **Work order:** … SD → ND → F/O → 7-segment → **FMS → MFD → flight model** (our own `.acf` builder, FBW's C++ control laws, fixes to FBW's Rust, each cross-checked against the FCOM) → OIS → EFB | `CLAUDE.md`, `docs/60` |
| 2026-11-04 | Factory stays; its output is compared with the port's v1.0.4 release, and what works better (AO bake, texture size choice) is rewritten in FXPC. Liveries: an FXPC tool that converts users' own MSFS liveries locally | `docs/70` |
| 2026-11-04 | Sounds: nacelle-sim asks FTSiM+ (A380RR pack); if they agree, FXPC writes its own download-and-adapt step | `docs/10` §7 |
| 2026-11-04 | Brigade (cook/prep agents) stopped: it cost too many tokens. Its branches are reviewed and merged by Claude | `CLAUDE.md` |
