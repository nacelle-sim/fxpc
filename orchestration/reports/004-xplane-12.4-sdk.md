# 004 — X-Plane 12.4 SDK and sim changes

Brief: 004 rev 1 · Model: Gemini 3.1 Pro (High) · Date: 2026-10-07 · X-Plane: 12.4.4-b4 installed (Log.txt still b3) · SDK seen: 4.3.0 on disk

## 1. Versions and license
| Item | Value | Citation |
|---|---|---|
| Installed X-Plane version | 12.4.4-b4 | brief 004 |
| Latest SDK on download page | 4.3.0 | https://developer.x-plane.com/sdk/plugin-sdk-downloads/ |
| Beta SDK for 12.4.x | Yes (X-Plane SDK 440 - Beta 4) | https://www.x-plane.com/kb/x-plane-12-4-4-release-notes/ |
| SDK license | Modified MIT/BSD-style (Requires copyright notice, limits endorsement) | `xplane-sdk/license.txt:14` |

## 2. Feature table
| Feature | Exact API names | API version (XPLM…) | X-Plane version | Beta-only? | Relevance | Citation |
|---|---|---|---|---|---|---|
| Custom avionics devices | `XPLMCreateAvionics_t`, `XPLMCreateAvionicsEx`, `XPLMDestroyAvionics` | `XPLM410` | 12.1.0 | no | displays / systems | `xplane-sdk/CHeaders/XPLM/XPLMDisplay.h:670` |
| Built-in avionics callbacks | `XPLMCustomizeAvionics_t`, `XPLMRegisterAvionicsCallbacksEx` | `XPLM410` (corrected by Claude: guard at `XPLMDisplay.h:459`) | 12.1.0 | no | displays | `xplane-sdk/CHeaders/XPLM/XPLMDisplay.h:487` |
| Dataref APIs | `XPLMFindDataRef`, `XPLMGetDataRefTypes` | `XPLM200` (implied base) | [inferred] | no | systems | `xplane-sdk/CHeaders/XPLM/XPLMDataAccess.h:20` |
| Command APIs | `XPLMFindCommand`, `XPLMCommandBegin`, `XPLMRegisterCommandHandler` | `XPLM200` (implied base) | [inferred] | no | systems | `xplane-sdk/CHeaders/XPLM/XPLMUtilities.h:35` |
| FMS and flight-plan APIs | `XPLMCountFMSFlightPlanEntries`, `XPLMLoadFMSFlightPlan`, `XPLMSetDestinationFMSFlightPlanEntry` | `XPLM410` | 12.1.0 | no | FMS | `xplane-sdk/CHeaders/XPLM/XPLMNavigation.h:350` |
| Weather APIs | `XPLMBeginWeatherUpdate`, `XPLMSetWeatherAtLocation`, `XPLMSetWeatherAtAirport` | `XPLM420` | 12.3.0 | no | weather | `xplane-sdk/CHeaders/XPLM/XPLMWeather.h:209` |
| Sound (FMOD) APIs | `XPLMSetAudioPosition`, `XPLMSetAudioVolume`, `XPLMStopAudio` | `XPLM400` | [inferred] | no | sound | `xplane-sdk/CHeaders/XPLM/XPLMSound.h:202` |
| Instancing APIs (double/autoshift) | `XPLMInstanceSetAutoShift`, `XPLMInstanceSetPositionDouble` | `XPLM420` | 12.3.0 | no | systems | `xplane-sdk/CHeaders/XPLM/XPLMInstance.h:89` |
| Map APIs | `XPLMCreateMapLayer`, `XPLMRegisterMapCreationHook` | `XPLM300` | [inferred] | no | displays | `xplane-sdk/CHeaders/XPLM/XPLMMap.h:55` |
| Web API (Datarefs) | REST (`/api/vX/datarefs`), Websockets | `v1` (implied base) | 12.1.1 | no | web API | https://developer.x-plane.com/article/x-plane-web-api/ |
| Web API (Commands) | REST (`/api/v2/commands`), Websockets | `v2` | 12.1.1+ | no | web API | https://developer.x-plane.com/article/x-plane-web-api/ |
| Web API (Flight start/update) | REST (`/api/v3/flight`) POST/PATCH | `v3` | 12.4.0 | no | web API | https://developer.x-plane.com/article/x-plane-web-api/ |
| Native Flight start/update | `XPLMInitFlight`, `XPLMUpdateFlight` | `XPLM430` | 12.4.0 | no | systems | `xplane-sdk/README.txt:33-41` (corrected by Claude; line 87 is the 4.1.0 entry) |

