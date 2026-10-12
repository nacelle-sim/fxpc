"""XLua glue: datarefs and commands the converted cockpit needs (docs/60 stage 4b/4c).

Naming (the mapping spec; docs/60 §8 hand-off: other developers meet us at these names):
  L:<NAME>                     -> dataref  fxpc/lvar/<NAME>                 (number, writable)
  derived value of a template  -> dataref  fxpc/derived/<NODE_ID>/<what>    (number, read-only)
  click on a control           -> command  fxpc/cockpit/<NODE_ID>[/<action>]
  A:<simvar>                   -> overlays/mapping.toml [avars] (a dataref) or [avar_lvars] (the systems
                                  L:var FBW's bridge copies it into); unmapped -> the use is skipped
  K:<event>                    -> overlays/mapping.toml [kevents]: what the event does to an A:var
  A:<simvar> held by the glue  -> dataref  fxpc/avar/<NAME>/<index>  (mapping.toml [avar_state]: MSFS
                                  state X-Plane has no slot for, e.g. LIGHT POTENTIOMETER:n; initial value
                                  from FBW's flight file)
  H:<event> / 'X' (>F:KeyEvent)-> dataref  fxpc/hevent/<NAME> / fxpc/keyevent/<NAME>: a counter the glue
                                  increments; the code that handles the event in MSFS (FBW's instruments,
                                  FCU, …) watches it in X-Plane [counters: FXPC's choice]

XLua (Laminar, MIT/X11; github.com/X-Plane/XLua) runs the generated script. API used, as in
Laminar's A330 scripts [measured]: create_dataref(name, "number"), create_command(name, desc,
handler(phase, duration)), after_physics(); a created dataref is read and written as a Lua global.

One owner per L:var: the L:vars FBW's Rust systems register are published by the systems plugin
(`bridge/`, tools/fxpc/systems.py); the glue finds those (XLua resolves a found dataref lazily,
`init.lua` wrap_dref_any_deferred [measured]) and creates only the rest. Initial values come from
FBW's flight file for the start state the plugin chose (`fxpc/systems/start_state`), applied once
the plugin is running; the plugin applies the same files to its own L:vars.
"""
import re
from pathlib import Path

from .rpn import LUA_PRELUDE, Unsupported, translate


def _ident(name):
    return re.sub(r"[^A-Za-z0-9_]", "_", name)


def _pattern(key):
    """Mapping key with {n} placeholders -> compiled regex capturing n."""
    return re.compile("^" + re.escape(key).replace(r"\{n\}", r"(?P<n>\d+)") + "$")


def _lookup(rules, name):
    for rx, target in rules:
        m = rx.match(name)
        if m:
            return target, m.groupdict()
    return None, None


# StartState numbering (FBW `systems::simulation::StartState` -> f64, simulation/mod.rs:96-107).
START_STATES = {"Hangar": 1, "Apron": 2, "Taxi": 3, "Runway": 4, "Climb": 5, "Cruise": 6, "Approach": 7,
                "Final": 8}


