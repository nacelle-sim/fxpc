# 016b — FBW's FWS phases, memos, limitations and SD page choice, compared with the FCOM
(brief 016b rev 1, gemini-3.8-flash-high, 2026-10-22, upstream HEAD 0a808f087932b8c46a022b9d98d35f04151a12a4)

## 1. Phases
| Phase (number, FBW name) | Enters when (inputs, thresholds) | Leaves when | FBW citation | FCOM citation |
|---|---|---|---|---|
| 1, ElecPwr | On ground (`Simplane.getIsGrounded()`), no engine running (`this.fws.N1Eng1..4.get() <= 15` for >= 30 s: `oneEngineRunningConf`), not phase 11, and `!phase112Memo` (not within 300 s of shutdown from phase 11 or cleared by fire PB) | Any engine N1 > 15 % | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts:290 | figure only (p2596) |
| 2, FirstEngineStarted | `ground` (`Simplane.getIsGrounded()` confirmed 1 s), `!twoEnginesTOPower`, CAS < 77 kt (`!acSpeedAbove80kts`), at least one engine N1 > 15 %, and `!phase11Nvm` (not yet taken off or landed) | Two engines at takeoff power (`twoEnginesTOPower`), or all engines shutdown for >= 30 s | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts:285 | figure only (p2596) |
| 3, SecondEngineTakeOffPower | `ground` (confirmed 1 s), `twoEnginesTOPower` (>= 2 engines with TLA in FLX with flex temp set, or TLA > 43.3°, or TLA >= 36.7°), CAS < 77 kt, at least one engine N1 > 15 % | CAS > 83 kt (enters phase 4), or thrust reduced (`!twoEnginesTOPower`, enters phase 11) | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts:270 | figure only (p2596) |
| 4, AtOrAboveEightyKnots | `ground`, `twoEnginesTOPower`, CAS > 83 kt (`acSpeedAbove80kts`), and CAS <= V1 + 3 kt (`!acAboveV1` via `L:AIRLINER_V1_SPEED`) | CAS > V1 + 3 kt (enters phase 5), or liftoff (enters phase 6), or thrust reduced / RTO (enters phase 10) | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts:271 | figure only (p2596) |
| 5, AtOrAboveV1 | `ground`, `twoEnginesTOPower`, CAS > 83 kt, and CAS > V1 + 3 kt (`acAboveV1`) | Liftoff (`!ground2sMemorized`, enters phase 6), or thrust reduced / RTO (enters phase 10) | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts:272 | figure only (p2596) |
| 6, LiftOff | Airborne (`!groundImmediate` for > 2 s), radio height <= 400 ft (`!hAbv400`), radio height valid (`!hFail`), `twoEnginesTOPower`, monostable 15 s active (`phase6Memo`) | 15 s timer expires or radio height > 400 ft (enters phase 7) | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts:296 | figure only (p2596) |
| 7, AtOrAbove400Feet | Airborne, `twoEnginesTOPower`, `!phase6`, radio height <= 1500 ft (`!hAbv1500`), radio height valid (`!hFail`), monostable 120 s active (`phase7Memo`) | 120 s timer expires or radio height > 1500 ft (enters phase 8), or thrust reduced (`!twoEnginesTOPower`) | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts:299 | fcom/text/p2597.txt:10 |
| 8, AtOrAbove1500FeetTo800Feet | Airborne (`!ground2sMemorized`), `!phase7`, and `!phase89Memo` (either radio height > 1500 ft, or `twoEnginesTOPower`, or outside 180 s monostable) | Radio height <= 800 ft with thrust not at takeoff (`!twoEnginesTOPower`, enters phase 9) | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts:304 | figure only (p2596) |
| 9, AtOrBelow800Feet | Airborne, radio height <= 800 ft and <= 1500 ft (`phase89Cond`), `!twoEnginesTOPower`, radio height valid (`!hFail`), within 180 s monostable (`phase89Memo`), `!phase10` | Touchdown (enters phase 10), or go-around (`twoEnginesTOPower`, enters phase 6 or 7), or 180 s expires (enters phase 8) | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts:305 | figure only (p2596) |
| 10, TouchDown | Ground immediate (`Simplane.getIsGrounded()` or within 2 s monostable: `phase10GroundMemo`), `!twoEnginesTOPower`, CAS > 83 kt (`acSpeedAbove80kts`) | CAS < 77 kt (`!acSpeedAbove80kts`, enters phase 11) | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts:264 | figure only (p2596) |
| 11, AtOrBelowEightyKnots | `ground` (confirmed 1 s), `!twoEnginesTOPower`, CAS < 77 kt, at least one engine N1 > 15 %, and `phase11Nvm` latched (set by phase 3 or phase 10) | All engines shutdown for >= 30 s (enters phase 12), or takeoff power applied (enters phase 3) | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts:284 | figure only (p2596) |
| 12, EnginesShutdown | Ground immediate, no engine running (all N1 <= 15 % confirmed 30 s: `noEngineRunning`), not phase 11, within 300 s monostable of entering shutdown (`phase112Memo`) | 300 s (5 min) timer expires (enters phase 1), or engine started (enters phase 2), or fire PB pressed (`resetFirePbClear12`) | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts:291 | figure only (p2596) |

