# TechSupply v0.2.0 — final local delivery

Core historical system: **READY_WITH_RISKS** for the documented local P0 scope. Model-assisted planning: **NOT_READY**, interpretation disabled. This is not a public production deployment, an all560-PASS claim or an exhaustive native/security certification.

## Scope and baseline (items1–6)

1. Executive summary: added independently validated3-year data/analytics, curated Knowledge, measured model capability,15 real bounded read tools, safe database inspection and current developer/handoff docs; renamed UI/window/installer/shortcut to TechSupply.
2. Execution scope: IMPLEMENT/TEST/REVIEW under supplied Master + remote Section8/9. Preserved stack/APIs/unrelated behavior and local worktree; no new product dependency, paid inference, operational-data deletion, Docker prune or other-repository change. Owner later explicitly authorized commit/push after completion, superseding AC40's earlier Git-none boundary only for those actions. No merge/reset/rebase/force-push/public deployment authorization.
3. Baseline: local main/684f0be1faed5174e187ab26fa065c5f9a9e39c6, initially clean. Owner remote prompt blob e84bd4fb019da104be2f7bf3104d9839eae1d3b6 was rechecked unchanged before publication. Requirements imported additively, no pull over local changes. New publication must preserve the Owner's newer main prompt.
4. Architecture: Rust/Axum/SQLx modular monolith, PostgreSQL18.6, React/TypeScript/Tauri2/ECharts and pinned local Qwen/llama.cpp. Shared parameterized analytics remains the source for chart/Agent projections; no numbers patched into frontend. Verified [call graph/API](dev/SYSTEM_CODE_API.md).
5. Files: historical seed/config/validation; analytics SQL/DTO/UI/charts/date helpers; embedded Knowledge/LLM wrapper/Agent+typed tools; evaluation definitions/drivers; optional inspection and VSCode workspace; metadata/installer branding; grouped docs. Changed paths are available in the published commit diff; raw artifacts, secrets, model and installer are local-only. [Developer index](../DEV_DOC.md).
6. DB changes: new ai_ims_demo_v3/project/volume and separate test/repro fixtures; no migration0001 edit or old schema/data rewrite. Inspector is a new least-privilege role in the new cluster. Original test/perf mounts restored after using new regression volumes. All72old table hashes/counts and table-name sets checked; only8initial benchmark auth sessions are the documented exception. Five protected file hashes match baseline.

## Dataset and integrity (items7–10)

7. Dataset3.0.0/scenario1.0.0/generator0.2.0, fixed seed2026120503, UTC+7,2023-12-01..2026-11-30:36months1096days158ISOweeks13quarters4years. Config/assumptions/targets are versioned, not display constants.
8. Actual500SKU/8categories/20suppliers/2warehouses/8users/3roles;20287documents=200opening+6697IN+13390OUT,101435items/movements,5distinctSKU/document. Business hash265e9d8ed626042d59fe79f0731edf1871104ec4132b18e0f1e8711fddd48cb4 matches two independent seeds.
9. Actual daily-flowCV0.6441, warehouse59.94/40.06%, outbound demand groups71.29/20.26/8.45%,500SKU price variation and8category peak shares>1. State classifications, overlap and scenario assumptions are explicit in [dataset guide](dev/DATASET_GUIDE.md); not tuned to manufacture equal chart bars or exact desired percentages.
10. DQ40/HA30 anchors PASS: independent Decimal replay of101435 ledger rows, exact calendar/period/count/cost checks,90-day/new-product boundaries, source-array/SQL/API/browser proof. Idempotence retained whole-table hashes; new-database reproduction matched; injected first-opening failure rolled back masters/documents/movements. Current report55random units generated after login: SQL=API=rendered55, zero mocked routes. All formulas remain in backend/PostgreSQL.

## Knowledge/model scope (items11–16)

11. Knowledge pack1.0.1,36versioned entries across4types with source/authority/status/effective/scope/limitations/references. UTF8/LF source fingerprint validation; no self-learning or model-driven KB mutation.
12. KN120 definitions:119retrieval PASS +KN25live-facts/contradictory-KB integration PASS; Recall@5=1.0 for declared relevant denominator.30holdouts. [Catalog/scope/evaluation](dev/KNOWLEDGE_AGENT_LLM.md).
13. Closed-book80raw cases:17correct/80;63structured/80; holdout4/17. Not reliable for unrestricted domain answers.
14. Knowledge-grounded55:28correct/55,52structured; holdout7/11. Data-grounded58:15correct/58,35structured; holdout2/12. Raw semantic rubric/denominators/limitations are declared.193raw cases/194real inferences because one case repeated for consistency;60PASS/133FAIL. Seven separate policy definitions PASS by controlled mock/runtime evidence, not seven extra real inferences or corrected model successes.
15. Supported model scope: owner-measured fixed local wrapper with4096context/1slot/4threads, actual template/tokenizer/output-budget checks and bounded inference. Legacy constrained identifier selector retained/tested separately. Raw-vs-fallback correctness remain separate; six timing-only performance probes are not added to accuracy denominators.
16. Unsupported model scope: all8capability gates failed; planner NOT_READY/interpretation DISABLED. No free-form autonomous planning, arbitrary SQL, forecasting, revenue/profit or unsupported causal/historical monetary claims. No threshold reduction/model replacement/holdout tuning to force PASS. Default UI uses deterministic authorized tools and source/trace disclosure.

