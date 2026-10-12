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
    kind: str = "command"          # command | knob | updown | leftright
    negative: str | None = None    # second command of knob/switch manipulators (decrease)

    def manip(self):
        """OBJ8 manipulator: positive (increase: clockwise, up) command first [sourced: OBJ8 spec,
        ATTR_manip_command_knob/_switch_up_down/_switch_left_right "<positive cmd> <negative cmd>"]."""
        if self.kind == "command":
            return ("ATTR_manip_command", self.cursor, self.command, self.tooltip)
        directive = {"knob": "ATTR_manip_command_knob", "updown": "ATTR_manip_command_switch_up_down",
                     "leftright": "ATTR_manip_command_switch_left_right"}[self.kind]
        return (directive, self.cursor, self.command, self.negative, self.tooltip)


@dataclass
class Bindings:
    anims: dict = field(default_factory=dict)    # node name -> AnimBinding
    lights: dict = field(default_factory=dict)   # node name -> (dataref, nits) for ATTR_light_level 0 1
    clicks: dict = field(default_factory=dict)   # node name -> ClickBinding
    visibility: dict = field(default_factory=dict)  # node name -> dataref (hidden while <= 0.5)
    uses: list = field(default_factory=list)     # (TemplateUse, status, detail) for the report
    notes: list = field(default_factory=list)    # what a converted use leaves out (for the report)
    partial: str = ""                            # set when the use converts without its full effect

    def merge(self, other):
        """First binding of a node wins (document order); later ones are reported, not applied."""
        clash = []
        for mine, theirs, what in ((self.anims, other.anims, "animation"), (self.lights, other.lights, "light"),
                                   (self.clicks, other.clicks, "click"),
                                   (self.visibility, other.visibility, "visibility")):
            for k, v in theirs.items():
                if k in mine:
                    clash.append(f"{what} on {k} already bound")
                else:
                    mine[k] = v
        self.uses.extend(other.uses)
        return clash


def _tooltip(use):
    """Static tooltip: FBW's TOOLTIPIDs are MSFS format strings; keep the readable words."""
    t = use.params.get("TOOLTIPID", "") or use.node_id or use.target or use.template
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
        b.lights[f"{node}_SEQ{n}"] = (glue.value_dataref(code, node, f"seq{n}"), LAMP_NITS)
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
    if "#" in name:
        raise Unsupported(f"unresolved template parameter in ANIM_NAME {name!r}")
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


# ---- Generic rules for Asobo's cockpit templates (their internals are MSFS content, docs/10 row 4).
# Each reads the parameters FBW passes; what Asobo's template does with them is [inferred] from the
# parameter names and FBW's own use, as stated per rule.

def _pot(index):
    """Lighting rheostat factor (A:LIGHT POTENTIOMETER:n as 0-1, mapping.toml [avar_state])."""
    return f"(A:LIGHT POTENTIOMETER:{index.strip()}, percent over 100)"


def _product(*codes):
    codes = [c for c in codes if c and c.strip() not in ("", "1")]
    if not codes:
        return "1"
    out = codes[0]
    for c in codes[1:]:
        out = f"{out} {c} *"
    return out


def _try_statements(glue, code, b):
    """Translate click code; an unresolved FBW parameter drops the code (FBW's own code is broken
    there, so MSFS does nothing useful either); other gaps keep the click and mark the use partial."""
    if not code:
        return []
    try:
        return glue.statements(code)
    except Unsupported as e:
        if "unresolved template parameter" in str(e):
            b.notes.append(f"click code left out ({e})")
        else:
            b.partial = f"click code not converted ({e})"
        return []


# Lamp brightness for ATTR_light_level's photometric form (5th field, nits: "the maximum brightness of
# your LIT texture" [sourced: OBJ8 spec]). Laminar's A330: annunciator and warning lamps 4000 (364 of
# its light levels), panel backlighting on instrument_brightness_ratio_manual 500 (117) [measured].
# Without it the lamps had no photometric brightness at all (sim run 5 lamps: 4-field form).
LAMP_NITS = 4000
PANEL_NITS = 500


