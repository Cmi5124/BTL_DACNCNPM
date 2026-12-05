# AI-IMS v0.1.0 — delivery report

Local verification completed over 2026-12-04/05, Asia/Bangkok. **READY_WITH_RISKS for the documented local P0 demo.** Selected installed-native receipt/issue and per-user installer checks passed in the follow-up. This is not an assertion of public production readiness or exhaustive native coverage.

## 1. Executive summary

VERIFIED: a Windows Tauri desktop, PostgreSQL-backed inventory service and real local Qwen runtime were built and exercised. The requested UI corrections include custom date ranges/day-month-year grouping, business timestamps, distinct period reconciliation reports, totals/numbered pagination, corrected chart layout, varied synthetic data and compact login/titlebar. Independent arithmetic, SQL, API and UI evidence is in [ALGORITHM_PROOF.md](testing/ALGORITHM_PROOF.md).

## 2. Execution mode

IMPLEMENT, within the supplied master prompt and subsequent screenshots. No Git commit/push/history action, other-repository mutation, paid inference, public deployment, global Docker prune or deletion of operational data was performed. Only verified isolated test resources were reset.

## 3. Repository baseline and current state

VERIFIED baseline: empty directory, no Git repository or CodeGraph index. Current source/configuration/docs are listed in testing/FILE_MANIFEST.json. Before UI changes, related source copies were retained in artifacts/ui-refresh/baseline; reviewed patch is artifacts/ui-refresh/review.diff. There is no fabricated Git diff or commit identifier.

## 4. Actual architecture

Tauri 2/WebView2 → React/TypeScript → loopback Axum modular monolith → SQLx/PostgreSQL. An isolated llama.cpp service serves Qwen3.5-0.8B; the backend supplies scoped structured facts and validates model identifiers. Stock posting/cost/ledger/audit changes commit atomically. See [ARCHITECTURE.md](../ARCHITECTURE.md).

## 5. Completed functionality

Login/logout/session expiry; three fixed roles and warehouse scope; user/role assignment and master data management; draft/pending/posted/cancelled receipt/issue lifecycle; locked atomic posting, exact moving average, no negative current balance, safe repeated posting, immutable history/audit; inventory/thresholds/alerts/restock; current dashboard and historical quantity reports; bounded local AI and explicit degraded responses. Latest UI changes are described in architecture/UI_REFRESH.md.

## 6. Incomplete/deferred functionality

P1 stocktake, adjustment, AI report generation, Excel export and backup/restore workflow; P2 transfers. Custom permission definitions, GPU acceleration, historical monetary valuation, reversal/down-migration workflow and installer signing are not implemented. No active menu claims these features.

## 7. Created/modified files

Backend: services/backend/src/{analytics.rs,analytics.sql,master.rs,users.rs,transactions.rs,seed.rs}, integration tests and existing P0 modules/migration. Frontend: App.tsx, AnalyticsViews.tsx, Chart.tsx, Pagination.tsx, WindowTitlebar.tsx, api.ts, main.tsx, style.css, lib/{dates,analyticsCharts} and tests; Tauri config/capabilities. Infrastructure: Compose/scripts/model manifest. New verification programs are tests/{algorithm_proof,report_benchmark,inference_overlap,delivery_check,write_report}.py. Full inventory and file hashes are in testing/FILE_MANIFEST.json.

## 8. Actual dependencies

Required stack retained: Rust/Axum 0.8.9/SQLx 0.8.6, PostgreSQL 18.6, React 19.3.1/TypeScript 7.0.2/Tauri 2.13, Tailwind 4.3.5, Lucide 1.87 and ECharts 6.1.0. Exact resolution is in Cargo/npm lockfiles; supporting versions/licenses in [DECISIONS.md](../DECISIONS.md). No dependency was added for the UI follow-up; independent proof uses Python standard library.

## 9. Docker services

