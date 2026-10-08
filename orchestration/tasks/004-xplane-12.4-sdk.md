# 004 — X-Plane 12.4 SDK and sim changes for avionics/systems integration

| | |
|---|---|
| Revision | 1 (2026-10-07) |
| Suggested model | gemini-3.1-pro-high |
| Rough runtime | 10–20 min [guess] |
| Extra flags | none (agy does not read the X-Plane install; the facts are below) |
| Output | `orchestration/reports/004-xplane-12.4-sdk.md` |

## Goal

Document what the X-Plane plugin SDK and the sim offer, as of X-Plane 12.4.x, for integrating aircraft
systems and avionics. Yosh runs **12.4.4-b4**, a beta. Go version by version, with sources, and mark
beta-only features.

**Do not describe any feature you have not found a source for.** Rumours and forum claims go in the
separate "Unconfirmed" table, with their URL.

## Inputs

X-Plane install facts, recorded by Claude on 2026-10-07 (agy does not read the install; cite these
as "brief 004"):
- **Installed version: 12.4.4-b4** (beta). Yosh confirmed it; `X-Plane-x86_64`, `Plane Maker-x86_64`
  and `Airfoil Maker-x86_64` were all modified 2026-10-06 15:34:08 -0400.
- `Log.txt` lags because X-Plane has not been launched since the update. Its line 1 reads
  `Log.txt for X-Plane 12.4.4-b3-5bfd5a53 (build 124413 Intel 64-bit, Vulkan 2405002687eb6dfc5b7754f7e59649ff0cc0f6d9)`,
  line 2 `Compiled on Sep 30 2026 13:45:45` (from a 2026-10-03 launch).
- `Resources/plugins/DataRefs.txt`: line 1 is `2 1210 Tue Oct  6 15:00:48 2026`, followed by 5,688
  non-empty entry lines. Entries by prefix: `sim/cockpit2/` 1,564; `sim/flightmodel/` 752;
  `sim/operation/override/` 68; `sim/aircraft/` 570; `sim/graphics/` 205.
- `Resources/plugins/Commands.txt`: no header line; 3,165 non-empty entry lines.
- No `XPLM*.h` headers anywhere under `Resources/` (searched to depth 5).

Local (read-only), inside the repo:
- If present, `helpful-repos/xplane-sdk/` (an SDK download Yosh may add): `CHEADERS/XPLM/*.h`, its
  readme and license, and the `#if defined(XPLM…)` version guards that show which API version each
  function belongs to. Also search `helpful-repos/` for any other `XPLM*.h` or `XPWidgets*.h`
  (`rg --files --no-ignore helpful-repos | grep -E 'XP(LM|Widgets)[^/]*\.h$'`).

Web, if you can fetch URLs:
- https://developer.x-plane.com/sdk/: the SDK reference and download pages, plus any "what's new" or
  changelog page for the SDK.
- The official X-Plane 12 release notes covering 12.1 through 12.4.x (find Laminar Research's page and
  give its URL).
- The X-Plane Web API documentation on developer.x-plane.com (REST/WebSocket, and the versions in which
  dataref/command access and flight start/update were added).

## Exclusions

- No third-party plugin source. No forums, except in "Unconfirmed".
- Do not install, run or launch anything, including X-Plane. Do not read `/mnt/data/X-Plane 12/`:
  it is outside the workspace, and its facts are above.
- Do the local part first and write the report; web fetches come last (rule 13).

## Questions

1. **Versions:** the installed X-Plane version (from the facts above); the latest SDK version on the
   download page; whether a beta SDK exists for 12.4.x; the SDK license.
2. **Feature table, by API version** (XPLM 3.x → 4.x and anything newer). Cover every feature that
   matters for aircraft systems and avionics:
   - custom avionics devices and glass displays
   - callbacks into built-in avionics
   - dataref and command APIs, including enumeration and introspection
   - navigation and flight-plan (FMS) APIs
   - weather
   - sound (FMOD)
   - instancing
   - map
   - the web API

   Give exact function and type names as written in the headers or docs, with path:line or URL.
3. **What changed in 12.4.x specifically** (release notes), especially anything mentioning the SDK,
   plugins, avionics, systems, electrical, FMS or displays. Mark beta-only items.
4. **DataRefs.txt / Commands.txt:** copy the facts above into section 4. If the release notes or SDK
   docs explain the DataRefs.txt header format (`2 1210 …`), cite that.
5. **Plugin hosting options named in official Laminar sources** (C/C++ XPLM plugins, Lua through
   XLua, others): only what those sources say, with the URL.

## Output schema

~~~markdown
# 004 — X-Plane 12.4 SDK and sim changes

Brief: 004 rev 1 · Model: … · Date: … · X-Plane: 12.4.4-b4 installed (Log.txt still b3) · SDK seen: <version, or "none on disk">

## 1. Versions and license
| Item | Value | Citation |
|---|---|---|

## 2. Feature table
| Feature | Exact API names | API version (XPLM…) | X-Plane version | Beta-only? | Relevance | Citation |
|---|---|---|---|---|---|---|

Relevance: displays / systems / FMS / sound / weather / web API.

## 3. 12.4.x changes
| Version (beta or release) | Change (as worded in the notes, ≤3 lines) | Relevance | URL |
|---|---|---|---|

## 4. DataRefs.txt and Commands.txt
| File | Header line(s) | Entries | Per-prefix counts |
|---|---|---|---|

## 5. Plugin hosting options (official sources only)
| Option | What the source says (≤3 lines) | URL |
|---|---|---|

## Unconfirmed
| Claim | Where seen (URL) | Why unconfirmed |
|---|---|---|

## Commands used

## Could not do / open issues
~~~

## Acceptance criteria

- Every feature row has exact API names and a citation. Nothing without a source appears outside
  "Unconfirmed".
- Every 12.4.x item says whether it is beta-only (yes / no / unknown).
- If the web was unreachable and no SDK is on disk, the report says so and lists exactly which files
  Yosh should download, and from where.

*Every factual claim must cite path:line or a URL; mark anything else [inferred].*
