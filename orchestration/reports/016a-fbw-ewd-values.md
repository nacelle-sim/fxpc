# 016a — FBW's EWD values, compared with the FCOM
(brief 016a rev 1, Gemini 3.8 Flash (High), 2026-10-22, upstream 0a808f087932b8c46a022b9d98d35f04151a12a4)

## 1. Inputs
| Element (file) | Variable, as written | Kind | Unit / encoding | Citation |
|---|---|---|---|---|
| `EwdSimvarPublisher.tsx` | `L:A32NX_ENGINE_STATE:#index#` | SimVar (L:var) | Enum (0..4: OFF, ON, STARTING, RESTARTING, SHUTTING) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/shared/EwdSimvarPublisher.tsx:78` |
| `EwdSimvarPublisher.tsx` | `L:A32NX_ENGINE_EGT:#index#` | SimVar (L:var) | Number (°C) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/shared/EwdSimvarPublisher.tsx:79` |
| `EwdSimvarPublisher.tsx` | `L:A32NX_ENGINE_N1:#index#` | SimVar (L:var) | Number (% N1) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/shared/EwdSimvarPublisher.tsx:80` |
| `EwdSimvarPublisher.tsx` | `L:A32NX_AUTOTHRUST_N1_COMMANDED:#index#` | SimVar (L:var) | Number (% N1) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/shared/EwdSimvarPublisher.tsx:83` |
| `EwdSimvarPublisher.tsx` | `L:A32NX_AUTOTHRUST_TLA_N1:#index#` | SimVar (L:var) | Number (% N1) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/shared/EwdSimvarPublisher.tsx:87` |
| `EwdSimvarPublisher.tsx` | `L:A32NX_AUTOTHRUST_TLA:#index#` | SimVar (L:var) | Number (degrees / mode) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/shared/EwdSimvarPublisher.tsx:89` |
| `EwdSimvarPublisher.tsx` | `L:A32NX_REVERSER_#index#_DEPLOYING` | SimVar (L:var) | Bool | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/shared/EwdSimvarPublisher.tsx:90` |
| `EwdSimvarPublisher.tsx` | `L:A32NX_REVERSER_#index#_DEPLOYED` | SimVar (L:var) | Bool | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/shared/EwdSimvarPublisher.tsx:91` |
| `EwdSimvarPublisher.tsx` | `L:A32NX_AUTOTHRUST_REVERSE:#index#` | SimVar (L:var) | Bool | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/shared/EwdSimvarPublisher.tsx:92` |
| `EwdSimvarPublisher.tsx` | `A:ENG ANTI ICE:#index#` | SimVar (A:var) | Bool | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/shared/EwdSimvarPublisher.tsx:93` |
| `EwdSimvarPublisher.tsx` | `A:STRUCTURAL DEICE SWITCH` | SimVar (A:var) | Bool | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/shared/EwdSimvarPublisher.tsx:94` |
| `EwdSimvarPublisher.tsx` | `L:XMLVAR_ENG_MODE_SEL` | SimVar (L:var) | Enum (0: CRANK, 1: NORM, 2: IGN/START) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/shared/EwdSimvarPublisher.tsx:95` |
| `EwdSimvarPublisher.tsx` | `L:A32NX_AUTOTHRUST_STATUS` | SimVar (L:var) | Enum (0: Disengaged, 1: Armed, 2: Active) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/shared/EwdSimvarPublisher.tsx:96` |
| `EwdSimvarPublisher.tsx` | `L:A32NX_AUTOTHRUST_THRUST_LIMIT_TYPE` | SimVar (L:var) | Number (enum 0..5: NONE, CLB, MCT, FLX, TOGA, MREV) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/shared/EwdSimvarPublisher.tsx:97` |
| `EwdSimvarPublisher.tsx` | `L:A32NX_AUTOTHRUST_THRUST_LIMIT` | SimVar (L:var) | Number (% N1) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/shared/EwdSimvarPublisher.tsx:98` |
| `EwdSimvarPublisher.tsx` | `L:A32NX_AUTOTHRUST_THRUST_LIMIT_IDLE` | SimVar (L:var) | Number (% N1) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/shared/EwdSimvarPublisher.tsx:99` |
| `EwdSimvarPublisher.tsx` | `L:A32NX_AUTOTHRUST_THRUST_LIMIT_TOGA` | SimVar (L:var) | Number (% N1) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/shared/EwdSimvarPublisher.tsx:100` |
| `EwdSimvarPublisher.tsx` | `L:A32NX_AUTOTHRUST_THRUST_LIMIT_REV` | SimVar (L:var) | Number (% N1, negative) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/shared/EwdSimvarPublisher.tsx:101` |
| `EwdSimvarPublisher.tsx` | `L:A32NX_ADIRS_ADR_1_STATIC_AIR_TEMPERATURE` | SimVar (L:var) | Number (raw ARINC 429 SAT register, °C) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/shared/EwdSimvarPublisher.tsx:102` |
| `EwdSimvarPublisher.tsx` | `L:A32NX_ENGINE_IDLE_N1` | SimVar (L:var) | Number (% N1) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/shared/EwdSimvarPublisher.tsx:103` |
| `EwdSimvarPublisher.tsx` | `L:A32NX_AIRLINER_TO_FLEX_TEMP` | SimVar (L:var) | Number (°C) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/shared/EwdSimvarPublisher.tsx:104` |
| `EwdSimvarPublisher.tsx` | `L:A32NX_AUTOTHRUST_THRUST_LEVER_WARNING_TOGA` | SimVar (L:var) | Bool | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/shared/EwdSimvarPublisher.tsx:105` |
| `EwdSimvarPublisher.tsx` | `L:A32NX_COND_CPIOM_B1_AGS_DISCRETE_WORD` | SimVar (L:var) | Number (raw ARINC 429 discrete word) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/shared/EwdSimvarPublisher.tsx:106` |
| `EwdSimvarPublisher.tsx` | `L:A32NX_COND_CPIOM_B2_AGS_DISCRETE_WORD` | SimVar (L:var) | Number (raw ARINC 429 discrete word) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/shared/EwdSimvarPublisher.tsx:107` |
| `EwdSimvarPublisher.tsx` | `L:A32NX_COND_CPIOM_B3_AGS_DISCRETE_WORD` | SimVar (L:var) | Number (raw ARINC 429 discrete word) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/shared/EwdSimvarPublisher.tsx:108` |
| `EwdSimvarPublisher.tsx` | `L:A32NX_COND_CPIOM_B4_AGS_DISCRETE_WORD` | SimVar (L:var) | Number (raw ARINC 429 discrete word) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/shared/EwdSimvarPublisher.tsx:109` |
| `EwdSimvarPublisher.tsx` | `L:A32NX_FWC_FLIGHT_PHASE` | SimVar (L:var) | Enum (1..12) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/shared/EwdSimvarPublisher.tsx:110` |
| `EwdSimvarPublisher.tsx` | `L:A32NX_EWD_LOWER_LEFT_LINE_#index#` | SimVar (L:var) | Number (indexed 1..10, memo ID) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/shared/EwdSimvarPublisher.tsx:111` |
| `EwdSimvarPublisher.tsx` | `L:A32NX_EWD_LOWER_RIGHT_LINE_#index#` | SimVar (L:var) | Number (indexed 1..10, memo ID) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/shared/EwdSimvarPublisher.tsx:112` |
| `EwdSimvarPublisher.tsx` | `L:A32NX_LGCIU_#index#_NOSE_GEAR_COMPRESSED` | SimVar (L:var) | Bool (indexed 1..2) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/shared/EwdSimvarPublisher.tsx:115` |
| `EwdSimvarPublisher.tsx` | `L:A32NX_FIRE_BUTTON_ENG#index#` | SimVar (L:var) | Bool (indexed 1..4) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/shared/EwdSimvarPublisher.tsx:117` |
| `EwdSimvarPublisher.tsx` | `L:A32NX_FWS1_IS_HEALTHY` | SimVar (L:var) | Bool | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/shared/EwdSimvarPublisher.tsx:118` |
| `EwdSimvarPublisher.tsx` | `L:A32NX_FWS2_IS_HEALTHY` | SimVar (L:var) | Bool | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/shared/EwdSimvarPublisher.tsx:119` |
| `EwdSimvarPublisher.tsx` | `L:A32NX_AFDX_3_3_REACHABLE` | SimVar (L:var) | Bool | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/shared/EwdSimvarPublisher.tsx:120` |
| `EwdSimvarPublisher.tsx` | `L:A32NX_AFDX_13_13_REACHABLE` | SimVar (L:var) | Bool | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/shared/EwdSimvarPublisher.tsx:121` |
| `EwdSimvarPublisher.tsx` | `L:A32NX_AFDX_4_3_REACHABLE` | SimVar (L:var) | Bool | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/shared/EwdSimvarPublisher.tsx:122` |
| `EwdSimvarPublisher.tsx` | `L:A32NX_AFDX_14_13_REACHABLE` | SimVar (L:var) | Bool | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/shared/EwdSimvarPublisher.tsx:123` |
| `ArincValueProvider.ts` | `satRaw` | Bus event | Number (raw register) → published as `sat` (`Arinc429Register`) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/shared/ArincValueProvider.ts:35-37` |
| `ArincValueProvider.ts` | `cpiomB1AgsDiscreteRaw` .. `cpiomB4AgsDiscreteRaw` | Bus event | Number (raw word) → published as `cpiomBAgsDiscrete` (`Arinc429WordData`) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/shared/ArincValueProvider.ts:40-70` |
| `EWD.tsx` | `engine_state_1` .. `4` | Bus topic (`EwdSimvars`) | Number (enum 0..4) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/EWD.tsx:39-42` |
| `EWD.tsx` | `thrust_reverse_2`, `3` | Bus topic (`EwdSimvars`) | Bool | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/EWD.tsx:46-47` |
| `EWD.tsx` | `eng_selector_position` | Bus topic (`EwdSimvars`) | Number (enum 0..2) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/EWD.tsx:52` |
| `EWD.tsx` | `fws_show_normal_checklists` | Bus topic (`FwsEvents`) | Bool | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/EWD.tsx:71` |
| `EWD.tsx` | `fws_show_abn_sensed` | Bus topic (`FwsEvents`) | Bool | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/EWD.tsx:84` |
| `EWD.tsx` | `fws_show_abn_non_sensed` | Bus topic (`FwsEvents`) | Bool | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/EWD.tsx:92` |
| `EWD.tsx` | `fws_normal_attention_getter_eng` | Bus topic (`FwsEvents`) | boolean[4] | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/EWD.tsx:106` |
| `EWD.tsx` | `fws_abnormal_primary_engine_parameters_attention_getter` | Bus topic (`FwsEvents`) | boolean[4] | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/EWD.tsx:111` |
| `EWD.tsx` | `engine_fire_pb_1` .. `4` | Bus topic (`EwdSimvars`) | Bool | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/EWD.tsx:117-120` |
| `EWD.tsx` | `fws_show_failure_pending` | Bus topic (`FwsEvents`) | Bool | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/EWD.tsx:132` |
| `EWD.tsx` | `fws_show_sts_indication` | Bus topic (`FwsEvents`) | Bool | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/EWD.tsx:141` |
| `EWD.tsx` | `fws_show_adv_indication` | Bus topic (`FwsEvents`) | Bool | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/EWD.tsx:147` |
| `EWD.tsx` | `fg.athr.mode` | Bus topic (`FGVars`) | AutoThrustMode (enum 0..14) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/EWD.tsx:154` |
| `EWD.tsx` | `fg.athr.message` | Bus topic (`FGVars`) | AutoThrustModeMessage (enum 0..5) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/EWD.tsx:161` |
| `EWD.tsx` | `fws_deferred_procedures` | Bus topic (`FwsEvents`) | Array | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/EWD.tsx:175` |
| `EWD.tsx` | `fws1_is_healthy`, `fws2_is_healthy`, `afdx_3_3_reachable`, `afdx_13_13_reachable`, `afdx_4_3_reachable`, `afdx_14_13_reachable` | Bus topic (`EwdSimvars`) | Bool | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/EWD.tsx:443-449` |
| `EWD.tsx` | `cpiom_a_available_1..4` .. `cpiom_g_available_1..4` | Bus topic (`CpiomData`) | Bool | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/EWD.tsx:513-584` |
| `ThrustGauge.tsx` | `n1_${props.engine}` | Bus topic (`EwdSimvars`) | Number (% N1, precision 2) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:40` |
| `ThrustGauge.tsx` | `engine_state_${props.engine}` | Bus topic (`EwdSimvars`) | Number (enum 0..4) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:45` |
| `ThrustGauge.tsx` | `throttle_position_n1_${props.engine}` | Bus topic (`EwdSimvars`) | Number (% N1, precision 2) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:50` |
| `ThrustGauge.tsx` | `n1_commanded_${props.engine}` | Bus topic (`EwdSimvars`) | Number (% N1, precision 2) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:55` |
| `ThrustGauge.tsx` | `autothrustStatus` | Bus topic (`EwdSimvars`) | Number (enum 0..2) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:60` |
| `ThrustGauge.tsx` | `thrust_limit_idle` | Bus topic (`EwdSimvars`) | Number (% N1) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:64` |
| `ThrustGauge.tsx` | `thrust_limit_toga` | Bus topic (`EwdSimvars`) | Number (% N1) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:65` |
| `ThrustGauge.tsx` | `thrust_limit_rev` | Bus topic (`EwdSimvars`) | Number (% N1, negative) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:66` |
| `ThrustGauge.tsx` | `cpiomBAgsDiscrete` | ARINC bus topic | Arinc429WordData (bits 13, 14: pack bleeds) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:68, 92, 221` |
| `ThrustGauge.tsx` | `reverser_deploying_${props.engine}` | Bus topic (`EwdSimvars`) | Bool | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:71` |
| `ThrustGauge.tsx` | `reverser_deployed_${props.engine}` | Bus topic (`EwdSimvars`) | Bool | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:74` |
| `ThrustGauge.tsx` | `thrust_reverse_${props.engine}` | Bus topic (`EwdSimvars`) | Bool | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:79` |
| `ThrustGauge.tsx` | `adr_computed_airspeed_1`, `2`, `3` | ADR bus events | Arinc429WordData (knots CAS) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:177-179` |
| `N1.tsx` | `n1_${props.engine}` | Bus topic (`EwdSimvars`) | Number (% N1, precision 1) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/N1.tsx:34` |
| `N1.tsx` | `throttle_position_n1_${props.engine}` | Bus topic (`EwdSimvars`) | Number (% N1, precision 2) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/N1.tsx:39` |
| `N1.tsx` | `n1_commanded_${props.engine}` | Bus topic (`EwdSimvars`) | Number (% N1, precision 2) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/N1.tsx:44` |
| `N1.tsx` | `autothrustStatus` | Bus topic (`EwdSimvars`) | Number (enum 0..2) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/N1.tsx:49` |
| `N1.tsx` | `n1Idle` | Bus topic (`EwdSimvars`) | Number (% N1, precision 1) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/N1.tsx:53` |
| `EGT.tsx` | `throttle_position_${props.engine}` | Bus topic (`EwdSimvars`) | Number (detent index / angle) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/EGT.tsx:26` |
| `EGT.tsx` | `egt_${props.engine}` | Bus topic (`EwdSimvars`) | Number (°C, precision 1) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/EGT.tsx:31` |
| `ThrustRatingMode.tsx` | `thrust_limit_type` | Bus topic (`EwdSimvars`) | Number (enum 0..5) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustRatingMode.tsx:23` |
| `ThrustRatingMode.tsx` | `thrust_limit` | Bus topic (`EwdSimvars`) | Number (% N1) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustRatingMode.tsx:24` |
| `ThrustRatingMode.tsx` | `flex` | Bus topic (`EwdSimvars`) | Number (°C) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustRatingMode.tsx:25` |
| `ThrustRatingMode.tsx` | `sat` | ARINC bus topic | Arinc429Register (°C) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustRatingMode.tsx:26` |
| `ThrustRatingMode.tsx` | `cpiomBAgsDiscrete` | ARINC bus topic | Arinc429WordData (bits 13, 14: pack bleeds) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustRatingMode.tsx:39, 44` |
| `ThrustRatingMode.tsx` | `thrust_limit_idle` | Bus topic (`EwdSimvars`) | Number (% N1) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustRatingMode.tsx:40` |
| `ThrustRatingMode.tsx` | `thrust_limit_toga` | Bus topic (`EwdSimvars`) | Number (% N1) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustRatingMode.tsx:41` |
| `BleedSupply.tsx` | `cpiomBAgsDiscrete` | ARINC bus topic | Arinc429WordData (bits 13, 14: pack bleeds) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/BleedSupply.tsx:25, 74, 100` |
| `BleedSupply.tsx` | `nose_gear_compressed_1`, `2` | Bus topic (`EwdSimvars`) | Bool | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/BleedSupply.tsx:27, 31` |
| `BleedSupply.tsx` | `engine_state_1` .. `4` | Bus topic (`EwdSimvars`) | Number (enum 0..4) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/BleedSupply.tsx:40-43` |
| `BleedSupply.tsx` | `eng_anti_ice_1` .. `4` | Bus topic (`EwdSimvars`) | Bool | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/BleedSupply.tsx:45-48` |
| `BleedSupply.tsx` | `wing_anti_ice` | Bus topic (`EwdSimvars`) | Bool | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/BleedSupply.tsx:49` |
| `BleedSupply.tsx` | `thrust_limit_type` | Bus topic (`EwdSimvars`) | Number (enum 0..5) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/BleedSupply.tsx:50` |
| `Idle.tsx` | `n1_1` .. `4` | Bus topic (`EwdSimvars`) | Number (% N1, precision 1) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/Idle.tsx:14-17` |
| `Idle.tsx` | `fwc_flight_phase` | Bus topic (`EwdSimvars`) | Number (enum 1..12) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/Idle.tsx:20` |
| `Idle.tsx` | `autothrustStatus` | Bus topic (`EwdSimvars`) | Number (enum 0..2) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/Idle.tsx:22` |
| `Idle.tsx` | `n1Idle` | Bus topic (`EwdSimvars`) | Number (% N1, precision 1) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/Idle.tsx:24` |
| `EngineGauge.tsx` | `active`, `n1Degraded`, `normal`, `abnormal` | Component props | Subscribable<boolean> | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/EngineGauge.tsx:14-17` |
| `AttentionGetter.tsx` | `active`, `normal`, `abnormal` | Component props | Subscribable<boolean> | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/AttentionGetter.tsx:10-12` |
| `FormattedFwcText.tsx` | `message` | Component prop | Subscribable<string> \| string (ANSI string) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/FormattedFwcText.tsx:8` |
| `WdMemos.tsx` | `memo_left_1` .. `10` | Bus topic (`EwdSimvars`) | Number (message ID) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/WdMemos.tsx:30` |
| `WdMemos.tsx` | `memo_right_1` .. `10` | Bus topic (`EwdSimvars`) | Number (message ID) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/WdMemos.tsx:34` |
| `WdMemos.tsx` | `realTime` | Clock event | void (0.05 Hz update trigger) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/WdMemos.tsx:66-68` |
| `WdLimitations.tsx` | `fws_limitations_all_phases` | Bus topic (`FwsEvents`) | string[] | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/WdLimitations.tsx:24` |
| `WdLimitations.tsx` | `fws_limitations_appr_ldg` | Bus topic (`FwsEvents`) | string[] | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/WdLimitations.tsx:25` |
| `WdAbstractChecklistComponent.tsx` | `fws_active_item` | Bus topic (`FwsEvents`) | Number (active item index) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/WdAbstractChecklistComponent.tsx:37` |
| `WdAbstractChecklistComponent.tsx` | `fws_show_from_line` | Bus topic (`FwsEvents`) | Number (scroll line offset) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/WdAbstractChecklistComponent.tsx:39` |

## 2. Enumerations
| Variable | Code → meaning | Where stated | Citation |
|---|---|---|---|
| `L:A32NX_ENGINE_STATE:#index#` | 0 → OFF (engine stopped)<br>1 → ON (engine running)<br>2 → STARTING (starting up)<br>3 → RESTARTING (in flight relight)<br>4 → SHUTTING (shutting down) | `enum EngineState` | `fbw-aircraft/fbw-a380x/src/wasm/fadec_a380x/src/Fadec/EngineControl_A380X.h:87-93` |
| `L:A32NX_AUTOTHRUST_THRUST_LIMIT_TYPE` | 0 → NONE ('')<br>1 → CLB ('CLB')<br>2 → MCT ('MCT')<br>3 → FLEX ('FLX')<br>4 → TOGA ('TOGA')<br>5 → REVERSE ('MREV') | `enum class athr_thrust_limit_type` & `thrustLimitTypeArray` | `fbw-aircraft/fbw-a380x/src/wasm/fbw_a380/src/model/A380FadecComputer_types.h:147-155`; `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustRatingMode.tsx:27` |
| `L:XMLVAR_ENG_MODE_SEL` | 0 → CRANK<br>1 → NORM<br>2 → IGN/START | Model behavior template | `fbw-aircraft/fbw-a380x/src/base/flybywire-aircraft-a380-842/SimObjects/AirPlanes/FlyByWire_A380X/attachments/flybywire/Part_Interior_Cockpit/model/behaviour/legacy/Airbus.xml:723-744` |
| `L:A32NX_AUTOTHRUST_STATUS` | 0 → Disengaged / OFF<br>1 → Armed (`atEngaged && !atActive`)<br>2 → Active (`atEngaged && atActive`) | C++ logic in `FlyByWireInterface.cpp` | `fbw-aircraft/fbw-a380x/src/wasm/fbw_a380/src/FlyByWireInterface.cpp:1891-1898` |
| `L:A32NX_FWC_FLIGHT_PHASE` | 1 → ElecPwr<br>2 → FirstEngineStarted<br>3 → SecondEngineTakeOffPower<br>4 → AtOrAboveEightyKnots<br>5 → AtOrAboveV1<br>6 → LiftOff<br>7 → AtOrAbove400Feet<br>8 → AtOrAbove1500FeetTo800Feet<br>9 → AtOrBelow800Feet<br>10 → TouchDown<br>11 → AtOrBelowEightyKnots<br>12 → EnginesShutdown | `enum FwcFlightPhase` | `fbw-aircraft/fbw-a380x/src/systems/systems-host/CpiomC/FlightWarningSystem/FwsFlightPhases.ts:12-25` |
| `fg.athr.mode` | 0 → NONE, 1 → MAN_TOGA, 2 → MAN_GA_SOFT, 3 → MAN_FLEX, 4 → MAN_DTO, 5 → MAN_MCT, 6 → MAN_THR, 7 → SPEED, 8 → MACH, 9 → THR_MCT, 10 → THR_CLB, 11 → THR_LVR, 12 → THR_IDLE, 13 → A_FLOOR, 14 → TOGA_LK | `enum AutoThrustMode` | `fbw-aircraft/fbw-a380x/src/systems/shared/src/autopilot.ts:66-82` |
| `fg.athr.message` | 0 → None, 1 → ThrustLock ("THR LK"), 2 → LeverToga, 3 → LeverClb, 4 → LeverMct, 5 → LeverAsym | `enum AutoThrustModeMessage` | `fbw-aircraft/fbw-a380x/src/systems/shared/src/autopilot.ts:57-64` |
| `throttle_position_${engine}` (in EGT) | `< 3` → Sub-takeoff detent (Idle, CLB, MCT) [inferred from use]<br>`[3, 4]` → Takeoff/reverse detent (TOGA, REV) [inferred from use]<br>`< 33` → TLA angle/mode below 33 (shows amber limit tick) [inferred from use] | Code logic in `EGT.tsx` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/EGT.tsx:45, 51, 61, 91` |
| `ChecklistLineStyle` | Standard, Cyan, Green, GreenTable, Amber, White, Red, Headline, SubHeadline, CenteredSubHeadline, SeparationLine, Empty, ChecklistItem, CompletedChecklist, CompletedDeferredProcedure, DeferredProcedure, OmissionDots, LandAsap, LandAnsa, ChecklistCondition, ChecklistItemInactive | `enum ChecklistLineStyle` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/index.ts:617-639` |
| `WdSpecialLine` | 0 → ClComplete, 1 → Reset, 2 → Clear, 3 → Empty, 4 → SeparationLine | `enum WdSpecialLine` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/index.ts:827-833` |

## 3. Numbers
| Element | Quantity | FBW value (unit) | FBW citation | FCOM value | FCOM citation | Agree? |
|---|---|---|---|---|---|---|
| `ThrustGauge.tsx` | THR forward scale minimum | 0 (0 % THR) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:210` | 0 % of THR | `fcom/text/p4119.txt:25` | Yes |
| `ThrustGauge.tsx` | THR forward scale maximum | 10 (100 % THR) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:211` | 100 % of THR | `fcom/text/p4119.txt:26` | Yes |
| `ThrustGauge.tsx` | THR forward scale radius | 64 px | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:207` | [figure only] | `fcom/text/p4119.txt:23` | [inferred] |
| `ThrustGauge.tsx` | THR forward start angle | 230 deg | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:208` | [figure only] | `fcom/text/p4119.txt:23` | [inferred] |
| `ThrustGauge.tsx` | THR forward end angle | 90 deg | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:209` | [figure only] | `fcom/text/p4119.txt:23` | [inferred] |
| `ThrustGauge.tsx` | THR forward tick positions | 0, 2.5, 5, 7.5, 10 | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:316-372` | Dial with graduations | `fcom/text/p4119.txt:23-26` | Yes |
| `ThrustGauge.tsx` | THR forward tick labels displayed | 0, 5, 10 | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:325, 354, 381` | 0, 10 | `fcom/text/p4119.txt:25-26` | Yes |
| `ThrustGauge.tsx` | THR running engine idle offset | 0.042 (4.2% scale / 0.42 dial) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:97, 270` | Idle thrust lower position | `fcom/text/p4120.txt:18` | [inferred] |
| `ThrustGauge.tsx` | THR pack bleed compensation | +0.6 % N1 | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:92` | Takes bleed demand into account | `fcom/text/p4120.txt:16` | [inferred] |
| `ThrustGauge.tsx` | METOTS N1 limit | 76.5 % N1 | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:34` | [none] | [none] | [FBW only] |
| `ThrustGauge.tsx` | METOTS CAS threshold | 35 kt CAS | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:195` | [none] | [none] | [FBW only] |
| `ThrustGauge.tsx` | Forward gray sector idle value | 0.42 | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:270` | Idle thrust | `fcom/text/p4120.txt:18` | [inferred] |
| `ThrustGauge.tsx` | Forward gray sector max value | 10 (or METOTS if CAS < 35) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:195-200, 271` | TOGA thrust | `fcom/text/p4120.txt:14` | [inferred] |
| `ThrustGauge.tsx` | THR digital readout split | Integer (F26) + 1 decimal (F20) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:158-159, 258-266` | [figure only] | `fcom/text/p4119.txt:19` | [inferred] |
| `ThrustGauge.tsx` | Inactive THR arc start / end angle | 320 deg to 40 deg (radius 64 px) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:238-240` | [figure only] | `fcom/text/p4119.txt:23` | [inferred] |
| `ThrustGauge.tsx` | Reverse scale minimum | 0 | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:215` | Reverse idle thrust | `fcom/text/p4122.txt:28` | [inferred] |
| `ThrustGauge.tsx` | Reverse scale maximum | 3 | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:216` | Maximum reverse thrust | `fcom/text/p4122.txt:32` | [inferred] |
| `ThrustGauge.tsx` | Reverse scale radius | 58 px | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:214` | [figure only] | `fcom/text/p4122.txt:7` | [inferred] |
| `ThrustGauge.tsx` | Reverse start angle | 130 deg | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:212` | [figure only] | `fcom/text/p4122.txt:7` | [inferred] |
| `ThrustGauge.tsx` | Reverse end angle | 230 deg | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:213` | [figure only] | `fcom/text/p4122.txt:7` | [inferred] |
| `ThrustGauge.tsx` | Reverse gray sector idle value | 0.04 | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:441` | Upper position (reverse idle) | `fcom/text/p4122.txt:29` | [inferred] |
| `ThrustGauge.tsx` | Reverse gray sector max value | 2.6 | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:442` | Lower position (max reverse) | `fcom/text/p4122.txt:33` | [inferred] |
| `ThrustGauge.tsx` | Reverse tick positions | 0 ("MAX"), 1.5 (`revMax / 2`) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:477, 492` | [figure only] | `fcom/text/p4122.txt:7` | [inferred] |
| `ThrustGauge.tsx` | Reverse needle mapping constant | `revMax - thr * 0.03` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:504` | % of max reverse | `fcom/text/p4122.txt:15` | [inferred] |
| `ThrustGauge.tsx` | Reverse donut mapping constant | `revMax - it * 3` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:418` | Thrust reverser lever position | `fcom/text/p4123.txt:10` | [inferred] |
| `ThrustGauge.tsx` | Reverse gray sector appearance dwell | 0 s (immediate) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:448-452` | More than 1 s | `fcom/text/p4122.txt:25` | Differ |
| `N1.tsx` | Normal digital N1 readout precision | 1 decimal place (precision 1) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/N1.tsx:34, 55-56` | [figure only] | `fcom/text/p4121.txt:17` | [inferred] |
| `N1.tsx` | Degraded mode dial minimum | 2 (20 % N1) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/N1.tsx:61` | [figure only] | `fcom/text/p4125.txt:30` | [inferred] |
| `N1.tsx` | Degraded mode dial maximum | 11.1 (111 % N1) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/N1.tsx:62` | 111 % N1 red limit | `fcom/text/p4127.txt:16` | Yes |
| `N1.tsx` | Degraded mode dial radius | 64 px | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/N1.tsx:58` | [figure only] | `fcom/text/p4125.txt:30` | [inferred] |
| `N1.tsx` | Degraded mode dial start angle | 230 deg | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/N1.tsx:59` | [figure only] | `fcom/text/p4125.txt:30` | [inferred] |
| `N1.tsx` | Degraded mode dial end angle | 90 deg | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/N1.tsx:60` | [figure only] | `fcom/text/p4125.txt:30` | [inferred] |
| `N1.tsx` | Degraded mode red line arc start angle | 66 deg (`endAngle - 24`) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/N1.tsx:147` | Red arc above red line | `fcom/text/p4127.txt:15` | [inferred] |
| `N1.tsx` | Degraded mode red line arc end angle | 90 deg (111 % N1) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/N1.tsx:148` | Red line at 111 % | `fcom/text/p4127.txt:16` | Yes |
| `N1.tsx` | Degraded mode red arc stroke width | 6 px (`ThickRedLine`) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/N1.tsx:150`; `style.scss:202` | [figure only] | `fcom/text/p4127.txt:15` | [inferred] |
| `N1.tsx` | Degraded mode tick marks | 2, 4, 6, 8, 10 | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/N1.tsx:153-210` | [figure only] | `fcom/text/p4125.txt:30` | [inferred] |
| `N1.tsx` | Degraded mode tick labels displayed | 2, 6, 10 | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/N1.tsx:162, 191, 218` | [figure only] | `fcom/text/p4125.txt:30` | [inferred] |
| `N1.tsx` | Degraded mode needle idle clamp | `idle / 10` (when N1 <= idle) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/N1.tsx:225` | [figure only] | `fcom/text/p4126.txt:7` | [inferred] |
| `N1.tsx` | Degraded mode donut lower clamp | 0.3 (when TLA < 0.3) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/N1.tsx:240` | [none] | [none] | [FBW only] |
| `N1.tsx` | Inactive N1 arc radius, angles | radius 64 px, 230 to 90 deg, WhiteLine SW2 | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/N1.tsx:78-83` | [figure only] | `fcom/text/p4121.txt:17` | [inferred] |
| `EGT.tsx` | EGT scale minimum | 0 °C | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/EGT.tsx:38` | [figure only] | `fcom/text/p4123.txt:29` | [inferred] |
| `EGT.tsx` | EGT scale maximum | 1 000 °C | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/EGT.tsx:39` | 1 002 °C red line | `fcom/text/p4125.txt:16` | Differ |
| `EGT.tsx` | EGT dial radius | 68 px | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/EGT.tsx:35` | [figure only] | `fcom/text/p4123.txt:29` | [inferred] |
| `EGT.tsx` | EGT dial start angle | 270 deg | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/EGT.tsx:36` | [figure only] | `fcom/text/p4123.txt:29` | [inferred] |
| `EGT.tsx` | EGT dial end angle | 90 deg | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/EGT.tsx:37` | [figure only] | `fcom/text/p4123.txt:29` | [inferred] |
| `EGT.tsx` | EGT scale tick markers | 0, 500, 1000 °C | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/EGT.tsx:113, 124, 135` | [figure only] | `fcom/text/p4123.txt:29` | [inferred] |
| `EGT.tsx` | EGT red arc start angle | 70 deg (`endAngle - 20`) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/EGT.tsx:107` | Red arc above red line | `fcom/text/p4125.txt:15` | [inferred] |
| `EGT.tsx` | EGT red arc end angle | 90 deg | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/EGT.tsx:108` | Red line at 1 002 °C | `fcom/text/p4125.txt:16` | Differ |
| `EGT.tsx` | EGT red warning threshold | 900 °C (`egt >= 900`) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/EGT.tsx:42` | >= 1 022 °C (TO) or >= 1 002 °C | `fcom/text/p4124.txt:28-31` | Differ |
| `EGT.tsx` | EGT amber warning threshold | 850 °C (`egt > 850 && throttleMode < 3`) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/EGT.tsx:45` | 745 °C / 865 °C / 970 °C | `fcom/text/p4124.txt:39-41` | Differ |
| `EGT.tsx` | EGT amber limit tick marker value | 850 °C | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/EGT.tsx:147` | 745 °C / 865 °C / 970 °C | `fcom/text/p4124.txt:39-41` | Differ |
| `EGT.tsx` | EGT amber tick visibility cutoff | `throttlePosition < 33` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/EGT.tsx:51` | Inhibited at TO / REV / α-floor | `fcom/text/p4125.txt:9-11` | Differ |
| `EGT.tsx` | EGT trim clamp ceiling | 900 °C (detent 3, 4) / 850 °C (other) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/EGT.tsx:61, 91` | [none stated in FCOM] | [none] | [FBW only] |
| `EGT.tsx` | Inactive EGT arc radius, angles | radius 68 px, 270 to 90 deg, WhiteLine SW2 | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/EGT.tsx:78-83` | [figure only] | `fcom/text/p4123.txt:29` | [inferred] |
| `Idle.tsx` | IDLE minimum engine count | 3 engines | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/Idle.tsx:30` | At least three engines | `fcom/text/p4118.txt:33` | Yes |
| `Idle.tsx` | IDLE N1 buffer margin | +2.0 % N1 (`idleBuf = idle + 2`) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/Idle.tsx:28` | At idle | `fcom/text/p4118.txt:33` | [inferred] |
| `Idle.tsx` | IDLE flight phase range | 6 to 9 (`fp >= 6 && fp <= 9`) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/Idle.tsx:30` | In flight | `fcom/text/p4118.txt:33` | Yes |
| `Idle.tsx` | IDLE pulse duration | 10 s (`animation: pulsing 1s 10`) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/style.scss:22` | Pulses for 10 s then steady | `fcom/text/p4118.txt:34` | Yes |
| `Idle.tsx` | IDLE pulse rate / duty cycle | 1 Hz (1s period, 50% dark / 50% bright) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/style.scss:8-20` | Pulses | `fcom/text/p4118.txt:34` | [inferred] |
| `ThrustRatingMode.tsx` | Flex temp validity threshold | `sat - 10 °C` (`flexTemp >= sat.value - 10`) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustRatingMode.tsx:31` | [none in EWD DSC] | `fcom/text/p4118.txt:8` | [FBW only] |
| `ThrustRatingMode.tsx` | Flex temp round precision | 0 decimals (`Math.round(flex)`) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustRatingMode.tsx:115` | [figure only] | `fcom/text/p4118.txt:8` | [inferred] |
| `AttentionGetter.tsx` | Bracket width | 162 px | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/AttentionGetter.tsx:34, 41` | [figure only] | `fcom/text/p4114.txt:14` | [inferred] |
| `AttentionGetter.tsx` | Bracket vertical return height | 72 px | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/AttentionGetter.tsx:34, 41` | [figure only] | `fcom/text/p4114.txt:14` | [inferred] |
| `AttentionGetter.tsx` | Upper bracket Y offset from gauge | -13 px | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/AttentionGetter.tsx:34` | [figure only] | `fcom/text/p4114.txt:14` | [inferred] |
| `AttentionGetter.tsx` | Lower bracket Y offset from gauge | +168 px | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/AttentionGetter.tsx:41` | [figure only] | `fcom/text/p4114.txt:14` | [inferred] |
| `WdMemos.tsx` | Memo line capacity per column | 10 lines left, 10 lines right | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/WdMemos.tsx:29, 33` | Two columns (T.O/LDG left, others right) | `fcom/text/p2632.txt:35-37` | [inferred] |
| `WdMemos.tsx` | Line spacing | 30 px (`lines * 30 + 3 px`) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/WdMemos.tsx:55-56` | [figure only] | `fcom/text/p2632.txt:35` | [inferred] |
| `WdMemos.tsx` | Memo polling frequency | 0.05 Hz (20 s interval) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/WdMemos.tsx:67` | [none] | [none] | [FBW only] |
| `WdAbstractChecklistComponent.tsx` | ECL lines per page | 18 lines (`WD_NUM_LINES = 18`) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/index.ts:4`; `WdAbstractChecklistComponent.tsx:61` | [figure only] | `fcom/text/p2632.txt:35` | [inferred] |
| `WdAbstractChecklistComponent.tsx` | ECL line container height | 34 px | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/style.scss:579` | [figure only] | `fcom/text/p2632.txt:35` | [inferred] |
| `WdAbstractChecklistComponent.tsx` | ECL line text character limit | 39 characters (`substring(0, 39)`) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/WdAbstractChecklistComponent.tsx:221` | [figure only] | `fcom/text/p2632.txt:35` | [inferred] |

