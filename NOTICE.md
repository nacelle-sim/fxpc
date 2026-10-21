# NOTICE (DRAFT, 2026-10-07; not final until release)

FXPC is an **unofficial**, free and non-commercial conversion of the FlyByWire Simulations A380X to
X-Plane 12. It is not affiliated with or endorsed by FlyByWire Simulations, Synaptic Simulations,
Laminar Research, Microsoft or Airbus.

## Original work and licenses

The aircraft is the work of **FlyByWire Simulations** (https://github.com/flybywiresim/aircraft),
converted from upstream commit `0a808f087932b8c46a022b9d98d35f04151a12a4` (aircraft-large-files
`5f07408bfec09c66dd6b5c5e484027f64664fb43`).

| Part of FXPC | License | Source |
|---|---|---|
| Code derived from FlyByWire source code | GNU GPLv3 (full text in `LICENSE`) | FlyByWire Simulations; parts also © Synaptic Simulations |
| 3D models, textures and liveries converted from FlyByWire assets | CC BY-NC 4.0 (https://creativecommons.org/licenses/by-nc/4.0/) | FlyByWire Simulations |
| Bundled third-party libraries, if used | their own licenses (MIT, zlib, …), notices kept beside the code | see `CREDITS.md` |
| FXPC's own original work (docs, tooling) | TBD by nacelle-sim | — |

## Changes made

Converted from Microsoft Flight Simulator formats to X-Plane 12 formats: glTF models to OBJ8, MSFS
behaviour XML to X-Plane animations and manipulators, and MSFS bridges to X-Plane plugin interfaces.
FlyByWire's A380X FADEC thrust limits and idle N1 (`fadec_a380x/src/Fadec/ThrustLimits_A380X.hpp`,
`Table1502_A380X.hpp`, parts of `EngineControl_A380X.cpp`; `fadec_common/src/Fadec.cpp`,
`EngineRatios.hpp`) were translated from C++ to Rust (`bridge/src/engines/limits.rs`, 2026-10-20).
Parts that may not be converted were rebuilt or replaced; see `docs/10-licensing-audit.md`. A dated
list of changes will be kept in the release notes (GPLv3 §5(a); CC BY-NC 4.0 "indicate if changes
were made").

## Not included

No code from Microsoft's `msfs-sdk` (licensed only for use in Microsoft Flight Simulator), and no
Microsoft, Asobo or Working Title files copied into FlyByWire's tree, are included, nor any MSFS
game content.

Airbus and A380 are trademarks of Airbus, used here only to describe the aircraft type.
