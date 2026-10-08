"""Locate the FBW A380X inside a flybywiresim/aircraft checkout (read-only).

FBW's build copies the source tree into the package first and the large-files tree second, so on a
name clash the large-files copy wins (`igniter.config.mjs:143-145`, `package.json:51-52` at 0a808f0)
[measured]. Example: Part_Exterior_Gear_Body_LH/model/A380_GEAR_BODY_LH_LOD00.gltf exists in both;
the source copy references PNGs that are not in the repo, the large-files copy references KTX2.
`Upstream.resolve()` follows the same order: large-files first.
"""
import subprocess
from dataclasses import dataclass
from pathlib import Path

SIMOBJECT = "fbw-a380x/src/base/flybywire-aircraft-a380-842/SimObjects/AirPlanes/FlyByWire_A380X"


def git_head(repo):
    try:
        out = subprocess.run(["git", "-C", str(repo), "rev-parse", "HEAD"], capture_output=True,
                             text=True, check=True)
        return out.stdout.strip()
    except (subprocess.CalledProcessError, FileNotFoundError):
        return None


@dataclass
class Upstream:
    root: Path

    def __post_init__(self):
        self.root = Path(self.root).resolve()
        self.large = self.root / "large-files"
        self.src_obj = self.root / SIMOBJECT
        self.large_obj = self.large / SIMOBJECT
        if not self.src_obj.is_dir():
            raise SystemExit(f"not an FBW aircraft checkout (missing {SIMOBJECT}): {self.root}")
        if not self.large_obj.is_dir():
            raise SystemExit(f"large-files submodule missing or not checked out: {self.large}")

    def shas(self):
        return {"aircraft": git_head(self.root), "large-files": git_head(self.large)}

    def resolve(self, rel):
        """Package-relative path -> absolute path in either tree, or None."""
        rel = str(rel).replace("\\", "/")
        for base in (self.large_obj, self.src_obj):
            p = (base / rel).resolve()
            if p.exists():
                return p
        return None

    def rel(self, path):
        """Absolute path -> path relative to the checkout root (as recorded in manifests)."""
        return str(Path(path).resolve().relative_to(self.root))