def _lamp(b, glue, node, code, what):
    if not node or not code:
        return
    try:
        b.lights[node] = (glue.value_dataref(code, node, what), LAMP_NITS)
    except Unsupported as e:
        b.notes.append(f"{what} lamp not converted ({e})")


def asobo_push_button(use, glue):
    """ASOBO_GT_Push_Button(_Airliner|_Held|_Airliner_Dummy): a sprung pushbutton.

    Click: LEFT_SINGLE_CODE when pressed, LEFT_LEAVE_CODE when released; with neither, HOLD_SIMVAR is
    1 while held and 0 after (FBW_Push_Held's documented use of HOLD_SIMVAR). The glTF animation
    ANIM_NAME plays while the button is held (sprung) [inferred]. Lamps: <NODE_ID>_SEQn lit by
    SEQn_EMISSIVE_CODE x SEQn_POWERED x rheostat POTENTIOMETER_SEQn; BACKLIGHT_NODE_ID by
    BACKLIGHT_POWERED x BACKLIGHT_POTENTIOMETER; INDICATOR_NODE_ID by INDICATOR_CODE x INDICATOR_POWERED
    [inferred from the parameter names].
    """
    p, node = use.params, use.target
    if not node:
        raise Unsupported("no node")
    b = Bindings()
    held = f"L:XMLVAR_FXPC_{node}_HELD"
    begin, end = p.get("LEFT_SINGLE_CODE", ""), p.get("LEFT_LEAVE_CODE", "")
    hold = p.get("HOLD_SIMVAR")
    if hold and not begin and not end:
        begin, end = f"1 (>{hold})", f"0 (>{hold})"
    if use.template.endswith("_Dummy"):
        begin = end = ""
    lb = _try_statements(glue, begin, b)
    le = _try_statements(glue, end, b)
    cmd = f"fxpc/cockpit/{node}"
    glue.command_lua(cmd, _tooltip(use), lb + glue.statements(f"1 (>{held})"), le + glue.statements(f"0 (>{held})"))
    b.clicks[node] = ClickBinding(cmd, _tooltip(use))
    anim = p.get("ANIM_NAME") or node
    b.anims[anim] = AnimBinding(anim, glue.lvar_dataref(held[2:]))
    glue.lvar(held[2:])
    seq_nodes = set()
    for n in ("1", "2", "3", "4"):
        code = p.get(f"SEQ{n}_EMISSIVE_CODE")
        if not code or use.has(f"NO_SEQ{n}") or use.has(f"DISABLE_SEQ{n}"):
            continue
        pot = p.get(f"POTENTIOMETER_SEQ{n}")
        lamp = p.get(f"SEQ{n}_NODE_ID") or f"{node}_SEQ{n}"
        seq_nodes.add(lamp)
        _lamp(b, glue, lamp, _product(code, p.get(f"SEQ{n}_POWERED"), _pot(pot) if pot else ""), f"seq{n}")
    bl = p.get("BACKLIGHT_NODE_ID")
    if bl and bl not in seq_nodes:
        pot = p.get("BACKLIGHT_POTENTIOMETER")
        _lamp(b, glue, bl, _product(p.get("BACKLIGHT_POWERED", "1"), _pot(pot) if pot else ""), "backlight")
    ind = p.get("INDICATOR_NODE_ID")
    if ind and p.get("INDICATOR_CODE"):
        _lamp(b, glue, ind, _product(p["INDICATOR_CODE"], p.get("INDICATOR_POWERED")), "indicator")
    return b