## 4. Thrust lever position and THR command
| Item | FBW value or mapping constants | FBW citation | FCOM citation |
|---|---|---|---|
| Forward thrust lever position (blue circle) variable | Reads `throttle_position_n1_${engine}` (`L:A32NX_AUTOTHRUST_TLA_N1:#index#`) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:49-52` | `fcom/text/p4121.txt:9-10` |
| Forward thrust lever mapping formula | `((TLA_N1 - Idle) / (Max - Idle)) * (1 - 0.042) + 0.042`, multiplied by 10 for 0..10 dial | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:99-107, 405` | `fcom/text/p4121.txt:10-14` |
| Forward thrust lever display condition | Shown when `active && !n1Degraded && !revSelected` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:251-255, 403` | `fcom/text/p4121.txt:14` |
| Forward thrust lever styling | Class `DonutThrottleIndicator`: cyan (`#00ffff`), stroke-width 2px, fill none | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/style.scss:236-240` | `fcom/text/p4121.txt:10` |
| Reverse thrust lever position variable | Reads `throttle_position_n1_${engine}` (`L:A32NX_AUTOTHRUST_TLA_N1:#index#`) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:49-52` | `fcom/text/p4123.txt:9-10` |
| Reverse thrust lever mapping formula | `3 - ((TLA_N1 - Idle) / (-RevMax - Idle)) * 3` on 0..3 reverse scale (`revMax = 3`) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:118-124, 418` | `fcom/text/p4123.txt:9-10` |
| Reverse thrust lever display condition | Shown when `active && !n1Degraded && revSelected` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:251-255, 416` | `fcom/text/p4123.txt:9-10` |
| Degraded mode thrust lever position | Reads `throttle_position_n1_${engine}`, clamped `TLA < 0.3 ? 0.3 : TLA / 10` on 2..11.1 scale | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/N1.tsx:238-241` | `fcom/text/p4126.txt:42-45` |
| Degraded mode thrust lever display condition | Shown when `active && n1Degraded` (in FCOM: inhibited when reverser selected) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/N1.tsx:106-110` | `fcom/text/p4126.txt:45` |
| Forward THR command target variable | Reads `n1_commanded_${engine}` (`L:A32NX_AUTOTHRUST_N1_COMMANDED:#index#`) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:54-57` | `fcom/text/p4120.txt:27-28` |
| Forward THR command mapping formula | `((N1Cmd - Idle) / (Max - Idle)) * (1 - 0.042) + 0.042` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:109-116` | `fcom/text/p4120.txt:27-28` |
| Forward THR command display condition | Shown via `ThrustTransientComponent` when `athrEngaged` (`autothrustStatus !== 0`) and `!revVisible` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:62, 257, 302` | `fcom/text/p4120.txt:28, 36` |
| Degraded mode N1 command target | Reads `n1Commanded / 100`, actual `n1 / 100` via `ThrustTransientComponent` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/N1.tsx:121-133` | `fcom/text/p4126.txt:34-35` |
| Degraded mode N1 command display condition | Shown when `active && n1Degraded && athrEngaged` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/N1.tsx:106-110, 131` | `fcom/text/p4126.txt:35` |

