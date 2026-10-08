# 008 — X-Plane side: how an airliner is described to X-Plane 12

| | |
|---|---|
| Revision | 1 (2026-10-07) |
| Suggested model | gemini-3.1-pro-high |
| Rough runtime | 5–12 min [guess] |
| Extra flags | `--add-dir '/mnt/data/X-Plane 12'` (read-only: writes there are denied by agy's settings) |
| Output | `orchestration/reports/008-xplane-side-reference.md` |

## Goal

For `docs/20` (MSFS vs X-Plane), document how X-Plane 12 describes an airliner, using Laminar's
shipped **Airbus A330-300** and the manuals that ship with X-Plane. Cover the flight model, engines,
systems, sound, failures, navigation data and object attachment. These are Laminar's files; quote at
most 3 lines each (rule 7). Report structure and meaning only.

## Inputs (read-only)

- `/mnt/data/X-Plane 12/Instructions/Plane Maker Manual.html`
- `/mnt/data/X-Plane 12/Aircraft/Laminar Research/Airbus A330-300/`: `A330.acf` (text),
  `A330_config.txt`, `fmod/`, `plugins/`, `objects/`, `cockpit_3d/`, `data/`
- `/mnt/data/X-Plane 12/Resources/plugins/DataRefs.txt` (search it; don't read it whole)
- `/mnt/data/X-Plane 12/Resources/default data/` and `/mnt/data/X-Plane 12/Custom Data/`
  (directory **listings** only, for navigation data)
- Web (last, rule 13; allow-listed sites only): https://developer.x-plane.com/ pages on sound/FMOD
  and on aircraft development, if linked from there.

## Exclusions

No other aircraft; no third-party plugins in `Resources/plugins/`; do not open binaries (`.xpl`,
`.bank`, textures).

## Questions

1. **The `.acf` format:** how `A330.acf` is structured (header lines; the `P <key> <value>` pattern);
   the 25 most common key prefixes (e.g. `_wing`, `_engn`, `_obja`, `_gear`, `acf/`), with counts.
   Which keys hold wing geometry (sections, chords, airfoils) versus aircraft-wide numbers?
2. **Flight model:** what the Plane Maker manual says about how X-Plane computes the flight model
   (blade-element theory: wings and bodies cut into elements, airfoils), and what the author must
   supply (geometry, airfoils, weights, engines). Quote ≤3 lines with section names. Which airfoil
   files does the A330 use (`airfoils/`)?
3. **Engines:** engine type and count in `A330.acf` (keys), and how thrust/fuel flow are specified.
4. **Systems:** which systems are configured in the `.acf` (electrical buses, hydraulics, …) versus
   in plugins: list `plugins/` contents (names, sizes, types; scripts' file names only) and what
   `A330_config.txt` configures.
5. **Sound:** the layout of `fmod/` (bank and `.snd` files, names, sizes); how a sound is tied to a
   dataref or command (quote ≤3 lines of a `.snd` file if present); what the manual or developer site
   says about aircraft sound.
6. **Failures:** count `DataRefs.txt` entries under `sim/operation/failures/`, with ≤5 examples.
   Does the Plane Maker manual describe failure configuration?
7. **Navigation data:** directory names and file counts under `Resources/default data/` and
   `Custom Data/` (e.g. `CIFP/`, `earth_*.dat`), and what the FMS manual or Plane Maker manual says
   about where nav data comes from.
8. **Objects:** how objects are attached in the `.acf` (`_obja` keys: file, position, flags) and what
   the manual says about the cockpit object and "misc objects" (this checks community step 7 in
   `docs/50` §3).

## Method notes

PROTOCOL rules 2 and 15. For the `.acf`: `rg -c '^P ' …`, and
`rg -o '^P [^/ ]+' … | sort | uniq -c | sort -rn | head -25`. For the HTML manual:
`rg -n -i '<h[1-3]' …` to find sections, then `sed -n 'A,Bp'`. Create the report first and update it
after each question (rule 14).

## Output schema

~~~markdown
# 008 — X-Plane side: A330-300 and manuals

Brief: 008 rev 1 · Model: … · Date: … · X-Plane 12.4.4-b4

## 1. .acf structure
| Key prefix | Count | Meaning (from manual or key names) | Example path:line |
|---|---|---|---|
## 2. Flight model
## 3. Engines
## 4. Systems
## 5. Sound
## 6. Failures
## 7. Navigation data
## 8. Objects
## Commands used
## Could not do / open issues
~~~

## Acceptance criteria

Every count is reproducible from "Commands used"; every claim has path:line or a URL.

*Every factual claim must cite path:line or a URL; mark anything else [inferred].*