## 2. Phase timers and special cases
| Item | Value | Starts / stops on | FBW citation | FCOM citation |
|---|---|---|---|---|
| Ground confirmation | 1 s confirm | Starts on `Simplane.getIsGrounded()`; stops on liftoff | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts:108 | [inferred] |
| One engine running confirmation | 30 s confirm | Starts when any engine N1 > 15 %; stops when all N1 <= 15 % | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts:110 | [inferred] |
| 80 kt speed hysteresis | > 83 kt set, < 77 kt reset | Memory node set when CAS > 83 kt, reset when CAS < 77 kt | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts:112 | figure only (p2596) |
| V1 speed hysteresis | > V1 + 3 kt set, < V1 - 3 kt reset | Memory node set when CAS > V1 + 3 kt, reset when CAS < V1 - 3 kt | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts:114 | figure only (p2596) |
| MCT takeoff power confirmation | 60 s confirm | Starts when >= 2 engines at takeoff power; holds TO power status | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts:116 | [inferred] |
| Engine fire PB confirmation | 0.2 s confirm | Confirms fire button pressed (`this.fws.fireButtonEng1.get()`) | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts:118 | [inferred] |
| Engine fire PB pulse | 2 s monostable | Triggered on confirmed fire button pressed | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts:119 | [inferred] |
| Phase 12 duration (shutdown memo) | 300 s (5 min) monostable | Triggered on transition from phase 11 to shutdown; enters phase 1 on expiry | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts:120 | figure only (p2596) |
| Phase 10 ground extension pulse | 2 s monostable | Triggered on touchdown (`groundImmediate`); extends ground sensing for phase 10 | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts:121 | [inferred] |
| Speed < 80 kt pulse | 2 s monostable | Triggered when CAS drops below 80 kt; resets phase 11 NVM | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts:122 | [inferred] |
| Prev phase 11 falling edge pulse | 3 s monostable | Triggered on falling edge of phase 11; resets phase 11 NVM | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts:123 | [inferred] |
| TO power falling edge pulse | 1 s monostable | Triggered on falling edge of takeoff power; resets phase 11 NVM | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts:124 | [inferred] |
| Airborne ground extension pulse | 2 s monostable | Triggered on liftoff (`groundImmediate`); prevents premature phase 6/7 entry | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts:125 | [inferred] |
| Phase 6 (liftoff) pulse | 15 s monostable | Triggered on liftoff with TO power and radio height <= 400 ft | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts:126 | figure only (p2596) |
| Phase 7 (400 ft) pulse | 120 s monostable | Triggered crossing 400 ft with TO power and radio height <= 1500 ft | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts:127 | figure only (p2596) |
| Phase 9 (800 ft approach) pulse | 180 s monostable | Triggered when airborne with radio height <= 800 ft and thrust not at TO | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts:128 | figure only (p2596) |
| Takeoff inhibit delay timer | 3 s confirm | Starts when entering phase 3..7; inhibited if RCL override active | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsCore.ts:1473 | fcom/text/p2597.txt:14 |
| Landing inhibit delay timer | 3 s confirm | Starts when entering phase 9..10; inhibited if RCL override active | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsCore.ts:1471 | fcom/text/p2597.txt:14 |
| Flight phase 11/12 persistence timer | 60 s confirm | Starts when phase >= 11; sets `flightPhase1112MoreThanOneMin` | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsCore.ts:1469 | [inferred] |
| Shutdown checklist reset timer | 3000 s (50 min) confirm | Starts when entering phase 12; resets checklist after 50 min | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsCore.ts:1516 | [inferred] |
| Phase 8 duration timer | 900 s (15 min) confirm | Starts when entering phase 8; times cruise phase | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsCore.ts:1531 | [inferred] |
| TO CONFIG TEST pulse | 0.5 s monostable | Triggered on ECP TO CONFIG button press (`L:A32NX_BTN_TOCONFIG`) | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsCore.ts:1483 | fcom/text/p2641.txt:29 |
| TO CONFIG TEST min hold pulse | 1.5 s monostable | Triggered on TO CONFIG button; holds test condition active min 1.5 s | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsCore.ts:1485 | fcom/text/p2641.txt:29 |
| Flight phase inhibition override | Memory node | Set on RCL pb release (`rclUpPulseNode`); reset on flight phase change (`flightPhaseEndedPulseNode`) | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsCore.ts:1510 | fcom/text/p2597.txt:14 |
| Go-around handling | Retrigger airborne | Airborne with `twoEnginesTOPower`: re-enters phase 6 if <= 400 ft or phase 7 if <= 1500 ft | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts:295 | figure only (p2596) |
| Rejected takeoff (RTO) handling | Speed-dependent | Thrust reduction in phase 4/5 enters phase 10 if CAS > 83 kt; decelerating below 77 kt enters phase 11; in phase 3 thrust reduction enters phase 11 directly | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts:264 | figure only (p2596) |
| Output variables written | Discrete / SimVar | `this.fws.flightPhase` (enum 1–12), `L:A32NX_FWC_TOMEMO` (Bool), `L:A32NX_FWC_LDGMEMO` (Bool), `L:A32NX_FWS_TO_CONFIG_TEST` (Bool) | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts:316 | [inferred] |

## 3. T.O memo
Shows when: Phase 2 (`FirstEngineStarted`) and all 4 engines running confirmed 120 s (`memoTo_conf01`), or ECP TO CONFIG button pressed (`toConfigTest`) in Phase 2 (`FwsFlightPhases.ts:350-364`). Hides when: entering Phase 3 (`SecondEngineTakeOffPower`), Phase 8, Phase 12, or Phase 1 (`FwsFlightPhases.ts:352-355`, inhibited in phases 1, 3, 8, 12 in `FwsMemos.ts:601`).

| Item | Code | Blue text | Green text | Green when | FBW citation | FCOM citation |
|---|---|---|---|---|---|---|
| T.O Title | 000001001 | — | ` \x1b<7m\x1b4mT.O\x1bm` | Always green when memo displayed | fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/index.ts:36 | fcom/text/p2635.txt:8 |
| SEAT BELTS | 000001002 (blue) / 000001003 (green) | `   \x1b<5m-SEAT BELTS ....ON` | `   \x1b<3m-SEAT BELTS ON` | `L:A32NX_NO_SMOKING_MEMO == 1` and `A:CABIN SEATBELTS ALERT SWITCH == 1` | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:605 | figure only (p2635) |
| GND SPLRs | 000001006 (blue) / 000001007 (green) | `   \x1b<5m-GND SPLRs ....ARM` | `   \x1b<3m-GND SPLRs ARM` | `this.fws.spoilersArmed.get()` is true | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:610 | figure only (p2635) |
| FLAPS | 000001008 (blue) / 000001009 (green) | `   \x1b<5m-FLAPS ........T.O` | `   \x1b<3m-FLAPS : T.O` | `slatFlapSelectionS18F10` or `slatFlapSelectionS22F15` or `slatFlapSelectionS22F20` | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:611 | figure only (p2635) |
| AUTO BRK | 000001010 (blue) / 000001011 (green) | `   \x1b<5m-AUTO BRK .....RTO` | `   \x1b<3m-AUTO BRK RTO` | `this.fws.autoBrake.get() === 6` (RTO mode selected) | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:614 | figure only (p2635) |
| T.O CONFIG | 000001012 (blue) / 000001013 (green) | `   \x1b<5m-T.O CONFIG ..TEST` | `   \x1b<3m-T.O CONFIG NORM` | `this.fws.toConfigNormal.get()` is true (0.3 s confirm: systems OK, speeds valid, brakes not hot, doors closed, surfaces in T.O pos) | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:615 | fcom/text/p2641.txt:29 |

## 4. LDG memo
Shows when: in Phase 8 below 2 000 ft RA (`radioHeight1..3.value < 2000` with 2 200 ft reset hysteresis), or in Phase 8 if all 3 RA invalid with gear downlocked (`GEAR TOTAL PCT EXTENDED > 0.95`) confirmed 10 s, or automatically in Phase 9 (`AtOrBelow800Feet`) or Phase 10 (`TouchDown`) (`FwsFlightPhases.ts:373-412`). Hides when: entering Phase 11 (`AtOrBelowEightyKnots`, rollout below ~80 kt) or phases 1..7, 12 (`FwsMemos.ts:636`).