def asobo_emissive(use, glue):
    """Emissive templates (ASOBO_GT_Emissive_Gauge, _Component_Emissive_Gauge, ASOBO_LIGHTING_*_Emissive_
    Template): the node lights with EMISSIVE_CODE; the LIGHTING templates and gauges that name a
    POTENTIOMETER are dimmed by that rheostat [inferred: "Potentiometer_Emissive" and FBW passing the
    panel's rheostat number]. Target: the enclosing component's node, else NODE_ID."""
    p, node = use.params, use.target
    code = p.get("EMISSIVE_CODE")
    if not node or not code:
        raise Unsupported("no node or EMISSIVE_CODE")
    b = Bindings()
    pot = p.get("POTENTIOMETER")
    try:
        b.lights[node] = (glue.value_dataref(_product(code, _pot(pot) if pot else ""), node, "emissive"),
                          PANEL_NITS if pot else LAMP_NITS)
    except Unsupported as e:
        if "unresolved template parameter" in str(e):
            raise
        raise Unsupported(f"emissive code: {e}")
    return b


def asobo_anim_code(use, glue):
    """ASOBO_GT_Anim_Code: the glTF animation ANIM_NAME follows ANIM_CODE, 0..ANIM_LENGTH (default 100)
    over the animation's keys, the reading verified on the gear (asobo_gt_anim). ANIM_LAG (smoothing)
    is not reproduced (reported)."""
    b = asobo_gt_anim(use, glue)
    if use.params.get("ANIM_LAG"):
        b.notes.append("ANIM_LAG smoothing not reproduced")
    return b


def asobo_wheel_knob(use, glue):
    """ASOBO_GT_Interaction_WheelAndContinuousLeft: a rotary knob. Clockwise runs CLOCKWISE_CODE,
    anticlockwise ANTICLOCKWISE_CODE; without them ANIM_SIMVAR steps by INCREMENT/DECREMENT within
    ANIM_SIMVAR_MIN..MAX (ANIM_WRAP: wraps) [inferred from the parameter names; FBW's own codes do
    exactly this]. Its animation comes from the ASOBO_GT_Anim_Code use on the same node."""
    p, node = use.params, use.target
    if not node:
        raise Unsupported("no node")
    cw, ccw = p.get("CLOCKWISE_CODE"), p.get("ANTICLOCKWISE_CODE")
    var = p.get("ANIM_SIMVAR")
    if (not cw or not ccw) and var:
        lo, hi = p.get("ANIM_SIMVAR_MIN", "0"), p.get("ANIM_SIMVAR_MAX", "100")
        inc, dec = p.get("INCREMENT", "1"), p.get("DECREMENT", p.get("INCREMENT", "1"))
        cw = cw or f"({var}) {inc} + {hi} min (>{var})"
        ccw = ccw or f"({var}) {dec} - {lo} max (>{var})"
    if not cw or not ccw:
        raise Unsupported("no knob code")
    b = Bindings()
    pos, neg = f"fxpc/cockpit/{node}/cw", f"fxpc/cockpit/{node}/ccw"
    glue.command_lua(pos, f"{_tooltip(use)} (clockwise)", _try_statements(glue, cw, b))
    glue.command_lua(neg, f"{_tooltip(use)} (anticlockwise)", _try_statements(glue, ccw, b))
    b.clicks[node] = ClickBinding(pos, _tooltip(use), "rotate_large", "knob", neg)
    return b


