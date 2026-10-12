"""Behaviour XML -> template-use records (docs/60 stage 3; "convert semantically").

A part's model XML includes its behaviour with <IncludeBase/Include RelativeFile=…>; FBW's
ModelBehaviorDefs are included with Path="fbw_a380x\\…". ModelBehaviorFile="Asobo\\…" is MSFS game
content (docs/10 row 4): never available, so ASOBO templates are always leaves.

Most FBW behaviour files define templates (e.g. FBW_A380X_Components_MIP) that the main file uses
[measured: 206 FBW definitions, 160 in use, in the cockpit tree]. FBW templates are GPLv3 (docs/10
row 3), so `collect()` expands them — parameter blocks in document order (Default: set if not yet
defined; Override: always set), #PARAM# substitution, <Condition Check|Valid|NotEmpty|Check+Match>,
<Condition><Test> comparisons, <Switch Param><Case Value> and <Switch><Case Check|Valid> with <Default>
— and stops at "leaf" templates: those the factory has a rule for, and any template FBW does not
define. Each leaf use becomes one TemplateUse record.
Construct semantics are read from FBW's own use of them [inferred where noted]; unsupported
constructs (loops, unknown tests) are reported, never guessed.
"""
import posixpath
import re
import xml.etree.ElementTree as ET
from dataclasses import dataclass, field

HELPERS = {"ASOBO_GT_Helper_Recursive_ID", "ASOBO_GT_Helper_Suffix_ID_Appender"}
DEFS_ROOT = "../../../../../../../ModelBehaviorDefs"   # from <pkg>/SimObjects/AirPlanes/<ac>/attachments/<x>/<part>/model


@dataclass
class TemplateUse:
    template: str
    params: dict
    components: list
    source: str
    flags: set = field(default_factory=set)   # parameters given empty, e.g. <MOMENTARY/>
    via: list = field(default_factory=list)   # FBW container templates expanded on the way
    comp_node: str | None = None              # Node= of the innermost enclosing <Component>

    @property
    def node_id(self):
        return self.params.get("NODE_ID")

    @property
    def target(self):
        """The model node the use acts on: the enclosing component's node (FBW_Push_Held puts its
        SEQ1 emissive in <Component Node="#SEQ1_NODE_ID#">), else NODE_ID [MSFS component scoping,
        inferred from FBW's templates]."""
        return self.comp_node or self.node_id

    def has(self, name):
        return name in self.params or name in self.flags


def _read_xml(path):
    text = path.read_text(encoding="utf-8-sig", errors="replace")
    text = re.sub(r"<\?xml[^>]*\?>", "", text)
    return ET.fromstring(f"<fxpc_root>{text}</fxpc_root>")


class Library:
    """Every reachable behaviour file of one part, plus its template definitions."""

    def __init__(self, up, problems):
        self.up, self.problems = up, problems
        self.files = {}          # rel -> root element
        self.defs = {}           # template name -> (element, rel)
        self.macros = {}         # <Macro Name="X">value</Macro> -> "@X" replacement

    def load(self, rel, pkg_root=None):
        rel = posixpath.normpath(rel.replace("\\", "/"))
        if rel in self.files:
            return self.files[rel]
        path = self.up.resolve(rel)
        if path is None:
            self.problems.append(f"behaviour file not found: {rel}")
            self.files[rel] = None
            return None
        try:
            root = _read_xml(path)
        except ET.ParseError as e:
            self.problems.append(f"behaviour file unreadable: {rel}: {e}")
            self.files[rel] = None
            return None
        self.files[rel] = root
        base = posixpath.dirname(rel)
        for el in root.iter():
            if el.tag == "Template" and el.get("Name"):
                self.defs.setdefault(el.get("Name"), (el, rel))
            elif el.tag == "Macro" and el.get("Name"):
                self.macros.setdefault(el.get("Name"), " ".join((el.text or "").split()))
            elif el.tag in ("Include", "IncludeBase"):
                if el.get("RelativeFile"):
                    self.load(posixpath.join(base, el.get("RelativeFile").replace("\\", "/")), pkg_root)
                elif el.get("Path") and pkg_root is not None:
                    self.load(posixpath.join(pkg_root, el.get("Path").replace("\\", "/")), pkg_root)
        return root


def _subst(text, params):
    if not text or "#" not in text:
        return text
    return re.sub(r"#([A-Za-z0-9_]+)#", lambda m: params.get(m.group(1), m.group(0)), text)


def _param_block(el, params, override, problems=None):
    for p in _resolve(list(el), params, problems):
        val = _subst(" ".join((p.text or "").split()), params)
        if override or p.tag not in params:
            params[p.tag] = val