| Item | Code | Blue text | Green text | Green when | FBW citation | FCOM citation |
|---|---|---|---|---|---|---|
| LDG Title | 000002001 | — | ` \x1b<7m\x1b4mLDG\x1bm` | Always green when memo displayed | fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/index.ts:47 | fcom/text/p2636.txt:7 |
| SEAT BELTS | 000002002 (blue) / 000002003 (green) | `   \x1b<5m-SEAT BELTS ....ON` | `   \x1b<3m-SEAT BELTS ON` | `L:A32NX_NO_SMOKING_MEMO == 1` and `A:CABIN SEATBELTS ALERT SWITCH == 1` | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:640 | figure only (p2636) |
| LDG GEAR | 000002006 (blue) / 000002007 (green) | `   \x1b<5m-LDG GEAR ....DOWN` | `   \x1b<3m-LDG GEAR DOWN` | `this.fws.isAllGearDownlocked` is true | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:645 | figure only (p2636) |
| GND SPLRs | 000002008 (blue) / 000002009 (green) | `   \x1b<5m-GND SPLRs ....ARM` | `   \x1b<3m-GND SPLRs ARM` | `this.fws.spoilersArmed.get()` is true | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:646 | figure only (p2636) |
| FLAPS | 000002010 (blue) / 000002011 (green) | `   \x1b<5m-FLAPS ........LDG` | `   \x1b<3m-FLAPS : LDG` | `L:A380X_FM_LANDING_CONF3 == 0` and `L:A32NX_FLAPS_HANDLE_INDEX == 4` (CONF FULL), or `L:A380X_FM_LANDING_CONF3 == 1` and `L:A32NX_FLAPS_HANDLE_INDEX == 3` (CONF 3) | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:647 | figure only (p2636) |