VERIFIED at delivery check: normal backend/PostgreSQL/AI healthy; backend published only on 127.0.0.1:8080; operational DB and AI have no host port bindings. Separate ai-ims-test and ai-ims-perf namespaces provide test endpoints. Actual health/bindings are in artifacts/test-results/delivery-check.json.

## 10. PostgreSQL schema/migration

Migration 0001_core.sql creates identity, scope, master, inventory, documents/items, immutable movements/audit, sessions, AI history and seed history. SQLx migration is idempotent; runtime is not superuser. Golden and demo seeds use the posting function. New demo: 500 products, 5000 documents, 25000 items/movements, zero inventory-versus-ledger mismatches. Original ai_ims database retained; active demo is ai_ims_demo_v2.

## 11. Model/inference

VERIFIED Qwen3.5-0.8B Q4_0 GGUF, revision 1c0b5292de5ccd62235595d1557c0d70d46c3d9d; SHA256 57d1997790d1744fba5b40a7317df71ea5e2acee28c47e78f0cce39c0703f8cf. Official pinned llama.cpp server image, CPU four threads, context 4096, one inference slot. Q4_K_M was absent from the official pinned repository; same-model Q4_0 fallback documented. No external inference API.

## 12. Builds

Rust tests/clippy, TypeScript/Vite, Linux backend Docker image, Windows release executable and NSIS installer completed. Latest compact native build log: artifacts/test-results/login-compact-native-build.log. PE headers/lengths/hashes are in delivery-check.json. Vite chunk-size warning remains.

## 13. Test summary

13 Rust test functions/groups, 11 frontend unit tests, 7 real browser E2E scenarios and a compact-login layout test at three sizes. The source prompt enumerates 124 requirement IDs despite saying 116; mapping and measurement boundaries are in [TEST_MATRIX.md](testing/TEST_MATRIX.md). Framework test counts are not represented as 124 independently timed tests.

## 14. Actual results

See [TEST_REPORT.md](testing/TEST_REPORT.md) and cases.json. Independent Decimal proof passed 331 assertions across 44 successful documents, with randomly generated inputs. The UI proof compared a new post-login quantity across direct SQL, real API response and rendered KPIs without mocked routes. Latest native smoke compared displayed current quantity/value to direct PostgreSQL aggregates.

## 15. Evidence paths

artifacts/test-results/{algorithm-proof.json,ui-report-proof.json,ui-report-proof.png,login-density.json,native-compact-verification.json,native-compact-dashboard.jpg,native-compact-charts.jpg,ai-evaluation.json,inference-overlap.json,report-benchmark.json,delivery-check.json}. Failed runs remain alongside verified logs. Raw model selection metadata is retained locally; credentials/tokens are excluded from report artifacts.

## 16. Bugs corrected

Legend/x-axis overlap, duplicated report layout, missing page totals, inaccessible category selector, absent business-date input, UTC/Vietnam minimum-date mismatch, zero donut slices/color drift, uniform demo output, native double-click event handling, and excessive login/titlebar density. Earlier compilation/topology/schema/precision issues and corrections are retained in known issues and logs.

## 17. Unresolved issues

No Critical/High P0 application blocker was established by the executed checks. Backend lockfile audit is not clean: two inactive optional-driver advisories remain, plus Chrono maintenance warning. Unsigned installer, chunk warning and verification limits below remain. Earlier native window-capture failures were tooling observations; latest compact native smoke succeeded and is separately hashed.

## 18. Security review

[SECURITY_REVIEW.md](testing/SECURITY_REVIEW.md) records scope, exact audit results and applicability. VERIFIED role/scope rejection, Argon2id/hashed sessions, bounded input, SQL binding, browser text escaping, rate/body limits, immutable ledger, atomic rollback and private ports. INFERRED optional MySQL/SQLite advisory paths are unreachable in the current PostgreSQL-only active Windows/Linux graph. This does not turn cargo-audit exit 1 into a passing audit. No exhaustive pentest or OS/image CVE scan claimed.

## 19. Performance