def asobo_switch_states(use, glue):
    """ASOBO_GT_Switch_3States / _2States / _XStates: a switch with NUM_STATES positions (default 3).

    Position: SWITCH_POSITION_TYPE:SWITCH_POSITION_VAR when given, else the switch's own variable.
    Moving to position n runs CODE_POS_n. Up/right raises the position [inferred]; the glTF animation
    runs from its first key at position 0 to its last at the top position (INVERT_ANIM reverses)
    [inferred]. SWITCH_DIRECTION Horizontal -> left/right manipulator, else up/down. Sprung switches
    (MOMENTARY_SWITCH) return to the middle when released."""
    p, node = use.params, use.target
    if not node:
        raise Unsupported("no node")
    n = int(p.get("NUM_STATES", "2" if use.template.endswith("2States") else "3"))
    kind, var = p.get("SWITCH_POSITION_TYPE", "L"), p.get("SWITCH_POSITION_VAR")
    if kind != "L":
        raise Unsupported(f"position variable of type {kind}")
    pos_var = var or f"XMLVAR_FXPC_{node}_POSITION"
    g = glue.lvar(pos_var)
    b = Bindings()
    branches = []
    for i in range(n):
        st = _try_statements(glue, p.get(f"CODE_POS_{i}", ""), b)
        branches.append((i, st))
    sel = " elseif ".join(f"s == {i} then " + ("; ".join(st) if st else "do end") for i, st in branches)

    def move(step):
        return [f"local s = math.floor({g} + 0.5) + ({step})",
                f"if s >= 0 and s <= {n - 1} then {g} = s; if {sel} end end"]
    up, down = f"fxpc/cockpit/{node}/up", f"fxpc/cockpit/{node}/down"
    end_up = end_down = []
    if use.has("MOMENTARY_SWITCH") and n == 3:
        end_up = end_down = [f"{g} = 1"] + branches[1][1]
    glue.command_lua(up, f"{_tooltip(use)} (up)", move(1), end_up)
    glue.command_lua(down, f"{_tooltip(use)} (down)", move(-1), end_down)
    horizontal = p.get("SWITCH_DIRECTION", "").lower() == "horizontal"
    b.clicks[node] = ClickBinding(up, _tooltip(use), "left_right" if horizontal else "up_down",
                                  "leftright" if horizontal else "updown", down)
    anim = p.get("ANIM_NAME") or node
    inv = use.has("INVERT_ANIM") and p.get("INVERT_ANIM", "True").lower() != "false"
    b.anims[anim] = AnimBinding(anim, glue.lvar_dataref(pos_var), float(n - 1) if inv else 0.0, 0.0 if inv else float(n - 1))
    return b


def asobo_left_single(use, glue):
    """ASOBO_GT_Interaction_LeftSingle_Code / _LeftSingle_Leave_Code: a click zone running
    LEFT_SINGLE_CODE when pressed and LEFT_LEAVE_CODE when released; no animation of its own."""
    p, node = use.params, use.target
    if not node:
        raise Unsupported("no node")
    b = Bindings()
    begin = _try_statements(glue, p.get("LEFT_SINGLE_CODE", ""), b)
    end = _try_statements(glue, p.get("LEFT_LEAVE_CODE", ""), b)
    if not begin and not end and not b.notes:
        raise Unsupported("no click code")
    cmd = f"fxpc/cockpit/{node}"
    glue.command_lua(cmd, _tooltip(use), begin, end)
    b.clicks[node] = ClickBinding(cmd, _tooltip(use))
    return b


def asobo_visibility(use, glue):
    """ASOBO_GT_Visibility_Code: the node is shown while VISIBILITY_CODE is true [inferred from the
    name; FBW uses it to hide the lever it replaces, `(L:XMLVAR_LeverFlapsHidden) !`]."""
    p, node = use.params, use.target
    if not node or not p.get("VISIBILITY_CODE"):
        raise Unsupported("no node or VISIBILITY_CODE")
    b = Bindings()
    b.visibility[node] = glue.value_dataref(p["VISIBILITY_CODE"], node, "visible")
    return b


def asobo_update(use, glue):
    """ASOBO_GT_Update: UPDATE_CODE runs continuously (UPDATE_FREQUENCY per second in MSFS; here every
    frame), or once when UPDATE_ONCE [inferred from the parameter names]."""
    code = use.params.get("UPDATE_CODE")
    if not code:
        raise Unsupported("no UPDATE_CODE")
    b = Bindings()
    stmts = glue.statements(code)
    glue.update(stmts, once=use.params.get("UPDATE_ONCE", "").lower() == "true")
    if use.params.get("UPDATE_FREQUENCY"):
        b.notes.append("runs every frame, not at UPDATE_FREQUENCY")
    return b