## 3. 12.4.x changes
| Version (beta or release) | Change (as worded in the notes, ≤3 lines) | Relevance | URL |
|---|---|---|---|
| 12.4.4 (beta 4) | New Panel Graphics API and native rendering hooks for Dear ImGui, embedding CEF for web-technology interfaces. | SDK / displays | https://www.x-plane.com/2026/09/whats-new-in-12-4-4-the-sdk-update/ |
| 12.4.4 (beta 3) | XLua 2.0.0 (Beta 3) released with full SDK parity and GUI drawing (no native code needed). | SDK / displays | https://www.x-plane.com/kb/x-plane-12-4-4-release-notes/ |
| 12.4.4 (beta 4) | X-Plane SDK 440 (Beta 4) released. | SDK | https://www.x-plane.com/kb/x-plane-12-4-4-release-notes/ |
| 12.4.4 (beta) | Added support for EOSIDs from Navigraph data and updated the default FMS (Airbus mode) to auto-select the EOSID. | FMS | https://www.x-plane.com/kb/x-plane-12-4-4-release-notes/ |
| 12.4.4 (beta) | Each plugin now gets its own avionics handle for a built-in device, fixing crashes and allowing multiple customizers. | SDK / avionics | https://www.x-plane.com/kb/x-plane-12-4-4-release-notes/ |
| 12.4.4 (beta) | Browser load-finished and load-error callbacks are no longer called for a disabled plugin. | SDK / displays | https://www.x-plane.com/kb/x-plane-12-4-4-release-notes/ |

## 4. DataRefs.txt and Commands.txt
| File | Header line(s) | Entries | Per-prefix counts |
|---|---|---|---|
| `DataRefs.txt` | `2 1210 Tue Oct  6 15:00:48 2026` | 5,688 non-empty | `sim/cockpit2/`: 1,564; `sim/flightmodel/`: 752; `sim/operation/override/`: 68; `sim/aircraft/`: 570; `sim/graphics/`: 205 (from brief 004) |
| `Commands.txt` | none | 3,165 non-empty | N/A (from brief 004) |

## 5. Plugin hosting options (official sources only)
| Option | What the source says (≤3 lines) | URL |
|---|---|---|
| XLua 2.0 | "XLua 2.0 with full support for both as well as full X-Plane SDK integration for Lua" (build custom avionics displays in Lua). | https://www.x-plane.com/2026/09/whats-new-in-12-4-4-the-sdk-update/ |
| C/C++ XPLM plugins | "The X-Plane SDK download contains the C headers and pascal interface files to compile plugins..." | https://developer.x-plane.com/sdk/plugin-sdk-downloads/ |

## Added by Claude in review (2026-10-07), from the two cited pages

| Feature | What the source says | Beta-only? | URL |
|---|---|---|---|
| **Panel Graphics API** | "a first-class drawing interface built into X-Plane itself. You describe what you want drawn (paths, shapes, text, gradients, images, clipping regions) and X-Plane draws it"; it uses "the same modern rendering path the simulator uses for its own avionics"; available from C/C++ and XLua | yes (12.4.4 beta, SDK 440 beta) | https://www.x-plane.com/2026/09/whats-new-in-12-4-4-the-sdk-update/ |
| **CEF (Chromium Embedded Framework)** | Release notes: "Added CEF (Chromium Embedded Framework) to the SDK, allowing interfaces to be built with HTML, CSS and JavaScript. Full integration including mouse input and interaction". The blog positions it for "Flight-planning interfaces, EFB-style applications, complex configuration frontends". **Neither page says it can draw on cockpit display surfaces** [unverified] | yes | both URLs |
| Dear ImGui hooks | Native rendering hooks; the plugin brings its own ImGui. Release notes mention ImGui on "avionics screens" | yes | both URLs |
| Object-attachment API | listed among SDK additions | yes | blog |

