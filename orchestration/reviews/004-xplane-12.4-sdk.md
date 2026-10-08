# Review 004 — X-Plane 12.4 SDK and sim changes

## Revision 1 (run 2026-10-07 ~22:22, gemini-3.1-pro-high)

**Verdict: accepted with corrections (applied in the report, marked "corrected by Claude").**
Conversation `89ca9bc1-389f-4be6-b540-e14f6c4351db`, 338 s, 294,847 tokens, no denials; web fetches
worked on the allow-listed sites.

| Claim | Check by Claude | Result |
|---|---|---|
| 12.4.4 release notes list "X-Plane SDK 440 – Beta 4", "Panel Graphics and ImGui", CEF, XLua 2.0.0 | fetched https://www.x-plane.com/kb/x-plane-12-4-4-release-notes/ | ✓ all present; CEF line quoted verbatim in the report addendum |
| SDK blog: Panel Graphics API, CEF, XLua 2.0 | fetched https://www.x-plane.com/2026/09/whats-new-in-12-4-4-the-sdk-update/ | ✓ |
| "Each plugin now gets its own avionics handle"; EOSID support | release notes | ✓ |
| `XPLMCreateAvionics_t` at `XPLMDisplay.h:670`, `XPLM410` | `sed -n 670p`; guard at line 666 | ✓ |
| `XPLMCustomizeAvionics_t` at `:487` under `XPLM400` | guard at line 459 is `XPLM410` | ✗ → corrected |
| `XPLMCountFMSFlightPlanEntries` at `XPLMNavigation.h:350` | `sed -n 350p` | ✓ |
| Weather `XPLM420` at `XPLMWeather.h:209` | `sed -n 209p` = `#if defined(XPLM420)` | ✓ |
| `XPLMInitFlight` cited to `README.txt:87` | line 87 is the 4.1.0 entry; 4.3.0 is lines 33–41 | ✗ → corrected |

Gap: the report did not name the **Panel Graphics API** (the blog's headline item, and the best fit for
rebuilt cockpit displays). Claude added it, with CEF's stated scope, to the report. Its API names
need the SDK 440 beta headers, which are not on disk.