## 5. Other memos
| Code | Text, as written | Shown when | Colour | Column / display | FBW citation | FCOM citation |
|---|---|---|---|---|---|---|
| 210000001 | `\x1b<3mHI ALT AIRPORT` | `this.fws.highLandingFieldElevation` is true; inhibited in phases [3, 4, 5, 6, 7, 9, 10] | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:31 | fcom/text/p2632.txt:35 |
| 271000001 | `\x1b<3mGND SPLRs ARMED` | `this.fws.spoilersArmed` is true; inhibited if T.O or LDG memo active | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:39 | fcom/text/p2632.txt:35 |
| 280000001 | `\x1b<3mCROSSFEED OPEN` | `this.fws.crossFeedOpenMemo` is true; inhibited in phases [3, 4, 5, 6, 7] | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:47 | fcom/text/p2632.txt:35 |
| 280000003 | `\x1b<3mDEFUEL IN PROGRESS` | `this.fws.defuelInProgress` is true; inhibited in phases [3..10] | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:55 | fcom/text/p2632.txt:35 |
| 280000009 | `\x1b<3mREFUEL IN PROGRESS` | `this.fws.refuelInProgress` is true; inhibited in phases [3..10] | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:63 | fcom/text/p2632.txt:35 |
| 280000010 | `\x1b<3mREFUEL PNL DOOR OPEN` | `this.fws.refuelPanelOpen` is true and no engine running; inhibited in phases [3..10] | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:71 | fcom/text/p2632.txt:35 |
| 280000011 | `\x1b<3mREFUEL PNL DOOR OPEN` | `this.fws.refuelPanelOpen` is true and at least one engine running; inhibited in phases [3..10] | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:74 | fcom/text/p2632.txt:35 |
| 280000013 | `\x1b<4mCROSSFEED OPEN` | `this.fws.crossFeedOpenMemo` is true during T.O or GA; inhibited in phases [1, 2, 8, 9, 10, 11, 12] | Amber | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:79 | fcom/text/p2632.txt:35 |
| 300000001 | `\x1b<3mENG A-ICE` | Any engine anti-ice active (`this.fws.eng1..4AntiIce`) | Green | EWD right, PFD (`pfdMemoDisplay`) | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:87 | fcom/text/p2632.txt:35 |
| 300000002 | `\x1b<3mWING A-ICE` | `this.fws.wingAntiIce` is active | Green | EWD right, PFD (`pfdMemoDisplay`) | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:101 | fcom/text/p2632.txt:35 |
| 300000003 | `\x1b<3mICE NOT DETECTED` | `this.fws.iceNotDetTimer2Status && !this.fws.aircraftOnGround`; inhibited in phases [1, 2, 3, 4, 8, 9, 10] | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:109 | fcom/text/p2632.txt:35 |
| 000017001 | `\x1b<3mAPU AVAIL` | `this.fws.apuAvail && !this.fws.apuBleedValveOpen` | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:124 | fcom/text/p2632.txt:35 |
| 000018001 | `\x1b<3mAPU BLEED` | `this.fws.apuAvail && this.fws.apuBleedValveOpen` | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:136 | fcom/text/p2632.txt:35 |
| 000029001 | `\x1b<3mSWITCHG PNL` | `this.fws.ndXfrKnob !== 1` (ND transfer knob not in normal position) | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:148 | fcom/text/p2632.txt:35 |
| 230000001 | `\x1b<3mCAPT ON RMP 3` | `rmp1Off && !rmp3Off && !rmp2Off` | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:156 | fcom/text/p2632.txt:35 |
| 220000001 | `\x1b<2mAP OFF` | `this.fws.autoPilotOffShowMemo` is true | Red | EWD right, PFD (`pfdMemoDisplay`) | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:170 | fcom/text/p2593.txt:18 |
| 220000002 | `\x1b<4mA/THR OFF` | `this.fws.autoThrustOffVoluntary` is true | Amber | EWD right, PFD (`pfdMemoDisplay`) | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:178 | fcom/text/p2594.txt:7 |
| 221000001 | `\x1b<3mFMS SWTG` | `this.fws.fmsSwitchingNotNorm` is true | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:186 | fcom/text/p2632.txt:35 |
| 221000002 | `\x1b<4mDEST EFOB` | `this.fws.fmsDestEfob` is true | Amber | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:194 | fcom/text/p2632.txt:35 |
| 230000002 | `\x1b<3mF/O ON RMP 3` | `rmp2Off && !rmp3Off && !rmp1Off` | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:202 | fcom/text/p2632.txt:35 |
| 230000003 | `\x1b<3mCAPT+F/O ON RMP 3` | `rmp1Off && rmp2Off && !rmp3Off` | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:214 | fcom/text/p2632.txt:35 |
| 230000009 | `\x1b<3mRMP 1+2+3 OFF` | `rmp1Off && rmp2Off && rmp3Off` | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:226 | fcom/text/p2632.txt:35 |
| 230000010 | `\x1b<3mRMP 1+3 OFF` | `rmp1Off && rmp3Off && !rmp2Off` | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:238 | fcom/text/p2632.txt:35 |
| 230000011 | `\x1b<3mRMP 2+3 OFF` | `rmp2Off && rmp3Off && !rmp1Off` | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:250 | fcom/text/p2632.txt:35 |
| 230000012 | `\x1b<3mRMP 3 OFF` | `rmp3Off && !rmp1Off && !rmp2Off` | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:262 | fcom/text/p2632.txt:35 |
| 230000015 | `\x1b<3mVHF VOICE` | `this.fws.voiceVhf3` is true; inhibited in phases [3, 4, 5, 7, 8] | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:274 | fcom/text/p2632.txt:35 |
| 241000001 | `\x1b<4mELEC EXT PWR` | `this.fws.extPwrConnected` and > 1 engine running; inhibited in phases [3..8] | Amber | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:285 | fcom/text/p2632.txt:35 |
| 241000002 | `\x1b<3mELEC EXT PWR` | `this.fws.extPwrConnected` and <= 1 engine running; inhibited in phases [3..8] | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:297 | fcom/text/p2632.txt:35 |
| 242000001 | `\x1b<4mRAT OUT` | `this.fws.ratDeployed > 0` in phases 1, 2, 11, 12 | Amber | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:305 | fcom/text/p2632.txt:35 |
| 242000002 | `\x1b<3mRAT OUT` | `this.fws.ratDeployed > 0` in phases 3..10 | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:306 | fcom/text/p2632.txt:35 |
| 290000001 | `\x1b<3mG ELEC PMP A CTL` | `this.fws.greenAPumpOn` is true | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:313 | fcom/text/p2632.txt:35 |
| 290000002 | `\x1b<3mG ELEC PMP B CTL` | `this.fws.greenBPumpOn` is true | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:321 | fcom/text/p2632.txt:35 |
| 290000003 | `\x1b<3mY ELEC PMP A CTL` | `this.fws.yellowAPumpOn` is true | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:329 | fcom/text/p2632.txt:35 |
| 290000004 | `\x1b<3mY ELEC PMP B CTL` | `this.fws.yellowBPumpOn` is true | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:337 | fcom/text/p2632.txt:35 |
| 314000001 | `\x1b<6mT.O INHIBIT` | `this.fws.showTakeoffInhibit` is true (phases 3..7 without RCL override, confirmed 3 s) | Magenta | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:352 | fcom/text/p2594.txt:24 |
| 314000002 | `\x1b<6mLDG INHIBIT` | `this.fws.showLandingInhibit` is true (phases 9..10 without RCL override, confirmed 3 s) | Magenta | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:360 | fcom/text/p2594.txt:24 |
| 320000001 | `\x1b<4mAUTO BRK OFF` | `this.fws.autoBrakeOffMemoAndAudio` is true (emitted for 9 s on autobrake deactivation) | Amber | EWD right, PFD (`pfdMemoDisplay`) | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:368 | fcom/text/p2632.txt:35 |
| 322000001 | `\x1b<4mN/W STEER DISC` | `this.fws.nwSteeringDisc` and > 1 engine running; inhibited in phases [3, 4, 5, 7, 8, 9, 10] | Amber | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:377 | fcom/text/p2632.txt:35 |
| 322000002 | `\x1b<3mN/W STEER DISC` | `this.fws.nwSteeringDisc` and <= 1 engine running; inhibited in phases [3, 4, 5, 7, 8, 9, 10] | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:389 | fcom/text/p2632.txt:35 |
| 320000002 | `\x1b<3mPARK BRK ON` | `this.fws.parkBrakeSet` is true; inhibited in phases [3..10] | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:397 | fcom/text/p2632.txt:35 |
| 333000001 | `\x1b<3mSTROBE LT OFF` | `this.fws.strobeLightsOn === 2` (AUTO/OFF) and `flightPhase === 8`; inhibited in all other phases | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:405 | fcom/text/p2632.txt:35 |
| 335000001 | `\x1b<3mSEAT BELTS` | `this.fws.seatBelt` is true; inhibited if T.O or LDG memo active | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:417 | fcom/text/p2632.txt:35 |
| 335000003 | `\x1b<3mNO MOBILE` | `this.fws.noMobileSwitchPosition === 0` | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:425 | fcom/text/p2632.txt:35 |
| 340000001 | `\x1b<3mTRUE NORTH REF` | `this.fws.trueNorthRef` is true | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:433 | fcom/text/p2632.txt:35 |
| 340003001..340003008 | `\x1b<3mIR IN ALIGN > 7 MN` .. `\x1b<4mIR IN ALIGN 4 MN` | `adirsRemainingAlignTime >= 240` and all 3 IR aligning; amber if any engine running, green if not; inhibited in phases [3..10] | Green / Amber | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:441 | fcom/text/p2632.txt:35 |
| 340003101..340003108 | `\x1b<3mIR IN ALIGN 3 MN` .. `\x1b<4mIR IN ALIGN` | `0 < adirsRemainingAlignTime < 240` and all 3 IR aligning; amber if any engine running, green if not; inhibited in phases [3..10] | Green / Amber | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:468 | fcom/text/p2632.txt:35 |
| 340068001 | `\x1b<3mADIRS SWTG` | `airKnob !== 1 || attKnob !== 1` (ADIRS switching knob not normal) | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:495 | fcom/text/p2632.txt:35 |
| 341000001 | `\x1b<3mGPWS OFF` | `this.fws.tawsGpwsOff` is true; inhibited in phases [1, 12] | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:507 | fcom/text/p2632.txt:35 |
| 341000002 | `\x1b<3mTAWS FLAP MODE OFF` | `this.fws.tawsFlapModeOff` is true; inhibited in phases [1, 12] | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:515 | fcom/text/p2632.txt:35 |
| 341000003 | `\x1b<3mTAWS G/S MODE OFF` | `this.fws.tawsGsOff` is true; inhibited in phases [1, 12] | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:523 | fcom/text/p2632.txt:35 |
| 343000001 | `\x1b<3mTCAS STBY` | `this.fws.tcasStandbyMemo` is true; inhibited in phases [1, 12] | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:532 | fcom/text/p2632.txt:35 |
| 343000002 | `\x1b<3mALT RPTG OFF` | `!this.fws.xpdrAltReporting` is true; inhibited in phases [1, 12] | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:540 | fcom/text/p2632.txt:35 |
| 343000003 | `\x1b<3mXPDR STBY` | `this.fws.xpdrStby` is true; inhibited in phases [1, 12] | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:548 | fcom/text/p2632.txt:35 |
| 350000001 | `\x1b<3mOXY PAX SYS ON` | `this.fws.paxOxyMasksDeployed` and `!aircraftOnGround && excessCabinAltitude` | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:560 | fcom/text/p2632.txt:35 |
| 350000002 | `\x1b<4mOXY PAX SYS ON` | `this.fws.paxOxyMasksDeployed` and not (airborne with excess cabin alt) | Amber | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:561 | fcom/text/p2632.txt:35 |
| 460000001 | `\x1b<3mCOMPANY MSG` | `this.fws.compMesgCount > 0`; inhibited in phases [3, 4, 5, 6, 7, 9, 10] | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:567 | fcom/text/p2632.txt:35 |
| 709000001 | `\x1b<3mIGNITION` | `this.fws.engSelectorPosition === 2` (IGN/START selected) | Green | EWD right | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:575 | fcom/text/p2632.txt:35 |
| 000006002 | [not present in EcamMemos] | Defined in `pfdMemoDisplay` list | [inferred] | PFD (`pfdMemoDisplay`) | fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/index.ts:175 | fcom/text/p2637.txt:13 |

