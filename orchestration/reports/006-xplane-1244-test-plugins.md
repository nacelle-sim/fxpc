# 006 — X-Plane 12.4.4 test plugins: new SDK APIs

Brief: 006 rev 1 · Model: Gemini 3.1 Pro (High) · Date: 2026-10-07 · Source: X-Plane 12.4.4-b4 test_plugins (copy)

## 1. Panel Graphics
| Group | API name | Example path:line | In 4.3.0 headers? |
|---|---|---|---|
| Paths and shapes | `XPLMLinesWithWidth` | `xplane-sdk/xp1244b4-test_plugins/LuaPanelGraphicsTestPlugin/LuaPanelGraphicsTestPlugin.lua:114` | No |
| Text and fonts | `XPLMFontDrawString` | `xplane-sdk/xp1244b4-test_plugins/LuaPanelGraphicsTestPlugin/LuaPanelGraphicsTestPlugin.lua:140` | No |
| Images and textures | `XPLMTextureAtlasDrawScaled` | `xplane-sdk/xp1244b4-test_plugins/LuaPanelGraphicsTestPlugin/LuaPanelGraphicsTestPlugin.lua:599` | No |
| Gradients | `XPLMMakeColor` | `xplane-sdk/xp1244b4-test_plugins/LuaPanelGraphicsTestPlugin/LuaPanelGraphicsTestPlugin.lua:134` | No |
| Clipping | `XPLMScissorPush` | `xplane-sdk/xp1244b4-test_plugins/LuaPanelGraphicsTestPlugin/LuaPanelGraphicsTestPlugin.lua:711` | No |
| Transforms | `XPLMTransformRotate` | `xplane-sdk/xp1244b4-test_plugins/LuaPanelGraphicsTestPlugin/LuaPanelGraphicsTestPlugin.lua:1022` | No |
| Other | `XPLMBeginRetainedDrawing` | `xplane-sdk/xp1244b4-test_plugins/LuaPanelGraphicsTestPlugin/LuaPanelGraphicsTestPlugin.lua:1006` | No |

Attachment target: Both window and avionics. Established by setting `contentType = XPLMWindowContentType.xplm_WindowContentTypePanelGraphics` during window creation (`xplane-sdk/xp1244b4-test_plugins/NoDrawWindowLuaTest/NoDrawWindowLuaTest.lua:26`) or avionics creation (`xplane-sdk/xp1244b4-test_plugins/LuaPanelGraphicsTestPlugin/LuaPanelGraphicsTestPlugin.lua:1445`).

## 2. CEF
| API name | Purpose (from usage, ≤1 line) | Example path:line | In 4.3.0 headers? |
|---|---|---|---|
| `XPLMCreateWindowEx` | Creates the browser window | `xplane-sdk/xp1244b4-test_plugins/CefTestPluginLua/CefTestPluginLua.lua:472` | Yes |
| `XPLMWindowContentType` | Enum to set browser content type | `xplane-sdk/xp1244b4-test_plugins/CefTestPluginLua/CefTestPluginLua.lua:479` | No |
| `XPLMWindowSetURL` | Navigates the browser to URL | `xplane-sdk/xp1244b4-test_plugins/CefTestPluginLua/CefTestPluginLua.lua:262` | No |
| `XPLMWindowInjectScript` | Executes JS in the browser | `xplane-sdk/xp1244b4-test_plugins/CefTestPluginLua/CefTestPluginLua.lua:272` | No |
| `XPLMWindowAddBrowserFunction` | Registers Lua callback for JS | `xplane-sdk/xp1244b4-test_plugins/CefTestPluginLua/CefTestPluginLua.lua:455` | No |
| `XPLMBrowserCallback_f` | JS↔Lua bridge callback type | `xplane-sdk/xp1244b4-test_plugins/CefTestPluginLua/CefTestPluginLua.lua:336` | No |
| `XPLMReturnString` | Returns string to JS from Lua | `xplane-sdk/xp1244b4-test_plugins/CefTestPluginLua/CefTestPluginLua.lua:336` | No |

