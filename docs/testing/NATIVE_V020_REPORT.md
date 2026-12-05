# TechSupply0.2 native and installation verification

Verified2026-12-05 on Windows11/WebView2, Tauri2. Native release and NSIS build succeeded; installer `TechSupply_0.2.0_x64-setup.exe` installed current-user with exit0 at `%LOCALAPPDATA%/TechSupply/ai-ims-desktop.exe`. Registry DisplayNameTechSupply/DisplayVersion0.2.0, Desktop and Start Menu shortcuts target that installed executable. Actual installed window showed TechSupply and TechSupply/0.2.0. Old Desktop AI-IMS.lnk was archived under local artifacts; old executable/install/data remain for rollback. The new productName creates a separate registry/install path, not a proven cross-version upgrade.

Release executable9418752bytes. SHA256 build `ba2d4c7b0ef30695d6725faecd42713afa5b5449d41cd85078877e6b131679eb`; installed `6cf0be6402edf7a41548e970b3ef3e9fec9b9d83bcc991bebbb8b8890a522720`; installer `69abf6b844a555ab96b53ef3b0683c2609ab3c452ef7d95bfab34cc65e0b0169`. Raw hashes differ only because Tauri patches exactly one `__TAURI_BUNDLE_TYPE_VAR_UNK` to NSS (3bytes). Replacing that exact single marker makes the entire installed payload byte-identical to release; arbitrary differences are rejected. Current final/native frontend assets both `index-C6uofC1g.css` and `index-BxP2Dy9V.js`.

## VIS22 actual native observations

- Logged into historical API18082; report preset changed to2023-12-01..2026-11-30/Auto. KPI opening179224/in1200464/out1255875/closing123813 agrees with independent SQL proof.
- Monthly line chart actually rendered in WebView2. Dragging right slider to the2025-12viewport changed the plotted viewport while totals/date controls remained full-range.
- Native “Xem ngày trong kỳ” drilled December2023 to12/01..12/31/groupDay and a real bar chart; Back restored full3year range/Auto/monthly line/KPI.
- Compact titlebar/login/brand/displayName TechSupply observed. Source build and installed copy share the proven normalized payload; installed launch verified separately.

Sky automation used fresh observed windows/controls, keyboard for popup selection and actual drag. A native popup UIA coordinate miss/temporarily occluded screenshot was reobserved/activated before further input; no action in another application was performed. Screenshots retained only from visually verified TechSupply frames. Numerical exact36/1096source-array assertions belong to separate real Chromium/SQL tests, not to screenshot inference.

Evidence local under artifacts/v020/native: VIS22.json, monthly-zoom.png, daily-drill.png, back-restored.png, installer-first.json, shortcuts-first.json, desktop-rename.json, binary-provenance.json, installed-launch.json, installed-login.png. Build log native-build-first.log; final delivery check separately validates payload/ports/contract.

The newly named installed copy was not used to rerun the complete native stock lifecycle. API/browser/SQLx posting/cost/atomicity/regression passed; native0.1stock report remains historical. No new uninstall, different-version upgrade, signing or SmartScreen/download-zone claim; old uninstall blocker was not retried. No database reset, credential disclosure, security-setting change or PC shutdown action occurred.