## 6. Limitations
| Code | Text | Shown when | Where shown | FBW citation | FCOM citation |
|---|---|---|---|---|---|
| 1 | `\x1b<2mLAND ASAP` | `this.fws.landAsap` is true | SD/EWD left column `( ALL PHASES )`, and PFD (`pfd: true`) | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsLimitations.ts:31 | fcom/text/p2629.txt:13 |
| 230400001 | `\x1b<5mNO COM AVAIL` | `this.fws.allRmpFault` is true | SD/EWD left column `( ALL PHASES )` | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsLimitations.ts:37 | fcom/text/p2630.txt:18 |
| 240400002 | `\x1b<5mMAX SPEED: 310/.86` | `this.fws.directLawCondition` is true | SD/EWD left column `( ALL PHASES )`, and PFD (`pfd: true`) | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsLimitations.ts:42 | fcom/text/p2630.txt:18 |
| 240400004 | `\x1b<5mMANEUVER WITH CARE` | `this.fws.directLawCondition` is true | SD/EWD left column `( ALL PHASES )`, and PFD (`pfd: true`) | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsLimitations.ts:48 | fcom/text/p2630.txt:18 |
| 260400001 | `\x1b<5mAPU BLEED DO NOT USE` | `this.fws.fireButtonEng1` is true | SD/EWD left column `( ALL PHASES )` | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsLimitations.ts:54 | fcom/text/p2630.txt:18 |
| 270400002 | `\x1b<5mMAX SPEED: 310 KT` | Alternate law active and not ALT 1A (`altnLawCondition && !altn1ALawCondition`) | SD/EWD left column `( ALL PHASES )`, and PFD (`pfd: true`) | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsLimitations.ts:59 | fcom/text/p2630.txt:18 |
| 290400001 | `\x1b<5mSLATS SLOW` | `this.fws.allSlatSysFault` is true | SD/EWD right column `( APPR & LDG )` | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsLimitations.ts:68 | fcom/text/p2631.txt:7 |
| 290400002 | `\x1b<5mFLAPS SLOW` | `this.fws.allFlapSysFault` is true | SD/EWD right column `( APPR & LDG )` | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsLimitations.ts:72 | fcom/text/p2631.txt:7 |
| 800400002 | `\x1b<5mLDG DIST AFFECTED` | `this.fws.ldgDistAffected` is true | SD/EWD right column `( APPR & LDG )` | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsLimitations.ts:77 | fcom/text/p2637.txt:18 |
| 800400003 | `\x1b<5mLDG PERF AFFECTED` | `this.fws.ldgPerfAffected` is true | SD/EWD right column `( APPR & LDG )` | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsLimitations.ts:82 | fcom/text/p2637.txt:18 |
| 2 | `\x1b<4mLAND ANSA` | [not yet wired in FwsLimitations.ts] | Defined in `EcamLimitations` | fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/index.ts:241 | fcom/text/p2629.txt:13 |
| 210400001 | `\x1b<5mMAX FL : 100/MEA-MORA` | [not yet wired in FwsLimitations.ts] | Defined in `EcamLimitations` | fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/index.ts:242 | fcom/text/p2630.txt:18 |
| 210400003 | `\x1b<5mMAN PRESS : DO NOT USE` | [not yet wired in FwsLimitations.ts] | Defined in `EcamLimitations` | fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/index.ts:243 | fcom/text/p2630.txt:18 |
| 210400004 | `\x1b<5mAVOID HI DESCENT V/S` | [not yet wired in FwsLimitations.ts] | Defined in `EcamLimitations` | fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/index.ts:244 | fcom/text/p2630.txt:18 |
| 220400001 | `\x1b<5mNO AUTOLAND` | [not yet wired in FwsLimitations.ts] | Defined in `EcamLimitations` | fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/index.ts:245 | fcom/text/p2630.txt:18 |
| 230400001 | `\x1b<5mNO COM AVAIL` | Wired in `FwsLimitations.ts` (see row 2 above) | Defined in `EcamLimitations` | fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/index.ts:246 | fcom/text/p2630.txt:18 |
| 240400001 | `\x1b<5mGA THR : TOGA ONLY` | [not yet wired in FwsLimitations.ts] | Defined in `EcamLimitations` | fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/index.ts:247 | fcom/text/p2630.txt:18 |
| 240400003 | `\x1b<5mSPD BRK: DO NOT USE` | [not yet wired in FwsLimitations.ts] | Defined in `EcamLimitations` | fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/index.ts:249 | fcom/text/p2630.txt:18 |
| 260400002 | `\x1b<5mMAX SPEED : 250/.55` | [not yet wired in FwsLimitations.ts] | Defined in `EcamLimitations` | fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/index.ts:252 | fcom/text/p2630.txt:18 |
| 270400001 | `\x1b<5mFOR LDG : FLAP LVR 3` | [not yet wired in FwsLimitations.ts] | Defined in `EcamLimitations` | fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/index.ts:253 | fcom/text/p2631.txt:7 |
| 270400003 | `\x1b<5mUSE RUDDER WITH CARE` | [not yet wired in FwsLimitations.ts] | Defined in `EcamLimitations` | fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/index.ts:255 | fcom/text/p2630.txt:18 |
| 270400004 | `\x1b<5mFOR LDG : FLAP LVR 1` | [not yet wired in FwsLimitations.ts] | Defined in `EcamLimitations` | fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/index.ts:256 | fcom/text/p2631.txt:7 |
| 290400001 | `\x1b<5mSLATS SLOW` | Wired in `FwsLimitations.ts` (see row 7 above) | Defined in `EcamLimitations` | fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/index.ts:257 | fcom/text/p2631.txt:7 |
| 290400002 | `\x1b<5mFLAPS SLOW` | Wired in `FwsLimitations.ts` (see row 8 above) | Defined in `EcamLimitations` | fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/index.ts:258 | fcom/text/p2631.txt:7 |
| 300400001 | `\x1b<5mAVOID ICING CONDs` | [not yet wired in FwsLimitations.ts] | Defined in `EcamLimitations` | fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/index.ts:259 | fcom/text/p2630.txt:18 |
| 320400001 | `\x1b<5mMAX SPEED : 220 KT` | [not yet wired in FwsLimitations.ts] | Defined in `EcamLimitations` | fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/index.ts:260 | fcom/text/p2630.txt:18 |
| 320400002 | `\x1b<5mL/G GRVTY EXTN ONLY` | [not yet wired in FwsLimitations.ts] | Defined in `EcamLimitations` | fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/index.ts:261 | fcom/text/p2630.txt:18 |
| 320400003 | `\x1b<5mSTEER ENDUR LIMITED` | [not yet wired in FwsLimitations.ts] | Defined in `EcamLimitations` | fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/index.ts:262 | fcom/text/p2630.txt:18 |
| 320400004 | `\x1b<5mAUTO BRK:DO NOT USE` | [not yet wired in FwsLimitations.ts] | Defined in `EcamLimitations` | fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/index.ts:263 | fcom/text/p2631.txt:7 |
| 340400001 | `\x1b<5mALL SPEED : MAX 330 / M .82` | [not yet wired in FwsLimitations.ts] | Defined in `EcamLimitations` | fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/index.ts:264 | fcom/text/p2630.txt:18 |
| 700400001 | `\x1b<5mREV : SYM USE ONLY` | [not yet wired in FwsLimitations.ts] | Defined in `EcamLimitations` | fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/index.ts:265 | fcom/text/p2630.txt:18 |
| 800400001 | `\x1b<5mFUEL CONSUMPT INCRSD` | [not yet wired in FwsLimitations.ts] | Defined in `EcamLimitations` | fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/index.ts:266 | fcom/text/p2630.txt:18 |
| 800400004 | `\x1b<5mFOR GA : KEEP S/F CONF` | [not yet wired in FwsLimitations.ts] | Defined in `EcamLimitations` | fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/index.ts:269 | fcom/text/p2631.txt:7 |
| 800400005 | `\x1b<5mMAX DIFF PR : 1 PSI` | [not yet wired in FwsLimitations.ts] | Defined in `EcamLimitations` | fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/index.ts:270 | fcom/text/p2630.txt:18 |
| 800400006 | `\x1b<5mMAX SPEED : 300/.85` | [not yet wired in FwsLimitations.ts] | Defined in `EcamLimitations` | fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/index.ts:271 | fcom/text/p2630.txt:18 |
| 800400007 | `\x1b<5mMIN SPEED : GREEN DOT` | [not yet wired in FwsLimitations.ts] | Defined in `EcamLimitations` | fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/index.ts:272 | fcom/text/p2630.txt:18 |
| 800400008 | `\x1b<5mTURB SPEED:` | [not yet wired in FwsLimitations.ts] | Defined in `EcamLimitations` | fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/index.ts:273 | fcom/text/p2630.txt:18 |

