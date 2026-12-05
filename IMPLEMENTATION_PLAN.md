# AI-IMS v0.1.0 implementation

Mode: IMPLEMENT. Scope/installation/Docker/local model authorization: supplied master prompt. No Git changes to history or public deployment authorized.

## Baseline and preflight

VERIFIED: workspace empty, no `.git`, `.codegraph`, existing source, manifest or local AGENTS.md. Windows 11 10.0.26200; Rust/Cargo 1.100 available under the user profile; Visual Studio Build Tools 18.7 and WebView2 installed. Node 24.17/npm 11.13, Docker Engine 29.9.3 and Compose 5.7.1 available. Approximately 250 GiB disk free. RAM 32 GiB; free memory fluctuates and was below 1 GiB during preflight. Use bounded build parallelism and CPU inference.

Engineering standard retrieved: https://raw.githubusercontent.com/Cmi5124/promt-it-ai-agent/main/PROMT-IT-AI-AGENT.md (1.1.0 integration candidate, accessed 2026-12-04). Existing explicit IMPLEMENT authorization covers the specified architecture and work.

## Dependency plan and risk

Official npm/crates registries verified before installation. Exact direct versions and lockfiles are required. Runtime frameworks implement the required stack; supporting crates handle async HTTP, decimal money, Argon2id passwords, opaque hashed sessions, UUIDs, dates, JSON and structured logs. Licenses: MIT/Apache-2.0; Lucide ISC. No paid services. Supply-chain/transitive advisories remain a risk until audit output is reviewed. Rollback removes only newly created project files/resources; persistent business volumes are retained.

PostgreSQL 18.6 official image digest verified. Model repository revision `1c0b5292de5ccd62235595d1557c0d70d46c3d9d`; Q4_K_M absent, use existing Q4_0 of the same required model. Expected SHA256 `57d1997790d1744fba5b40a7317df71ea5e2acee28c47e78f0cce39c0703f8cf`. llama.cpp official server image will be pinned to its pulled digest.

## Execution and quality gates

1. Specify API, schema, authorization and test traceability before implementation.
2. Bootstrap backend, native desktop and isolated Compose stack. Gate: compilation/config validation.
3. Migrate PostgreSQL; implement identity, master data and audit. Gate: real database authorization/validation checks.
4. Implement locked atomic receipt/issue posting, weighted average, ledger and lifecycle. Gate: concurrent/rollback/idempotency checks.
5. Implement live analytics and Vietnamese desktop UI. Gate: golden KPIs, typecheck, Vitest, build and browser E2E.
6. Implement local AI intent allowlist, minimal context, structured output validation and explicit degraded fallback. Gate: real model evaluation, separately scoring raw and final output.
7. Verify lifecycle, native build, security and performance. Debug at most three different evidence-backed attempts per issue. Report blockers honestly and continue independent work.
8. Review final sources/configuration, write reproducible commands and release assessment. Mandatory unverified criteria prevent READY.

## Risk assessment

HIGH: concurrent stock posting, authorization leakage, money precision, seed isolation and credentials. Mitigation: SQL transaction/row locks in product order, immutable posted documents, NUMERIC(24,6), backend scope checks, separate namespace/volumes and ignored generated secrets. All are explicitly in the authorized implementation scope.

MEDIUM: local model schema compliance, resource pressure, Windows packaging. Mitigation: single-flight bounded inference, bounded context, validator/fallback telemetry, small build concurrency and distinct native verification.

ASSUMED: each user has one of three fixed roles; role management means assigning one of those roles, not adding arbitrary permissions. Global master data is shared; inventory, documents, audit and AI metrics are warehouse scoped. Money is VND with six decimal cost precision, half-up rounding; display rounds VND to whole units. Current valuation is labeled current; period quantities come from ledger. Session lifetime is 8 hours. These design choices implement the supplied constraints.