def asobo_switch_code(use, glue):
    """ASOBO_GT_Switch_Code: a click zone (LEFT_SINGLE_CODE) with its own ANIM_CODE animation."""
    b = asobo_left_single(use, glue)
    if use.params.get("ANIM_CODE") and use.params.get("ANIM_NAME"):
        try:
            b2 = asobo_gt_anim(use, glue)
            b.anims.update(b2.anims)
        except Unsupported as e:
            b.notes.append(f"animation not converted ({e})")
    return b


def asobo_knob_infinite(use, glue):
    """ASOBO_GT_Knob_Infinite(_PushPull): an endless rotary knob (CLOCKWISE_CODE / ANTICLOCKWISE_CODE);
    the push/pull of the _PushPull variant (PUSH_CODE / PULL_CODE) are commands of their own
    (fxpc/cockpit/<node>/push|pull) without a click zone yet. The knob has no position to animate."""
    b = asobo_wheel_knob(use, glue)
    node = use.target
    for what in ("PUSH", "PULL"):
        if use.params.get(f"{what}_CODE"):
            glue.command_lua(f"fxpc/cockpit/{node}/{what.lower()}", f"{_tooltip(use)} ({what.lower()})",
                             _try_statements(glue, use.params[f"{what}_CODE"], b))
            b.notes.append(f"{what.lower()} is a command without a click zone")
    return b


KNOB_STEP = 5   # input-event knobs: value change per click (percent) [FXPC's choice: FBW passes no step]


def asobo_interaction(use, glue):
    """ASOBO_Interaction_Base_Template / ASOBO_Interaction_Push_Event_Base_Template: MSFS 2024 input-
    event controls. FBW gives the state as code: GET_STATE_EXTERNAL reads it (`(L:X) sp0` stores it in
    p0), SET_STATE_EXTERNAL writes p0. Reading used [inferred from FBW's codes]:
      Push: pressing runs SET with p0 = 1, releasing with p0 = 0 (codes like
            `if{ (>H:RMP_1_VHF_PRESSED) } els{ (>H:RMP_1_VHF_RELEASED) }` test it); LEFT_SINGLE_CODE
            variants get the same 1/0 on the stack. Animation ANIM_NAME while held.
      Knob: each step sets p0 = GET +/- KNOB_STEP; ANIM_NAME_KNOB follows GET (0-100).
      Push_Event (a knob's push): each press flips the GET state; ANIM_NAME_SWITCH follows it.
    Lamps SEQ1/SEQ2_EMISSIVE_CODE light <node>_SEQ1/_SEQ2."""
    p, node = use.params, use.target
    if not node:
        raise Unsupported("no node")
    b = Bindings()
    kind = "PushEvent" if use.template == "ASOBO_Interaction_Push_Event_Base_Template" else p.get("INTERACTION_TYPE")
    set_code, get_code = p.get("SET_STATE_EXTERNAL", ""), p.get("GET_STATE_EXTERNAL", "")

    def run_set(value_lua, code):
        # p0 holds the new state; codes that start with if{ test it from the stack
        return [f"fxr_0 = {value_lua}"] + _try_statements(glue, f"p0 {code}", b)
    if kind == "Push":
        code = set_code or p.get("LEFT_SINGLE_CODE", "")
        if not code:
            raise Unsupported("Push without code")
        held = f"XMLVAR_FXPC_{node}_HELD"
        g = glue.lvar(held)
        cmd = f"fxpc/cockpit/{node}"
        glue.command_lua(cmd, _tooltip(use), run_set("1", code) + [f"{g} = 1"], run_set("0", code) + [f"{g} = 0"])
        b.clicks[node] = ClickBinding(cmd, _tooltip(use))
        anim = p.get("ANIM_NAME")
        if anim:
            b.anims[anim] = AnimBinding(anim, glue.lvar_dataref(held))
    elif kind in ("Knob", "PushEvent"):
        if not set_code or not get_code:
            raise Unsupported(f"{kind} without SET/GET code")
        from .rpn import translate
        get_stmts, get_val = translate(get_code, glue._read)
        if get_val is None and not get_stmts:
            raise Unsupported("GET code gives no value")
        cur = get_val if get_val is not None else "fxr_0"
        if kind == "Knob":
            pos, neg = f"fxpc/cockpit/{node}/cw", f"fxpc/cockpit/{node}/ccw"
            glue.command_lua(pos, f"{_tooltip(use)} (clockwise)",
                             get_stmts + run_set(f"math.min(100, {cur} + {KNOB_STEP})", set_code))
            glue.command_lua(neg, f"{_tooltip(use)} (anticlockwise)",
                             get_stmts + run_set(f"math.max(0, {cur} - {KNOB_STEP})", set_code))
            b.clicks[node] = ClickBinding(pos, _tooltip(use), "rotate_large", "knob", neg)
            anim = p.get("ANIM_NAME_KNOB")
            what = "knob"
        else:
            cmd = f"fxpc/cockpit/{node}/push"
            glue.command_lua(cmd, f"{_tooltip(use)} (push)", get_stmts + run_set(f"(1 - ({cur}))", set_code))
            anim = p.get("ANIM_NAME_SWITCH")
            what = "push"
            b.notes.append("push is a command without a click zone (the knob owns the zone)")
        if anim:
            try:
                dref = glue.value_dataref(get_code.replace("sp0", "").replace("s0", ""), node, f"{what}_state")
                b.anims[anim] = AnimBinding(anim, dref, 0.0, 100.0 if kind == "Knob" else 1.0)
            except Unsupported as e:
                b.notes.append(f"animation not converted ({e})")
    else:
        raise Unsupported(f"interaction type {kind}")
    for n in ("1", "2"):
        code = p.get(f"SEQ{n}_EMISSIVE_CODE")
        if code:
            _lamp(b, glue, f"{node}_SEQ{n}", _product(code, p.get(f"SEQ{n}_FAILURE", "")), f"seq{n}")
    return b


