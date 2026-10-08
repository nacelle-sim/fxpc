"""Stages 1-2: ingest (pin and list upstream) and classify (docs/10 rules as data).

Ingest uses git's own records (`git ls-tree -r -l HEAD`) for each file's blob id and size, so the
5 GB of large files are listed without being read. Split buffers (`*.bin.part01`, …) are joined in
memory by the glTF reader, so no work copy is needed.
"""
import fnmatch
import json
import re
import subprocess
from collections import Counter
from datetime import datetime, timezone
from pathlib import Path

CODE_EXT = (".ts", ".tsx", ".js", ".jsx", ".mjs")
IMPORT_RE = re.compile(r"""import\s+(?:type\s+)?\{([^}]*)\}\s*from\s*['"]([^'"]+)['"]""")
STRICTNESS = {"PORTABLE": 0, "NOT_NEEDED": 1, "REIMPLEMENT": 2, "EXCLUDED": 3}


def _ls_tree(repo, roots, prefix=""):
    out = subprocess.run(["git", "-C", str(repo), "ls-tree", "-r", "-l", "HEAD", "--", *roots],
                         capture_output=True, text=True, check=True).stdout
    files = []
    for line in out.splitlines():
        meta, path = line.split("\t", 1)
        mode, kind, sha, size = meta.split()
        if kind != "blob":
            continue   # submodule commits are listed by their own repo
        files.append({"path": prefix + path, "blob": sha, "size": int(size)})
    return files


def ingest(up, rules, out_dir):
    cfg = rules.get("ingest", {})
    files = _ls_tree(up.root, cfg.get("aircraft_roots", ["fbw-a380x"]))
    files += _ls_tree(up.large, cfg.get("large_files_roots", ["fbw-a380x"]), "large-files/")
    manifest = {
        "created": datetime.now(timezone.utc).isoformat(timespec="seconds"),
        "upstream": str(up.root),
        "shas": up.shas(),
        "roots": cfg,
        "files": files,
    }
    out = Path(out_dir) / "manifest.json"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(manifest, indent=0))
    return manifest


class Classifier:
    def __init__(self, rules):
        self.paths = rules.get("path", [])
        self.content = rules.get("content", [])
        for c in self.content:
            c["_re"] = re.compile(c["regex"]) if "regex" in c else None
        nr = rules.get("needs_replacement", {})
        self.symbols = set(nr.get("symbols", []))
        mods = nr.get("modules", [])
        self.repl_re = re.compile(
            r"""(?:from|import|require\()\s*['"]([^'"]*(?:""" + "|".join(re.escape(m) for m in mods) + r"""))['"]"""
        ) if mods else None

    def path_class(self, path):
        for r in self.paths:
            if fnmatch.fnmatchcase(path, r["glob"]):
                return r
        return None

    def classify(self, path, read_text):
        rule = self.path_class(path)
        rec = {"class": rule["class"] if rule else "UNCLASSIFIED",
               "row": rule.get("row") if rule else None,
               "rule": rule["glob"] if rule else None}
        if rule and rule.get("note"):
            rec["note"] = rule["note"]
        if rule and path.endswith(CODE_EXT) and rec["class"] != "EXCLUDED":
            text = read_text(path)
            for c in self.content:
                hit = c["_re"].search(text) if c["_re"] else c["pattern"] in text
                if hit and STRICTNESS[c["class"]] > STRICTNESS[rec["class"]]:
                    rec.update({"class": c["class"], "row": c["row"], "rule": "content: " +
                                (c.get("pattern") or c.get("regex")), "note": c.get("note", "")})
                    break
            if self.repl_re and rec["class"] == "PORTABLE":
                deps = set(self.repl_re.findall(text))
                for names, module in IMPORT_RE.findall(text):
                    for n in names.split(","):
                        n = n.strip().split(" as ")[0].replace("type ", "").strip()
                        if n in self.symbols and "msfs-sdk" not in module:
                            deps.add(f"{n} (from {module})")
                deps = sorted(deps)
                if deps:
                    rec["needs_replacement"] = deps
        return rec


def classify(up, rules, manifest, out_dir):
    clf = Classifier(rules)

    def read_text(rel):
        p = up.root / rel
        try:
            return p.read_text(encoding="utf-8", errors="replace")
        except OSError:
            return ""

    classes = {}
    for f in manifest["files"]:
        classes[f["path"]] = clf.classify(f["path"], read_text)
    counts = Counter(c["class"] for c in classes.values())
    unclassified = sorted(p for p, c in classes.items() if c["class"] == "UNCLASSIFIED")
    repl = sorted(p for p, c in classes.items() if c.get("needs_replacement"))
    out = Path(out_dir)
    (out / "classes.json").write_text(json.dumps({"shas": manifest["shas"], "counts": counts,
                                                  "files": classes}, indent=0))
    by_dir = Counter(p.rsplit("/", 1)[0] if p.count("/") < 9 else "/".join(p.split("/")[:9])
                     for p in unclassified)
    lines = ["# Classification report", "", f"Upstream: `{manifest['shas']}`", "",
             "| Class | Files |", "|---|---:|"] + [f"| {k} | {v} |" for k, v in counts.most_common()]
    lines += ["", f"## Unclassified ({len(unclassified)}): needs human review, never converted", ""]
    lines += [f"- `{d}/…`: {n}" for d, n in by_dir.most_common()]
    lines += ["", f"## PORTABLE files that import an EXCLUDED module ({len(repl)})", ""]
    lines += [f"- `{p}`: {', '.join(classes[p]['needs_replacement'])}" for p in repl]
    (out / "classes.md").write_text("\n".join(lines) + "\n")
    return classes, counts, unclassified


def allowed(classes, rel_path):
    """The gate used by conversion stages: only PORTABLE inputs may be converted."""
    rec = classes.get(rel_path)
    return rec is not None and rec["class"] == "PORTABLE"