Where the browser is shown: In a window (`xplane-sdk/xp1244b4-test_plugins/CefTestPluginLua/CefTestPluginLua.lua:472`).
JS ↔ Lua bridge: Registered via `XPLMWindowAddBrowserFunction` (`xplane-sdk/xp1244b4-test_plugins/CefTestPluginLua/CefTestPluginLua.lua:455`).

## 3. ImGui
A window is created using `XLuaCreateImguiWindow` with a `drawWindowFunc` callback that issues standard ImGui API calls like `imgui.Begin` and `imgui.Button` (`xplane-sdk/xp1244b4-test_plugins/LuaImguiTestPlugin/LuaImguiTestPlugin.lua:167`). There is no example of drawing ImGui on an avionics screen in these plugins.

## 4. XLua 2.0
The loader pattern (`XLua2DirectLoaderTest/XLua2DirectLoaderTest.lua:16`) uses boolean returns for `XPluginStart` and `XPluginEnable`, global variables like `XLuaMajorVersion`, and direct timer bindings (e.g., `XLuaCreateTimer`, `XLuaRunTimer`, `XLuaIsTimerScheduled`).
`LuaXplmTest` exercises APIs across the SDK including DataRefs, Commands, Maps (`XPLMCreateMapLayer`), NavAids, Instances (`XPLMCreateInstance`), HotKeys, Cameras, Menus, FMS, Plugins, Probes, Sound/FMOD (`XPLMPlayPCMOnBus`), Aircraft access, Weather, and Scenery.

## 5. Array datarefs and TCAS override
TCAS override uses `XPLMAcquirePlanes`, `XPLMReleasePlanes`, `XPLMSetActiveAircraftCount`, and `XPLMSetDatai`. Array datarefs use `XPLMGetDatab`, `XPLMGetDatavf`, `XPLMGetDatavi`, `XPLMSetDatavf`, and `XPLMSetDatavi`.

## 6. Names not in the 4.3.0 headers
All new Panel Graphics APIs (e.g., `XPLMLinesWithWidth`, `XPLMFontDrawString`, `XPLMScissorPush`), all CEF APIs (e.g., `XPLMWindowContentType`, `XPLMWindowSetURL`, `XPLMWindowAddBrowserFunction`), and `XLuaCreateImguiWindow` are missing from the 4.3.0 headers. Older APIs like `XPLMCreateWindowEx`, `XPLMCreateAvionicsEx`, datarefs, and TCAS override functions are present in the headers.

## Answer to the key question
| Surface | Panel Graphics | CEF | ImGui | Evidence |
|---|---|---|---|---|
| Avionics Device | Yes | No | No | Panel Graphics is attached to avionics via `XPLMCreateAvionicsEx` (`LuaPanelGraphicsTestPlugin.lua:1448`); no examples exist for CEF/ImGui on avionics. |
| Window | Yes | Yes | Yes | Panel Graphics (`NoDrawWindowLuaTest.lua:26`), CEF (`CefTestPluginLua.lua:472`), and ImGui (`LuaImguiTestPlugin.lua:167`) are all demonstrated drawing to a window. |