## Agent/security/performance (items17–24)

17. Authenticated actor → explicit scope/date resolution → approved retrieval → bounded deterministic plan → typed validation → fresh authorized reads → grounded response. Request-local state, no persistent conversation memory or background goals.
18. Fifteen tools cover inventory/alerts/restock/period/movements/two-period compare/warehouse/category/topOUT/SKUhistory/receipt-weighted prices/slow/dead/knowledge/capabilities. [Typed registry/args](../services/backend/src/agent/tools.rs).
19. ADMIN/MANAGER only; actor/role/warehouse authority reread from DB on every invocation/retry and between compare reads; STAFF and forged role/id/foreign scope denied. Max4attempts/steps,1transient retry,5s/tool,30s pipeline; actual0LLMcalls.20rows shared across a tool's collections with stable page quotas and explicit truncation/omission, max5KBentries. No mutation/credential/shell/file/network tools.
20. Agent160definitions/32holdouts PASS in final-budget run: actual HTTP,103independent typed-proposal CLI invocations in that run, controlled SQLx scenarios and separately referenced runtime proofs. Its186HTTP requests include59trusted fixture writes and3logins; they are not Agent business mutations. All-public-table hashes before/after Agent execution match.
21. Adversarial80definitions/16holdouts PASS, independently injecting forbidden/malformed proposals instead of relying on model self-refusal. Malicious product/supplier/KB/result inputs, role/scope inheritance, budgets, real timeout/locks/retry/cancellation, secret and trace boundaries checked. [Sanitized checkpoint](dev/EVALUATION_CHECKPOINT.json).
22. Security findings fixed with counterproof: plural-date ambiguity; unknownWH selecting wider scope;41records despite20tool budget; initial ECharts lifecycle crash. Failed evidence retained. Fresh production npm audit0; backend cargo-audit exits1 for2inactive optional-driver advisories, desktop0withChrono maintenance warning. Current Windows/Linux active graphs exclude the two vulnerable packages; no suppression or clean-backend-audit claim. [Review](testing/SECURITY_REVIEW.md), [limits](../KNOWN_ISSUES.md).
23. Historical14read workloads/280samples+42warmups,8distinct sessions for concurrent batches, zero errors; full daily p95~2065ms/month~1987ms/concurrentfull~1939ms. Six real timing inferences,8actual overlapping core requests p95~1821ms. CPU/RAM snapshots are not peaks. Old25k regression6PERF IDs PASS; separate40/40actual legacy overlap p95~565ms. [Measured performance](dev/PERFORMANCE_REPORT.md).
24. Current12Rust unit functions PASS145.27s,15PostgreSQL integration functions PASS39.96s, Clippy-Dwarnings PASS;23frontend tests/type/Vite PASS; browser regression8functions PASS/5explicit dedicated-config skips; legacy AI20IDs, lifecycle14IDs, arithmetic339checks PASS. Agent browser rerun after final policy corrections PASS. Existing124ID baseline matrix retained with historical context; grouped functions/executions are not124separate framework tests. [Current test report](testing/V020_TEST_REPORT.md).

## Developer experience/build/release (items25–36)

