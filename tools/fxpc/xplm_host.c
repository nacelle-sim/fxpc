/* xplm_host: a minimal stand-in for X-Plane's plugin host, for the static gate (tools/fxpc/check.py).
 *
 * It implements the XPLM functions the FXPC systems plugin imports (signatures from the X-Plane SDK
 * 4.3.0 headers), loads the real .xpl with dlopen, and drives its lifecycle like X-Plane does:
 * XPluginStart, XPluginEnable, flight loops, XPluginDisable, XPluginStop. Sim datarefs are plain
 * variables here. Script (argv[2..]): "frames N", "simt NAME TYPEBITS VALUE" (declare a sim dataref),
 * "sim NAME VALUE", "set NAME VALUE" (through the plugin's own write accessor), "expect NAME VALUE"
 * (through its read accessor). Declarations before the first "frames" exist when the plugin starts.
 *
 *   gcc -O1 -rdynamic -o xplm_host xplm_host.c -ldl
 *   xplm_host PLUGIN.xpl frames 3 sim sim/cockpit2/electrical/GPU_generator_on 1 frames 20 ...
 *
 * Cockpit devices (XPLM 440 avionics + Panel Graphics, xplane-sdk/xlua-master-headers): a device the plugin
 * creates is drawn once per frame; the stubs count primitives and check that transform and stencil calls
 * balance, that a mask is recorded with no rotation active, and that the plugin's XPLMCreateAvionics_t
 * has the 440 size. "HOST: device ..." reports each device's own counts (calls made while it draws); a
 * device left after disable, no draw, or an unbalanced draw fails the run, as does any Panel Graphics call
 * made outside a draw.
 *
 * Copyright (C) 2026 FXPC. GPLv3.
 */
#include <dlfcn.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef int (*GetI)(void *);
typedef void (*SetI)(void *, int);
typedef float (*GetF)(void *);
typedef void (*SetF)(void *, float);
typedef double (*GetD)(void *);
typedef void (*SetD)(void *, double);
typedef float (*FlightLoop)(float, float, int, void *);

enum { T_INT = 1, T_FLOAT = 2, T_DOUBLE = 4, T_FLOAT_ARRAY = 8, T_INT_ARRAY = 16 };

typedef struct {
    char name[256];
    int types, writable, owned;   /* owned: registered by the plugin */
    double value[16];             /* sim datarefs: scalar in [0], arrays in [0..15] */
    GetI gi; SetI si; GetF gf; SetF sf; GetD gd; SetD sd;
    void *rr, *wr;
} Dref;

static Dref drefs[8192];
static int ndrefs;
static FlightLoop loop_fn;
static void *loop_ref;
static const char *plugin_path;
static int log_lines;

static Dref *find(const char *name) {
    for (int i = 0; i < ndrefs; i++)
        if (drefs[i].types && !strcmp(drefs[i].name, name)) return &drefs[i];
    return NULL;
}

static Dref *sim(const char *name, int types, double v) {
    Dref *d = find(name);
    if (!d) { d = &drefs[ndrefs++]; snprintf(d->name, sizeof d->name, "%s", name); }
    d->types = types;
    for (int i = 0; i < 16; i++) d->value[i] = v;
    return d;
}

void XPLMDebugString(const char *s) { fputs(s, stdout); log_lines++; }
int XPLMGetMyID(void) { return 1; }
void XPLMEnableFeature(const char *f, int e) { (void)f; (void)e; }
void XPLMGetPluginInfo(int id, char *name, char *path, char *sig, char *desc) {
    (void)id;
    if (name) name[0] = 0;
    if (sig) sig[0] = 0;
    if (desc) desc[0] = 0;
    if (path) snprintf(path, 512, "%s", plugin_path);
}
void *XPLMFindDataRef(const char *name) { return find(name); }
int XPLMGetDataRefTypes(void *r) { return r ? ((Dref *)r)->types : 0; }
int XPLMGetDatai(void *r) { Dref *d = r; return d->owned ? (d->gi ? d->gi(d->rr) : 0) : (int)d->value[0]; }
float XPLMGetDataf(void *r) { Dref *d = r; return d->owned ? (d->gf ? d->gf(d->rr) : 0) : (float)d->value[0]; }
double XPLMGetDatad(void *r) { Dref *d = r; return d->owned ? (d->gd ? d->gd(d->rr) : 0) : d->value[0]; }

