# AI-IMS v0.2.0 — execution plan

Owner scope: [Master](../requirements/MASTER_V020.md), [ACTIVE HANDOFF](../requirements/ACTIVE_HANDOFF_2026-12-05.md). Mode IMPLEMENT + TEST + REVIEW; Git permission NONE. Baseline branch main, HEAD 684f0be1faed5174e187ab26fa065c5f9a9e39c6; initially clean. Engineering standard 1.1.0 integration candidate was read from the Owner's current URL on 2026-12-05. No CodeGraph/Graphify index exists; no index is being created.

## Baseline facts and impact

VERIFIED: seed::run has golden/demo modes; golden and demo quantities must remain unchanged. Stock writes use post_stock inside a SQL transaction. analytics::data calls analytics.sql after Actor::scope; date range is bounded to 3,660 days. Existing buckets support day/month/year. ai::query uses keyword routing, copies preselected identifiers through Qwen, validates selection and renders server facts. It is not autonomous planning. Actor authenticates against current session/user/role on every request. ADMIN/MANAGER use AI; STAFF is denied.

CONFIRMED paths: main → seed::run → post_stock; router → analytics::dashboard → analytics::data → analytics.sql; router → ai::query → analytics::data → local llama.cpp → ai::validate → renderer; React App → api → backend. Detailed call graph will be updated only after new symbols exist and tests exercise them.

Read-only baseline captured every public table in existing databases on ai-ims, ai-ims-test and ai-ims-perf, plus all 146 tracked source file hashes and hashes of existing local configuration/secrets/model. Evidence: artifacts/v020/baseline/preservation.json (local-only). Docker was initially unavailable; installed Docker Desktop was started and engine 29.9.3 became available. VS Code 1.149.0/code CLI is available; Container Tools 2.5.3 is already installed; SQLTools, its PG driver, Rust Analyzer and Even Better TOML were absent in CLI inventory.

Risk: MEDIUM for historical read models and seed; security-sensitive Agent and inspector are explicitly authorized within this task. Existing posting/auth semantics and migrations will be preserved. No HIGH/CRITICAL out-of-scope change is authorized. No new product dependency is planned.

## Implementation and verification order

1. PHASE 00: source/config/test inspection, baseline fingerprints, actual workload measurements and old AI capability separation. Finish baseline execution before changing relevant implementations. Preserve old raw evidence rather than overwrite it.
2. PHASE 01: versioned JSON scenario, exact monthly targets, fixed RNG, tolerances declared before generation, event definitions and generator test cases.
3. PHASE 02: add a historical seed branch and child module, reuse existing master identifiers, post all 20,287 documents/101,435 lines through unchanged post_stock in an atomic transaction. Separate historical Compose namespace/database/volume and ignored credentials. Old database stacks remain intact. No main-app cutover before validation.
4. PHASE 03: independent Python Decimal and direct-SQL verification; calendar/count/ledger/temporal/distribution tests; repeat seed in another isolated database and compare canonical business hash. Failed transactions cannot mark the dataset complete. Existing golden/demo definitions remain untouched.
5. PHASE 04: extend existing analytics with week/quarter and authorized SKU filter; add ledger-based daily balances, rolling means, comparison periods, price history and analytical slow/dead classification. Keep old response keys/semantics, including sparse legacy daily and kind-filtered flows with unfiltered balances. Add optional historical fields and UI drill-down/navigation. Historical monetary valuation remains unsupported.
6. PHASE 05: versioned JSON Knowledge Base, typed validation/source/conflict/staleness checks and bounded deterministic retrieval. Embed approved entries in backend build; do not read arbitrary model-provided paths or learn from user chat.
7. PHASE 06: separate closed-book/knowledge-grounded/data-grounded datasets and actual local-model evaluation; strict expected-answer isolation and holdout handling. Raw correctness and final application correctness remain distinct. Planner stays deterministic until measured gates pass.
8. PHASE 07: separate /agent/query compatibility path, real allowlisted read services/typed tool contracts, authenticated scope on every call, request-local state, budgets, timeout and trace. Legacy /ai/query remains available for clients/regression. No mutation/raw SQL/shell/file/network tool is exposed to Agent.
9. PHASE 08: independent policy injection tests, unauthorized proposals, cross-warehouse/user checks, malformed arguments, cancellation, loops/budgets and environment failure on isolated fixtures. No destructive probe against old/demo databases.
10. PHASE 09: verify Marketplace publishers, install only missing approved extensions; workspace-only config; optional loopback inspection and dedicated read-only role in historical environment. Separate SQL client and SQLTools GUI results. Create sanitized root README_DATABASE.md and ignored .secrets/README_DATABASE.md with actual local inspector/app-demo credentials after ignore/tracking checks and Windows ACL restriction where feasible. Never print its content.
11. PHASE 10: retain 124 original requirement IDs, run old backend/frontend/browser/AI/lifecycle suites and new deterministic suites; historical workload benchmark with eight distinct sessions, actual-model/core overlap, native build and selected native smoke. Preserve old test/performance databases; use a newly named regression volume and verify original database fingerprints after restoring their container mapping.
12. PHASE 11: root DEV_DOC/README/README_DATABASE, source-verified architecture/API/data/knowledge/Agent/security/tooling/test/performance guides and executed read-only SQL examples. Commands are VERIFIED or NOT_RUN explicitly.
13. PHASE 12: review diff/secrets/ports/privileges/data/rollback, acceptance matrix AC01–40 and final report. Separate core readiness from model-assisted planning readiness. No Git mutations or publication.

