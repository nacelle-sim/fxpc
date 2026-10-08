"""Behaviour XML -> template-use records (docs/60 stage 3; "convert semantically").

A part's model XML includes its behaviour with <IncludeBase/Include RelativeFile=…>; FBW's
ModelBehaviorDefs are included with Path="fbw_a380x\\…". ModelBehaviorFile="Asobo\\…" is MSFS game
content (docs/10 row 4): never available, so ASOBO templates are always leaves.

Most FBW behaviour files define templates (e.g. FBW_A380X_Components_MIP) that the main file uses
[measured: 206 FBW definitions, 160 in use, in the cockpit tree]. FBW templates are GPLv3 (docs/10
row 3), so `collect()` expands them — parameter defaults/overrides, #PARAM# substitution, simple
<Condition Check|Valid> — and stops at "leaf" templates: those the factory has a rule for, and any
template FBW does not define. Each leaf use becomes one TemplateUse record.
Unsupported constructs (complex conditions, loops) are reported, never guessed.
"""
import posixpath
import re
import xml.etree.ElementTree as ET
from dataclasses import dataclass, field

DEFS_ROOT = "../../../../../../ModelBehaviorDefs"   # from SimObjects/AirPlanes/<ac>/attachments/<x>/<part>


@dataclass
class TemplateUse:
    template: str
    params: dict
    components: list
    source: str
    flags: set = field(default_factory=set)   # parameters given empty, e.g. <MOMENTARY/>
    via: list = field(default_factory=list)   # FBW container templates expanded on the way

    @property
    def node_id(self):
        return self.params.get("NODE_ID")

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
            elif el.tag in ("Include", "IncludeBase"):
                if el.get("RelativeFile"):
                    self.load(posixpath.join(base, el.get("RelativeFile").replace("\\", "/")))
                elif el.get("Path") and pkg_root is not None:
                    self.load(posixpath.join(pkg_root, el.get("Path").replace("\\", "/")), pkg_root)
        return root


def _subst(text, params):
    if not text or "#" not in text:
        return text
    return re.sub(r"#([A-Za-z0-9_]+)#", lambda m: params.get(m.group(1), m.group(0)), text)


def _param_block(el, params, override):
    for p in el:
        if p.tag == "Condition":
            for sub in _cond_branch(p, params, None):
                _param_block(sub, params, override) if sub.tag in ("True", "False", "true", "false") else None
            continue
        val = _subst(" ".join((p.text or "").split()), params)
        if override or p.tag not in params:
            params[p.tag] = val


def _cond_branch(cond, params, problems):
    """Children of the chosen <True>/<False> branch, or None if the condition is unsupported."""
    check, valid = cond.get("Check"), cond.get("Valid")
    if check is None and valid is None:
        if problems is not None:
            problems.append(f"unsupported <Condition> {dict(cond.attrib)}")
        return []
    name = check or valid
    v = params.get(name)
    ok = v is not None and (check is not None or v.strip() != "")
    want = "true" if ok else "false"
    for br in cond:
        if br.tag.lower() == want:
            return list(br)
    return []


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
        for c in el:
            if c.tag == "Condition":
                for sub in _cond_branch(c, params, problems):
                    if len(sub) == 0 and not (sub.text or "").strip():
                        flags.add(sub.tag)
                    else:
                        p[sub.tag] = _subst(" ".join((sub.text or "").split()), params)
                continue
            if len(c) == 0 and not (c.text or "").strip():
                flags.add(c.tag)
            else:
                p[c.tag] = _subst(" ".join((c.text or "").split()), params)
        if name in lib.defs and name not in leaves:
            if name in via:
                problems.append(f"recursive template {name}")
                return
            expand(name, p, flags, comps, via + [name])
        else:
            flags |= {k for k, v in p.items() if v == "" and k not in ("NODE_ID",)}
            uses.append(TemplateUse(name, {k: v for k, v in p.items() if v != ""}, list(comps), rel,
                                    flags, list(via)))

    def expand(name, use_params, flags, comps, via):
        tdef, rel = lib.defs[name]
        params = dict(use_params)
        for f in flags:
            params[f] = ""
        for blk in tdef:
            if blk.tag == "DefaultTemplateParameters" or (blk.tag == "Parameters" and blk.get("Type") == "Default"):
                _param_block(blk, params, override=False)
        for blk in tdef:
            if blk.tag == "OverrideTemplateParameters" or (blk.tag == "Parameters" and blk.get("Type") == "Override"):
                _param_block(blk, params, override=True)
        walk(tdef, params, comps, rel, via)

    def walk(el, params, comps, rel, via):
        for child in el:
            tag = child.tag
            if tag in ("Template", "DefaultTemplateParameters", "OverrideTemplateParameters", "Parameters",
                       "Include", "IncludeBase"):
                continue
            if tag == "UseTemplate":
                emit_use(child, params, comps, rel, via)
            elif tag == "Component":
                walk(child, params, comps + [_subst(child.get("ID", "?"), params)], rel, via)
            elif tag == "Condition":
                walk_list(_cond_branch(child, params, problems), params, comps, rel, via)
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
