# Known issues and limits — AI-IMS v0.1.0

## Open risks

1. Backend lockfile audit exits 1 for two **inactive optional driver** advisories (rsa / libsqlite3-sys). Active Windows/Linux trees contain neither package. SQLx default features are disabled and PostgreSQL is the only enabled database. Keep the failed audit evidence; do not treat it as a clean scan. See SECURITY_REVIEW.md for applicability and official Medium severities.
2. Chrono is marked unmaintained by RUSTSEC-2026-0543, including a transitive desktop dependency. No patched version is specified. Future maintenance should assess a compatible time-library migration; this work does not silently change the approved stack.
3. NSIS installer was installed per user and reinstalled after the chart fix; the installed executable was exercised. It remains unsigned. Uninstall, different-version upgrade and SmartScreen/download-zone behavior were not tested. See docs/testing/NATIVE_INSTALL_REPORT.md.
4. The latest compact native executable launch, login and PostgreSQL-backed Dashboard were observed on Windows 11; displayed quantity/value were compared with direct SQL. Selected installed-native STAFF/MANAGER receipt/issue, insufficient-stock, zero-balance, report and restart journeys passed with direct SQL snapshots; an exhaustive native rerun of the entire browser suite was not performed. Computer-use capture briefly returned a transient icon/background before activation; final native evidence was captured from the verified app window.
5. Frontend production JavaScript is about 884 kB before gzip and triggers Vite's chunk-size warning. The local native bundle runs without downloading that file; startup/large-screen/long-duration UI performance has not been benchmarked.
6. Historical quantity reports are supported; historical monetary valuation is not. Current value is labeled current. Alert rates count product–warehouse positions, distinct SKU count is separately labeled. No sales revenue data exists.
7. AI covers the documented deterministic Vietnamese intents, with a maximum 20 alert/replenishment positions in context, top 10 outbound products and one inference at a time. Other wording may return unsupported. JSON grammar enforces shape; independent backend validation enforces identifiers. It is not unrestricted forecasting or free-form SQL/agent execution.
8. In-memory rate limiting resets on backend restart. Eight-user local behavior is verified at the documented sample count, not high availability or arbitrary scale. Benchmarks ran with other owner applications active; timings are observations for this machine.
9. A client timeout at commit can be uncertain; read the document status and safely replay the same `/post` ID. Posted records cannot be corrected until a future approved adjustment/reversal workflow exists.
10. Business dates can be backdated within the documented range; monetary weighted costs remain based on posting order and are not recomputed chronologically. Historical monetary valuation/reversal is outside P0.
11. OpenAPI JSON and referenced schema construction were checked locally; an external full OpenAPI conformance validator was not run. No public hosting/TLS configuration is provided.

## Deferred scope

P1 stocktakes, stock adjustments, AI report generation, Excel export and backup/restore workflow, and P2 transfers are not implemented. No active menu pretends to provide them. Custom permission definitions/multiple simultaneous roles, GPU acceleration, installer signing and schema down-migrations are not included.

## Resolved during implementation

TimeoutLayer version compatibility; ApiError error trait; PostgreSQL reserved alias; Docker Desktop internal-only published-port behavior; Vite watching native target artifacts; implicit category selection label; extra E2E login hitting the valid limiter; Windows UTF-8 tooling; initial model extra-field output through JSON schema; and large monetary formatting beyond Rust Decimal display range. Targeted and regression evidence is retained, including failed attempts. See docs/testing/TEST_REPORT.md for the latest outcomes.

Rollback retains all normal named volumes and generated secrets/model files. There is no automated destructive downgrade. Only reset-test.ps1 can reset the explicitly verified ai-ims-test volume; never use global Docker prune commands.

The compact titlebar/login revision was checked at three Chromium sizes including DPR 1.5 and observed in the latest native app. Earlier capture/restore automation had stale geometry/minimized-window failures; those partial observations are retained separately and do not replace the latest native smoke. Selected WebView2 stock journeys are now verified separately; exhaustive control/security/AI native E2E remains unverified.

Native follow-up corrected a default chart zoom that showed only the first 31 days and hid late postings. A failing regression was recorded before the one-line fix; the installed 35-day report now visibly includes the final-day 100/100 bars.
