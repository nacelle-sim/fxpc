--[[ XLua 2.0 ]]
-- FXPC proving test (docs/60 §4, rows "Display tech" and "EFB host"). Not part of the aircraft:
-- `./fxpc variant display` installs it in a separate test aircraft.
--
-- Two cockpit devices on two of FBW's screens (overlays/models.toml [[screen]] binds them):
--   fxpc_test_pfd_capt  captain PFD (SCREEN_DU_PFDL)  Panel Graphics test pattern
--   fxpc_test_efb_capt  captain EFB (SCREEN_EFB)      CEF browser device showing web/index.html
-- API as in XLua 2.0.0-b3 (include/XPLMDisplay.lua, include/XPLMPanelGraphics.lua) and Laminar's
-- LuaPanelGraphicsTestPlugin / CefTestPluginLua examples. Everything this script does is logged
-- with the prefix "FXPC display test:" so a run can be read from Log.txt.
--
-- Copyright (C) 2026 FXPC. GPLv3.

require("XPLMDisplay")
require("XPLMPanelGraphics")
require("XPLMDataAccess")
require("XPLMUtilities")
require("XPLMPlanes")

local TAG = "FXPC display test: "
local function log(msg) XPLMDebugString(TAG .. msg .. "\n") end

-- Screen sizes from FBW's screen quads [measured: PFD 159 x 209 mm, EFB 222 x 156 mm].
local PW, PH = 768, 1024
local EW, EH = 1280, 896

local s_font, s_pfd, s_efb = nil, nil, nil
local s_frames = 0
local s_dr = {}

local function script_dir()
	local src = debug.getinfo(1, "S").source
	if src:sub(1, 1) == "@" then
		return src:sub(2):match("^(.*)[/\\]")
	end
	local m = XPLMGetNthAircraftModel(0)
	local p = type(m.outPath) == "table" and m.outPath[1] or m.outPath
	return (p or ""):match("^(.*)[/\\]") .. "/plugins/xlua2/scripts/fxpc_display_test"
end

local function rect(color, x0, y0, x1, y1)
	XPLMPolygon(color, { { x = x0, y = y0 }, { x = x0, y = y1 }, { x = x1, y = y1 }, { x = x1, y = y0 } }, 4)
end

local function value(name)
	local d = s_dr[name]
	if d == nil then
		d = XPLMFindDataRef(name) or false
		s_dr[name] = d
	end
	if not d then return nil end
	return XPLMGetDataf(d)   -- our status datarefs publish int and float, not double
end

local s_seen = {}
local function report(which, handle, bus)
	local bound = handle and XPLMIsAvionicsBound(handle)
	local key = tostring(bound) .. " " .. tostring(bus)
	if s_seen[which] ~= key then
		s_seen[which] = key
		log(string.format("%s bound=%s bus volts ratio=%s (-1 = not bound to this aircraft)", which,
			tostring(bound), tostring(bus)))
	end
end