class Glue:
    def __init__(self, mapping, owned=(), flt_init=None, flt_raw=None):
        self.owned = set(owned)          # L:vars the systems plugin publishes
        self.flt_init = flt_init or {}   # start state -> {L:var: value}
        self.flt_raw = flt_raw or {}     # start state -> {section: {key: value}}
        self.avars = mapping.get("avars", {})
        self.avar_constants = {k.upper(): v for k, v in mapping.get("avar_constants", {}).items()}
        self.defaults = mapping.get("lvar_defaults", {})
        self.from_sim = mapping.get("lvar_from_sim", {})
        self.avar_lvars = [(_pattern(k), v) for k, v in mapping.get("avar_lvars", {}).items()]
        self.avar_state = [(_pattern(k), v) for k, v in mapping.get("avar_state", {}).items()]
        self.evars = {k.upper(): v for k, v in mapping.get("evars", {}).items()}
        self.avar_sim = [(_pattern(k), v) for k, v in mapping.get("avar_sim", {}).items()]
        self.sim_arrays = {}     # dataref -> lua global (array datarefs read by element)
        self.scope = None        # node of the template use being translated (for O: variables)
        self.updates = []        # (statements, once) from ASOBO_GT_Update
        self.xp_commands = {}    # X-Plane command -> lua global
        self.landing_switches = []  # position globals of the landing-light switches (ON = 1)
        self.sim_scalars = {}    # scalar X-Plane dataref -> lua global
        self.states = {}         # dataref -> (lua global, initial-value spec)
        self.events = {}         # dataref -> lua global (event counters)
        self.kevents = [(_pattern(k), v) for k, v in mapping.get("kevents", {}).items()]
        self.lvars = {}          # name -> lua global
        self.derived = {}        # dataref -> (lua global, expr, statements-before)
        self.commands = {}       # name -> (description, lua handler body)
        self.used_avars = set()

    # -- variables ------------------------------------------------------------------------------
    def lvar(self, name):
        name = name.strip()
        if "#" in name:
            raise Unsupported(f"unresolved template parameter in L:{name}")
        if name not in self.lvars:
            self.lvars[name] = "lv_" + _ident(name)
        return self.lvars[name]

    @staticmethod
    def lvar_dataref(name):
        return f"fxpc/lvar/{name.strip()}"

    def _avar_lvar(self, name):
        """A:var that FBW's systems bridge turns into a systems L:var -> that L:var's Lua global."""
        target, g = _lookup(self.avar_lvars, name.strip().upper())
        return self.lvar(target.format(**g)) if target else None

    def _avar_state(self, key):
        """A:var held by the glue -> (lua global, unit of the stored value) or None."""
        spec, g = _lookup(self.avar_state, key)
        if spec is None:
            return None
        ref = spec["dataref"].format(**g)
        if ref not in self.states:
            flt = spec.get("flt", "").format(**g)
            self.states[ref] = ("as_" + _ident(ref.split("fxpc/avar/", 1)[-1]), flt, float(spec.get("default", 0)))
        return self.states[ref][0], spec.get("unit", "ratio")

    @staticmethod
    def _unit_scale(stored, asked):
        """MSFS unit conversion between a stored ratio and the unit the code asks for."""
        asked = (asked or "").strip().lower()
        if stored == "ratio" and asked in ("percent", "percentage"):
            return " * 100"
        if stored == "ratio" and asked in ("", "number", "percent over 100", "bool", "boolean", "ratio"):
            return ""
        if stored == "number" and asked in ("", "number", "enum", "bool", "boolean"):
            return ""
        raise Unsupported(f"unit {asked!r} for a value stored as {stored}")

    def _read(self, kind, name, unit=""):
        if kind == "L":
            return self.lvar(name)
        if kind == "O":
            return self._ovar(name)
        if kind == "E":
            key = name.strip().upper()
            if key in self.evars:
                self.used_avars.add("E:" + key)
                return "av_" + _ident("E:" + key)
            return None
        if kind == "A":
            key = name.strip().upper()
            if key in self.avar_constants:
                return repr(float(self.avar_constants[key]))
            if key in self.avars:
                self.used_avars.add(key)
                return "av_" + _ident(key)
            st = self._avar_state(key)
            if st:
                return f"({st[0]}{self._unit_scale(st[1], unit)})"
            spec, g = _lookup(self.avar_sim, key)
            if spec:
                var = self.sim_arrays.setdefault(spec["ref"], "sa_" + _ident(spec["ref"]))
                idx = int(spec.get("index", "0").format(**g))
                return f"({var}[{idx}]{self._unit_scale(spec.get('unit', 'ratio'), unit)})"
            return self._avar_lvar(key)
        return None

    def _event(self, prefix, name):
        ref = f"fxpc/{prefix}/{name.strip()}"
        if " " in ref or "#" in ref:
            raise Unsupported(f"bad event name {name!r}")
        var = self.events.setdefault(ref, "ev_" + _ident(f"{prefix}_{name.strip()}"))
        return lambda args: f"{var} = {var} + 1"

    def _ovar(self, name):
        """O: component variable -> an L:var private to the component's node (glue.scope)."""
        if not self.scope:
            raise Unsupported(f"O:{name} outside a component")
        return self.lvar(f"XMLVAR_FXPC_O_{self.scope}_{_ident(name.strip())}")

    def _write(self, kind, name):
        if kind == "L":
            return self.lvar(name)
        if kind == "O":
            return self._ovar(name)
        if kind == "A":
            st = self._avar_state(name.strip().upper())
            return st[0] if st else None
        if kind == "K":
            return self._kevent(name.strip().upper())
        if kind == "H":
            return self._event("hevent", name)
        if kind == "F":
            return self._event("keyevent", name)
        return None

    def _kevent(self, name):
        """Key event -> function(param Lua expression or None) -> Lua statement (or None if unmapped)."""
        rule, g = _lookup(self.kevents, name)
        if rule is None:
            return None

        def literal(args, i):
            if len(args) <= i or not re.fullmatch(r"\d+", args[i]):
                raise Unsupported(f"K:{name} needs a literal parameter [{i}], got {args[i] if len(args) > i else None!r}")
            return args[i]

        def stmt(args):
            if "command" in rule:
                return f"{self.xp_command(rule['command'])}:once()"
            if "toggle_state" in rule:
                avar = rule["toggle_state"]
                for i in range(2):
                    if "{p%d}" % i in avar:
                        avar = avar.replace("{p%d}" % i, literal(args, i))
                st = self._avar_state(avar.format(**g).upper())
                if st is None:
                    raise Unsupported(f"K:{name} toggles {avar}, which the glue does not hold")
                return f"{st[0]} = b2n(not ({st[0]} ~= 0))"
            if "toggle" in rule:
                avar = rule["toggle"]
                if "{arg}" in avar:
                    avar = avar.replace("{arg}", literal(args, 0))
                target = self._avar_lvar(avar.format(**g))
                if target is None:
                    raise Unsupported(f"K:{name} toggles {avar}, which has no mapping")
                return f"{target} = b2n(not ({target} ~= 0))"
            avar = rule["set"]
            for i in range(2):
                avar = avar.replace("{p%d}" % i, literal(args, i) if "{p%d}" % i in avar else "")
            st = self._avar_state(avar.format(**g).upper())
            if st is None:
                raise Unsupported(f"K:{name} sets {avar}, which the glue does not hold")
            vi = int(rule.get("value", "p0")[1:])
            if len(args) <= vi:
                raise Unsupported(f"K:{name} without its value parameter")
            return f"{st[0]} = ({args[vi]}) * {float(rule.get('scale', 1.0))!r}"
        return stmt

    # -- expressions ----------------------------------------------------------------------------
    def value_dataref(self, code, node, what):
        """A dataref holding the value of RPN `code`; plain L:var reads map straight through."""
        toks = re.fullmatch(r"\s*\(L:([^,)]+)(?:,[^)]*)?\)\s*", code or "")
        if toks:
            self.lvar(toks.group(1))
            return self.lvar_dataref(toks.group(1))
        stmts, expr = translate(code, self._read)
        if expr is None or any(not re.match(r"fxr_\d = ", st) for st in stmts):
            raise Unsupported(f"{what}: not a pure expression")
        ref = f"fxpc/derived/{node}/{what}"
        self.derived[ref] = ("dv_" + _ident(f"{node}_{what}"), expr, stmts)
        return ref

    def command(self, name, description, on_begin, on_end=""):
        """Command whose begin/end phases run translated RPN statements."""
        begin = translate(on_begin, self._read, self._write)[0] if on_begin else []
        end = translate(on_end, self._read, self._write)[0] if on_end else []
        self.commands[name] = (description, begin, end)
        return name

    def statements(self, code):
        """RPN -> Lua statements (for rules that assemble their own handlers)."""
        return translate(code, self._read, self._write)[0] if code else []

    def xp_command(self, name):
        """An X-Plane command the glue fires (find_command once at load)."""
        return self.xp_commands.setdefault(name, "xc_" + _ident(name))

    def sim_ref(self, name):
        """A scalar X-Plane dataref the glue reads or writes."""
        return self.sim_scalars.setdefault(name, "xs_" + _ident(name))

    def update(self, stmts, once=False):
        """Statements run every frame (or once, on the first frame) after the derived values."""
        self.updates.append((list(stmts), once))

    def command_lua(self, name, description, begin, end=()):
        """Command whose phases run ready Lua statements."""
        self.commands[name] = (description, list(begin), list(end))
        return name

    # -- output ---------------------------------------------------------------------------------
    def write(self, path):
        L = ["-- FXPC generated XLua glue. Do not edit: regenerate with ./fxpc build.",
             "-- Logic translated from FlyByWire A380X behaviour XML (GPLv3, (c) FlyByWire Simulations).",
             LUA_PRELUDE]
        for ref, var in sorted(self.sim_arrays.items()):
            L.append(f'{var} = find_dataref("{ref}")')
        for ref, var in sorted(self.sim_scalars.items()):
            L.append(f'{var} = find_dataref("{ref}")')
        for name, var in sorted(self.xp_commands.items()):
            L.append(f'{var} = find_command("{name}")')
        for key in sorted(self.used_avars):
            ref = self.evars[key[2:]] if key.startswith("E:") else self.avars[key]
            L.append(f'av_{_ident(key)} = find_dataref("{ref}")')
        for name in sorted(self.lvars):
            how = "find_dataref(\"{}\")" if name in self.owned else "create_dataref(\"{}\", \"number\")"
            L.append(f"{self.lvars[name]} = " + how.format(self.lvar_dataref(name)))
        for ref, (var, _, _) in sorted(self.derived.items()):
            L.append(f'{var} = create_dataref("{ref}", "number")')
        for ref, (var, _, _) in sorted(self.states.items()):
            L.append(f'{var} = create_dataref("{ref}", "number")')
        for ref, var in sorted(self.events.items()):
            L.append(f'{var} = create_dataref("{ref}", "number")')
        L.append("")
        for i, (name, (desc, begin, end)) in enumerate(sorted(self.commands.items())):
            fn = f"cmd_{i}"
            L.append(f"function {fn}(phase, duration)")
            if begin:
                L.append("  if phase == 0 then " + "; ".join(begin) + " end")
            if end:
                L.append("  if phase == 2 then " + "; ".join(end) + " end")
            L.append("end")
            L.append(f'create_command("{name}", "{desc}", {fn})')
        sim_refs, sim_lines = {}, []
        for name, expr in sorted(self.from_sim.items()):
            if name not in self.lvars or name in self.owned:
                continue
            ref = expr.split()[0]
            base = re.sub(r"\[(\d+)\]$", "", ref)
            idx = re.search(r"\[(\d+)\]$", ref)
            var = sim_refs.setdefault(base, "sv_" + _ident(base))
            lua_ref = f"{var}[{idx.group(1)}]" if idx else var
            rest = expr[len(ref):]
            # XLua array datarefs are indexed from 0 [measured: A330 scripts, gear_deploy_ratio[0..2]]
            sim_lines.append(f"  {self.lvars[name]} = {lua_ref}{rest}")
        for base, var in sorted(sim_refs.items()):
            L.append(f'{var} = find_dataref("{base}")')
        # Per frame: each dataref is read once into R (XLua dataref access is a call into C; the
        # expressions reference ~6,000 of them), and a derived dataref is written only when it changes.
        derived = sorted(self.derived.items())
        ident = re.compile(r"\b(?:lv|av|as)_\w+\b")
        reads = sorted({m for _, (_, expr, pre) in derived for m in ident.findall(expr + " " + " ".join(pre))})
        slot = {name: i + 1 for i, name in enumerate(reads)}
        sub = lambda text: ident.sub(lambda m: f"R[{slot[m.group(0)]}]", text)
        L += ["", "local R, P = {}, {}", "function update_derived()"]
        L += sim_lines
        L += [f"  R[{slot[n]}] = {n}" for n in reads]
        L.append("  local v")
        for i, (ref, (var, expr, pre)) in enumerate(derived, 1):
            L.append("  " + "; ".join([sub(x) for x in pre] + [f"v = {sub(expr)}",
                                                                f"if v ~= P[{i}] then P[{i}] = v; {var} = v end"]))
        L += ["end", ""]
        # Flight-file initial values for the L:vars the glue owns, per start state.
        L += ['sys_running = find_dataref("fxpc/systems/running")',
              'sys_start_state = find_dataref("fxpc/systems/start_state")',
              "FLT_INIT = {"]
        n_init = 0
        for state, num in sorted(START_STATES.items(), key=lambda kv: kv[1]):
            vals = {self.lvars[k]: v for k, v in self.flt_init.get(state, {}).items()
                    if k in self.lvars and k not in self.owned}
            raw = self.flt_raw.get(state, {})
            for ref, (var, flt, default) in self.states.items():
                sec, _, key = flt.partition("/")
                vals[var] = raw.get(sec, {}).get(key, default)
            n_init = max(n_init, len(vals))
            # Plain assignments inside a function defined in this chunk: XLua runs each script in a
            # namespace whose parent is the master _G (init.lua create_namespace), so `_G[k] = v` never
            # reached the dataref properties (sim run 6: ANN LT stayed 0, every value from the flight
            # files was lost). A function written here shares the script's namespace.
            body = "; ".join(f"{k} = {v!r}" for k, v in sorted(vals.items())) or "do end"
            L.append(f"  [{num}] = function() {body} end,   -- {state}")
        L += ["}", "flt_init_done = false", "",
              "function apply_flt_init()",
              "  if flt_init_done or sys_running ~= 1 then return end",
              "  local s = math.floor(sys_start_state + 0.5)",
              "  if FLT_INIT[s] then FLT_INIT[s]() end",
              "  glue_flt_init = s",
              "  flt_init_done = true",
              "end", ""]
        L += ["function aircraft_load()"]
        for ref, (var, flt, default) in sorted(self.states.items()):
            L.append(f"  {var} = {default!r}")
        for name, val in sorted(self.defaults.items()):
            if name in self.lvars and name not in self.owned:
                L.append(f"  {self.lvars[name]} = {val}   -- stand-in (overlays/mapping.toml)")
        L += ["  update_derived()", "end", "", "updates_done_once = false", "function run_updates()"]
        for i, (st, once) in enumerate(self.updates):
            body = "; ".join(st) if st else "do end"
            L.append(f"  if not updates_done_once then {body} end" if once else f"  do {body} end")
        if self.landing_switches:
            ref = self.sim_ref("sim/cockpit2/switches/landing_lights_on")
            anyon = " or ".join(f"math.floor({g} + 0.5) == 1" for g in self.landing_switches)
            L.append(f"  {ref} = ({anyon}) and 1 or 0")
        # Self-report for the systems plugin's Log.txt trace (sim run 6: the lamps stayed dark and nothing
        # in the log said whether the glue computed them): frames completed, lamp values above 0, the
        # start state whose flight-file values were applied, and the last Lua error (XLua 1.5 does not
        # put errors from callbacks in Log.txt [unverified], so they are caught here).
        L += ["  updates_done_once = true", "end", ""]
        lamps = [i for i, (ref, _) in enumerate(derived, 1) if re.search(r"/(seq\d|emissive)$", ref)]
        L += ['glue_frames = create_dataref("fxpc/glue/frames", "number")',
              'glue_lamps_lit = create_dataref("fxpc/glue/lamps_lit", "number")',
              'glue_flt_init = create_dataref("fxpc/glue/flt_init", "number")',
              'glue_error = create_dataref("fxpc/glue/error", "string")',
              # local: XLua turns a global table into a namespace proxy that ipairs cannot walk (run 7:
              # lamps_lit stayed 0 with lamps at 1; init.lua namespace_write) [measured].
              "local LAMPS = {" + ", ".join(map(str, lamps)) + "}",
              "local glue_n, glue_last_error = 0, nil",
              "local function frame_body() apply_flt_init(); update_derived(); run_updates() end",
              "function after_physics()",
              "  local ok, err = pcall(frame_body)",
              "  if not ok and tostring(err) ~= glue_last_error then glue_last_error = tostring(err); glue_error = glue_last_error end",
              "  glue_n = glue_n + 1",
              "  glue_frames = glue_n",
              "  if glue_n % 30 == 1 then",
              "    local n = 0",
              "    for _, i in ipairs(LAMPS) do if (P[i] or 0) > 0 then n = n + 1 end end",
              "    glue_lamps_lit = n",
              "  end",
              "end", ""]
        Path(path).parent.mkdir(parents=True, exist_ok=True)
        Path(path).write_text("\n".join(L))
        return {"lvars": len(self.lvars), "found": len(set(self.lvars) & self.owned), "derived": len(self.derived),
                "commands": len(self.commands), "flt_init": n_init}