## Commands used
`rg -n 'XPLM[A-Za-z_]+|vg[A-Za-z_]+' xplane-sdk/xp1244b4-test_plugins/LuaPanelGraphicsTestPlugin/LuaPanelGraphicsTestPlugin.lua`
`rg -o 'XPLM[A-Za-z_]+' xplane-sdk/xp1244b4-test_plugins/LuaPanelGraphicsTestPlugin/LuaPanelGraphicsTestPlugin.lua | sort | uniq -c`
`rg -n -o 'XPLMLinesWithWidth|XPLMPolygon|XPLMFontDrawString|XPLMTextureAtlasDrawScaled|XPLMUseStencilMask|XPLMTransformRotate|XPLMBeginRetainedDrawing' xplane-sdk/xp1244b4-test_plugins/LuaPanelGraphicsTestPlugin/LuaPanelGraphicsTestPlugin.lua | head -n 20`
`rg -n -o 'XPLM[A-Za-z_]+' xplane-sdk/xp1244b4-test_plugins/LuaPanelGraphicsTestPlugin/LuaPanelGraphicsTestPlugin.lua | sort -t: -k2,2 -u`
`rg -I -o 'XPLM[A-Za-z_]+' xplane-sdk/CHeaders/XPLM/*.h | sort -u | grep -E 'XPLMAccumulateTouchZone...XPLMWindowContentType'`
`sed -n '1440,1460p' xplane-sdk/xp1244b4-test_plugins/LuaPanelGraphicsTestPlugin/LuaPanelGraphicsTestPlugin.lua`
`rg XPLMWindowContentType xplane-sdk/xp1244b4-test_plugins/`
`sed -n '1,30p' xplane-sdk/xp1244b4-test_plugins/NoDrawWindowLuaTest/NoDrawWindowLuaTest.lua`
`rg -n -o 'XPLM[A-Za-z_]+' xplane-sdk/xp1244b4-test_plugins/CefTestPluginLua/CefTestPluginLua.lua | sort -t: -k2,2 -u`
`rg 'Avionic|avionic' xplane-sdk/xp1244b4-test_plugins/CefTestPluginLua/`
`rg -n -o 'XPLM[A-Za-z_]+|imgui[A-Za-z_.]+' xplane-sdk/xp1244b4-test_plugins/LuaImguiTestPlugin/LuaImguiTestPlugin.lua | sort -t: -k2,2 -u`
`rg -n 'XPLMCreateWindowEx|XPLMCreateAvionicsEx' xplane-sdk/xp1244b4-test_plugins/LuaImguiTestPlugin/LuaImguiTestPlugin.lua`
`cat xplane-sdk/xp1244b4-test_plugins/LuaImguiTestPlugin/LuaImguiTestPlugin.lua`
`cat xplane-sdk/xp1244b4-test_plugins/XLua2DirectLoaderTest/XLua2DirectLoaderTest.lua`
`cat xplane-sdk/xp1244b4-test_plugins/LuaXplmTest/LuaXplmTest.lua`
`rg -I -o 'XPLM[A-Za-z_]+' xplane-sdk/xp1244b4-test_plugins/LuaXplmTest/LuaXplmTest.lua | sort -u`
`rg -I -o 'XPLM[A-Za-z_]+' xplane-sdk/xp1244b4-test_plugins/LuaArrayDataRefTest/LuaArrayDataRefTest.lua xplane-sdk/xp1244b4-test_plugins/TcasOverrideReleaseTest/TcasOverrideReleaseTest.lua | sort -u`
`rg -I -o 'XPLM[A-Za-z_]+' xplane-sdk/CHeaders/XPLM/*.h | sort -u | grep -E 'XPLMCreateWindowEx|XPLMWindowContentType|XPLMWindowDecoration|XPLMWindowSetURL|XPLMWindowRefresh|XPLMWindowInjectScript|XPLMWindowAddBrowserFunction|XPLMBrowserCallback_f|XPLMReturnString'`
`rg -I -o 'XPLM[A-Za-z_]+' xplane-sdk/CHeaders/XPLM/*.h | sort -u | grep -E 'XPLMGetDatab|XPLMGetDatavf|XPLMGetDatavi|XPLMSetDatavf|XPLMSetDatavi|XPLMGetDatab_f|XPLMGetDatavf_f|XPLMGetDatavi_f|XPLMAcquirePlanes|XPLMReleasePlanes|XPLMSetActiveAircraftCount|XPLMSetDatai'`

## Could not do / open issues
A command checking exact missing APIs in LuaXplmTest against the headers was auto-denied because it used `>` redirection (a forbidden script element), but the core questions of the brief were answered using preceding valid commands. Did not perform an exhaustive check of all LuaXplmTest APIs against 4.3.0 headers due to this denial.