## Preservation and rollback

Use new historical namespace rather than add inspector privileges or alter PUBLIC grants in any old database cluster. New historical database: ai_ims_demo_v3. Old runtime/demo, golden/test and performance volumes/databases are retained. New regression volumes must be distinct from the original ai-ims-test_postgres_data. No docker prune or operational reset is allowed. A historical switch uses explicit environment/project selection and only happens after independent validation; rollback stops the historical backend and restarts the original backend with its original ignored .env and intact data. Preserve source diff and local baseline hashes; no git reset/checkout/clean is used.

## Coverage contract

DQ01–40, HA01–30, KN01–30, LM01–40, AG01–50, ADV01–20 and DBI01–20 are acceptance anchors, not assumed executed cases. Evaluation definitions minimum KN 120, LM 200, AG 160, ADV 80 with relevant 20% holdouts. Record definitions, functions, executions and actual model calls separately. Status PASS requires actual evidence. Baseline/install reports remain historical; blocked uninstall/version-only upgrade are not silently relabeled as v0.2.0 validation.

## Handoff integration

ACTIVE HANDOFF remote blob d0b58221400d15d32d8da1d40e252932ebfcfb54 was compared with local prompt blob 2eae04c2fc105f22ba56c2494f9974df4a75fdff. Imported additively; no pull or worktree replacement. Codex–ChatGPT communication uses append-only entries in docs/HANDOFF_CODEX_CHATGPT.md, stable finding IDs and redacted evidence paths. Owner decides when to transfer/publish local changes; neither session silently writes to GitHub. Local raw artifacts and local credentials do not accompany a public handoff.


## Addendum 2026-12-05 — adaptive visualization / publication permission

Imported remote Section 9 from blob e84bd4fb019da104be2f7bf3104d9839eae1d3b6 into requirements/ADAPTIVE_VISUALIZATION_2026-12-05.md. Existing worktree and local web prompt remain intact. Completed DQ/HA/DBI evidence remains valid for its execution; visualization changes get separate VIS01–22 tests and relevant regression. Add PHASE 04b while PHASE 05/06 are in progress: Auto defaults (1–31 day, 32–180 ISO week, 181+ month), monthly line overview, explicit manual group, semantic hierarchy/back/reset, full-year/clipped tooltip, preserved viewport on same-query refresh, zero-filled backend series, optional correctly labelled trend or no trend addition. Keep KPI/table scope synchronized with explicit drill-down and protect stale responses. No dataset/posting/AI policy changes for this addendum; do not rerun model evaluation solely for UI changes.

Owner's latest direct message authorizes COMMIT and PUSH after completion, replacing the earlier Git NONE boundary for those two actions only. Merge/reset/rebase/clean and force-push remain unauthorized. Before publication review complete diff, secrets/tracking/ignored paths, source/evidence consistency and remote revisions; preserve Owner's newer remote prompt updates. No commit/push has occurred at this checkpoint.


## Final checkpoint — PHASE12, 2026-12-05

The ordered implementation and local verification phases are complete within the reported scope. Historical dataset/analytics, Knowledge, bounded deterministic Agent, adversarial policy, optional database inspection, measured historical/old regression performance, native build/install/VIS22 and preservation checks have actual evidence. Current core assessment READY_WITH_RISKS; model planner remains NOT_READY after all eight measured capability gates failed. Final totals are427PASS/133FAIL of560 definitions, not560independent functions or model calls. Details and unrun behaviors are in FINAL_DELIVERY_REPORT, V020_TEST_REPORT and handoff HO007.

The opening Git NONE statement describes initial authority. Owner later authorized completion-time COMMIT/PUSH only; this addendum supersedes that boundary for those two actions. Publication uses codex/techsupply-v020-historical-agent based on remote95c18c5, retaining Owner's newer prompt and the original dirty worktree. No merge/reset/rebase/clean/force-push/deployment or operational-data deletion is authorized/performed. Publication success must be established from the actual remote branch/commit, not inferred from this plan.
