/* fxpc_shot: scripted cockpit screenshots for Claude's own sim checks (docs/60 §10).
 *
 * Inert unless the environment variable FXPC_SHOT names a script file. The script runs one command
 * per line, in order, from the first flight loop after the aircraft has loaded:
 *
 *   wait <s>                 pause
 *   dref <name>[<i>] <v>     set a float/int/double dataref (or one array element)
 *   cmd <command>            XPLMCommandOnce
 *   origin <x> <y> <z>       the default pilot eye in OBJ coordinates (m; x right, y up, z aft)
 *   eye <x> <y> <z>          move the cockpit camera to this OBJ-frame point
 *   look <x> <y> <z>         aim the camera at this OBJ-frame point
 *   localtime <h>            set the local time of day (hours) through sim/time/zulu_time_sec
 *   shot <label>             sim/operation/screenshot; the label goes to Log.txt
 *   log <name>               write a dataref's value to Log.txt
 *   quit                     sim/operation/quit
 *
 * Camera: XPLMControlCamera (XPLMCamera.h) owns the camera from the first `eye`/`look`; writing
 * sim/graphics/view/pilots_head_* did not move it (first run, 2026-10-11: another plugin, probably
 * HeadShake, sets the head every frame [inferred]). OBJ points become CG-relative through the default
 * head (sim/graphics/view/pilots_head_*, relative to the CG, DataRefs.txt) read at `origin`, then
 * world points through the aircraft's OpenGL position and psi/theta/phi.
 */
#include <math.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "XPLMCamera.h"
#include "XPLMDataAccess.h"
#include "XPLMDefs.h"
#include "XPLMPlugin.h"
#include "XPLMProcessing.h"
#include "XPLMUtilities.h"

#define MAXL 512
static char lines[MAXL][512];
static int nlines, pc;
static float wake_at;
static float head0[3], org[3], eye[3], look[3] = {0, 0, -100};
static int have_head0, cam_on;

static void logf_(const char *fmt, ...) __attribute__((format(printf, 1, 2)));
static void logf_(const char *fmt, ...) {
    char b[1024];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(b, sizeof b, fmt, ap);
    va_end(ap);
    XPLMDebugString(b);
}

static float now(void) {
    static XPLMDataRef t;
    if (!t) t = XPLMFindDataRef("sim/time/total_running_time_sec");
    return XPLMGetDataf(t);
}

static int set_dref(const char *spec, double v) {
    char name[256];
    int idx = -1;
    snprintf(name, sizeof name, "%s", spec);
    char *br = strchr(name, '[');
    if (br) { idx = atoi(br + 1); *br = 0; }
    XPLMDataRef r = XPLMFindDataRef(name);
    if (!r) { logf_("FXPC shot: no dataref %s\n", name); return 0; }
    int ty = XPLMGetDataRefTypes(r);
    if (idx >= 0) {
        if (ty & xplmType_FloatArray) { float f = (float)v; XPLMSetDatavf(r, &f, idx, 1); }
        else if (ty & xplmType_IntArray) { int i = (int)v; XPLMSetDatavi(r, &i, idx, 1); }
    } else if (ty & xplmType_Double) XPLMSetDatad(r, v);
    else if (ty & xplmType_Float) XPLMSetDataf(r, (float)v);
    else if (ty & xplmType_Int) XPLMSetDatai(r, (int)v);
    return 1;
}

static double get_dref(const char *spec) {
    char name[256];
    int idx = -1;
    snprintf(name, sizeof name, "%s", spec);
    char *br = strchr(name, '[');
    if (br) { idx = atoi(br + 1); *br = 0; }
    XPLMDataRef r = XPLMFindDataRef(name);
    if (!r) return NAN;
    int ty = XPLMGetDataRefTypes(r);
    if (idx >= 0) {
        if (ty & xplmType_FloatArray) { float f = 0; XPLMGetDatavf(r, &f, idx, 1); return f; }
        if (ty & xplmType_IntArray) { int i = 0; XPLMGetDatavi(r, &i, idx, 1); return i; }
        return NAN;
    }
    if (ty & xplmType_Double) return XPLMGetDatad(r);
    if (ty & xplmType_Float) return XPLMGetDataf(r);
    if (ty & xplmType_Int) return XPLMGetDatai(r);
    return NAN;
}

/* body (x right, y up, z aft; CG-relative) -> OpenGL: Ry(-psi) Rx(theta) Rz(-phi) */
static void to_world(const double b[3], double w[3]) {
    double ps = -get_dref("sim/flightmodel/position/psi") * M_PI / 180,
           th = get_dref("sim/flightmodel/position/theta") * M_PI / 180,
           ph = -get_dref("sim/flightmodel/position/phi") * M_PI / 180;
    double x = b[0] * cos(ph) - b[1] * sin(ph), y = b[0] * sin(ph) + b[1] * cos(ph), z = b[2];
    double y2 = y * cos(th) - z * sin(th), z2 = y * sin(th) + z * cos(th);
    w[0] = x * cos(ps) + z2 * sin(ps);
    w[1] = y2;
    w[2] = -x * sin(ps) + z2 * cos(ps);
}

