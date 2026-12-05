# Assistant reply labels — quick UI verification

Owner requested removal of the technical labels shown around replies and limited verification to one or two cases. `apps/desktop/src/AgentAnswer.tsx` removes the two labels, preserves both reply contents and moves the model/status line into the existing collapsed lookup details. The model-failure notice and source/trace details remain available; no backend/API/data/authorization change.

Two headless Chromium cases against the real historical API PASS: STAFF asks “SKU là gì?” (SUPPORTED, actual Qwen response used and visible); STAFF asks “Duyệt phiếu” (FORBIDDEN_ACTION, no inference). Both verify the two labels are absent and runtime status is inside collapsed details. Real HTTP, no mocked routes. Screenshot was visually inspected. A Node/Playwright script ran from apps/desktop using the ignored current-login override; no password was written into source.

Diff review verified a presentation-only change; the production build runs TypeScript and Vite. No new dependency, standalone unit test or full regression suite was added for this small copy change. Raw browser/build evidence and previous native payloads stay in the local ignored artifacts/agent-copy-* directory. Browser evidence does not establish an authenticated native test.

Executed npm run tauri --prefix apps/desktop -- build: TypeScript/Vite and native/NSIS PASS (Rust release step48.67s; existing chunk-size warning remains). Installer /S exited0; installed payload matches release except the exact Tauri UNK-to-NSS marker. This presentation patch keeps version0.2.2; prior payloads were backed up. No native authenticated functional case was added.