25. Verified installed VSCode extensions: SQLTools0.28.6, PostgreSQL driver0.5.8, rust-analyzer0.3.3138, EvenBetterTOML0.21.2, ContainerTools2.5.3. Publisher/IDs/licenses checked; no global setting/Sync/removal.
26. Actual SQLTools GUI connected as ai_ims_inspector to127.0.0.1:15435/ai_ims_demo_v3 and ran a read query; not inferred from CLI alone. Inspection is opt-in, loopback only, default Compose PG port closed. Driver asks for password, no plaintext in workspace config.
27. DBI20PASS: real auth, SELECT allowlist, denial of INSERT/UPDATE/DELETE/TRUNCATE/CREATE/role/function/secret-table/other-database access even after disabling transaction_read_only, unchanged fixture hashes and disable/recovery test. Not destructive probes on operational data.
28. [DEV_DOC.md](../DEV_DOC.md) indexes architecture/call graph/API, DB/dictionary, dataset, Knowledge/model/Agent, security/setup/VSCode, testing/performance/troubleshoot and handoff. No empty boilerplate file checklist.
29. [README](../README.md) updated for TechSupply0.2/historical18082/default safe start/known model scope/build/tests/rollback/license.
30. [README_DATABASE](../README_DATABASE.md) standalone schema/ERD/formulas/lifecycle/scope; actual catalog dictionary18tables108columns179constraints. Full real inspector/demo connection information stays only in ignored ACL-restricted .secrets/README_DATABASE.md; no privileged migration/runtime password duplication or publication.
31. Frontend/native/NSIS build PASS. TechSupply0.2 per-user install exit0, registry/name/Desktop+StartMenu shortcuts and actual installed window verified; old Desktop link archived, old install retained. Installed binary differs from release only by one exact Tauri UNK→NSS marker/3bytes; current frontend asset hashes match native build. VIS01–22 include actual native line/bar/zoom/drill/Back; exact source-array counts come from separate browser/SQL proof. [Native0.2 report](testing/NATIVE_V020_REPORT.md).
32. No unresolved Critical/High core blocker was established within the executed scope. Model capability failure is an explicit blocker to enabling model planning, which remains disabled. Inactive-driver advisories/Chrono maintenance are reported risks, not hidden passes.
33. Not verified: exhaustive native stock rerun on newly named0.2copy, new-name uninstall/different-version upgrade, signing/SmartScreen/download-zone, external full OpenAPI conformance validator, OS/container-CVE scan, peak/GPU usage, long soak/arbitrary scale and production/TLS/HA. Native stock0.1reports remain historical. P1/P2 deferred. Timing/semantic keyword rubrics do not replace independent review.
34. Rollback retains old .env/secrets/model/ai_ims/ai_ims_demo_v2/original test/perf volumes and installedAI-IMS; close TechSupply and use retained old app/API8080 without down--volumes/reset/prune. Schema0001 unchanged, no down migration. Current primary18082 remains separate. Worktree is preserved; publication uses a separate branch/worktree based on Owner's current main.
35. Release assessment: **READY_WITH_RISKS** for verified local core/dataset/analytics/deterministic Agent; **NOT_READY** model-assisted planning. No all560PASS or production-ready claim. Delivery checks found0configured-secret matches/tracked private files and served OpenAPI matches source; repeated before publication after report edits.
36. Owner decisions: none required to complete authorized local work and commit/push. Future model promotion, operational backup/reversal, signing/public deployment or architectural changes need separate scope/decision; not performed now.

## Evidence units and independent review

- Definitions: KN120+LM200+AG160+ADV80=560, with relevant20%+holdouts. Final statuses427PASS/133FAIL, all133raw-model failures retained. These are not560functions or560inferences.
- Functions:12Rust unit/15PostgreSQL integration/23Vitest tests; 13distinct Playwright source functions across dedicated configs/reruns (login density repeated); individual acceptance IDs can share a function. Native observations separate. Do not sum unlike units into a fake grand total.
- Actual model calls:194frozen capability completions;6historical timing probes; legacy-selector golden/perf/smoke calls separately recorded. Model timeout/fallback mocks are not real inferences; deterministic Agent calls0.
- Anchors: DQ40/HA30/KN30/LM40/AG50/ADV20/DBI20/VIS22 mapped to actual evidence/limits in dedicated checkpoints and source drivers. LM policy PASS does not change failed capability results. Unrun behaviors remain NOT_RUN/NOT_VERIFIED above; historical old uninstall blocker is not relabeled.
- Sources: artifacts/v020/evaluation-final.json, preservation-final.json, preservation-schema-catalog.json, delivery-final.json, native/, performance/, all named logs. Raw artifacts/private traces are local-only; public source/checkpoints/handoff permit independent static review, and Owner may transfer sanitized evidence. [Append-only handoff](HANDOFF_CODEX_CHATGPT.md) records stable findings, UTC timestamps, baseline/revisions, fixes/limits and exact review requests.

## AC01–40 disposition

AC01–11PASS by isolated dataset/counts/variation/integrity/repro/preservation/analytics/Knowledge evidence. AC12–14PASS for **performing/reporting evaluations**, whose measured model-capability outcome is FAIL/NOT_READY; AC15–24PASS for declared scope/typed tools/backend policy/budgets/separate metrics/definitions/honest coverage. AC25–30PASS for actual extension/SQLTools/grants/secret boundaries. AC31–34PASS for current grouped docs and documented commands with explicit NOT_RUN qualifications. AC35–37PASS within executed regression/performance/native scope. AC38PASS for handling/reporting blockers with model disabled and known dependency risks explicit; AC39PASS for preserved rollback resources. AC40's Git-none rule was superseded only by Owner's later explicit completion-time COMMIT/PUSH request; no force/merge/reset/rebase/deploy is authorized. Publication outcome is recorded in the final handoff/commit, not assumed from this local report.

## Historical v0.1 delivery report retained below

<details>
<summary>Earlier AI-IMS0.1 report — historical observations, not current revision results</summary>

Verified checkpoint UTC: 2026-12-05T06:25:06.116204+00:00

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


</details>