def _num(v):
    try:
        return float(v)
    except (TypeError, ValueError):
        return None


def _test(t, params, problems):
    """<Test> expression: <Greater|Lower|Equal|GreaterEqual|LowerEqual> of <Value>param</Value> or
    <Number>; <And|Or|Not>; <Arg>/<Value> name a parameter."""
    ops = {"Greater": lambda a, b: a > b, "Lower": lambda a, b: a < b, "Equal": lambda a, b: a == b,
           "GreaterEqual": lambda a, b: a >= b, "LowerEqual": lambda a, b: a <= b}

    def val(e):
        if e.tag == "Number":
            return _num(e.text)
        if e.tag in ("Value", "Arg"):
            return _num(params.get((e.text or "").strip()))
        return None
    if t.tag in ops and len(t) == 2:
        a, b = val(t[0]), val(t[1])
        return a is not None and b is not None and ops[t.tag](a, b)
    if t.tag == "And":
        return all(_test(c, params, problems) for c in t)
    if t.tag == "Or":
        return any(_test(c, params, problems) for c in t)
    if t.tag == "Not" and len(t) == 1:
        return not _test(t[0], params, problems)
    if problems is not None:
        problems.append(f"unsupported <Test> <{t.tag}>")
    return False


def _holds(attrs, params, el=None, problems=None):
    """Truth of a Condition/Case selector."""
    if "Match" in attrs and "Check" in attrs:
        return (params.get(attrs["Check"]) or "").strip() == attrs["Match"]
    if "Check" in attrs:
        return params.get(attrs["Check"]) is not None
    for k in ("Valid", "NotEmpty"):
        if k in attrs:
            v = params.get(attrs[k])
            return v is not None and v.strip() != ""
    if el is not None:
        test = el.find("Test")
        if test is not None and len(test) == 1:
            return _test(test[0], params, problems)
    if problems is not None:
        problems.append(f"unsupported condition {attrs}")
    return False


def _cond_branch(cond, params, problems):
    """Children of the chosen <True>/<False> branch."""
    want = "true" if _holds(dict(cond.attrib), params, cond, problems) else "false"
    for br in cond:
        if br.tag.lower() == want:
            return list(br)
    return []


def _switch_branch(sw, params, problems):
    """Children of the first matching <Case>, else <Default>."""
    param = sw.get("Param")
    for case in sw:
        if case.tag != "Case":
            continue
        if param is not None and "Value" in case.attrib:
            if (params.get(param) or "").strip() == case.get("Value"):
                return list(case)
        elif _holds(dict(case.attrib), params, case, problems):
            return list(case)
    for case in sw:
        if case.tag == "Default":
            return list(case)
    return []


def _resolve(children, params, problems):
    """Flatten <Condition>/<Switch> in a list of elements into the chosen elements."""
    out = []
    for c in children:
        if c.tag == "Condition":
            out += _resolve(_cond_branch(c, params, problems), params, problems)
        elif c.tag == "Switch":
            out += _resolve(_switch_branch(c, params, problems), params, problems)
        elif c.tag in ("Test", "True", "False"):
            continue
        else:
            out.append(c)
    return out


