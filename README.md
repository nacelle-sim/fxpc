<div align="center">

<img src="docs/img/header.png" alt="FXPC: the FlyByWire A380X as a wireframe mesh, with the FXPC title in B612" width="100%">

### A re-conversion of FlyByWire's A380X for X-Plane 12

<sub>**all credit for the aircraft belongs to the FlyByWire Simulations team**</sub>

<sub>a **Human/Agentic** conversion project</sub>

<a href="https://claude.ai/new"><img src="https://img.shields.io/badge/Claude-D97757?style=for-the-badge&logo=claude&logoColor=white" alt="Claude" /></a>
<a href="https://gemini.google.com/app"><img src="https://img.shields.io/badge/Google%20Gemini-8E75B2?style=for-the-badge&logo=googlegemini&logoColor=white" alt="Gemini" /></a>

</div>

---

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
| Exterior models (fuselage, wings, engines, gear) | ✅ Converted to OBJ8 with LODs and light levels |
| Cockpit geometry and textures | ✅ Converted; materials mapped to X-Plane PBR (albedo, normal, gloss) |
| Cockpit behaviour (switches, knobs, levers, lamps) | 🟡 **1,790 of 2,101** behaviour uses converted; the rest are reported, not hidden |
| Systems | 🟡 FBW's Rust systems run inside an XPLM plugin (`bridge/`); electrical panel drives FBW's model |
| Displays (PFD, ND, EWD, SD, FCU, MCDU …) | 🟡 Clean-room displays on avionics devices in progress |
| Sound | ⬜ Not started |
| Flight model tuning | ⬜ Not started |
| Release | ⬜ Not yet; the factory gate must pass first |

The **coverage report** is the progress metric: every node, animation, template use, variable and
file ends up as *converted*, *skipped*, *excluded* or *unsupported*, with a reason.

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
  **REIMPLEMENT** (clean room, from real-aircraft or observed sim behaviour) or **EXCLUDED**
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
| `bridge/` | XPLM plugin that runs FlyByWire's A380 systems crates (GPLv3) |
| `displays/` | Clean-room display code and proving tests |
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

<div align="center"><sub>Built by nacelle-sim · Factory build, 2026</sub></div>
