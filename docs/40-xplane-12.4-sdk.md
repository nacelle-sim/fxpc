# 40 — X-Plane 12.4 SDK: what it offers the A380X

Status: **draft 1, 2026-10-07.** Built from accepted briefs 004 and 006, the local SDK 4.3.0
(`xplane-sdk/`), and the 12.4.4 beta pages on x-plane.com (fetched and checked by Claude).

Installed sim: **X-Plane 12.4.4-b4** (beta), binaries dated 2026-10-06 (`docs/sources.md`).

Tags: **[measured]** (local files), **[sourced]** (cited web pages), **[inferred]**, **[unverified]**.

## 1. SDK versions

| SDK | Date | Needs X-Plane | What it added that matters here | Source |
|---|---|---|---|---|
| 4.0.0 | 2023-03-08 | 12.04 (12.00 without weather, sound, dataref introspection) | Avionics display callbacks ("direct drawing to avionic devices"), the XPLMSound API (FMOD) | `xplane-sdk/README.txt:102-109` |
| 4.1.0 | 2024-04-10 | 12.1.0 | **Custom plugin-driven glass displays** (`XPLMCreateAvionicsEx`, `XPLM410`) and extended overrides of built-in displays; **FMS and flight-plan APIs** in XPLMNavigation | `README.txt:85-89`; `XPLMDisplay.h:666-772`; `XPLMNavigation.h:350-516` |
| 4.2.0 | 2025-10-31 | 12.3.0 | Spatial weather APIs; the **weather-radar return texture** for avionics drawing; double-precision instances; more cursor types; compiled against FMOD 2.0.2 | `README.txt:54-67`; `XPLMWeather.h:209` |
| 4.3.0 | 2026-02-21 | 12.4.0 | `XPLMInitFlight` / `XPLMUpdateFlight`; a third MCDU in the avionics API. (It reports itself as "421" in 12.4.0, fixed to 430 in 12.4.1.) | `README.txt:35-50` |
| **440 beta** | 12.4.4 betas (beta 4 current) | 12.4.4 beta | **Panel Graphics API, CEF browser, Dear ImGui hooks, XLua 2.0**, object-attachment API, per-plugin avionics handles. **Headers not public**; examples ship with the sim | release notes and SDK blog (below); report 006 |

Sources for 440: https://www.x-plane.com/kb/x-plane-12-4-4-release-notes/ and
https://www.x-plane.com/2026/09/whats-new-in-12-4-4-the-sdk-update/ [sourced, checked 2026-10-07].

## 2. APIs by A380X need

