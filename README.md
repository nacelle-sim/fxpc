<div align="center">

<img src="docs/img/header.png" alt="FXPC: the FlyByWire A380X as a wireframe mesh, with the FXPC title in B612" width="100%">

### A re-conversion of FlyByWire's A380X for X-Plane 12

<sub>**all credit for the aircraft belongs to the FlyByWire Simulations team**</sub>

<sub>a **Human/Agentic** conversion project</sub>

<a href="https://claude.ai/new"><img src="https://img.shields.io/badge/Claude-D97757?style=for-the-badge&logo=claude&logoColor=white" alt="Claude" /></a>
<a href="https://gemini.google.com/app"><img src="https://img.shields.io/badge/Google%20Gemini-8E75B2?style=for-the-badge&logo=googlegemini&logoColor=white" alt="Gemini" /></a>

</div>

---

> **Status (2026-11-08): resting.** FXPC is paused. Vihaan2012-cmyk's FBW A380X conversion for
> X-Plane 12 is further along and has FlyByWire's support, so this repo is offered to that project
> as-is: the factory, the systems bridge, the native displays (PFD, EWD, SD pages, BAT, FCU EFIS CP)
> and the docs. Nothing upstream, no Airbus documents and no build output are in it; see
> `.gitignore` and `docs/10`.

## What this is

**FXPC** (F.B.W. X-Plane Conversion) takes [FlyByWire's](https://github.com/flybywiresim/aircraft)
open-source Airbus A380X and converts it to X-Plane 12: the 3D models, the cockpit and its
behaviour, the systems, and, eventually, the displays.

It is not a new aircraft. It is a conversion, built by a repeatable **factory**: one command turns a
pinned FlyByWire commit into an X-Plane aircraft folder, with every rule and mapping kept as data in
`overlays/`, not as hand edits to the output.

```bash
./fxpc build      # ingest → classify → systems → models → assemble → preview
./fxpc check      # static readiness gate; sim testing starts only when it prints READY
```

> [!IMPORTANT]
> FXPC is **unofficial**. It is not affiliated with or endorsed by FlyByWire Simulations,
> Synaptic Simulations, Laminar Research, Microsoft or Airbus. The A380 and Airbus are trademarks of
> Airbus, used here only to name the aircraft type.

## Progress

<div align="center">
<img src="docs/img/preview-front-left.png" alt="Converted A380X rendered in X-Plane's OBJ8 format, three-quarter front view" width="100%">
</div>

<br>

| Area | Status |
|---|---|
| Exterior models (fuselage, wings, engines, gear) | ✅ Converted to OBJ8 with light levels; gear extends and retracts in the sim |
| Cockpit geometry and textures | ✅ Converted; materials mapped to X-Plane PBR (albedo, normal, gloss); screens, lamps and glass render correctly |
| Cockpit behaviour (switches, knobs, levers, lamps) | 🟡 **1,814 of 2,101** behaviour uses converted (167 n/a); pushbuttons click, move and light; the rest are reported, not hidden |
| Systems | 🟡 FBW's Rust systems run inside an XPLM plugin (`bridge/`): electrical model powers the panels and lamps; ADIRS feeds the PFD |
| Displays | 🟡 **Native, on X-Plane's Panel Graphics, rebuilt from the A380 FCOM** (FBW's values as the cross-check). Captain PFD complete on the bench; next the upper and lower ECAM (EWD, SD), then ND, F/O side, 7-segment displays, OIS, EFB |
| EFB | 🟡 Web page on the cockpit EFB screen proven; AviTab-based EFB with A380 apps (weight and balance, fuel, ground services) planned |
| Exterior animation | 🟡 Doors, surfaces, spoilers and reversers move; flaps partly (the flap panel does not yet follow its fairings) |
| Flight model | 🟡 Flies on an A330-based test shell; a real A380 `.acf` and FBW's fly-by-wire laws come next |
| Sound | ⬜ Not started |
| Release | ⬜ Not yet; the factory gate must pass first |

The **coverage report** is the progress metric: every node, animation, template use, variable and
file ends up as *converted*, *skipped*, *excluded* or *unsupported*, with a reason.

## First native display

The A380 displays are being rebuilt from scratch rather than ported: FlyByWire's are written for MSFS's
avionics framework, which may only be used in Microsoft Flight Simulator. The new ones are written in
Rust inside the systems plugin, drawn with X-Plane 12.4's Panel Graphics API, and specified only from
the A380 Flight Crew Operating Manual (layout and colours measured from its figures). The data comes
from FlyByWire's own systems: here, the attitude from its IR 1, after alignment.

