"""Discover the A380X's model parts from FBW's MSFS 2024 attachment configuration.

The aircraft is assembled from attachments (measured at 0a808f0):
  attachments/flybywire/Function_*/model/*.xml           a function's own model (e.g. the fuselage LODs)
  attachments/flybywire/Function_*/config/attached_objects.cfg
      [sim_attachment.N] attachment_root / attachment_file / attach_to_node
Each part's model XML lists its LODs as <LOD minSize=".." ModelFile=".."/>.
The attach nodes (ATTACH_CENTER, ATTACH_COCKPIT, ATTACH_CABIN) carry no transform [measured], so all
parts share one origin. A non-identity attach node is reported, not guessed.
"""
import configparser
import json
import posixpath
import re
import xml.etree.ElementTree as ET
from dataclasses import dataclass, field

import numpy as np

PKG_PREFIX = "SimObjects/Airplanes/FlyByWire_A380X/"


@dataclass
class Lod:
    min_size: float | None
    rel: str          # package-relative glTF path
    path: object      # resolved absolute path (or None)


@dataclass
class Part:
    name: str               # e.g. A380_FUSELAGE
    xml_rel: str            # package-relative model XML
    lods: list
    attach_node: str | None = None
    sources: list = field(default_factory=list)   # which config/XML declared it

    @property
    def interior(self):
        return "Interior" in self.xml_rel


def _norm(rel):
    return posixpath.normpath(rel.replace("\\", "/"))


def parse_lods(up, xml_rel):
    path = up.resolve(xml_rel)
    if path is None:
        return None
    try:
        root = ET.parse(path).getroot()
    except ET.ParseError:
        return None
    base = posixpath.dirname(_norm(xml_rel))
    lods = []
    for lod in root.iter("LOD"):
        mf = lod.get("ModelFile")
        if not mf:
            continue
        rel = _norm(posixpath.join(base, mf.replace("\\", "/")))
        ms = lod.get("minSize")
        lods.append(Lod(float(ms) if ms is not None else None, rel, up.resolve(rel)))
    return lods


def _part_name(lods, xml_rel):
    stem = posixpath.basename(lods[0].rel).rsplit(".", 1)[0]
    return re.sub(r"_LOD0*0$", "", stem) or posixpath.basename(xml_rel)


def _attach_transform(up, host_lods, node_name):
    """World matrix of `node_name` in the host's first LOD, or None if not found."""
    if not host_lods or host_lods[0].path is None:
        return None
    g = json.loads(host_lods[0].path.read_text(encoding="utf-8"))
    for n in g.get("nodes", []):
        if n.get("name") == node_name:
            keys = [k for k in ("matrix", "translation", "rotation", "scale") if k in n]
            return np.eye(4) if not keys else n
    return None


def discover(up):
    """Return (parts, problems). Parts are de-duplicated by their first LOD."""
    att = up.src_obj / "attachments"
    parts, problems, seen = [], [], {}

    def add(xml_rel, source, attach=None, host=None):
        lods = parse_lods(up, xml_rel)
        if lods is None:
            problems.append(f"{source}: model XML not found or unreadable: {xml_rel}")
            return
        if not lods:
            return  # behaviour-only XML or a Helper-only model
        key = lods[0].rel
        if key in seen:
            seen[key].sources.append(source)
            return
        if any(l.path is None for l in lods):
            problems.append(f"{xml_rel}: missing LOD file(s): "
                            + ", ".join(l.rel for l in lods if l.path is None))
        if attach and host is not None:
            t = _attach_transform(up, host, attach)
            if t is None:
                problems.append(f"{xml_rel}: attach node {attach} not found in host model")
            elif not isinstance(t, np.ndarray):
                problems.append(f"{xml_rel}: attach node {attach} has a transform {t}; not applied")
        p = Part(_part_name(lods, xml_rel), xml_rel, lods, attach, [source])
        seen[key] = p
        parts.append(p)

    for fn in sorted(att.glob("*/Function_*")):
        fn_rel = str(fn.relative_to(up.src_obj))
        host = []
        for xml in sorted(fn.glob("model/*.xml")):
            xml_rel = str(xml.relative_to(up.src_obj))
            add(xml_rel, f"{fn_rel}/model")
            host = host or (parse_lods(up, xml_rel) or [])
        cfg_path = fn / "config" / "attached_objects.cfg"
        if not cfg_path.exists():
            continue
        cp = configparser.ConfigParser(interpolation=None, strict=False)
        cp.read(cfg_path, encoding="utf-8")
        for sec in cp.sections():
            if not sec.startswith("sim_attachment"):
                continue
            root = cp[sec].get("attachment_root", "").strip().strip('"')
            fil = cp[sec].get("attachment_file", "").strip().strip('"')
            node = cp[sec].get("attach_to_node", "").strip().strip('"') or None
            if root.lower().startswith(PKG_PREFIX.lower()):
                root = root[len(PKG_PREFIX):]
            add(_norm(posixpath.join(root, fil)), f"{fn_rel}/config [{sec}]", node, host)
    # Variants such as A380_NoCabin.xml reuse a subset of another part's LODs: keep the full part.
    sets = [{l.rel for l in p.lods} for p in parts]
    keep = []
    for i, p in enumerate(parts):
        if any(i != j and sets[i] < sets[j] for j in range(len(parts))):
            problems.append(f"note: {p.xml_rel} is a LOD subset of another part; not converted separately")
        else:
            keep.append(p)
    return keep, problems
