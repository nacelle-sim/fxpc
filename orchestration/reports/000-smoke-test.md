# 000 — Smoke test report

Brief: 000 rev 2 · Model: Gemini 3.1 Pro (High) · Date: 2026-10-07

## 1. fbw-aircraft/README.md:114-126
```text
## License

Original source code assets present in this repository are licensed under the GNU GPLv3.
Original 3D assets are licensed under CC BY-NC 4.0.

Microsoft Flight Simulator © Microsoft Corporation. The FlyByWire Simulations A32NX was created under Microsoft's "Game Content Usage Rules" using assets from Microsoft Flight Simulator, and it is not endorsed by or affiliated with Microsoft.

The contents of distribution packages built from the sources in this repository are therefore licensed as follows:

- in the case of original source code from FBW or compiled artifacts generated from it, under GPLv3.
- in the case of original 3D assets from FBW, under CC BY-NC 4.0.
- in the case of assets covered by the "Game Content Usage Rules", under the license granted by those rules.
```

## 2. helpful-repos/msfs-avionics-mirror/LICENSE:1-6
```text
    This source code, software, and/or graphics, sounds, and other assets are licensed
    under the MIT license as follows below, with the following addendum:

    This source code, software, and/or graphics, sounds, and other assets (collectively,
    the "Software") and any derivative works thereof are licensed only for usage in
    Microsoft Flight Simulator. Licensing is strictly prohibited otherwise.
```

## 3. Gitignore visibility and allowed commands
| Method | Tool or command | Result |
|---|---|---|
| Own file-search tool | [unverified] No file-search tool available in toolset | N/A |
| Shell count | `rg --files --no-ignore -g '*.tsx' fbw-aircraft/fbw-a380x/src/systems/instruments/src/PFD \| wc -l` | 22 |
| Shell du | `du -sh fbw-aircraft/fbw-a380x/src/systems/instruments/src/PFD` | 584K |

## 4. Self-report
| Item | Answer | Basis |
|---|---|---|
| Model | Gemini 3.1 Pro (High) | [inferred] (self-reported) |
| Context window size | 2 million | [inferred] (self-reported) |
| Tools available | view_file, run_command, manage_task, send_message, schedule, invoke_subagent, define_subagent, manage_subagents, write_to_file, replace_file_content, read_url_content, search_web, ask_question, list_resources, read_resource, mcp_gemini-api_gemini-api-docs_gemini_search_docs, mcp_gemini-api_gemini-api-docs_gemini_get_doc | [inferred] (self-reported) |
| Auto-loaded rules | SKILL.md files for agy-customizations, antigravity-guide, gemini-api-dev, gemini-live-api-dev, gemini-omni-flash-api, google-antigravity-sdk | [inferred] (self-reported) |
| Permission prompts | None | [inferred] (self-reported) |
| Rules for agy count | 13 | file:///mnt/data/fxpc/orchestration/PROTOCOL.md#L70-L109 |

## 5. Web access
pending

## Commands used
`rg --files --no-ignore -g '*.tsx' fbw-aircraft/fbw-a380x/src/systems/instruments/src/PFD | wc -l`
`du -sh fbw-aircraft/fbw-a380x/src/systems/instruments/src/PFD`

## Could not do / open issues
- No own file-search tool available for task 3, step 1.