## 7. SD page choice
| Item | Value | FBW citation | FCOM citation |
|---|---|---|---|
| SD Page Enum `SdPages` | `None = -1`, `Eng = 0`, `Apu = 1`, `Bleed = 2`, `Cond = 3`, `Press = 4`, `Door = 5`, `ElecAc = 6`, `ElecDc = 7`, `Fuel = 8`, `Wheel = 9`, `Hyd = 10`, `Fctl = 11`, `Cb = 12`, `Crz = 13`, `Status = 14`, `Video = 15` | fbw-aircraft/fbw-a380x/src/systems/shared/src/EcamSystemPages.ts:10-29 | fcom/text/p2675.txt:19 |
| Phase 1 & 12 SD page | `Door` (5) default | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsSystemDisplayLogic.ts:162 | fcom/text/p2675.txt:33 |
| Phase 2 SD page | `Wheel` (9) default; switches to `Fctl` (11) for 20 s if sidestick moved > 0.05 or rudder pedal moved > 0.2 | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsSystemDisplayLogic.ts:169-183 | fcom/text/p2676.txt:14 |
| Phase 3..7 SD page | `Eng` (0) | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsSystemDisplayLogic.ts:189 | fcom/text/p2676.txt:8 |
| Phase 8..11 SD page | `Wheel` (9) if landing gear extended (`GEAR TOTAL PCT EXTENDED > 0.95`) and pressure altitude < 16 000 ft; else `Crz` (13) (delayed 60 s if flaps/spoilers deployed or TO power set) | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsSystemDisplayLogic.ts:193-233 | fcom/text/p2676.txt:18 |
| Priority order | 1. ECP ALL button cycling (3 000 ms per page, 200 ms light delay); 2. Manual selection (`L:A32NX_ECAM_SD_CURRENT_PAGE_INDEX`), overridden on new failure; 3. Alert / failure page (`failPage` via `L:A32NX_ECAM_SFAIL`); 4. System overrides (ENG start 10 s, APU start 10 s, FCTL movement 20 s, STATUS normal 3 s); 5. Flight phase default (`pageWhenUnselected`) | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsSystemDisplayLogic.ts:123-247 | fcom/text/p2643.txt:12-17 |
| APU page start override | Shows `Apu` (1) while APU Master sw is ON and APU RPM <= 95 %; remains for 10 s (`APU_CONDITION_TIMER_DURATION = 10`) after RPM > 95 % | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsSystemDisplayLogic.ts:281-294 | fcom/text/p2675.txt:36-38 |
| Engine page start override | Shows `Eng` (0) when `L:XMLVAR_ENG_MODE_SEL` is CRANK (0) or IGN/START (2) with any engine not running; remains for 10 s (`ENG_CONDITION_TIMER_DURATION = 10`) after all engines running | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsSystemDisplayLogic.ts:262-279 | fcom/text/p2676.txt:8-11 |
| Flight controls check timer | 20 s (`FCTL_CONDITION_TIMER_DURATION = 20`) display of `Fctl` (11) following sidestick/rudder displacement in phase 2 | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsSystemDisplayLogic.ts:176-182 | fcom/text/p2676.txt:17 |
| Cruise condition timer | 60 s (`CRZ_CONDITION_TIMER_DURATION = 60`) delay before displaying `Crz` (13) if flaps/spoilers deployed or TO power set in phases 8..11 | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsSystemDisplayLogic.ts:219-225 | [inferred] |
| Status normal display timer | 3 s (`STS_DISPLAY_TIMER_DURATION = 3`) display of `Status` (14) when status is empty/normal, then reverts to previous page | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsSystemDisplayLogic.ts:296-312 | [inferred] |
| ALL button cycle delay | 3 000 ms (`ECAM_ALL_CYCLE_DELAY = 3000`) per page; 200 ms (`ECAM_LIGHT_DELAY_ALL = 200`) button light delay | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsSystemDisplayLogic.ts:15-16, 128 | fcom/text/p2587.txt:12 |
| ECP inputs read | `L:A32NX_BTN_ALL` (Bool), `L:A32NX_ECAM_SD_CURRENT_PAGE_INDEX` (Enum), `hEvent` 'A32NX_SD_STS_NEXT_PAGE', `hEvent` 'A32NX_SD_REQUEST_MORE', `L:A32NX_ECAM_SD_STS_NUMBER_OF_PAGES` (Number), `L:A32NX_ECAM_SD_STS_MORE_AVAILABLE` (Number) | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsSystemDisplayLogic.ts:23-65 | fcom/text/p2587.txt:12 |
| Variables written | `L:A32NX_ECAM_SD_PAGE_TO_SHOW` (Enum `SdPages`), `L:A32NX_ECAM_SD_CURRENT_PAGE_INDEX` (Enum `SdPages`), `L:A32NX_ECAM_SD_STS_PAGE_TO_SHOW` (Number), `L:A32NX_ECAM_SD_MORE_SHOWN` (Number) | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsSystemDisplayLogic.ts:79-89, 117, 245, 252 | [inferred] |