New 25,000-line demo benchmark: product p95 43.4 ms, daily report p95 197.7 ms, 8 concurrent monthly-range queries p95 447.5 ms; zero errors. Those requests share one session; eight distinct sessions are documented in the earlier performance-results.json. New explicit overlap test: 40/40 core queries overlapped a real AI request, p95 622.6 ms, zero errors; AI inference 6084 ms. Measurements are machine/workload observations, not arbitrary-scale guarantees.

## 20. AI evaluation

Latest real-model test: 12/12 schema-constrained identifier selections valid; checked final response correctness 100%, refusal accuracy 100%, fallback 0%, unsupported checked numeric claims 0. The baseline with unconstrained JSON had 7/12 invalid selections and is preserved. These metrics concern supported intents/identifiers; they do not imply free-form reasoning or forecasting quality. Per-answer latencies and raw/final scoring are separate.

## 21. Known risks/assumptions/limits

ASSUMED: shared global catalogs; one fixed role/user; VND six-place cost precision; posting-order weighted average; current-cost restock estimate. VERIFIED: period quantities use business timestamps in Vietnam time. NOT_VERIFIED: exhaustive native case coverage, uninstall/different-version upgrade, SmartScreen/download-zone behavior, GPU, external OpenAPI validation, exhaustive secrets/supply-chain scans, soak and high availability. Read [KNOWN_ISSUES.md](../KNOWN_ISSUES.md).

## 22. Rollback

Keep databases, volumes, model and generated secrets. To return to the retained old demo, change only POSTGRES_DB and the database-name suffix of DATABASE_URL/MIGRATION_DATABASE_URL in ignored .env from ai_ims_demo_v2 to ai_ims, then run docker compose --env-file .env up -d backend. Do not drop either database. UI baseline sources are retained in artifacts/ui-refresh/baseline; no automatic destructive schema downgrade exists. Reset-test.ps1 applies only to its verified isolated test namespace.

## 23. Startup

Follow [README.md](../README.md). Run setup.ps1, model.ps1, then docker compose --env-file .env --profile ai up -d --build. Seed only a fresh permitted demo/test database; existing seed is idempotent. Core ready endpoint: http://127.0.0.1:8080/ready. Generated demo credentials stay in .env, never in frontend or this report.

## 24. Desktop artifacts

Executable: apps/desktop/src-tauri/target/release/ai-ims-desktop.exe. Installer: apps/desktop/src-tauri/target/release/bundle/nsis/AI-IMS_0.1.0_x64-setup.exe. Absolute paths, SHA256 and sizes are in artifacts/test-results/delivery-check.json. The installer was executed and reinstalled; the installed app at C:/Users/ADMIN/AppData/Local/AI-IMS/ai-ims-desktop.exe passed the scoped native flow. See [native report](testing/NATIVE_INSTALL_REPORT.md).

## 25. Release status

**READY_WITH_RISKS for local P0 demo**, supported by the mapped tests, actual model inference and latest native smoke. Residual nonblocking risks are explicit above. Selected native receipt/issue scenarios and installation are verified; no public production release, exhaustive native suite or signed installer claim is made. P1/P2 remain deferred.

## 26. Owner decisions

No further decision is required to use the authorized local demo. Future production rollout would need decisions on signing/distribution, operational backup, reversal/correction policy and advisory maintenance. Those are future scope, not hidden prerequisites for this UI/test follow-up.

## Installed-native follow-up — 2026-12-05

See [NATIVE_INSTALL_REPORT.md](testing/NATIVE_INSTALL_REPORT.md): STAFF pending receipts/issues, MANAGER posting, stock sequence 0 → 100 → 63 → 0, excessive issue rejected with unchanged ledger, exact captured cost, three POST audits, native period report and restart/reinstall persistence. The follow-up found and fixed a default 31-day zoom that hid late-period bars; the rebuilt installed app shows the final-day 100/100 bars. Four clearly marked test documents and a separate SKU were retained for audit.