static int camera(XPLMCameraPosition_t *out, int losing, void *ref) {
    (void)ref;
    if (losing) { cam_on = 0; return 0; }
    if (!out) return 1;
    double e[3], l[3], we[3], wl[3];
    for (int i = 0; i < 3; i++) {
        e[i] = head0[i] + (eye[i] - org[i]);
        l[i] = head0[i] + (look[i] - org[i]);
    }
    to_world(e, we);
    to_world(l, wl);
    double dx = wl[0] - we[0], dy = wl[1] - we[1], dz = wl[2] - we[2];
    out->x = (float)(get_dref("sim/flightmodel/position/local_x") + we[0]);
    out->y = (float)(get_dref("sim/flightmodel/position/local_y") + we[1]);
    out->z = (float)(get_dref("sim/flightmodel/position/local_z") + we[2]);
    out->heading = (float)(atan2(dx, -dz) * 180 / M_PI);
    out->pitch = (float)(atan2(dy, sqrt(dx * dx + dz * dz)) * 180 / M_PI);
    out->roll = 0;
    out->zoom = 1;
    return 1;
}

static void put_head(void) {
    if (!cam_on) {
        XPLMControlCamera(xplm_ControlCameraUntilViewChanges, camera, NULL);
        cam_on = 1;
    }
}

static float step(float since, float elapsed, int counter, void *ref) {
    (void)since; (void)elapsed; (void)counter; (void)ref;
    while (pc < nlines) {
        if (now() < wake_at) return -1;
        char *l = lines[pc++];
        char a[256] = "";
        double x = 0, y = 0, z = 0;
        if (l[0] == '#' || l[0] == 0) continue;
        logf_("FXPC shot: t=%.1f %s\n", now(), l);
        if (sscanf(l, "wait %lf", &x) == 1) { wake_at = now() + (float)x; return -1; }
        else if (sscanf(l, "dref %255s %lf", a, &x) == 2) set_dref(a, x);
        else if (sscanf(l, "cmd %255s", a) == 1) {
            XPLMCommandRef c = XPLMFindCommand(a);
            if (c) XPLMCommandOnce(c); else logf_("FXPC shot: no command %s\n", a);
        } else if (sscanf(l, "origin %lf %lf %lf", &x, &y, &z) == 3) {
            org[0] = (float)x; org[1] = (float)y; org[2] = (float)z;
            memcpy(eye, org, sizeof eye);
            if (!have_head0) {
                head0[0] = (float)get_dref("sim/graphics/view/pilots_head_x");
                head0[1] = (float)get_dref("sim/graphics/view/pilots_head_y");
                head0[2] = (float)get_dref("sim/graphics/view/pilots_head_z");
                have_head0 = 1;
                logf_("FXPC shot: default head %.3f %.3f %.3f\n", head0[0], head0[1], head0[2]);
            }
        } else if (sscanf(l, "eye %lf %lf %lf", &x, &y, &z) == 3) {
            eye[0] = (float)x; eye[1] = (float)y; eye[2] = (float)z;
            put_head();
        } else if (sscanf(l, "look %lf %lf %lf", &x, &y, &z) == 3) {
            look[0] = (float)x; look[1] = (float)y; look[2] = (float)z;
            put_head();
        } else if (sscanf(l, "localtime %lf", &x) == 1) {
            double loc = get_dref("sim/time/local_time_sec"), zulu = get_dref("sim/time/zulu_time_sec");
            double z2 = fmod(x * 3600 - (loc - zulu) + 2 * 86400, 86400);
            set_dref("sim/time/use_system_time", 0);
            set_dref("sim/time/zulu_time_sec", z2);
        } else if (sscanf(l, "shot %255s", a) == 1) {
            XPLMCommandOnce(XPLMFindCommand("sim/operation/screenshot"));
            logf_("FXPC shot: SHOT %s\n", a);
            wake_at = now() + 1.5f;
            return -1;
        } else if (sscanf(l, "log %255s", a) == 1) logf_("FXPC shot: %s = %g\n", a, get_dref(a));
        else if (strncmp(l, "quit", 4) == 0) {
            logf_("FXPC shot: done\n");
            XPLMCommandOnce(XPLMFindCommand("sim/operation/quit"));
            return 0;
        } else logf_("FXPC shot: bad line '%s'\n", l);
    }
    return 0;
}

PLUGIN_API int XPluginStart(char *name, char *sig, char *desc) {
    strcpy(name, "FXPC shot");
    strcpy(sig, "fxpc.a380x.shot");
    strcpy(desc, "Scripted screenshots for FXPC sim checks (inert unless FXPC_SHOT is set)");
    const char *p = getenv("FXPC_SHOT");
    if (!p || !*p) return 1;
    FILE *f = fopen(p, "r");
    if (!f) { logf_("FXPC shot: cannot open %s\n", p); return 1; }
    while (nlines < MAXL && fgets(lines[nlines], sizeof lines[0], f)) {
        lines[nlines][strcspn(lines[nlines], "\r\n")] = 0;
        nlines++;
    }
    fclose(f);
    logf_("FXPC shot: %d script lines from %s\n", nlines, p);
    return 1;
}

PLUGIN_API void XPluginStop(void) {}
PLUGIN_API void XPluginDisable(void) { XPLMUnregisterFlightLoopCallback(step, NULL); }
PLUGIN_API int XPluginEnable(void) {
    if (nlines) XPLMRegisterFlightLoopCallback(step, 5.0f, NULL);   /* first step 5 s after enable */
    return 1;
}
PLUGIN_API void XPluginReceiveMessage(XPLMPluginID from, int msg, void *param) {
    (void)from; (void)msg; (void)param;
}