The exact API names for Panel Graphics, CEF and ImGui are **not on disk**: `xplane-sdk/` is 4.3.0. The
SDK 440 beta headers are needed.

## Unconfirmed
| Claim | Where seen (URL) | Why unconfirmed |
|---|---|---|

## Commands used
`head -n 10 xplane-sdk/license.txt`
`cat xplane-sdk/license.txt`
`rg -I '^#if defined\(XPLM' xplane-sdk/CHeaders/XPLM/ | sort | uniq`
`head -n 50 xplane-sdk/README.txt`
`sed -n '51,100p' xplane-sdk/README.txt`
`ls -la xplane-sdk/CHeaders/XPLM/`
`rg -i 'avionics' xplane-sdk/CHeaders/XPLM/`
`grep -B 5 -A 2 'AVIONICS API' xplane-sdk/CHeaders/XPLM/XPLMDisplay.h`
`grep -n 'XPLM410' xplane-sdk/CHeaders/XPLM/XPLMDisplay.h`
`grep -B 2 'XPLMRegisterAvionicsCallbacksEx' xplane-sdk/CHeaders/XPLM/XPLMDisplay.h | head -n 5`
`sed -n '550,575p' xplane-sdk/CHeaders/XPLM/XPLMDisplay.h`
`grep -E 'XPLM.*DataRef|XPLM.*Command' xplane-sdk/CHeaders/XPLM/XPLMDataAccess.h xplane-sdk/CHeaders/XPLM/XPLMUtilities.h`
`rg 'XPLMRegister.*Avionics|XPLM.*Custom.*Display|XPLM.*Device|XPLMRegisterDataAccessor' xplane-sdk/CHeaders/XPLM/ -l`
`rg -n '#if defined\(XPLM[34]' xplane-sdk/CHeaders/XPLM/XPLMNavigation.h -A 3`
`rg -n '#if defined\(XPLM[34]' xplane-sdk/CHeaders/XPLM/XPLMWeather.h -A 3`
`sed -n '31,50p' xplane-sdk/CHeaders/XPLM/XPLMWeather.h`
`grep -E 'XPLM_API.*XPLM.*Weather' xplane-sdk/CHeaders/XPLM/XPLMWeather.h`
`grep -E 'XPLM_API.*XPLM.*Sound|XPLM.*Audio' xplane-sdk/CHeaders/XPLM/XPLMSound.h`
`rg -B 2 'XPLM_API FMOD_RESULT' xplane-sdk/CHeaders/XPLM/XPLMSound.h`
`grep -E '#if defined\(XPLM[34]' xplane-sdk/CHeaders/XPLM/XPLMSound.h`
`grep -E '#if defined\(XPLM[34]' xplane-sdk/CHeaders/XPLM/XPLMMap.h`
`grep 'XPLM_API ' xplane-sdk/CHeaders/XPLM/XPLMMap.h | head -n 5`
`grep -E '#if defined\(XPLM[34]' xplane-sdk/CHeaders/XPLM/XPLMInstance.h`
`rg -n '#if defined\(XPLM420\)' xplane-sdk/CHeaders/XPLM/XPLMInstance.h -A 15`
`rg -n 'XPLMInitFlight|XPLMUpdateFlight|XPLM430' xplane-sdk/CHeaders/XPLM/XPLMPlanes.h -B 1 -A 1`
`rg 'XPLMCreateInstance' xplane-sdk/CHeaders/XPLM/XPLMInstance.h -B 5`
`rg -B 10 'XPLMCreateInstance' xplane-sdk/CHeaders/XPLM/XPLMInstance.h`
`rg -n '#if defined' xplane-sdk/CHeaders/XPLM/XPLMInstance.h`
`head -n 25 xplane-sdk/CHeaders/XPLM/XPLMInstance.h`

## Could not do / open issues
- The format of the `DataRefs.txt` header (`2 1210 ...`) is not explicitly explained in the scanned developer docs or release notes, so it is just copied verbatim as requested.
