"""XLua glue: datarefs and commands the converted cockpit needs (docs/60 stage 4b/4c).

Naming (the mapping spec; docs/60 §8 hand-off: other developers meet us at these names):
  L:<NAME>                     -> dataref  fxpc/lvar/<NAME>                 (number, writable)
  derived value of a template  -> dataref  fxpc/derived/<NODE_ID>/<what>    (number, read-only)
  click on a control           -> command  fxpc/cockpit/<NODE_ID>[/<action>]
  A:<simvar>                   -> overlays/mapping.toml [avars]; unmapped -> the use is skipped

XLua (Laminar, MIT/X11; github.com/X-Plane/XLua) runs the generated script. API used, as in
Laminar's A330 scripts [measured]: create_dataref(name, "number"), create_command(name, desc,
handler(phase, duration)), after_physics(); a created dataref is read and written as a Lua global.
Until the systems port (M4) exists, L:vars that systems would drive hold the defaults from
overlays/mapping.toml [lvar_defaults] (stand-ins, reported).
"""
import re
from pathlib import Path

from .rpn import LUA_PRELUDE, Unsupported, translate


def _ident(name):
    return re.sub(r"[^A-Za-z0-9_]", "_", name)


class Glue:
    def __init__(self, mapping):
        self.avars = mapping.get("avars", {})
        self.avar_constants = {k.upper(): v for k, v in mapping.get("avar_constants", {}).items()}
        self.defaults = mapping.get("lvar_defaults", {})
        self.from_sim = mapping.get("lvar_from_sim", {})
        self.lvars = {}          # name -> lua global
        self.derived = {}        # dataref -> (lua global, expr, statements-before)
        self.commands = {}       # name -> (description, lua handler body)
        self.used_avars = set()

    # -- variables ------------------------------------------------------------------------------
    def lvar(self, name):
        name = name.strip()
        if name not in self.lvars:
            self.lvars[name] = "lv_" + _ident(name)
        return self.lvars[name]

    @staticmethod
    def lvar_dataref(name):
        return f"fxpc/lvar/{name.strip()}"

    def _read(self, kind, name):
        if kind == "L":
            return self.lvar(name)
        if kind == "A":
            key = name.strip().upper()
            if key in self.avar_constants:
                return repr(float(self.avar_constants[key]))
            if key in self.avars:
                self.used_avars.add(key)
                return "av_" + _ident(key)
            return None
        return None

    def _write(self, kind, name):
        return self.lvar(name) if kind == "L" else None

    # -- expressions ----------------------------------------------------------------------------
    def value_dataref(self, code, node, what):
        """A dataref holding the value of RPN `code`; plain L:var reads map straight through."""
        toks = re.fullmatch(r"\s*\(L:([^,)]+)(?:,[^)]*)?\)\s*", code or "")
        if toks:
            self.lvar(toks.group(1))
            return self.lvar_dataref(toks.group(1))
        stmts, expr = translate(code, self._read)
        if expr is None or stmts:
            raise Unsupported(f"{what}: not a pure expression")
        ref = f"fxpc/derived/{node}/{what}"
        self.derived[ref] = ("dv_" + _ident(f"{node}_{what}"), expr)
        return ref

    def command(self, name, description, on_begin, on_end=""):
        """Command whose begin/end phases run translated RPN statements."""
        begin = translate(on_begin, self._read, self._write)[0] if on_begin else []
        end = translate(on_end, self._read, self._write)[0] if on_end else []
        self.commands[name] = (description, begin, end)
        return name

    # -- output ---------------------------------------------------------------------------------
    def write(self, path):
        L = ["-- FXPC generated XLua glue. Do not edit: regenerate with ./fxpc build.",
             "-- Logic translated from FlyByWire A380X behaviour XML (GPLv3, (c) FlyByWire Simulations).",
             LUA_PRELUDE]
        for key in sorted(self.used_avars):
            L.append(f'av_{_ident(key)} = find_dataref("{self.avars[key]}")')
        for name in sorted(self.lvars):
            L.append(f'{self.lvars[name]} = create_dataref("{self.lvar_dataref(name)}", "number")')
        for ref, (var, _) in sorted(self.derived.items()):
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
            if name not in self.lvars:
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
        L += ["", "function update_derived()"]
        L += sim_lines
        for ref, (var, expr) in sorted(self.derived.items()):
            L.append(f"  {var} = {expr}")
        L += ["end", "", "function aircraft_load()"]
        for name, val in sorted(self.defaults.items()):
            if name in self.lvars:
                L.append(f"  {self.lvars[name]} = {val}   -- stand-in until the systems port (M4)")
        L += ["  update_derived()", "end", "", "function after_physics()", "  update_derived()", "end", ""]
        Path(path).parent.mkdir(parents=True, exist_ok=True)
        Path(path).write_text("\n".join(L))
        return {"lvars": len(self.lvars), "derived": len(self.derived), "commands": len(self.commands)}
