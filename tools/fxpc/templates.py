"""Per-template translation rules (docs/60 §3): one template use -> bindings.

A rule reads a TemplateUse and returns Bindings: which glTF animation drives which node from which
dataref, which lamp meshes are lit by which value, and which node is a click zone for which command.
The model stage applies bindings by node name; the glue registry collects the datarefs and commands.

Each rule mirrors FBW's own template (GPLv3, PORTABLE, docs/10 row 3). What the ASOBO template under
it does with the resulting codes is not available; the reading used is stated per rule [inferred].
"""
from dataclasses import dataclass, field

from .rpn import Unsupported

POWER_TEST = "(L:A32NX_OVHD_INTLT_ANN) 0 == (L:A32NX_ELEC_DC_2_BUS_IS_POWERED, Bool) and"


@dataclass
class AnimBinding:
    anim: str              # glTF animation name
    dataref: str
    v0: float = 0.0        # dataref value at the animation's first key
    v1: float = 1.0        # … and at its last key


@dataclass
class ClickBinding:
    command: str
    tooltip: str
    cursor: str = "button"


@dataclass
class Bindings:
    anims: dict = field(default_factory=dict)    # node name -> AnimBinding
    lights: dict = field(default_factory=dict)   # node name -> dataref (ATTR_light_level 0 1)
    clicks: dict = field(default_factory=dict)   # node name -> ClickBinding
    uses: list = field(default_factory=list)     # (TemplateUse, status, detail) for the report
    notes: list = field(default_factory=list)    # what a converted use leaves out (for the report)

    def merge(self, other):
        self.anims.update(other.anims)
        self.lights.update(other.lights)
        self.clicks.update(other.clicks)
        self.uses.extend(other.uses)


def _tooltip(use):
    """Static tooltip: FBW's TOOLTIPIDs are MSFS format strings; keep the readable words."""
    t = use.params.get("TOOLTIPID", "") or use.node_id
    if "%{if}" in t:   # "%(cond)%{if}Turn OFF x%{else}Turn ON x%{end}" -> "Turn OFF/ON x"
        a = t.split("%{if}", 1)[1].split("%{else}")[0]
        b = t.split("%{else}", 1)[1].split("%{end}")[0] if "%{else}" in t else ""
        t = a if not b else f"{a} / {b}"
    if t.startswith("TT:"):
        t = t[3:].split(".")[-1].replace("_", " ").title()
    return " ".join(t.replace("\n", " ").split())[:120]


def fbw_push_toggle(use, glue):
    """FBW_Push_Toggle (fbw-a32nx/src/behavior/src/A32NX_Interior_Generics.xml:185).

    Click: TOGGLE_SIMVAR flips the L:var, else LEFT_SINGLE_CODE runs (plus FBW's own
    XMLVAR_Momentary_<NODE>_Pressed tracking when not momentary and no DOWN_CODE).
    Animation: the glTF animation named NODE_ID; DOWN_STATE_CODE (as in the template) drives it,
    0 = first key, 1 = last key [inferred: ASOBO_GT_Push_Button_Airliner internals unavailable].
    Momentary buttons animate while the command is held.
    Lamps: <NODE_ID>_SEQ1 / _SEQ2 meshes (docs/archive/01 "Lamp nodes") lit by the template's
    SEQn_EMISSIVE_CODE.
    Neither TOGGLE_SIMVAR nor LEFT_SINGLE_CODE: FBW passes no click code to Asobo's button template,
    so the button is an indicator: lamps only, no click, no press animation [inferred].
    """
    p, node = use.params, use.node_id
    b = Bindings()
    momentary = use.has("MOMENTARY")
    toggle = p.get("TOGGLE_SIMVAR")
    cmd = f"fxpc/cockpit/{node}"
    dim = p.get("EMISSIVE_DIM", "(L:A32NX_OVHD_INTLT_ANN, number) 2 == if{ 0.1 } els{ 1 }")
    seq_pw = p.get("SEQ_POWERED", "1")

    # click + down state
    down = None
    if toggle:
        glue.command(cmd, _tooltip(use), f"({toggle}, Bool) ! (>{toggle})")
        if not momentary:
            down = p.get("DOWN_CODE") or (f"({toggle}) !" if use.has("INVERTED_ANIMATION") else f"({toggle})")
    elif p.get("LEFT_SINGLE_CODE"):
        code = p["LEFT_SINGLE_CODE"]
        if momentary:
            pressed = f"L:XMLVAR_FXPC_{node}_HELD"
            glue.command(cmd, _tooltip(use), f"{code} 1 (>{pressed})",
                         f"{p.get('LEFT_LEAVE_CODE', '')} 0 (>{pressed})")
            down = f"({pressed})"
        elif p.get("DOWN_CODE"):
            glue.command(cmd, _tooltip(use), code)
            down = p["DOWN_CODE"]
        else:
            mom = f"L:XMLVAR_Momentary_{node}_Pressed"
            glue.command(cmd, _tooltip(use), f"{code} ({mom}) ! (>{mom})")
            down = f"({mom})"
    if momentary and toggle:
        pressed = f"L:XMLVAR_FXPC_{node}_HELD"
        glue.command(cmd, _tooltip(use), f"({toggle}, Bool) ! (>{toggle}) 1 (>{pressed})", f"0 (>{pressed})")
        down = f"({pressed})"
    if toggle or p.get("LEFT_SINGLE_CODE"):
        b.clicks[node] = ClickBinding(cmd, _tooltip(use))
        b.anims[node] = AnimBinding(node, glue.value_dataref(down, node, "down"))

    # lamps
    seq2_dim = "1" if p.get("SEQ2_EMISSIVE_OVRD") else dim
    for n, dimv in (("1", dim), ("2", seq2_dim)):
        if use.has(f"DISABLE_SEQ{n}"):
            continue
        pw = f"{p.get(f'SEQ{n}_POWERED', '1')} and {seq_pw} and {dimv} *"
        if p.get(f"SEQ{n}_CODE"):
            code = f"{p[f'SEQ{n}_CODE']} {POWER_TEST} or {pw}"
        elif n == "2" and toggle:
            inv = " !" if use.has("INVERTED") else ""
            code = f"({toggle}, Bool){inv} {POWER_TEST} or {pw}"
        else:
            code = f"{POWER_TEST} {pw}"
        b.lights[f"{node}_SEQ{n}"] = glue.value_dataref(code, node, f"seq{n}")
    return b