def collect(up, xml_rel, leaves=(), problems=None):
    """All leaf template uses reachable from a part's model XML (package-relative path)."""
    problems = problems if problems is not None else []
    lib = Library(up, problems)
    pkg_root = posixpath.normpath(posixpath.join(posixpath.dirname(xml_rel), DEFS_ROOT))
    root = lib.load(xml_rel, pkg_root)
    leaves = set(leaves)
    uses = []
    if root is None:
        return uses

    def emit_use(el, params, comps, rel, via):
        name = _subst(el.get("Name", "?"), params)
        # The enclosing template's parameters are inherited by the templates it uses [inferred:
        # FBW wrappers such as FBW_Airbus_Fuel_Pump pass NODE_ID to FBW_Push_Toggle only this way].
        p, flags = dict(params), set()
        for c in _resolve(list(el), params, problems):
            if len(c) == 0 and not (c.text or "").strip():
                flags.add(c.tag)
            else:
                p[c.tag] = _subst(" ".join((c.text or "").split()), params)
        call = p.get("TEMPLATE_TO_CALL")
        if name in HELPERS and call in lib.defs and call not in leaves:
            # Asobo's ID helpers call an FBW template; FBW passes which one. Recursive_ID calls it for
            # ID = FIRST_ID..MAX_ID with each PARAMk set to PARAMk_PREFIX + ID + PARAMk_SUFFIX (node
            # names PUSH_RMP_1_ADK1..3 [measured]; the suffix closes FBW's L:var code, e.g.
            # "(L:A380X_RMP_#RMP_ID#_HF_CALL_" + ID + ")", rmp.xml:216-220 [inferred from the names];
            # without it the lamp code ran into the next expression); Suffix_ID_Appender calls it once
            # [inferred from the parameter names].
            if name == "ASOBO_GT_Helper_Recursive_ID":
                lo, hi = int(p.get("FIRST_ID", "1")), int(p.get("MAX_ID", "1"))
                for i in range(lo, hi + 1):
                    q = dict(p)
                    q["ID"] = str(i)
                    for k in [k for k in p if re.fullmatch(r"PARAM\d+", k)]:
                        q[p[k]] = p.get(f"{k}_PREFIX", "") + str(i) + p.get(f"{k}_SUFFIX", "")
                    expand(call, q, flags, comps, via + [name, call])
            else:
                expand(call, p, flags, comps, via + [name, call])
            return
        if name in lib.defs and name not in leaves:
            if name in via:
                problems.append(f"recursive template {name}")
                return
            expand(name, p, flags, comps, via + [name])
        else:
            flags |= {k for k, v in p.items() if v == "" and k not in ("NODE_ID",)}
            node = next((n for _, n in reversed(comps) if n), None)
            if lib.macros:
                # @NAME macros (FBW's id_definitions.xml: <Macro Name="POT_EFIS_CS_OIT">78</Macro>)
                p = {k: re.sub(r"@([A-Za-z_][A-Za-z0-9_]*)", lambda m: lib.macros.get(m.group(1), m.group(0)), v)
                     for k, v in p.items()}
            uses.append(TemplateUse(name, {k: v for k, v in p.items() if v != ""}, [c for c, _ in comps], rel,
                                    flags, list(via), node if node and "#" not in node else None))

    def expand(name, use_params, flags, comps, via):
        tdef, rel = lib.defs[name]
        params = dict(use_params)
        for f in flags:
            params[f] = ""
        # Parameter blocks in document order: a later block sees what earlier ones defined
        # (rmp.xml: an Override <Switch Param="RMP_ID"> sets RMP_INTEG_ELEC used by later defaults).
        for blk in tdef:
            if blk.tag == "DefaultTemplateParameters" or (blk.tag == "Parameters" and blk.get("Type") == "Default"):
                _param_block(blk, params, override=False, problems=problems)
            elif blk.tag == "OverrideTemplateParameters" or (blk.tag == "Parameters" and blk.get("Type") == "Override"):
                _param_block(blk, params, override=True, problems=problems)
        walk(tdef, params, comps, rel, via)

    def walk(el, params, comps, rel, via):
        # Parameter blocks inside a body element (e.g. a <Component> with <DefaultTemplateParameters>,
        # A380_Cockpit_Behavior.xml:4717-4725) apply to what follows inside that element only.
        # A template's own top-level blocks were applied by expand().
        params = dict(params)
        for child in el:
            tag = child.tag
            if tag in ("DefaultTemplateParameters", "OverrideTemplateParameters", "Parameters"):
                if el.tag != "Template":
                    override = tag == "OverrideTemplateParameters" or child.get("Type") == "Override"
                    _param_block(child, params, override=override, problems=problems)
                continue
            if tag in ("Template", "Include", "IncludeBase"):
                continue
            if tag == "UseTemplate":
                emit_use(child, params, comps, rel, via)
            elif tag == "Component":
                walk(child, params, comps + [(_subst(child.get("ID", "?"), params),
                                              _subst(child.get("Node"), params) if child.get("Node") else None)],
                     rel, via)
            elif tag == "Condition":
                walk_list(_cond_branch(child, params, problems), params, comps, rel, via)
            elif tag == "Switch":
                walk_list(_switch_branch(child, params, problems), params, comps, rel, via)
            elif tag in ("Test", "True", "False"):
                continue
            elif tag == "Loop":
                problems.append(f"{rel}: <Loop> not supported (skipped)")
            else:
                walk(child, params, comps, rel, via)

    def walk_list(children, params, comps, rel, via):
        holder = ET.Element("x")
        holder.extend(children)
        walk(holder, params, comps, rel, via)

    # Entry: the model XML and the files it includes directly (behaviour bodies), definitions skipped.
    def walk_file(rel, seen):
        if rel in seen or lib.files.get(rel) is None:
            return
        seen.add(rel)
        r = lib.files[rel]
        base = posixpath.dirname(rel)
        for el in r.iter():
            if el.tag in ("Include", "IncludeBase") and el.get("RelativeFile"):
                walk_file(posixpath.normpath(posixpath.join(base, el.get("RelativeFile").replace("\\", "/"))), seen)
        walk(r, {}, [], rel, [])

    walk_file(posixpath.normpath(xml_rel), set())
    return uses
