# 003b — msfs-avionics-mirror (clean room)

Brief: 003b rev 1 · Model: Gemini 3.1 Pro (High) · Date: 2026-10-07 · Repo HEAD: 366be5056166c639a2189e09e5af7143174fd910

## 1. License
```text
    This source code, software, and/or graphics, sounds, and other assets are licensed
    under the MIT license as follows below, with the following addendum:

    This source code, software, and/or graphics, sounds, and other assets (collectively,
    the "Software") and any derivative works thereof are licensed only for usage in
    Microsoft Flight Simulator. Licensing is strictly prohibited otherwise.
    
    MIT License

    Copyright (c) Microsoft Corporation.

    Permission is hereby granted, free of charge, to any person obtaining a copy
    of this software and associated documentation files (the "Software"), to deal
    in the Software without restriction, including without limitation the rights
    to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
    copies of the Software, and to permit persons to whom the Software is
    furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice shall be included in all
    copies or substantial portions of the Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
    AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
    OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
    SOFTWARE
```

| Line(s) | What it says (plain restatement, no interpretation) |
|---|---|
| 1–2 | The software and assets are licensed under the MIT license with an addendum. |
| 4–6 | The software and any derivative works are licensed only for use in Microsoft Flight Simulator. Any other use is strictly prohibited. |
| 8–24 | The standard MIT License text, including copyright notice and limitation of liability. |

## 2. Other license-ish files
| Path | First line | Same as the root LICENSE? |
|---|---|---|
| (None found) | | |

## 3. Repository facts
| Field | Value | Citation |
|---|---|---|
| Purpose | A mirror for the provided avionics source for reference purposes and community usage. | `helpful-repos/msfs-avionics-mirror/README.md`:21–22 |
| Branches | `main`, `v1`, `gh-pages` | brief 003b |
| Tags | 15 tags; newest: framework-v2.4.3 (2026-04-30) | brief 003b |
| Last commit | "MSFS 2024 SU5 SDK update." (2026-04-30) on HEAD 366be5... | brief 003b |
| MSFS 2020 (v1) vs 2024 branches | MSFS 2024 (V2) is in the root (`main`); MSFS 2020 (V1) uses the `v1` branch. | `helpful-repos/msfs-avionics-mirror/README.md`:3, 15 |

## 4. Packages
| package.json path | name | version | license | private | description |
|---|---|---|---|---|---|
| `src/workingtitle-instruments-ifd/package.json` | `workingtitle-instruments-ifd` | `1.1.4` | `Modified MIT` | (missing) | `Working Title IFD` |
| `src/wtlinesdk/package.json` | `@microsoft/msfs-wtlinesdk` | `0.1.0-dev.7` | `MIT` | (missing) | `Common files for various avionics systems` |
| `src/workingtitle-instruments-wt21/shared/package.json` | `@microsoft/msfs-wt21-shared` | `3.2.13` | `Modified MIT` | (missing) | `Working Title MSFS WT21 Shared library` |
| `src/workingtitle-instruments-g3000/wtg3000common/package.json` | `@microsoft/msfs-wtg3000-common` | `2.3.3` | `Modified MIT` | (missing) | `Working Title MSFS G3000 Common Library` |
| `src/msfstypes/package.json` | `@microsoft/msfs-types` | `1.14.6` | `ISC` | (missing) | `Base MSFS TS Types` |
| `src/workingtitle-aircraft-sr22t/package.json` | `workingtitle-aircraft-sr22t` | `2.1.9` | `Modified MIT` | (missing) | `Working Title MSFS SR22T` |
| `src/workingtitle-instruments-g1000/package.json` | `workingtitle-instruments-g1000` | `2.1.13` | `Modified MIT` | (missing) | `Working Title Garmin G1000 NXi` |
| `src/workingtitle-instruments-epic2/shared/package.json` | `workingtitle-instruments-epic2-common` | `2.2.12` | `Modified MIT` | (missing) | `Working Title Epic2 Common Library` |
| `src/workingtitle-instruments-epic2/instruments/package.json` | `workingtitle-instruments-epic2` | `2.2.12` | `Modified MIT` | (missing) | `Working Title MSFS Epic 2` |
| `src/garminsdk/package.json` | `@microsoft/msfs-garminsdk` | `2.4.1` | `MIT` | (missing) | `Common files for the Garmin series of avionics systems` |
| `src/workingtitle-aircraft-cj4/package.json` | `workingtitle-aircraft-cj4` | `2.1.8` | `Modified MIT` | (missing) | `Working Title MSFS CJ4` |
| `src/workingtitle-instruments-wt21/instruments/package.json` | `workingtitle-instruments-wt21` | `3.2.13` | `Modified MIT` | (missing) | `Working Title MSFS WT21` |
| `src/workingtitle-instruments-g3000/package.json` | `workingtitle-instruments-g3000` | `2.3.3` | `Modified MIT` | (missing) | `Working Title MSFS G3000` |
| `src/workingtitle-instruments-gns/package.json` | `workingtitle-instruments-gns` | `2.1.12` | `Modified MIT` | (missing) | `Working Title MSFS GNS430/530` |
| `src/sdk/package.json` | `@microsoft/msfs-sdk` | `2.4.3` | `MIT` | (missing) | `HTML and Typescript SDK for MSFS Coherent based instruments and aircraft development.` |
| `src/workingtitle-instruments-uns-1lw/package.json` | `workingtitle-instruments-uns1` | `2.1.11` | `Modified MIT` | (missing) | `Working Title MSFS UNS-1lw` |
| `src/workingtitle-instruments-g3x-touch/package.json` | `workingtitle-instruments-g3x-touch` | `2.3.3` | `Modified MIT` | (missing) | `Working Title Garmin G3X Touch` |

## 5. Directory map (names only, depth ≤3; file counts per src/ subdir)

## 6. npm registry metadata (if reachable)
**Filled by Claude (2026-10-07)**: agy's run ended on a denial before its web steps.

| Package | license field | latest version | Evidence |
|---|---|---|---|
| `@microsoft/msfs-sdk` | `MIT` | 2.3.3 (FBW locks 2.3.3) | `npm view @microsoft/msfs-sdk license version` |
| `@microsoft/msfs-types` | `MIT` (the mirror's package.json says `ISC`) | 1.14.6 | `npm view @microsoft/msfs-types license version` |

The npm tarball of `@microsoft/msfs-sdk@2.3.3` contains only 5 files (`msfssdk.js`, `msfssdk-iife.js`,
`.map`, `.d.ts`, `package.json`). There is **no LICENSE file** and no license header in the bundle;
its only license statement is `"license": "MIT"` in package.json (`npm pack`, listing and package.json
read by Claude; code not read).

**Mismatch to note:** the GitHub mirror's `LICENSE:1-6` adds the MSFS-only clause, but the mirror's
`src/sdk/package.json` and the npm metadata both say plain `MIT`, and most Working Title packages say
`Modified MIT`.

## 7. Public documentation contents (titles and URLs only)

## Commands used

## Could not do / open issues