def asobo_drag_code(use, glue):
    """Dragged controls with UP_CODE / DOWN_CODE (ASOBO_GT_Interaction_Dragging{X,Y}Axis_Code, sunshades,
    armrests; ASOBO_GT_Lever_DraggingYAxis_Code, the gear lever): an up/down (left/right for X) manipulator
    whose increase command runs UP_CODE and decrease runs DOWN_CODE; levers animate ANIM_NAME from
    ANIM_CODE [inferred from the parameter names]."""
    p, node = use.params, use.target
    up_code, down_code = p.get("UP_CODE"), p.get("DOWN_CODE")
    if not node or not up_code or not down_code:
        raise Unsupported("no node or UP/DOWN code")
    b = Bindings()
    up, down = f"fxpc/cockpit/{node}/up", f"fxpc/cockpit/{node}/down"
    glue.command_lua(up, f"{_tooltip(use)} (up)", _try_statements(glue, up_code, b))
    glue.command_lua(down, f"{_tooltip(use)} (down)", _try_statements(glue, down_code, b))
    horizontal = "XAxis" in use.template
    b.clicks[node] = ClickBinding(up, _tooltip(use), "left_right" if horizontal else "up_down",
                                  "leftright" if horizontal else "updown", down)
    if p.get("ANIM_CODE") and p.get("ANIM_NAME"):
        try:
            b.anims.update(asobo_gt_anim(use, glue).anims)
        except Unsupported as e:
            b.notes.append(f"animation not converted ({e})")
    return b


def asobo_lever_axis(use, glue):
    """ASOBO_GT_Lever_DraggingWheelLeftDrag_Axis (the flap lever): up runs POSITIVE_AXIS_CODE, down
    NEGATIVE_AXIS_CODE (FBW: FLAPS_DECR / FLAPS_INCR), the lever animates from ANIM_CODE [inferred]."""
    p = dict(use.params)
    p.setdefault("UP_CODE", p.get("POSITIVE_AXIS_CODE", ""))
    p.setdefault("DOWN_CODE", p.get("NEGATIVE_AXIS_CODE", ""))
    use2 = type(use)(use.template, p, use.components, use.source, use.flags, use.via, use.comp_node)
    return asobo_drag_code(use2, glue)