-- PFD test pattern: orientation, colour, text and live data in one picture.
local function pfd_draw(ref)
	s_frames = s_frames + 1
	if s_frames == 1 or s_frames % 600 == 0 then report("PFD (draw)", s_pfd, "n/a") end
	local white = XPLMMakeColor(1, 1, 1, 1)
	rect(XPLMMakeColor(0.02, 0.05, 0.15, 1), 0, 0, PW, PH)
	-- grid every 128 px
	local grid = XPLMMakeColor(0.3, 0.3, 0.4, 1)
	for x = 128, PW - 1, 128 do XPLMLinesWithWidth(grid, 1, { { x = x, y = 0 }, { x = x, y = PH } }, 2) end
	for y = 128, PH - 1, 128 do XPLMLinesWithWidth(grid, 1, { { x = 0, y = y }, { x = PW, y = y } }, 2) end
	-- corner markers: top-left red, top-right green, bottom-left blue, bottom-right yellow
	local m = 96
	rect(XPLMMakeColor(1, 0, 0, 1), 0, PH - m, m, PH)
	rect(XPLMMakeColor(0, 1, 0, 1), PW - m, PH - m, PW, PH)
	rect(XPLMMakeColor(0, 0.3, 1, 1), 0, 0, m, m)
	rect(XPLMMakeColor(1, 1, 0, 1), PW - m, 0, PW, m)
	-- border
	XPLMLineLoopWithWidth(white, 4, { { x = 2, y = 2 }, { x = 2, y = PH - 2 }, { x = PW - 2, y = PH - 2 }, { x = PW - 2, y = 2 } }, 4)
	-- arrow pointing up, centred
	XPLMPolygon(white, { { x = PW / 2 - 60, y = PH - 260 }, { x = PW / 2, y = PH - 160 }, { x = PW / 2 + 60, y = PH - 260 } }, 3)
	local J = XPLMJustification_t
	XPLMFontDrawString(s_font, white, 44, PW / 2, PH - 140, "TOP", J.xplm_JustCenter)
	XPLMFontDrawString(s_font, white, 36, PW / 2, PH / 2 + 80, "FXPC PANEL GRAPHICS", J.xplm_JustCenter)
	XPLMFontDrawString(s_font, white, 28, PW / 2, PH / 2 + 30, "captain PFD, 768 x 1024", J.xplm_JustCenter)
	XPLMFontDrawString(s_font, white, 28, 120, 140, "LEFT", J.xplm_JustLeft)
	XPLMFontDrawString(s_font, white, 28, PW - 120, 140, "RIGHT", J.xplm_JustRight)
	-- live values: a rotating needle (proves redraw) and the systems plugin's state
	local t = value("sim/time/total_running_time_sec") or 0
	local a = math.rad((t * 45) % 360)
	local cx, cy, r = PW / 2, PH / 2 - 180, 110
	XPLMLineLoopWithWidth(white, 3, (function()
		local v = {}
		for i = 0, 35 do v[#v + 1] = { x = cx + r * math.cos(i * math.pi / 18), y = cy + r * math.sin(i * math.pi / 18) } end
		return v
	end)(), 36)
	XPLMLinesWithWidth(XPLMMakeColor(0, 1, 0, 1), 6, { { x = cx, y = cy }, { x = cx + r * math.sin(a), y = cy + r * math.cos(a) } }, 2)
	local running = value("fxpc/systems/running")
	local dcess = value("fxpc/lvar/A32NX_ELEC_DC_ESS_BUS_IS_POWERED")
	XPLMFontDrawString(s_font, white, 26, PW / 2, 330, string.format("frames %d   time %.1f s", s_frames, t), J.xplm_JustCenter)
	XPLMFontDrawString(s_font, white, 26, PW / 2, 290,
		string.format("FBW systems %s   DC ESS %s", running == 1 and "RUNNING" or "not running",
			dcess == nil and "?" or (dcess > 0.5 and "POWERED" or "off")), J.xplm_JustCenter)
end

-- Full brightness whatever the bus: the test is about drawing, not power. X-Plane passes the bus ratio
-- in: 1.0 for a device on no bus, -1 if the device is not bound to the aircraft (XLua 2.0.0-b3
-- include/XPLMDisplay.lua:267). Logged on the first call and on every change, with XPLMIsAvionicsBound,
-- so Log.txt shows whether the screens object picked the device up (sim run 5: drew, never shown).
local function pfd_brightness(rheo, ambient, bus, ref) report("PFD", s_pfd, bus); return 1.0 end
local function efb_brightness(rheo, ambient, bus, ref) report("EFB", s_efb, bus); return 1.0 end

function XPluginStart()
	log("start, XLua " .. tostring(XLuaPluginVersion))
	s_font = XPLMCreateFont(XPLMCharSet_t.xplm_CharSetUnicode)
	XPLMFontAddFace(s_font, "Resources/fonts/DejaVuSans.ttf")
	return true
end

function XPluginEnable()
	s_pfd = XPLMCreateAvionicsEx({
		screenWidth = PW, screenHeight = PH, bezelWidth = PW, bezelHeight = PH,
		drawCallback = pfd_draw, brightnessCallback = pfd_brightness,
		deviceID = "fxpc_test_pfd_capt", deviceName = "FXPC test: captain PFD (Panel Graphics)",
		contentType = XPLMWindowContentType.xplm_WindowContentTypePanelGraphics,
	})
	log("Panel Graphics device fxpc_test_pfd_capt " .. (s_pfd and "created" or "NOT created"))
	-- X-Plane remembers a device's popup state in Output/preferences/Miscellaneous.prf
	-- (device_window_visible) [measured]; run 7 opened this one, so close it explicitly.
	if s_pfd then XPLMSetAvionicsPopupVisible(s_pfd, false) end

	local url = "file://" .. script_dir():gsub(" ", "%%20") .. "/web/index.html"
	s_efb = XPLMCreateAvionicsEx({
		screenWidth = EW, screenHeight = EH, bezelWidth = EW, bezelHeight = EH,
		brightnessCallback = efb_brightness,
		deviceID = "fxpc_test_efb_capt", deviceName = "FXPC test: captain EFB (CEF)",
		contentType = XPLMWindowContentType.xplm_WindowContentTypeBrowser,
		browserLoadFinishedFunc = function(id, u, ref) log("EFB page loaded: " .. tostring(u)) end,
		browserLoadErrorFunc = function(id, u, err, ref) log("EFB page FAILED: " .. tostring(u) .. " " .. tostring(err)) end,
	})
	log("browser device fxpc_test_efb_capt " .. (s_efb and "created" or "NOT created"))
	if s_efb then
		XPLMAvionicsSetURL(s_efb, url)
		log("EFB url " .. url)
	end
	return true
end

function XPluginDisable()
	if s_pfd then XPLMDestroyAvionics(s_pfd); s_pfd = nil end
	if s_efb then XPLMDestroyAvionics(s_efb); s_efb = nil end
	log("disabled after " .. s_frames .. " PFD frames")
end

function XPluginStop()
	if s_font then XPLMDestroyFont(s_font); s_font = nil end
end
