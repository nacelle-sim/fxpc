# 006 — X-Plane 12.4.4 beta: new SDK APIs as used in Laminar's test plugins

| | |
|---|---|
| Revision | 1 (2026-10-07) |
| Suggested model | gemini-3.1-pro-high |
| Rough runtime | 3–8 min [guess] |
| Extra flags | none |
| Output | `orchestration/reports/006-xplane-1244-test-plugins.md` |

## Goal

The X-Plane 12.4.4 betas add the SDK 440 features (Panel Graphics API, CEF, Dear ImGui hooks, XLua 2.0).
Their C headers are not available to us (the SDK on disk, `xplane-sdk/`, is 4.3.0). X-Plane does ship
Laminar's own **test plugins** that use these APIs. Extract, from those files, the exact API names and
how they are called, so `docs/40` can describe the new APIs with citations.

The key question for this project: **can a CEF browser, or Panel Graphics, draw onto a cockpit
display surface (an avionics device), or only into a window?** Answer only from the code; mark
anything else [inferred].

These files are Laminar's (part of X-Plane), so quoting short API-usage lines is fine (rule 7 still
caps quotes at 3 lines).

## Inputs

`xplane-sdk/xp1244b4-test_plugins/`, a copy Claude made on 2026-10-07 of
`/mnt/data/X-Plane 12/Resources/test_plugins/` from X-Plane 12.4.4-b4 (216 KB, 4,073 lines of Lua):

- `LuaPanelGraphicsTestPlugin/LuaPanelGraphicsTestPlugin.lua`
- `CefTestPluginLua/CefTestPluginLua.lua` and `CefTestPluginLua/web/` (`index.html`, `main.js`,
  `page2.html`, `slow.html`, `style.css`)
- `LuaImguiTestPlugin/LuaImguiTestPlugin.lua`
- `XLua2DirectLoaderTest/XLua2DirectLoaderTest.lua`, `LuaXplmTest/LuaXplmTest.lua`,
  `LuaArrayDataRefTest/LuaArrayDataRefTest.lua`, `NoDrawWindowLuaTest/`, `ErrorHandlingLuaTestPlugin/`,
  `ShutdownAssertLuaTest/`, `TcasOverrideReleaseTest/`, `ProLicenseLuaTest/`

For comparison with the 4.3.0 API: `xplane-sdk/CHeaders/XPLM/*.h`.

## Exclusions

Nothing outside the two folders above. No web.

## Questions

1. **Panel Graphics API:** every distinct function or method name used, grouped (paths and shapes,
   text and fonts, images and textures, gradients, clipping, transforms, other), with one example
   path:line each. Where is the drawing attached (avionics device, window, both)? Which call
   establishes it?
2. **CEF:** every distinct API name used (create, navigate, destroy, JS↔Lua functions such as
   `AddBrowserFunction` and `XPLMReturnString`, input). Where is the browser shown: a window, an
   avionics device, a texture? Cite the call. How does `main.js` call back into Lua?
3. **ImGui:** how a window is created and drawn; whether any example draws ImGui on an avionics screen.
4. **XLua 2.0:** the loader pattern (`XLua2DirectLoaderTest`), and which XPLM areas the `LuaXplmTest`
   exercises (datarefs, commands, avionics, menus, …), as a list of API names.
5. **Array datarefs and TCAS override:** the API names used.
6. **New vs 4.3.0:** which of the names found are **not** in `xplane-sdk/CHeaders/XPLM/*.h`. Check
   with `rg -l <name> xplane-sdk/CHeaders`.

## Method notes

Use only PROTOCOL rule 2 commands, one simple command at a time (rule 15), for example
`rg -n -o '[A-Za-z_]+\.[A-Za-z_]+\(' <file> | sort | uniq -c`, `rg -n 'XPLM[A-Za-z]+' <file>`,
`sed -n 'A,Bp' <file>`. Create the report first and update it after each question (rule 14).

## Output schema

~~~markdown
# 006 — X-Plane 12.4.4 test plugins: new SDK APIs

Brief: 006 rev 1 · Model: … · Date: … · Source: X-Plane 12.4.4-b4 test_plugins (copy)

## 1. Panel Graphics
| Group | API name | Example path:line | In 4.3.0 headers? |
|---|---|---|---|
Attachment target: … (path:line)

## 2. CEF
| API name | Purpose (from usage, ≤1 line) | Example path:line | In 4.3.0 headers? |
|---|---|---|---|
Where the browser is shown: … (path:line)
JS ↔ Lua bridge: … (path:line)

## 3. ImGui
## 4. XLua 2.0
## 5. Array datarefs and TCAS override
## 6. Names not in the 4.3.0 headers
## Answer to the key question
| Surface | Panel Graphics | CEF | ImGui | Evidence |
|---|---|---|---|---|

## Commands used

## Could not do / open issues
~~~

## Acceptance criteria

- Every API name is cited to path:line; question 6 is backed by `rg` results.
- The key question is answered from code, or marked [unverified] with what is missing.

*Every factual claim must cite path:line or a URL; mark anything else [inferred].*