| A380X need | API | Version | Evidence |
|---|---|---|---|
| Systems ↔ sim variables (L:vars, A:vars become datarefs) | `XPLMFindDataRef`, `XPLMRegisterDataAccessor`, typed get/set including arrays (`XPLMGetDatavf`, `XPLMSetDatavi`, …) | long-standing | `XPLMDataAccess.h`; array use in `LuaArrayDataRefTest.lua` (report 006) |
| Cockpit controls (manipulators fire commands) | `XPLMFindCommand`, `XPLMCommandBegin`/`End`, `XPLMRegisterCommandHandler` | long-standing | `XPLMUtilities.h` |
| **Glass displays (PFD, ND, EWD, SD, MFD, …)** | `XPLMCreateAvionicsEx` (custom device, popup and screen), touch handling, **Panel Graphics** drawing on the device | 4.1.0 + **440 beta** | `XPLMDisplay.h:666-772`; `LuaPanelGraphicsTestPlugin.lua:1445-1450` [measured] |
| Panel Graphics drawing | paths and lines (`XPLMLinesWithWidth`), text (`XPLMFontDrawString`), images (`XPLMTextureAtlasDrawScaled`), colours (`XPLMMakeColor`), clipping (`XPLMScissorPush`), transforms (`XPLMTransformRotate`), retained drawings (`XPLMBeginRetainedDrawing`); set via `contentType = xplm_WindowContentTypePanelGraphics` | **440 beta** | `LuaPanelGraphicsTestPlugin.lua:114,134,140,599,711,1006,1022` [measured]; blog: same rendering path as X-Plane's own avionics [sourced] |
| Synthetic vision on the PFD | `XPLMCreateSVTDisplay` | **440 beta** | `LuaPanelGraphicsTestPlugin.lua:1452-1455` (comment: "What the G1000 PFD uses") [measured] |
| Weather radar on the ND | radar-return texture enum for avionics drawing | 4.2.0 | `README.txt:63-64` |
| Terrain on the ND (FBW's `terronnd`) | `XPLMCreateSVTDisplay` or Panel Graphics with terrain probes | 440 beta / long-standing | [inferred]; probes are in `LuaXplmTest` (report 006) |
| **EFB (FBW's React flyPad)** | **CEF**: `contentType = xplm_WindowContentTypeBrowser`, `XPLMWindowSetURL`, `XPLMWindowInjectScript`, `XPLMWindowAddBrowserFunction` + `XPLMReturnString` (JS ↔ plugin bridge) | **440 beta** | `CefTestPluginLua.lua:262,272,455,472-480` [measured]. Shown **only in windows**; CEF on an avionics device is not demonstrated [unverified] |
| MCDU / FMS | XPLMNavigation FMS and flight-plan APIs; MCDU devices in the avionics API (third MCDU since 4.3.0) | 4.1.0 / 4.3.0 | `XPLMNavigation.h:350-516`; `README.txt:45` |
| Sound | XPLMSound (FMOD buses, `XPLMPlayPCMOnBus`) | 4.0.0 | `README.txt:110`; `LuaXplmTest` (report 006) |
| TCAS / traffic | `XPLMAcquirePlanes`, `XPLMSetActiveAircraftCount` | long-standing | `TcasOverrideReleaseTest` (report 006) |
| Flight setup for tests | `XPLMInitFlight` / `XPLMUpdateFlight`; Web API `/api/v3/flight` (12.4.0) | 4.3.0 | `README.txt:37-41`; report 004 |
| Live validation without a plugin | Web API: datarefs (12.1.1+), commands (`/api/v2/commands`), flight (`/api/v3`) | 12.1.1+ / 12.4.0 | https://developer.x-plane.com/article/x-plane-web-api/ (report 004) |

## 3. Plugin hosting options

| Option | What it gives | For the A380X | Source |
|---|---|---|---|
| C/C++ XPLM plugin (`.xpl`) | Everything; Linux resolves SDK symbols at run time (no link libraries) | Host for the Rust systems (compiled natively) and the C++ fly-by-wire | `xplane-sdk/README.txt:24-27` |
| Rust through the C ABI | Same as C/C++ | Natural fit for FBW's Rust systems core, which has no MSFS code (`docs/30`) [inferred] | — |
| **XLua 2.0** (beta) | Lua with "almost 100% parity" with the C/C++ SDK, Panel Graphics and ImGui, no native code | Candidate for displays and glue logic | blog [sourced]; `XLua2DirectLoaderTest.lua` (report 006) |

## 4. What this means for the conversion [inferred]

- **The displays have a native home.** Panel Graphics draws on custom avionics devices, using the
  same rendering path as X-Plane's own glass. The rebuilt (clean-room) PFD, ND, EWD, SD and MFD can
  target it from C/C++ or XLua.
- **The EFB fits CEF.** FBW's flyPad is mostly React (portable, `docs/10` row 14) and could run in a
  CEF window with a bridge replacing the MSFS calls. Whether CEF can render on an in-cockpit screen
  is an open question for a phase-2 test.
- **Beta risk:** everything marked 440 is beta-only and has no public C headers yet. The factory
  plan must allow for API changes before 12.4.4 is final, and the C headers will be needed when
  Laminar publishes them.

## 5. Open items

1. The SDK 440 C headers: Laminar's 12.4.4 blog post links `XPSDK440b1.zip`, which returned 404 on
   2026-10-11 (probably replaced by a later beta). XLua 2.0.0-b3 (github.com/X-Plane/XLua, 2026-10-01,
   MIT) ships Lua stubs "auto-generated from the SDK headers" (`include/XPLM*.lua`, its docs) that list the
   440 API: Panel Graphics, browser devices, maps, SVT. Copy in `toolchain/xlua-2.0.0-b3/`. API doc
   sites: https://xpsdk-api.docs.staging.x-plane.com, https://xlua-api.docs.staging.x-plane.com [sourced].
2. CEF on an avionics device: **supported** for devices a plugin creates: `contentType =
   xplm_WindowContentTypeBrowser`, driven with `XPLMAvionicsSetURL`; "Browser content is only valid for
   devices you create here, not when customising a built-in device" (XLua 2.0.0-b3
   `include/XPLMDisplay.lua:301`) [sourced]. In-sim test: the display variant (`docs/60` §10.1 run 5).
3. The exact Panel Graphics API surface: now from the XLua 2.0.0-b3 stubs (`include/XPLMPanelGraphics.lua`,
   1,507 lines) rather than one example plugin.
4. XLua 2.0 marks v2 scripts with `--[[ XLua 2.0 ]]` as the literal first line and runs v1 scripts
   unchanged (`docs/migrating-v1-to-v2.md:125`; Laminar blog) [sourced]. Scripts live in
   `<plugin folder>/scripts/<name>/<name>.lua`.