## 5. Texts and colours
| Element | Text, as written | Colour (class → value) | Shown when (inputs, thresholds) | FBW citation | FCOM citation |
|---|---|---|---|---|---|
| `EWD.tsx` | `A.FLOOR` | Amber (`Amber` → `#e68000`) | `autoThrustMode === 13` (A_FLOOR) or `14` (TOGA_LK) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/EWD.tsx:156-158, 229` | `fcom/text/p4116.txt:19-21` |
| `EWD.tsx` | `THR LK` | Amber (`Amber PulseAmberInfinite` → `#e68000` pulsing) | `autoThrustModeMessage === 1` (ThrustLock) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/EWD.tsx:165, 233-245` | [PFD FMA only; p0391.txt:19] |
| `ThrustRatingMode.tsx` | `XX` | Amber (`Amber` → `#e68000`) | `!active` (`!engineRunningOrIgnitionOn`) and `!n1LimitHidden` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustRatingMode.tsx:66-72` | `fcom/text/p4058.txt:18` |
| `ThrustRatingMode.tsx` | `CLB`, `MCT`, `FLX`, `TOGA`, `MREV` | Cyan (`Cyan` → `#00ffff`) | `active` and `thrustLimitType` is 1, 2, 3, 4, 5 respectively | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustRatingMode.tsx:74-80` | `fcom/text/p4117.txt:13-40` |
| `ThrustRatingMode.tsx` | Rating limit digits & `.` | Green (`Green` → `#00ff00`) | `active` and `!n1LimitHidden` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustRatingMode.tsx:81-101` | `fcom/text/p4117.txt:42` |
| `ThrustRatingMode.tsx` | `%` | Cyan (`Cyan` → `#00ffff`) | `active` and `!n1LimitHidden` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustRatingMode.tsx:103-108` | `fcom/text/p4116.txt:26` |
| `ThrustRatingMode.tsx` | `{Math.round(flex)}°C` | Cyan (`Cyan` → `#00ffff`) | `active && flex !== 0 && flex >= sat - 10 && N1LimitType === 3` (FLX) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustRatingMode.tsx:29-37, 110-117` | `fcom/text/p4118.txt:7-9` |
| `BleedSupply.tsx` | `PACKS`, `NAI`, `WAI` (joined by `/`) | Green (`Green` → `#00ff00`) | `!revSelected && ((onGround && oneEngineRunning) \|\| (!onGround && thrustLimit >= 2))`. PACKS: CPIOM B bit 13/14; NAI: any NAI on; WAI: WAI on | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/BleedSupply.tsx:61-95, 105` | `fcom/text/p4118.txt:14-27` |
| `Idle.tsx` | `IDLE` | Green (`Green IdleTextPulse` → `#00ff00`, 10 s pulse) | `>= 3` engines `N1 <= n1Idle + 2`, flight phase 6..9, `autothrustStatus !== 0` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/Idle.tsx:26-39, 43-45` | `fcom/text/p4118.txt:30-35` |
| `ThrustGauge.tsx` | `THR XX` | Amber (`Amber Spread` → `#e68000`) | `!active \|\| n1Degraded` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:228-249` | `fcom/text/p4121.txt:28` |
| `ThrustGauge.tsx` | THR digital value & `.` | Green (`Green` → `#00ff00`) | `active && !n1Degraded && !revVisible` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:251-266` | `fcom/text/p4119.txt:18-20` |
| `ThrustGauge.tsx` | `AVAIL` | Green (`Green` → `#00ff00`) | `n1 > Math.floor(thrustLimitIdle) && engineState === 2` (STARTING) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:161-166, 551-555` | `fcom/text/p4118.txt:39-44` |
| `ThrustGauge.tsx` | `REV ${engineNumber}` | Amber (`Amber` → `#e68000`) or Green (`Green` → `#00ff00`) | `revVisible` (`revDeployed \|\| revDeploying \|\| revSelected`). Amber if `!revDeployed`; Green if `revDeployed` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:83-88, 543-550` | `fcom/text/p4123.txt:13-23` |
| `ThrustGauge.tsx` | `MAX` | White (via `GaugeText Gauge` → `#ffffff`) | `active && revVisible && !n1Degraded` (tick label at reverse 0) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:430-436, 489` | `fcom/text/p4122.txt:32-35` |
| `N1.tsx` | `XX` | Amber (`Amber Spread` → `#e68000`) | `!active` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/N1.tsx:74, 84` | `fcom/text/p4121.txt:28` |
| `N1.tsx` | N1 digital value & `.` | Green (`Green` → `#00ff00`) | `active && !n1Degraded` (normal) or `active && n1Degraded` (degraded) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/N1.tsx:89-104, 106-120` | `fcom/text/p4121.txt:18` |
| `EGT.tsx` | `XX` | Amber (`Amber` → `#e68000`) | `!active` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/EGT.tsx:74, 84` | `fcom/text/p4123.txt:29` |
| `EGT.tsx` | EGT digital value | Green / Amber / Red | `active`. Red if `egt >= 900`; Amber if `egt > 850 && throttleMode < 3`; Green otherwise | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/EGT.tsx:41-49, 89` | `fcom/text/p4124.txt:9-32` |
| `EWD.tsx` | `THR`, `N1`, `EGT` | White (`White` → `#ffffff`) | Permanently visible parameter column headers | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/EWD.tsx:314, 323, 375` | `fcom/text/p4119.txt:21, p4121.txt:15, p4123.txt:27` |
| `EWD.tsx` | `%`, `°C` | Cyan (`Cyan` → `#00ffff`) | Permanently visible parameter units | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/EWD.tsx:317, 326, 378` | `fcom/text/p4119.txt:24, p4121.txt:15, p4123.txt:27` |
| `AttentionGetter.tsx` | Engine column brackets | White (`WhiteLine` → `#ffffff`) or Amber (`AmberLine` → `#e68000`) | White when `normal` (`fws_normal_attention_getter_eng[i]`); Amber when `abnormal` (`fws_abnormal_primary_engine_parameters_attention_getter[i]`) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/AttentionGetter.tsx:29-42` | `fcom/text/p4114.txt:15, p4115.txt:11, p4116.txt:11` |

## 6. Reverse thrust
- **Applicable engines**:
  - FBW: Reverser logic is instantiated per engine in `ThrustGauge.tsx`, but `EWD.tsx:46-48` listens strictly to `thrust_reverse_2` and `thrust_reverse_3` for hiding upper rating/bleed indications (`reverserSelected`). Upstream FADEC variables exist only for inner engines (2 and 3) (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/EWD.tsx:46-48`).
  - FCOM: Reverse thrust indications exist exclusively on inner engines (ENG 2 and ENG 3); outer engines 1 and 4 have no reversers (`fcom/text/p4121.txt:37`).