/* Read a plugin-owned dataref through whichever accessor it registered. */
static double read_any(Dref *d) {
    if (!d->owned) return d->value[0];
    if (d->gd) return d->gd(d->rr);
    if (d->gf) return d->gf(d->rr);
    if (d->gi) return d->gi(d->rr);
    return NAN;
}
int XPLMGetDatavf(void *r, float *out, int off, int max) {
    Dref *d = r; int n = 0;
    for (int i = off; i < 16 && n < max; i++, n++) if (out) out[n] = (float)d->value[i];
    return n;
}
int XPLMGetDatavi(void *r, int *out, int off, int max) {
    Dref *d = r; int n = 0;
    for (int i = off; i < 16 && n < max; i++, n++) if (out) out[n] = (int)d->value[i];
    return n;
}
/* The host has no byte-array (string) datarefs: nothing to copy. */
int XPLMGetDatab(void *r, void *out, int off, int max) { (void)r; (void)out; (void)off; (void)max; return 0; }
void *XPLMRegisterDataAccessor(const char *name, int types, int writable, GetI gi, SetI si, GetF gf, SetF sf,
                               GetD gd, SetD sd, void *a, void *b, void *c, void *e, void *f, void *g,
                               void *rr, void *wr) {
    (void)a; (void)b; (void)c; (void)e; (void)f; (void)g;
    if (find(name)) { printf("HOST: duplicate dataref %s\n", name); return NULL; }
    if (ndrefs >= 8192) { printf("HOST: too many datarefs\n"); return NULL; }
    Dref *d = &drefs[ndrefs++];
    snprintf(d->name, sizeof d->name, "%s", name);
    d->types = types; d->writable = writable; d->owned = 1;
    d->gi = gi; d->si = si; d->gf = gf; d->sf = sf; d->gd = gd; d->sd = sd; d->rr = rr; d->wr = wr;
    return d;
}
void XPLMUnregisterDataAccessor(void *r) { if (r) ((Dref *)r)->types = 0; }
void XPLMRegisterFlightLoopCallback(FlightLoop fn, float interval, void *ref) { (void)interval; loop_fn = fn; loop_ref = ref; }
void XPLMUnregisterFlightLoopCallback(FlightLoop fn, void *ref) { (void)ref; if (loop_fn == fn) loop_fn = NULL; }

/* ---- avionics devices and Panel Graphics (XPLMDisplay.h / XPLMPanelGraphics.h, XPLM 440) ---------- */
typedef struct {
    int structSize, screenWidth, screenHeight, bezelWidth, bezelHeight, screenOffsetX, screenOffsetY, drawOnDemand;
    void *bezelDrawCallback;
    void (*drawCallback)(void *);
    void *bezelClick, *bezelRightClick, *bezelScroll, *bezelCursor, *screenTouch, *screenRightTouch,
         *screenScroll, *screenCursor, *keyboard, *brightness;
    const char *deviceID, *deviceName;
    void *refcon;
    int contentType, windowWithChrome;           /* XPLM440 */
    void *browserLoadFinished, *browserLoadError; /* XPLM440 */
} CreateAvionics;
typedef struct { float x, y; } Vertex;
typedef struct {
    int live, w, h, draws, size_ok, masks; char id[65]; void (*draw)(void *); void *ref;
    long polys, lines, texts, bad;
} Device;
/* Every cockpit display is a device: 8 DUs, plus ISIS, RMPs, FCU, clock, RTPI, BAT, OITs, EFBs. */
#define MAX_DEVICES 32
static Device devices[MAX_DEVICES];
static int ndevices;
static Device *cur;   /* the device being drawn, NULL outside a draw */
static long pg_bad;   /* calls made outside any draw */
static int pg_depth, pg_rotated[64], pg_recording;