# Cockpit light switches -> X-Plane's light switches, which drive the airplane_* lights of A380_LIGHTS.obj.
# Positions and their meaning from FBW's tooltips (ANIMTIP_n is position n): strobe ON/AUTO/OFF, landing
# OFF/ON/RETRACT, nose TO/TAXI/OFF [inferred from the tooltips]. Light types X-Plane has no switch for
# (logo, wing, runway turn-off) animate only.
LIGHT_SWITCHES = {
    "ASOBO_LIGHTING_Switch_Light_Beacon_Template": (2, {"sim/cockpit2/switches/beacon_on": "s == 1"}),
    "ASOBO_LIGHTING_Switch_Light_Strobe_Template": (3, {"sim/cockpit2/switches/strobe_lights_on":
                                                        "s == 0 or (s == 1 and GROUND == 0)"}),
    "ASOBO_LIGHTING_Switch_Light_Navigation_Template": (2, {"sim/cockpit2/switches/navigation_lights_on": "s == 1"}),
    "ASOBO_LIGHTING_Switch_Light_Landing_Template": (3, {}),
    "ASOBO_LIGHTING_Switch_Light_Logo_Template": (3, {}),
    "ASOBO_LIGHTING_Switch_Light_Wing_Template": (2, {}),
    "ASOBO_LIGHTING_Switch_Light_Taxi_Template": (2, {}),
}


def asobo_light_switch(use, glue):
    """A cockpit light switch: its own position (0..n-1, up/down manipulator), the glTF animation, and
    X-Plane's light switch set from the position every frame (LIGHT_SWITCHES)."""
    p, node = use.params, use.target
    if not node:
        raise Unsupported("no node")
    n, effects = LIGHT_SWITCHES[use.template]
    if use.template.endswith("Landing_Template"):
        if p.get("LIGHT_TYPE_2") == "TAXI":       # nose: TO / TAXI / OFF
            effects = {"sim/cockpit2/switches/taxi_light_on": "s <= 1"}
        else:                                    # wing landing lights: OFF / ON / RETRACT
            effects = {"sim/cockpit2/switches/landing_lights_on": "LAND_ANY"}
    pos = f"XMLVAR_FXPC_{node}_POSITION"
    g = glue.lvar(pos)
    b = Bindings()
    up, down = f"fxpc/cockpit/{node}/up", f"fxpc/cockpit/{node}/down"
    glue.command_lua(up, f"{_tooltip(use)} (up)", [f"{g} = math.min({n - 1}, math.floor({g} + 0.5) + 1)"])
    glue.command_lua(down, f"{_tooltip(use)} (down)", [f"{g} = math.max(0, math.floor({g} + 0.5) - 1)"])
    b.clicks[node] = ClickBinding(up, _tooltip(use), "up_down", "updown", down)
    anim = p.get("ANIM_NAME") or node
    inv = p.get("INVERT_ANIM", "").lower() in ("true", "1")
    b.anims[anim] = AnimBinding(anim, glue.lvar_dataref(pos), float(n - 1) if inv else 0.0, 0.0 if inv else float(n - 1))
    ground = glue.sim_ref("sim/flightmodel/failures/onground_any")
    for ref, cond in effects.items():
        if cond == "LAND_ANY":
            glue.landing_switches.append(g)
            continue
        cond = cond.replace("GROUND", ground)
        glue.update([f"local s = math.floor({g} + 0.5); {glue.sim_ref(ref)} = ({cond}) and 1 or 0"])
    if not effects:
        b.notes.append("no X-Plane light switch for this light: animation only")
    return b