- **Texts and colours**:
  - `REV ${engineNumber}` (e.g. `REV 2`, `REV 3`): Amber (`#e68000`, `F26 Spread Centre Amber`) when reverser deploying/in transit (`!revDeployed`); Green (`#00ff00`, `F26 Spread Centre Green`) when reverser fully deployed (`revDeployed`) (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:544-550`).
  - `MAX`: White (`#ffffff`, class `GaugeText Gauge`) at reverse tick 0 (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:489`).
  - Digital THR readout: Hidden during reverse operation (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:257`).
  - Upper rating mode (`N1Limit`) and `BleedSupply`: Hidden when reversers selected (`reverserSelected = thrust_reverse_2 || thrust_reverse_3`) (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/EWD.tsx:169-173, 254`).
- **Reverse gauge scale and bounds**:
  - Scale radius: 58 px (`revRadius = 58`) (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:214`).
  - Angular sweep: 130 deg (`revStartAngle`) to 230 deg (`revEndAngle`) (total sweep 100 deg) (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:212-213`).
  - Domain: Min 0 (`revMin`), Max 3 (`revMax`) (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:215-216`).
  - Tick marks: 0 (marked "MAX") and 1.5 (`revMax / 2`, unmarked tick) (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:476, 492`).
  - Reverse gray sector bounds: Idle bound `valueIdle = 0.04`; Max bound `valueMax = 2.6` (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:441-442`).
  - Reverse indicator needle: Green needle at `3 - (thrustPercentReverse * 0.03)` on 0..3 scale (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:504-515`).
  - Reverse thrust lever position (blue donut): Cyan donut at `3 - (throttleTargetReverse * 3)` (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:418`).
- **Conditions and triggering**:
  - Reverser active visibility (`revVisible`): `revDeployed || revDeploying || revSelected` (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:83-88`).
  - Reverse gauge shown when: `active && revVisible && !n1Degraded` (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:430-436`).
  - Reverse gray sector shown when: `revDeploying || revDeployed || engineState === 1` (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:448-453`).
  - Reverse thrust % formula: `Math.min(1, Math.max(0, (n1 - thrustLimitIdle) / (-thrustLimitRev - thrustLimitIdle))) * 100` (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:150-156`).
- **FCOM comparison**:
  - FCOM specifies reverse gray sector appears on ground when reverser selected, unlocked, engine at/above reverse idle for > 1 s, engine not failed (`fcom/text/p4122.txt:21-27`). FBW does not implement the > 1 s dwell or on-ground interlock inside `ThrustGauge.tsx`.
  - FCOM specifies in-flight unlocked REV pulses amber for 9 s then remains steady (`fcom/text/p4123.txt:18-19`). FBW displays steady amber when `!revDeployed` without in-flight pulse logic (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:544`).

## 7. Degraded mode
- **Trigger**:
  - FBW implementation: Evaluated via boolean Subject `n1Degraded[engineIndex]` in `EWD.tsx:64-69`, currently hardcoded `false` as a placeholder for all 4 engines (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/EWD.tsx:64-69`).
  - FCOM system trigger: Automatic reversion to DEGRADED mode occurs upon the total loss of any one of three air data parameters required to compute the THR command: ambient static pressure (P0), total pressure (PT), or total air temperature (TAT) (`fcom/text/p4125.txt:27-29`, `p4069.txt:18-22`).
- **What replaces THR**:
  - In `ThrustGauge.tsx`: Forward/reverse thrust gauge dials and digital THR readout are hidden; replaced by an amber arc (radius 64 px, 320 to 40 deg, stroke-width 2, `#e68000`) and amber text `THR XX` at `x + 55, y - 48` (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:228-249`).
  - In `N1.tsx`: Normal digital N1 readout is replaced by a full circular N1 dial at `x + 2, y`:
    - Dial geometry: radius 64 px, sweep 230 deg (`startAngle`) to 90 deg (`endAngle`), min 2 (20 % N1), max 11.1 (111 % N1) (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/N1.tsx:58-64, 134-142`).
    - Red arc: start angle 66 deg (`endAngle - 24`), end angle 90 deg, radius 62 px, stroke-width 6 px (`ThickRedLine`, `#ff0000`) representing 111 % N1 red line (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/N1.tsx:143-151`).
    - Graduation marks: 2 (labeled "2"), 4 (tick), 6 (labeled "6"), 8 (tick), 10 (labeled "10") (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/N1.tsx:153-222`).
    - Digital readout box: Dark grey box (`x - 13, y + 19, 96 × 30 px`, `#4f5467`) containing N1 split digits (integer F26 Green, `.` F26 Green, decimal F20 Green) (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/N1.tsx:112-120, 223`).
    - Needle indicator: Green pointer mapped to `n1 <= idle ? idle / 10 : n1 / 10` on 2..11.1 scale (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/N1.tsx:224-236`).
    - Thrust lever donut: Cyan circle (`DonutThrottleIndicator`, `#00ffff`) mapped to `throttle_position < 0.3 ? 0.3 : throttle_position / 10` (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/N1.tsx:238-250`).
    - Transient thrust arcs: Four arcs (`TransientIndicator`) active when `athrEngaged` (`autothrustStatus !== 0`), showing delta between `n1 / 100` and `n1Commanded / 100` (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/N1.tsx:121-133`).
  - In `EWD.tsx`: Inter-engine light grey tick divider paths (`m 171 228 l 24 -2`, etc.) are hidden when any adjacent engine is degraded (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/EWD.tsx:331-371`).
- **FCOM differences in degraded mode**:
  - FCOM specifies the N1 dial completely replaces the THR gauge (`fcom/text/p4125.txt:27`). FBW instead renders `THR XX` on the upper THR dial and places the N1 dial on the lower N1 line.
  - FCOM specifies an N1 MAX tick mark corresponding to TOGA or MAX REV (`fcom/text/p4127.txt:9-11`). FBW's degraded N1 gauge does not implement the N1 MAX tick mark.
  - FCOM specifies an N1 red line exceedance memory mark (`fcom/text/p4127.txt:19-21`). FBW does not implement the exceedance memory mark.
  - FCOM inhibits the thrust lever blue circle when reverse thrust is selected (`fcom/text/p4126.txt:45`). FBW's degraded N1 donut lacks a reverse inhibition condition (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/N1.tsx:238-250`).

## 8. Warning display rendering
| Item | Value | Citation |
|---|---|---|
| EWD overall screen width and height | 768 px × 1024 px (aspect ratio 3:4 / 1:1.33) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/style.scss:263-265` |
| EngineDisplayArea height and margin | Height 379 px; margin 0px 8px 0px 8px; border-bottom 4px solid `#c4c6cf` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/style.scss:274-276` |
| WarningDisplayArea layout | `flex: 1`, flex-direction column, margin 0px 8px 0px 8px | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/style.scss:280-284` |
| Status area (`StsArea`) height | 40 px | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/style.scss:292` |
| `FailurePendingBox` styling and position | Left 40 px, top 4 px, border 2px outset `#ffffff`, font-size 24px, padding 2px | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/style.scss:298-303` |
| `StsBox` styling and position | Left 150 px, top 4 px, border 2px outset `#ffffff`, font-size 24px, padding 2px | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/style.scss:308-313` |
| `AdvBox` styling and position | Left 360 px, top 4 px, border 2px outset `#ffffff`, font-size 24px, padding 2px | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/style.scss:318-323` |
| Text escape code: `\x1Bm` | Reset formatting attributes (underlined = false, flashing = false, framed = false) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/FormattedFwcText.tsx:88-93` |
| Text escape code: `\x1B4m` | Underline attribute ON | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/FormattedFwcText.tsx:94-97` |
| Text escape code: `\x1B)m` | Flashing attribute ON | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/FormattedFwcText.tsx:98-101` |
| Text escape code: `\x1B'm` | Framed / outline box attribute ON | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/FormattedFwcText.tsx:102-105` |
| Text escape code: `\x1B<1m` | Yellow text colour (`Yellow` → `#ffff00`) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/FormattedFwcText.tsx:106-109` |
| Text escape code: `\x1B<2m` | Red text colour (`Red` → `#ff0000`) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/FormattedFwcText.tsx:110-113` |
| Text escape code: `\x1B<3m` | Green text colour (`Green` → `#00ff00`) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/FormattedFwcText.tsx:114-117` |
| Text escape code: `\x1B<4m` | Amber text colour (`Amber` → `#e68000`) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/FormattedFwcText.tsx:118-121` |
| Text escape code: `\x1B<5m` | Cyan text colour (`Cyan` → `#00ffff`) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/FormattedFwcText.tsx:122-125` |
| Text escape code: `\x1B<6m` | Magenta text colour (`Magenta` → `#ff94ff`) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/FormattedFwcText.tsx:126-129` |
| Text escape code: `\x1B<7m` | White text colour (`White` → `#ffffff`) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/FormattedFwcText.tsx:130-133` |
| Formatted FWC text line spacing (`\r`) | 30 px (`LINE_SPACING = 30`) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/FormattedFwcText.tsx:25, 155` |
| Formatted FWC letter width pitch | 16 px (`LETTER_WIDTH = 16`) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/FormattedFwcText.tsx:26, 60, 71` |
| Underline geometry | Path `M ${x + startCol * 16} ${y + yOffset + 4} h ${(col - startCol) * 16 + 5}` (stroke-width 2, round cap) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/FormattedFwcText.tsx:55-63` |
| Framed text box geometry | Path `M ${x + startCol * 16} ${y + yOffset - 22} h ${w + 12} v 27 h ${-(w + 12)} v -27` (height 27 px, Y offset -22 px) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/FormattedFwcText.tsx:65-75` |
| Formatted FWC font size | 24 px (`EWDWarn`), letter-spacing 1.75 px | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/style.scss:122-123` |
| Memos column structure | 2 columns: `MemosLeft` (T.O and LDG memos) and `MemosRight` (other memos), separated by 2px solid lightgrey | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/WdMemos.tsx:75-86`; `style.scss:357` |
| Memos capacity per column | 10 lines left (`memo_left_1..10`), 10 lines right (`memo_right_1..10`) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/WdMemos.tsx:29-35` |
| Memos SVG height calculation | `activeLinesCount * 30 + 3 px` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/WdMemos.tsx:55-56` |
| Memos text initial render offset | `x = 0, y = 24` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/WdMemos.tsx:78, 83` |
| Limitations headings font size | 24 px (`LimitationsHeading`), letter-spacing 1.75 px | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/style.scss:374-375` |
| Limitations column structure | 2 columns: `MemosLeft` (`ALL PHASES`) and `MemosRight` (`APPR & LDG`) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/WdLimitations.tsx:71-84` |
| Limitations SVG height calculation | `Math.max(all.length, apprLdg.length) * 30 + 3 px` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/WdLimitations.tsx:45` |
| ECL number of visible lines | 18 lines (`WD_NUM_LINES = 18`) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/index.ts:4`; `WdAbstractChecklistComponent.tsx:61` |
| ECL line container height | 34 px (`EclLineContainer`, 30 px when `.smaller`) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/style.scss:579, 587` |
| ECL overflow column width | 30 px (`OverflowIndicatorColumn`), padding 50px 0px 12px 0px | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/style.scss:392-394` |
| ECL checkbox dimensions & styling | Width 24 px, font-size 26 px, margin-right 20 px (`EclLineCheckboxArea`) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/style.scss:538-540` |
| ECL checkbox glyphs | Unchecked: `\u25A1` (□); Checked: `\u25A0` (■) | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/WdAbstractChecklistComponent.tsx:208` |
| ECL text font size & truncation | Font size 26 px (`EclLineText`, 24 px when `.smaller`); truncated at 39 characters | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/WdAbstractChecklistComponent.tsx:221`; `style.scss:561, 565` |
| ECL abnormal headline SVG width/height | Width 680 px, height 33 px; text origin `x = 10, y = 24` | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/WdAbstractChecklistComponent.tsx:250-258` |
| ECL line end marker width/height | Width 28 px, height 34 px; border-left/right 3px solid `#ffffff`, margin-left -5px | `fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/style.scss:596-600` |

## 9. FBW and FCOM differ
| Item | FBW (citation) | FCOM (citation) | Note |
|---|---|---|---|
| EGT red line / scale maximum | Scale max 1000 °C; red arc from ~900 °C to 1000 °C (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/EGT.tsx:39, 107-108`) | Red line at 1 002 °C (`fcom/text/p4125.txt:16`) | Disagree: FBW max scale 1000 °C vs FCOM 1 002 °C red line |
| EGT red warning alert threshold | Triggers red text at >= 900 °C unconditionally (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/EGT.tsx:42-44`) | Red at >= 1 022 °C (TO) or >= 1 002 °C for > 20 s (TO) / >= 1 002 °C (other) (`fcom/text/p4124.txt:28-31`) | Disagree: FBW static 900 °C vs FCOM 1002 / 1022 °C flight-phase logic |
| EGT amber limit line | Fixed tick at 850 °C (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/EGT.tsx:147`) | 745 °C (ground start), 865 °C (relight), 970 °C (other) (`fcom/text/p4124.txt:38-41`) | Disagree: FBW fixed 850 °C vs FCOM dynamic 3-phase thresholds |
| EGT amber limit tick inhibition | Inhibited when `throttlePosition >= 33` (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/EGT.tsx:51`) | Inhibited during takeoff, with reversers selected, or if α-floor active (`fcom/text/p4125.txt:8-11`) | Disagree: FBW uses simple TLA threshold vs FCOM phase/system flags |
| EGT digital readout artificial clamp | Displayed EGT is clamped to max 900 °C (detent 3, 4) or 850 °C (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/EGT.tsx:61, 91`) | Reads actual sensed EGT (`fcom/text/p4124.txt:9`) | FBW only: artificial clamp absent in FCOM |
| EGT and N1 exceedance memory marks | Absent from `EGT.tsx` and `N1.tsx` | Red mark retained at highest achieved value until ground engine start (`fcom/text/p4125.txt:19-21, p4127.txt:19-21`) | FBW lacks red exceedance memory marks |
| AVAIL indication disappearance timeout | Disappears immediately when `engineState !== 2` (transitions to ON) (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:161-166`) | Disappears after 1 min in flight, after 10 s on ground, or if thrust lever above idle (`fcom/text/p4118.txt:42-44`) | Disagree: FBW has no timer logic |
| AVAIL in-flight relight pulsing | Steady green only (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:552`) | Pulses on in-flight relight (`fcom/text/p4118.txt:41`) | FBW lacks relight pulsing |
| Reverse gray sector dwell time & ground check | Appears immediately when `revDeploying \|\| revDeployed \|\| engineState === 1` (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:448-453`) | Appears on ground, at/above reverse idle for > 1 s (`fcom/text/p4122.txt:22-27`) | Disagree: FBW lacks 1 s dwell and on-ground condition |
| In-flight reverser unlocked indication | Steady amber text (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:544`) | Pulses amber for 9 s then steady (`fcom/text/p4123.txt:18-19`) | FBW lacks 9 s pulse animation |
| `THR LK` annunciation location | Displayed in amber pulsing on EWD at `x=387, y=30` (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/EWD.tsx:233-245`) | Displayed on PFD FMA, not on EWD (`fcom/text/p0391.txt:18-19, p4116.txt:19`) | FBW places `THR LK` on EWD |
| Degraded mode layout replacement | Upper THR dial shows `THR XX`; degraded N1 dial appears on lower N1 position (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:247-248`, `N1.tsx:106-251`) | N1 dial completely replaces THR gauge dial (`fcom/text/p4125.txt:27`) | Disagree: FBW preserves upper dial as `THR XX` |
| Degraded mode N1 MAX mark | Absent from `N1.tsx` | Tick mark at TOGA or MAX REV (`fcom/text/p4127.txt:9-11`) | FBW lacks N1 MAX mark |
| Degraded mode reverse donut inhibition | Donut always rendered if active and degraded (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/N1.tsx:238-250`) | Blue circle does not appear when thrust reversers selected (`fcom/text/p4126.txt:45`) | FBW lacks reverse inhibition for degraded donut |
| METOTS N1 takeoff limitation | Implements 76.5 % N1 max limit below 35 kt CAS (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:34, 195-200`) | [none in GP7270 FCOM] | FBW Trent-specific feature |
| Flex temp display condition | Requires `flexTemp >= sat.value - 10` (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustRatingMode.tsx:31`) | Displayed when FLEX thrust rating mode selected (`fcom/text/p4118.txt:7-9`) | FBW has additional SAT - 10 °C constraint |
| Inactive / failed parameter symbols | Amber text `XX` or `THR XX` with arc (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:247`, `N1.tsx:84`, `EGT.tsx:84`) | Amber crosses or amber dashes (`fcom/text/p4121.txt:28, p4126.txt:25, p6860.txt:13`) | Disagree: text `XX` vs FCOM graphical crosses |

## Extra findings
- **Engine spool architecture (GP7270 vs Trent 900)**: The FCOM documents Qatar Airways A380-861 aircraft equipped with Engine Alliance GP7270 dual-spool turbofans (N1 LP and N2 HP rotors, `fcom/text/p4051.txt:11`). FBW models the Rolls-Royce Trent 900 (A380-842) three-spool turbofan (N1 LP, N2 IP, N3 HP). On the EWD, both show N1 and EGT in the same positions, but FBW implements Trent-specific takeoff thrust limits such as the METOTS 76.5 % N1 limit below 35 kt CAS (`fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/elements/ThrustGauge.tsx:34, 195-200`).
- **Claude brief formula line verification**: In brief 016a, Claude noted: "THR linear in N1 from idle to the TOGA limit (+0.6 % N1 with packs), offset 0.042 for a running engine (`ThrustGauge.tsx:90-97,135-147`)." We confirm these exact line numbers: `ThrustGauge.tsx:90-95` computes `thrustLimitMax` (+0.6 % N1 with packs from CPIOM B AGS discrete bit 13/14), `ThrustGauge.tsx:97` assigns `thrIdleOffset = 0.042` when `engineState === 1`, and `ThrustGauge.tsx:136-147` defines `thrustPercentFromN1(n1, thrustLimitIdle, thrustLimitMax, thrIdleOffset)`.
- **FADEC EngineState machine**: `L:A32NX_ENGINE_STATE:#index#` is managed by `fadec_a380x` C++ WASM module (`EngineControl_A380X.h:87-93`), using `OFF = 0`, `ON = 1`, `STARTING = 2`, `RESTARTING = 3`, `SHUTTING = 4`. In `EWD.tsx:56-62`, `engineRunningOrIgnitionOn` is true if any engine is not OFF (`eng !== 0`) or `engSelectorPosition === 2` (IGN/START).
- **Attention Getting Box geometry**: Implemented as two SVG bracket paths (top and bottom) with width 162 px and vertical return height 72 px (`AttentionGetter.tsx:34, 41`). Normal start/crank renders `WhiteLine` (`#ffffff`, stroke-width 2); abnormal primary engine parameter alert renders `AmberLine` (`#e68000`, stroke-width 2).

## Commands used
1. `rg --files --no-ignore fbw-aircraft/fbw-a380x/src/systems/instruments/src/EWD/ | sort`
2. `rg -n "WD_NUM_LINES" fbw-aircraft/fbw-a380x/src/systems/instruments/src/`
3. `rg -n "display-" fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/`
4. `rg -n "GenericPulsingFill|Blink10SecondsFill" fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/`
5. `rg -n "A32NX_ENGINE_STATE" fbw-aircraft/`
6. `rg -n "engineState\[" fbw-aircraft/fbw-a380x/src/wasm/fadec_a380x/`
7. `rg -n "enum.*EngineState" fbw-aircraft/fbw-a380x/src/wasm/fadec_a380x/`
8. `rg -n "THRUST_LIMIT_TYPE" fbw-aircraft/`
9. `rg -n "idAutothrustThrustLimitType" fbw-aircraft/fbw-a380x/src/wasm/fbw_a380/src/`
10. `rg -n "thrust_limit_type" fbw-aircraft/fbw-a380x/src/wasm/fadec_a380x/`
11. `rg -n "thrust_limit_type" fbw-aircraft/fbw-a380x/src/wasm/`
12. `rg -n "XMLVAR_ENG_MODE_SEL" fbw-aircraft/fbw-a380x/`
13. `rg -n "AUTOTHRUST_STATUS" fbw-aircraft/`
14. `rg -n "idAutothrustStatus->set" fbw-aircraft/fbw-a380x/src/wasm/fbw_a380/src/FlyByWireInterface.cpp`
15. `rg -n "idAutothrust.*Status" fbw-aircraft/fbw-a380x/src/wasm/fbw_a380/src/FlyByWireInterface.cpp`
16. `rg -n "athrStatus\s*=" fbw-aircraft/fbw-a380x/src/wasm/fbw_a380/src/FlyByWireInterface.cpp`
17. `rg -n "enum.*FlightPhase|FlightPhase\s*=" fbw-aircraft/`
18. `rg -n "enum AutoThrustMode" fbw-aircraft/`
19. `rg -n "enum ChecklistLineStyle" fbw-aircraft/fbw-a380x/src/systems/instruments/src/MsfsAvionicsCommon/EcamMessages/`

## Could not do / open issues
None. All 9 questions in brief 016a have been answered and cross-checked against FBW source files and FCOM text files. Every in-scope file is cited with line numbers. No code bodies or FCOM sentences are quoted.