void *XPLMCreateAvionicsEx(CreateAvionics *p) {
    if (ndevices >= MAX_DEVICES || !p) return NULL;
    Device *d = &devices[ndevices++];
    d->live = 1; d->w = p->screenWidth; d->h = p->screenHeight; d->draw = p->drawCallback; d->ref = p->refcon;
    d->size_ok = p->structSize == (int)sizeof(CreateAvionics);
    snprintf(d->id, sizeof d->id, "%s", p->deviceID ? p->deviceID : "?");
    return d;
}
void XPLMDestroyAvionics(void *h) { if (h) ((Device *)h)->live = 0; }
int XPLMIsAvionicsBound(void *h) { return h != NULL; }
void XPLMSetAvionicsPopupVisible(void *h, int v) { (void)h; (void)v; }
void XPLMGetSystemPath(char *out) { strcpy(out, "./"); }

#define PG_CHECK() do { if (!cur) pg_bad++; } while (0)
#define BAD() do { if (cur) cur->bad++; else pg_bad++; } while (0)
#define COUNT(field) do { if (cur) cur->field++; } while (0)
unsigned XPLMMakeColor(float r, float g, float b, float a) {
    return ((unsigned)(r * 255) << 24) | ((unsigned)(g * 255) << 16) | ((unsigned)(b * 255) << 8) | (unsigned)(a * 255);
}
static void count_line(int n, int min) { PG_CHECK(); if (n < min) BAD(); COUNT(lines); }
void XPLMLinesWithWidth(unsigned c, float w, const Vertex *v, int n) { (void)c; (void)w; (void)v; count_line(n, 2); if (n % 2) BAD(); }
void XPLMLineStripWithWidth(unsigned c, float w, const Vertex *v, int n) { (void)c; (void)w; (void)v; count_line(n, 2); }
void XPLMLineLoopWithWidth(unsigned c, float w, const Vertex *v, int n) { (void)c; (void)w; (void)v; count_line(n, 2); }
void XPLMPolygon(unsigned c, const Vertex *v, int n) { (void)c; (void)v; PG_CHECK(); if (n < 3) BAD(); COUNT(polys); }
void *XPLMCreateFont(int charset) { (void)charset; static int font; return &font; }
void XPLMDestroyFont(void *f) { (void)f; }
int XPLMFontAddFace(void *f, const char *path) { (void)f; (void)path; return 1; }
void XPLMFontDrawString(void *f, unsigned c, float size, float x, float y, const char *s, int j) {
    (void)f; (void)c; (void)size; (void)x; (void)y; (void)j; PG_CHECK(); if (!s) BAD(); COUNT(texts);
}
void XPLMTransformPush(void) { PG_CHECK(); if (pg_depth < 63) pg_rotated[pg_depth + 1] = pg_rotated[pg_depth]; pg_depth++; }
void XPLMTransformPop(void) { PG_CHECK(); if (--pg_depth < 0) { BAD(); pg_depth = 0; } }
void XPLMTransformTranslate(float dx, float dy) { (void)dx; (void)dy; PG_CHECK(); if (!pg_depth) BAD(); }
void XPLMTransformRotate(float x, float y, float a) { (void)x; (void)y; (void)a; PG_CHECK(); if (!pg_depth) BAD(); else pg_rotated[pg_depth] = 1; }
void XPLMBeginSetupStencilMask(unsigned bits, unsigned mask) {
    PG_CHECK(); if (pg_recording || pg_rotated[pg_depth] || bits > 255 || mask > 255 || (bits & ~mask)) BAD(); pg_recording = 1;
}
void XPLMEndSetupStencilMask(void) { PG_CHECK(); if (!pg_recording) BAD(); pg_recording = 0; COUNT(masks); }
void XPLMUseStencilMask(unsigned bits, unsigned mask) { PG_CHECK(); if (pg_recording || bits > 255 || mask > 255) BAD(); }
void XPLMClearStencilMask(void) { PG_CHECK(); if (pg_recording) BAD(); }

