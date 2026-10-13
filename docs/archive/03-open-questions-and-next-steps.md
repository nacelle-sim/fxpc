# Open questions and next steps

## Status (session 2, 2026-09-19)

- **All measurement commands have been run** (A0–A3, B, C, plus A2n, A3n and D) against main
  `0a808f0` / large-files `5f07408`. Results are in `01-upstream-findings.md`.
- The XML→glTF join is **confirmed for animating button templates and refuted as a universal rule**.
- The slice button `PUSH_OVHD_ELEC_COMMERCIAL2` is confirmed in the glTF.
- The repo scaffold exists: `docs/`, `map/`, empty `tools/`, `blender/`, `out/`, `.gitignore`, and the
  `upstream` symlink. It is not a git repo yet.
- **Not started:** Blender setup, the hand-build, any code.

## Measurement commands (all run 2026-09-19; kept for re-runs against a new pin)

Run from `/mnt/data/fxpc/fbw-aircraft` (fish or bash). **A3 needs A1 and A2; A3n needs A1 and A2n.**
Everything else is independent. All of them are read-only on the clone and write only to `/tmp`.

**A0 — record the pinned commits** (main repo, then the `large-files` submodule).
```
git rev-parse HEAD; git submodule status
```

**A1 — extract XML button IDs** into `/tmp/xml_nodes.txt` (undercounts slightly: some nodes are named
in attributes, not `<NODE_ID>` tags):
```
grep -rhoE '<NODE_ID>[^<]+' fbw-a380x/src/base --include='A380_Cockpit_Behavior.xml' | sed 's/<NODE_ID>//' | sort -u > /tmp/xml_nodes.txt
```

**A2 — extract glTF animation names** into `/tmp/gltf_anims.txt`:
```
python3 -c 'import json,sys; g=json.load(open(sys.argv[1])); print("\n".join(x.get("name","") for x in g.get("animations",[])))' large-files/fbw-a380x/src/base/flybywire-aircraft-a380-842/SimObjects/AirPlanes/FlyByWire_A380X/attachments/flybywire/Part_Interior_Cockpit/model/A380_COCKPIT_LOD00.gltf | sort -u > /tmp/gltf_anims.txt
```

**A2n — extract glTF node names** into `/tmp/gltf_nodes.txt` (the template also sets `NODE_ID`, so the
node name is a second join to test):
```
python3 -c 'import json,sys; g=json.load(open(sys.argv[1])); print("\n".join(x.get("name","") for x in g.get("nodes",[])))' large-files/fbw-a380x/src/base/flybywire-aircraft-a380-842/SimObjects/AirPlanes/FlyByWire_A380X/attachments/flybywire/Part_Interior_Cockpit/model/A380_COCKPIT_LOD00.gltf | sort -u > /tmp/gltf_nodes.txt
```

**A3 — compare (after A1 and A2).** Prints both list sizes, the count of names in both, and the first
30 XML IDs with no same-named animation:
```
wc -l /tmp/xml_nodes.txt /tmp/gltf_anims.txt && comm -12 /tmp/xml_nodes.txt /tmp/gltf_anims.txt | wc -l && comm -23 /tmp/xml_nodes.txt /tmp/gltf_anims.txt | head -30
```

**A3n — the same against node names (after A1 and A2n).**
```
wc -l /tmp/gltf_nodes.txt && comm -12 /tmp/xml_nodes.txt /tmp/gltf_nodes.txt | wc -l && comm -23 /tmp/xml_nodes.txt /tmp/gltf_nodes.txt | head -30
```

**B — expression vocabulary.** Top 25 non-variable tokens in lamp/power/animation expressions; sets the
scope of the RPN evaluator:
```
grep -rhoE '<(SEQ[0-9]?_CODE|SEQ[0-9]?_POWERED|SEQ_POWERED|ANIM_CODE)>[^<]+' fbw-a380x/src/base large-files/fbw-a380x/src/base --include='*.xml' | sed -E 's/^<[A-Z0-9_]+>//' | tr ' ' '\n' | grep -vE 'L:|^\(|^[0-9.]+$|^$|Bool\)|number\)' | sort | uniq -c | sort -rn | head -25
```