# Templates with nothing to convert in X-Plane, with the reason (reported as "n/a").
NOT_APPLICABLE = {
    "ASOBO_GT_Interaction_Tooltip": "tooltip only: tooltips are carried by the click zones",
    "ASOBO_GT_MouseRect": "mouse area of a control whose interaction comes from its other template",
    "ASOBO_GT_Highlight_Template": "MSFS highlight effect",
    "ASOBO_GT_AnimTriggers_SoundEvent": "sound trigger: sound lane (docs/60 stage 4f)",
    "ASOBO_GT_AnimTriggers_2SoundEvents": "sound trigger: sound lane (docs/60 stage 4f)",
    "ASOBO_GT_AnimTriggers_SoundEvents_Same": "sound trigger: sound lane (docs/60 stage 4f)",
}


RULES = {"FBW_Push_Toggle": fbw_push_toggle, "ASOBO_GT_Anim": asobo_gt_anim,
         "ASOBO_GT_Visibility_Code": asobo_visibility, "ASOBO_GT_Update": asobo_update,
         "ASOBO_GT_Switch_Code": asobo_switch_code, "ASOBO_GT_Knob_Infinite": asobo_knob_infinite,
         "ASOBO_GT_Knob_Infinite_PushPull": asobo_knob_infinite,
         "ASOBO_Interaction_Base_Template": asobo_interaction,
         "ASOBO_GT_Interaction_DraggingYAxis_Code": asobo_drag_code,
         "ASOBO_GT_Interaction_DraggingXAxis_Code": asobo_drag_code,
         "ASOBO_GT_Lever_DraggingYAxis_Code": asobo_drag_code,
         "ASOBO_GT_Lever_DraggingWheelLeftDrag_Axis": asobo_lever_axis,
         **{t: asobo_light_switch for t in LIGHT_SWITCHES},
         "ASOBO_Interaction_Push_Event_Base_Template": asobo_interaction,
         "ASOBO_GT_Switch_Dummy": asobo_gt_switch_dummy,
         "ASOBO_GT_Push_Button_Airliner": asobo_push_button, "ASOBO_GT_Push_Button": asobo_push_button,
         "ASOBO_GT_Push_Button_Held": asobo_push_button, "ASOBO_GT_Push_Button_Airliner_Dummy": asobo_push_button,
         "ASOBO_GT_Emissive_Gauge": asobo_emissive, "ASOBO_GT_Component_Emissive_Gauge": asobo_emissive,
         "ASOBO_LIGHTING_Panel_Emissive_Template": asobo_emissive,
         "ASOBO_LIGHTING_Potentiometer_Emissive_Template": asobo_emissive,
         "ASOBO_LIGHTING_Pedestal_Emissive_Template": asobo_emissive,
         "ASOBO_LIGHTING_Cabin_Emissive_Template": asobo_emissive,
         "ASOBO_GT_Anim_Code": asobo_anim_code,
         "ASOBO_GT_Interaction_WheelAndContinuousLeft": asobo_wheel_knob,
         "ASOBO_GT_Switch_3States": asobo_switch_states, "ASOBO_GT_Switch_2States": asobo_switch_states,
         "ASOBO_GT_Interaction_LeftSingle_Code": asobo_left_single,
         "ASOBO_GT_Interaction_LeftSingle_Leave_Code": asobo_left_single}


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
            na = NOT_APPLICABLE.get(use.template)
            out.uses.append((use, "n/a", na) if na else (use, "no rule", ""))
            continue
        if only_nodes is not None and use.node_id not in only_nodes:
            out.uses.append((use, "not selected", ""))
            continue
        try:
            glue.scope = use.target
            b = rule(use, glue)
            notes = b.notes + out.merge(b)
            out.uses.append((use, "partial" if b.partial else "converted",
                             "; ".join(([b.partial] if b.partial else []) + notes)))
        except Unsupported as e:
            out.uses.append((use, "skipped", str(e)))
    return out