## 8. Text format
- **Line dimensions**:
  - `WD_NUM_LINES = 18` (warning display area vertical line capacity): `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/index.ts:4`
  - `WD_LINE_CHARACTERS = 41` (character width without leading checkbox and space): `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/index.ts:5`
- **ID convention** (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/index.ts:22-32`):
  - Digits 1–2: ATA chapter (`00` for T.O and LDG memos)
  - Digit 3: Sub chapter, if needed
  - Digit 4: Message category:
    - `0` for MEMOs
    - `1` for normal checklists
    - `2` for infos
    - `3` for INOP SYS
    - `4` for limitations
    - `8` for ABN sensed procedures
    - `9` for ABN non-sensed procedures
  - Digits 5–9: Sequential unique identifier within category
- **Distinct formatting escape codes** occurring in texts across lines 1–276:
  - `\x1b<2m` (Red text, e.g. `220000001: '\x1b<2mAP OFF'`, `1: '\x1b<2mLAND ASAP'`)
  - `\x1b<3m` (Green text, e.g. `000000001: '              \x1b<3mNORMAL'`, `000017001: '\x1b<3mAPU AVAIL'`)
  - `\x1b<4m` (Amber text, e.g. `220000002: '\x1b<4mA/THR OFF'`, `2: '\x1b<4mLAND ANSA'`)
  - `\x1b4m` (Underline formatting on, e.g. `000001001: ' \x1b<7m\x1b4mT.O\x1bm'`)
  - `\x1b<5m` (Blue text, e.g. `000001002: '   \x1b<5m-SEAT BELTS ....ON'`, `210400001: '\x1b<5mMAX FL : 100/MEA-MORA'`)
  - `\x1b<6m` (Magenta text, e.g. `314000001: '\x1b<6mT.O INHIBIT'`, `314000002: '\x1b<6mLDG INHIBIT'`)
  - `\x1b<7m` (White / title formatting, e.g. `000001001: ' \x1b<7m\x1b4mT.O\x1bm'`)
  - `\x1bm` (Reset formatting / underline off, e.g. `\x1bm` at end of title lines)
  - `\xa0` (Non-breaking space character, used for fixed visual indentation in multi-line INFO messages: `MSG/index.ts:227, 230`)

## 9. Outputs
| Variable | Values | Written in | Citation |
|---|---|---|---|
| `this.fws.flightPhase` | Enum `FwcFlightPhase` (1..12) | `FwsFlightPhases.ts` | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts:316, 329, 345 |
| `L:A32NX_FWC_TOMEMO` | `Bool` (0 or 1) | `FwsFlightPhases.ts` | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts:365 |
| `L:A32NX_FWC_LDGMEMO` | `Bool` (0 or 1) | `FwsFlightPhases.ts` | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts:413 |
| `L:A32NX_FWS_TO_CONFIG_TEST` | `boolean` (0 or 1) | `FwsCore.ts` | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsCore.ts:2939 |
| `L:A32NX_TO_CONFIG_NORMAL` | `bool` (0 or 1) | `FwsCore.ts` | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsCore.ts:2519 |
| `L:A32NX_ECAM_SD_PAGE_TO_SHOW` | Enum `SdPages` (-1..15) | `FwsSystemDisplayLogic.ts` | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsSystemDisplayLogic.ts:252 |
| `L:A32NX_ECAM_SD_CURRENT_PAGE_INDEX` | Enum `SdPages` (-1..15) | `FwsSystemDisplayLogic.ts` | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsSystemDisplayLogic.ts:117, 245, 298 |
| `L:A32NX_ECAM_SD_STS_PAGE_TO_SHOW` | `Number` (0, 1, ...) | `FwsSystemDisplayLogic.ts` | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsSystemDisplayLogic.ts:79, 81, 88 |
| `L:A32NX_ECAM_SD_MORE_SHOWN` | `Number` (0 or 1) | `FwsSystemDisplayLogic.ts` | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsSystemDisplayLogic.ts:80, 89 |
| `L:A32NX_ECAM_FAILURE_ACTIVE` | `Bool` (0 or 1) | `FwsCore.ts` | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsCore.ts:5961 |
| `L:A32NX_ECAM_SFAIL` | `number` (-1 or SD page index) | `FwsCore.ts` | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsCore.ts:5964, 5978 |
| `this.fws.debugDataToOis[0].value` | String representation of current flight phase ('1'..'12') | `FwsCore.ts` | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsCore.ts:6194 |
| `this.fws.ewdMessageLinesLeft` | Array of 18 `Subject<string>` lines (T.O and LDG memo item codes) | `FwsCore.ts` | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsCore.ts:5988 |
| `this.fws.ewdMessageLinesRight` | Array of 18 `Subject<string>` lines (right column EWD memo codes) | `FwsCore.ts` | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsCore.ts:5990 |
| `this.fws.pfdMemoLines` | Array of `Subject<string>` lines (PFD memo codes filtered by `pfdMemoDisplay`) | `FwsCore.ts` | fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsCore.ts:6001 |

## 10. FBW and FCOM differ
| Item | FBW (citation) | FCOM (citation) | Note |
|---|---|---|---|
| Phase 7 thrust reduction transition | Transitions directly from phase 7 to phase 8 if radio height > 800 ft (`fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts:301-305`) | Phase 7 changes to 9 on thrust reduction, then 9 to 8 crossing 1 500 ft (`fcom/text/p2597.txt:10-13`) | FBW requires `!hAbv800` (radio height <= 800 ft) for `phase89Cond`; FCOM transitions through phase 9 whenever thrust is reduced in phase 7 |
| T.O memo engine start trigger | Starts 2 min confirm timer only after all 4 engines are running (`fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts:356-361`) | Two minutes after third engine starts (`fcom/text/p2635.txt:10`) | FBW checks `engine1Running && engine2Running && engine3Running && engine4Running` for 120 s |
| LDG memo RA fail trigger | Displays only when gear downlocked confirmed 10 s (`fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts:399-406`) | Gear downlocked or flaps in landing configuration (`fcom/text/p2636.txt:9-10`) | FBW does not check flaps configuration upon all radio altimeters failure |
| SD page priority: Advisories | No automatic advisory SD page display logic implemented (`fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsSystemDisplayLogic.ts:145-247`) | Advisory SD page is priority 3, above flight phase (`fcom/text/p2643.txt:15`) | FBW omits advisory SD callup |
| SD page priority: Manual vs Alert | New alert/failure clears manual selection and forces failure page (`fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsSystemDisplayLogic.ts:241-246`) | Manually selected page has highest priority (`fcom/text/p2643.txt:13`, `fcom/text/p2675.txt:29`) | FBW gives newly triggered failure priority over manual selection |
| Cruise SD page transition | In phases 8..11, Wheel page shown if gear extended & pressure alt < 16 000 ft; else 60 s delay if flaps/spoilers deployed or TO power, then CRZ (`fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsSystemDisplayLogic.ts:208-233`) | At 1 500 ft AGL or thrust reduction until gear extension (`fcom/text/p2676.txt:18-20`) | FBW adds 16 000 ft altitude check, flaps/spoilers check, and 60 s timer |
| Engine 4 TLA logic typo in FBW | `eng4TLAFullPwr = eng3TLA > 43.3` (`fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts:241`) and duplicated TLA:3 in `FwsSystemDisplayLogic.ts:199` | [inferred] Each engine evaluated independently | Bug in FBW upstream: checks engine 3 TLA instead of engine 4 |
| CABIN READY memo item | Defined as code `230000004` in `MSG/index.ts:72`, but not wired into `ewdToLdgMemos` (`fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts:599-663`) | Optionally displayed in T.O memo, LDG memo, and checklists (`fcom/text/p1719.txt:12`, `fcom/text/p2635.txt:8`, `fcom/text/p2636.txt:7`) | FBW does not include CABIN READY in left-column takeoff or landing memos |

## Extra findings
- In `FwsFlightPhases.ts:241`, there is an upstream bug where `eng4TLAFullPwr` is evaluated against `eng3TLA` rather than `eng4TLA` (`const eng4TLAFullPwr = eng3TLA > 43.3;`).
- In `FwsSystemDisplayLogic.ts:198-201`, `SimVar.GetSimVarValue('L:A32NX_AUTOTHRUST_TLA:3', 'number')` is duplicated twice in the `Math.max` check for `ToPowerSet`, omitting engine 4.
- In `FwsFlightPhases.ts:24-27`, FBW includes an altitude alert monitor (`_updateAltitudeWarning`) within `FwsFlightPhases`, triggering C-chord aural warnings based on FCU/constraint altitude deviations.
- In `FwsLimitations.ts`, only 10 limitations are actively wired up into the dictionary from `FwsLimitations.ts:30-85`, while `EcamLimitations` in `MSG/index.ts:240-274` defines 34 limitation strings.

## Commands used
1. `sed -n '1,50p' fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts`
2. `sed -n '51,150p' fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts`
3. `sed -n '151,260p' fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts`
4. `sed -n '261,380p' fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts`
5. `sed -n '381,532p' fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts`
6. `sed -n '1420,1540p' fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsCore.ts`
7. `sed -n '1541,1650p' fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsCore.ts`
8. `rg -n 'flightPhaseInhibitOverrideNode' fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsCore.ts`
9. `sed -n '2930,2980p' fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsCore.ts`
10. `rg -n 'flightPhase' fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsCore.ts`
11. `sed -n '1,100p' fcom/reports/012-fcom-ecam-wd.md`
12. `sed -n '1,50p' fcom/text/p2596.txt`
13. `sed -n '1,50p' fcom/text/p2597.txt`
14. `rg -n 'takeoff|toMemo|Takeoff|ldgMemo|LandingMemo|landing' fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts`
15. `sed -n '590,684p' fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts`
16. `sed -n '1,120p' fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/index.ts`
17. `sed -n '121,276p' fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/index.ts`
18. `rg -n 'toConfigNormal' fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsCore.ts`
19. `sed -n '5410,5440p' fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsCore.ts`
20. `sed -n '25,120p' fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts`
21. `sed -n '121,220p' fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts`
22. `sed -n '221,340p' fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts`
23. `sed -n '341,460p' fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts`
24. `sed -n '461,595p' fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsMemos.ts`
25. `cat fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsLimitations.ts`
26. `sed -n '1,120p' fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsSystemDisplayLogic.ts`
27. `sed -n '121,230p' fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsSystemDisplayLogic.ts`
28. `sed -n '231,329p' fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsSystemDisplayLogic.ts`
29. `rg --no-ignore 'enum SdPages' fbw-aircraft/fbw-a380x/`
30. `sed -n '1,40p' fbw-aircraft/fbw-a380x/src/systems/shared/src/EcamSystemPages.ts`
31. `sed -n '25,45p' fcom/text/p2675.txt`
32. `sed -n '1,35p' fcom/text/p2676.txt`
33. `sed -n '10,25p' fcom/text/p2643.txt`
34. `sed -n '1,276p' fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/index.ts | rg -o '\\x1b[^a-zA-Z]*[a-zA-Z]' | sort | uniq`
35. `rg -n 'ewdMemos' fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/`
36. `sed -n '5850,5900p' fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsCore.ts`
37. `sed -n '5901,5950p' fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsCore.ts`
38. `sed -n '5951,6020p' fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsCore.ts`

## Could not do / open issues
- None. All requested files (`FwsFlightPhases.ts`, `FwsMemos.ts`, `FwsSystemDisplayLogic.ts`, `FwsLimitations.ts`, `MSG/index.ts:1-276`, `FwsCore.ts` relevant sections) and FCOM reference texts were read, compared, and cited completely within the strict command and safety rules.

