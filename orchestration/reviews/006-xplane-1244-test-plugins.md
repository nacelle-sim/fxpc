# Review 006 — X-Plane 12.4.4 test plugins

## Revision 1 + resumed conversation (2026-10-07 ~22:30–22:40, gemini-3.1-pro-high)

**Verdict: accepted.** The first run (conversation `72793c9a-20ed-472a-ae30-4b09bfc91e29`, 128 s,
124k tokens) ended on a denied `>` redirect with only the skeleton written. The resume-to-write
recovery (191 s, 142k tokens, no denials) produced the report.

| Claim | Check by Claude | Result |
|---|---|---|
| Panel Graphics on an avionics device: `contentType = XPLMWindowContentType.xplm_WindowContentTypePanelGraphics`, then `XPLMCreateAvionicsEx` (`LuaPanelGraphicsTestPlugin.lua:1445-1448`) | `sed -n 1440,1460p` | ✓ |
| `XPLMLinesWithWidth` :114, `XPLMFontDrawString` :140, `XPLMScissorPush` :711 | `sed` | ✓ |
| CEF shown in a window: `XPLMCreateWindowEx` with `contentType = …xplm_WindowContentTypeBrowser` (`CefTestPluginLua.lua:472-480`) | `sed` | ✓; no "avionic" anywhere in `CefTestPluginLua/` |
| ImGui via `XLuaCreateImguiWindow` (`LuaImguiTestPlugin.lua:167`) | `sed` | ✓ |
| New names absent from the 4.3.0 headers | `rg -l` in `xplane-sdk/CHeaders`: 0 hits each for `XPLMLinesWithWidth`, `XPLMFontDrawString`, `XPLMScissorPush`, `XPLMWindowSetURL`, `XPLMWindowAddBrowserFunction`, `XPLMWindowContentType`; `XPLMCreateAvionicsEx` present | ✓ |

**Added by Claude** (same lines, missed by agy): `XPLMCreateSVTDisplay` (synthetic-vision display;
the comment says "What the G1000 PFD uses", `LuaPanelGraphicsTestPlugin.lua:1452-1455`) and
`XPLMAvionicsSetTouchEventHandler` (`:1450`). Windows and avionics devices take the **same**
`XPLMWindowContentType` enum, so a browser content type on an avionics device is plausible but
**not shown** in any example [unverified].