static void draw_devices(void) {
    for (int i = 0; i < ndevices; i++) {
        Device *d = &devices[i];
        if (!d->live || !d->draw) continue;
        pg_depth = 0; pg_rotated[0] = 0; pg_recording = 0;
        cur = d;
        d->draw(d->ref);
        if (pg_depth != 0 || pg_recording) BAD();
        cur = NULL;
        d->draws++;
    }
}

int main(int argc, char **argv) {
    if (argc < 2) { fprintf(stderr, "usage: xplm_host PLUGIN.xpl [script...]\n"); return 2; }
    plugin_path = argv[1];
    /* A parked aircraft at sea level (the probe's REST environment, bridge/src/bin/probe.rs). */
    sim("sim/time/paused", T_INT, 0);
    Dref *t = sim("sim/time/total_flight_time_sec", T_FLOAT, 0);
    sim("sim/flightmodel/failures/onground_any", T_INT, 1);
    sim("sim/flightmodel/engine/ENGN_running", T_INT_ARRAY, 0);
    sim("sim/weather/aircraft/barometer_current_pas", T_FLOAT, 101325);
    sim("sim/weather/aircraft/qnh_pas", T_FLOAT, 101325);
    sim("sim/weather/aircraft/temperature_ambient_deg_c", T_FLOAT, 15);
    sim("sim/weather/aircraft/temperature_leadingedge_deg_c", T_FLOAT, 15);
    sim("sim/weather/rho", T_FLOAT, 1.225);
    sim("sim/flightmodel2/gear/on_ground", T_INT_ARRAY, 1);
    sim("sim/flightmodel2/gear/deploy_ratio", T_FLOAT_ARRAY, 1);
    sim("sim/flightmodel/weight/m_total", T_FLOAT, 400000);
    sim("sim/cockpit2/controls/gear_handle_down", T_INT, 1);
    sim("sim/cockpit2/electrical/GPU_generator_on", T_INT, 0);
    /* No SD page selected on the ECP: the glue's flight-file value (core.rs PARKED); 0 would be ENG. */
    sim("fxpc/lvar/A32NX_ECAM_SD_CURRENT_PAGE_INDEX", T_FLOAT, -1);
    /* BAT selector at OFF and ANN LT at BRT, as core.rs PARKED; 0 would be ESS and TEST (the BAT display). */
    sim("fxpc/lvar/A380X_OVHD_ELEC_BAT_SELECTOR_KNOB", T_FLOAT, 2);
    sim("fxpc/lvar/A32NX_OVHD_INTLT_ANN", T_FLOAT, 1);
    /* FCU windows: baro unit hPa, navaids off on both EFIS CPs, as core.rs PARKED. */
    sim("fxpc/lvar/A32NX_FCU_EFIS_L_BARO_IS_INHG", T_FLOAT, 0);
    sim("fxpc/lvar/A32NX_FCU_EFIS_R_BARO_IS_INHG", T_FLOAT, 0);
    sim("fxpc/lvar/A32NX_FCU_EFIS_L_NAVAID_1_MODE", T_FLOAT, 0);
    sim("fxpc/lvar/A32NX_FCU_EFIS_L_NAVAID_2_MODE", T_FLOAT, 0);
    sim("fxpc/lvar/A32NX_FCU_EFIS_R_NAVAID_1_MODE", T_FLOAT, 0);
    sim("fxpc/lvar/A32NX_FCU_EFIS_R_NAVAID_2_MODE", T_FLOAT, 0);

    void *h = dlopen(argv[1], RTLD_NOW | RTLD_LOCAL);
    if (!h) { printf("HOST: dlopen failed: %s\n", dlerror()); return 1; }
    int (*start)(char *, char *, char *) = (int (*)(char *, char *, char *))dlsym(h, "XPluginStart");
    int (*enable)(void) = (int (*)(void))dlsym(h, "XPluginEnable");
    void (*disable)(void) = (void (*)(void))dlsym(h, "XPluginDisable");
    void (*stop)(void) = (void (*)(void))dlsym(h, "XPluginStop");
    if (!start || !enable || !disable || !stop) { printf("HOST: missing entry points\n"); return 1; }
    char name[256], sig[256], desc[256];
    int ok = start(name, sig, desc) == 1;
    printf("HOST: started '%s' (%s)\n", name, sig);
    ok &= enable() == 1;
    int failures = 0, frames = 0;
    for (int i = 2; i < argc; i++) {
        if (!strcmp(argv[i], "frames") && i + 1 < argc) {
            int n = atoi(argv[++i]);
            for (int k = 0; k < n; k++) {
                t->value[0] += 0.05;
                if (loop_fn) loop_fn(0.05f, 0.05f, ++frames, loop_ref);
                draw_devices();
            }
        } else if (!strcmp(argv[i], "simt") && i + 3 < argc) {   /* declare with X-Plane's type bits */
            Dref *d = find(argv[i + 1]);
            if (d) d->types = atoi(argv[i + 2]);                 /* keep the parked-aircraft value */
            else sim(argv[i + 1], atoi(argv[i + 2]), atof(argv[i + 3]));
            i += 3;
        } else if (!strcmp(argv[i], "sim") && i + 2 < argc) {
            Dref *d = find(argv[i + 1]);
            if (!d) d = sim(argv[i + 1], T_INT | T_FLOAT, 0);
            for (int k = 0; k < 16; k++) d->value[k] = atof(argv[i + 2]);
            i += 2;
        } else if (!strcmp(argv[i], "set") && i + 2 < argc) {
            Dref *d = find(argv[i + 1]);
            if (!d || !d->owned || !d->sd) { printf("HOST: cannot write %s\n", argv[i + 1]); failures++; }
            else d->sd(d->wr, atof(argv[i + 2]));
            i += 2;
        } else if (!strcmp(argv[i], "expect") && i + 2 < argc) {
            Dref *d = find(argv[i + 1]);
            double want = atof(argv[i + 2]);
            double got = d ? read_any(d) : NAN;
            int pass = d && fabs(got - want) < 1e-6;
            printf("HOST: expect %s = %g: got %g %s\n", argv[i + 1], want, got, pass ? "PASS" : "FAIL");
            failures += !pass;
            i += 2;
        }
    }
    int owned = 0;
    for (int i = 0; i < ndrefs; i++) owned += drefs[i].owned && drefs[i].types;
    disable();
    int left = 0;
    for (int i = 0; i < ndrefs; i++) left += drefs[i].owned && drefs[i].types;
    stop();
    printf("HOST: %d frames, %d datarefs published, %d left after disable, flight loop %s, %d log lines\n",
           frames, owned, left, loop_fn ? "still registered" : "unregistered", log_lines);
    int dev_left = 0;
    for (int i = 0; i < ndevices; i++) {
        Device *d = &devices[i];
        printf("HOST: device %s %dx%d: %d draws, %ld polygons, %ld line calls, %ld texts, %d masks, %ld bad calls, struct size %s, %s\n",
               d->id, d->w, d->h, d->draws, d->polys, d->lines, d->texts, d->masks, d->bad,
               d->size_ok ? "ok" : "MISMATCH", d->live ? "LEFT after disable" : "destroyed");
        dev_left += d->live;
        ok &= d->draws > 0 && d->size_ok && d->bad == 0;
    }
    if (pg_bad) printf("HOST: %ld Panel Graphics calls outside any device draw\n", pg_bad);
    ok &= dev_left == 0 && pg_bad == 0;
    ok &= left == 0 && !loop_fn && failures == 0;
    printf("HOST_RESULT %s\n", ok ? "PASS" : "FAIL");
    return ok ? 0 : 1;
}