**C — sim-native `A:` variables** (top 30; these should map to X-Plane's own datarefs):
```
grep -rhoE '\(A:[^,)]+' fbw-a380x/src/base large-files/fbw-a380x/src/base --include='*.xml' | sort | uniq -c | sort -rn | head -30
```

**D — inspect the slice candidates in the glTF.** For nodes and animations whose names contain the given
substrings, it prints hierarchy, materials (flagging emissive ones), animation channels, key counts and
time ranges:
```
python3 -c 'import json,sys; g=json.load(open(sys.argv[1])); K=sys.argv[2:]; N=g["nodes"]; A=g["accessors"]; M=g.get("materials",[]); nm=lambda i: "-" if i is None else N[i].get("name","?"); par={c:i for i,n in enumerate(N) for c in n.get("children",[])}; hit=lambda s: any(k in s for k in K); mat=lambda p: M[p["material"]].get("name","?")+("[emissive]" if "emissiveTexture" in M[p["material"]] or any(M[p["material"]].get("emissiveFactor",[0])) else ""); [print("NODE",i,nm(i),"| parent:",nm(par.get(i)),"| children:",[nm(c) for c in n.get("children",[])],"| mats:",[mat(p) for p in g["meshes"][n["mesh"]]["primitives"] if "material" in p] if "mesh" in n else "no-mesh") for i,n in enumerate(N) if hit(n.get("name",""))]; [print("ANIM",a.get("name"),"| target:",nm(c["target"].get("node")),c["target"]["path"],"|",s.get("interpolation","LINEAR"),"| keys:",A[s["input"]]["count"],"| t:",A[s["input"]].get("min"),A[s["input"]].get("max"),"| out:",A[s["output"]].get("min"),A[s["output"]].get("max")) for a in g.get("animations",[]) if hit(a.get("name","")) for c in a["channels"] for s in [a["samplers"][c["sampler"]]]]' large-files/fbw-a380x/src/base/flybywire-aircraft-a380-842/SimObjects/AirPlanes/FlyByWire_A380X/attachments/flybywire/Part_Interior_Cockpit/model/A380_COCKPIT_LOD00.gltf ELEC_COMMERCIAL ELEC_ELMU ELEC_GALYCAB
```

**Ad-hoc script (not saved in the repo).** A throwaway, read-only Python script measured:
- the join rate per template, over the main file and over all 37 cockpit behavior files
- whether unmatched IDs exist in any of the 24 glTFs
- the `_SEQn` node counts
- keyframe values, decoded from the two `.bin` parts joined in memory
- the glTF `asset` and `extensions` blocks

A second one-off query listed `FBW_Push_Toggle` usages that have both lamps. If these numbers need
re-running against a new pin, ask Claude to recreate the script in `tools/`.

## Next steps, in order

> Superseded by the phases in `05-converter-plan.md` (2026-09-20). Kept for the questions below.

1. ~~Run A0–A3, B, C; update `01-upstream-findings.md`.~~ **Done 2026-09-19.**
2. Ask the systems dev the questions below; agree the `lvar_map.yaml` format.
3. Set up Blender 4.5 LTS + XPlane2Blender 4.4.0 (clean install) and an MSFS glTF importer.
4. Make a **work copy** of the cockpit LOD00 with the `.bin` parts joined, outside the read-only clone
   (location to be decided; see open questions).
5. Vertical slice (`02-conversion-design.md`): hand-build `PUSH_OVHD_ELEC_COMMERCIAL2`, read the OBJ8,
   then script it. Second button: `PUSH_OVHD_AIRCOND_PACK1`.
6. Grow the template translation table down the histogram; add the manipulator converter.
7. Decide display path and `.acf` ownership with the team.

## Questions for the systems dev

- What is your dataref naming convention? (Most upstream L:vars are `A32NX_`-prefixed even in the A380X.)
- Can your layer evaluate derived RPN expressions (`and or ! == * if{}els{}`), or should the converter
  compile them to something you implement?
- `PUSH_OVHD_ELEC_COMMERCIAL`, `_COMMERCIAL2` and `_ELMU` are three separate buttons in the 3D model
  (separate nodes, animations and power buses) but share one variable upstream. `_GALYCAB` and `_PAX`
  do the same. Will your layer give them separate datarefs, or keep upstream's sharing?
- What commands will you expose for click interactions (toggle / push / momentary / knob steps)?
- How do the HTML/React instruments (PFD/ND/ECAM/MFD/MCDU) get onto cockpit textures in your design?
- Who owns the `.acf`, sound and liveries?

## Open questions

- Has anyone told the FBW team about the port? Are any A380X assets MSFS-derived (license)?
- Which cockpit variant/LOD is the target for the first playable build?
- What did nacelle-sim mean by "Model Editor"? (No standalone X-Plane model editor is known; see charter.)
- Where do engines, tail, doors and control surfaces live in the glTFs (none appeared as separate files)?
- **Where do the work copy (joined `.bin`, ~112 MB with the glTF) and slice `.blend` files live?**
  Neither may go in the clone. Keeping FBW geometry inside this repo, even gitignored, bends the "no
  upstream assets in the repo" rule. Proposal: a sibling folder such as `/mnt/data/fxpc-work/`. Also
  decide whether `blender/*.blend` (which would embed FBW meshes) is ever committed.
- **How will a finished OBJ be tested in X-Plane with no `.acf`?** For personal testing only, attach it
  to a copy of a default aircraft **[proposal]**. Reading the exported OBJ8 text needs no X-Plane at all.
- The 218 XML `NODE_ID`s that name no glTF node: stale A32NX-era entries, or nodes renamed in the
  model? The converter will skip and report them either way.
- nacelle-sim is new to Blender. The hand-build could be done by them with step-by-step guidance, or by AI
  through a Blender MCP or `bpy` with them refining it. Either way, the ground rule "verify before
  scripting" still applies.

## Unverified assumptions to check

- XPlane2Blender dataref/keyframe/light-level properties are settable from `bpy`. (Their names can be
  read from the add-on's Python source once installed.)
- Exact OBJ8 manipulator types for each FBW template.
- LOD handling in XPlane2Blender; PBR channel layout for X-Plane 12.
- `NORMALIZED_TIME_1/2` semantics, now alongside the measured 2-key STEP press animation; SDK behavior
  of `ASOBO_GT_Push_Button_Airliner` (incl. how it uses `DOWN_STATE_CODE`), `ASOBO_GT_Anim_Code`,
  `ASOBO_GT_Visibility_Code`, `ASOBO_LIGHTING_*` (read the MSFS SDK docs).
- The template lights `<NODE_ID>_SEQn` meshes by name [inferred from node naming].
- glTF import:
  - The **exporter** is measured: Asobo MSFS2024 Blender I/O v6.4.4 on Blender 4.5.10.
  - Whether that add-on's (or Blender's stock) **importer** loads the file is unverified.
  - `MSFT_texture_dds` is a *required* extension, and image URIs are bare filenames (textures are in
    `../texture/`).
- ~~`A:` vars map cleanly to native X-Plane datarefs.~~ **Refuted as a blanket rule** (01, command C).
- The `.bin.part01/02` split is a plain byte split [inferred strongly]; FBW's rejoin step was not found.