def asobo_gt_anim(use, glue):
    """ASOBO_GT_Anim: the glTF animation ANIM_NAME follows ANIM_CODE.

    The template is Asobo's (not available); reading used [inferred, consistent with 3 measured gear
    animations]: ANIM_CODE 0..ANIM_LENGTH (default 100) spans the animation's first to last key.
    E.g. l_b_gear = gear position x 0.5 + compression x 0.5: at gear 100 / compression 0 the body gear
    is fully extended at half the animation (wheel lowest point -4.76 m), and compresses after.
    """
    p = use.params
    name, code = p.get("ANIM_NAME"), p.get("ANIM_CODE")
    if not name or not code:
        raise Unsupported("ANIM_NAME or ANIM_CODE missing")
    length = float(p.get("ANIM_LENGTH", 100))
    b = Bindings()
    b.anims[name] = AnimBinding(name, glue.value_dataref(code, name, "anim"), 0.0, length)
    return b


def asobo_gt_switch_dummy(use, glue):
    """ASOBO_GT_Switch_Dummy: a switch that only moves (FBW uses it for pushbutton guards, from
    FBW_Covered_Push_Toggle, legacy/generated/A32NX_Interior_Generics.xml:376-384).

    Asobo's template is not available. Reading used [inferred from the name and FBW's use]: the
    switch keeps its own two-state position, a click flips it, and the glTF animation ANIM_NAME runs
    from its first key (0, closed) to its last (1, open). FBW's extra LEFT_SINGLE_CODE runs as well when
    it translates; for guards without TOGGLE_SIMVAR it reads `(#TOGGLE_SIMVAR#_LOCK)`, an unresolved
    parameter, and is left out (reported).
    """
    p, node = use.params, use.node_id
    anim = p.get("ANIM_NAME") or node
    state = f"L:XMLVAR_FXPC_{node}_POSITION"
    code = f"({state}) ! (>{state})"
    extra = p.get("LEFT_SINGLE_CODE", "")
    note = ""
    if extra:
        try:
            from .rpn import translate
            translate(extra, glue._read, glue._write)
            code = f"{extra} {code}"
        except Unsupported as e:
            note = f"its LEFT_SINGLE_CODE is left out ({e})"
    cmd = f"fxpc/cockpit/{node}"
    glue.command(cmd, _tooltip(use) if p.get("TOOLTIPID") else f"{node.replace('_', ' ').title()}", code)
    b = Bindings()
    b.clicks[node] = ClickBinding(cmd, f"{node.replace('_', ' ').title()}")
    b.anims[anim] = AnimBinding(anim, glue.value_dataref(f"({state})", node, "position"))
    if note:
        b.notes.append(note)
    return b


RULES = {"FBW_Push_Toggle": fbw_push_toggle, "ASOBO_GT_Anim": asobo_gt_anim,
         "ASOBO_GT_Switch_Dummy": asobo_gt_switch_dummy}


def apply(uses, glue, only_nodes=None, allow=None):
    """Run every rule; returns merged Bindings. `only_nodes` limits output (e.g. M2's one button);
    `allow` = {template: [ANIM_NAME/NODE_ID patterns]} limits templates enabled per overlay."""
    import fnmatch
    out = Bindings()
    for use in uses:
        rule = RULES.get(use.template)
        if rule is not None and allow is not None:
            pats = allow.get(use.template)
            ident = use.params.get("ANIM_NAME") or use.node_id or ""
            if pats is None or not any(fnmatch.fnmatchcase(ident, q) for q in pats):
                out.uses.append((use, "not enabled", ""))
                continue
        if rule is None:
            out.uses.append((use, "no rule", ""))
            continue
        if only_nodes is not None and use.node_id not in only_nodes:
            out.uses.append((use, "not selected", ""))
            continue
        try:
            b = rule(use, glue)
            out.merge(b)
            out.uses.append((use, "converted", "; ".join(b.notes)))
        except Unsupported as e:
            out.uses.append((use, "skipped", str(e)))
    return out