<table>
<tr>
<td width="45%"><img src="docs/img/pfd-attitude.png" alt="Captain PFD attitude section drawn natively in X-Plane"></td>
<td width="55%"><img src="docs/img/pfd-pilot-view.png" alt="The captain PFD seen from the pilot's seat"></td>
</tr>
</table>

## Screenshots

<table>
<tr>
<td width="50%"><img src="to-fbw/FBWA380x-XP12-Displays.png" alt="A380x Displays"></td>
<td width="50%"><img src="to-fbw/FBWA380x-XP12-EFB.png" alt="EFB showing the Chromium Embedded Framework being able to be loaded "></td>
</tr>
<tr>
<td width="50%"><img src="to-fbw/FBWA380x-XP12-Overhead.png" alt="A380x overhead panel"></td>
<td width="50%"><img src="to-fbw/FBWA380x-XP12-Takeoff.png" alt="A380x Takeoff"></td>
</tr>
</table>

## How it works

```
 FlyByWire commit ─► ingest ─► classify ─► normalise ─► convert ─► assemble ─► validate
   (pinned SHA)      (SHAs,    (licence    (glTF, XML    (models,     (.acf, objects,   (static gate,
                      hashes)   class per   → neutral     behaviour,   plugin, folders)  then X-Plane)
                                file)       model)        systems)
```

- **Licensing is gate zero.** Every upstream file gets one class: **PORTABLE** (may be converted),
  **REIMPLEMENT** (rebuilt from real-aircraft sources or observed sim behaviour, never translated;
  FBW's values may be used) or **EXCLUDED**
  (not used at all). The audit lives in `docs/10-licensing-audit.md`; the factory converts only
  PORTABLE files.
- **Convert semantically.** FlyByWire's templates wrap Microsoft/Asobo SDK internals that are not in
  the repository, so each template becomes an X-Plane equivalent from what it means, not from
  copied code.
- **Verify against X-Plane itself.** Output is checked against the file specs and against
  Laminar Research's own A330-300, then in the running sim.
- **Upstream is read-only.** Nothing is edited in the FlyByWire tree; its pinned SHA is recorded in
  `docs/sources.md` and in every build manifest.

## Repository

| Path | What's there |
|---|---|
| `docs/` | Charter, licensing audit, MSFS-vs-X-Plane comparison, A380X inventory, X-Plane SDK notes, tooling survey, factory plan |
| `tools/fxpc/` | The factory: ingest, classify, models, behaviour, glue, systems, textures, preview and the readiness gate |
| `overlays/` | Versioned inputs: licence classes, skip rules, mappings, the systems bridge spec |
| `bridge/` | XPLM plugin that runs FlyByWire's A380 systems crates (GPLv3) and draws the native displays |
| `bridge/src/pfd.rs` | The native PFD (Panel Graphics), with an SVG preview tool for checking without X-Plane |
| `displays/` | Display proving tests (Panel Graphics and CEF) |
| `orchestration/` | The Claude × Antigravity review loop used to read and check large trees |

## License

FXPC combines material under different terms. Full details are in [`NOTICE.md`](NOTICE.md) and
[`CREDITS.md`](CREDITS.md).

| Part | License |
|---|---|
| Code derived from FlyByWire source | GNU GPLv3 |
| 3D models, textures and liveries converted from FlyByWire assets | CC BY-NC 4.0 |
| Bundled third-party libraries | Their own licences, kept beside the code |
| FXPC's original tooling and docs | To be decided |

Non-commercial only: the converted aircraft may not be sold or bundled into anything commercial.

## Credits

- **[FlyByWire Simulations](https://github.com/flybywiresim/aircraft)**: the A380X this project converts. Everything about the aircraft is theirs.
- **Synaptic Simulations**: copyright holder of parts of the FlyByWire code.
- **[Laminar Research](https://www.x-plane.com)**: X-Plane, and the A330-300 used as the reference for output formats.
- **B612 Foundation**: the B612 typeface, used for the cockpit displays and this header (SIL OFL 1.1).
- **Claude (Anthropic)** and **Google Antigravity**: code, reading and review.

---

<div align="center"><sub>Built by nacelle-sim · Factory build and native displays, 2026</sub></div>
