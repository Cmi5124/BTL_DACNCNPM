# AI-IMS v0.1.0 architecture

## System and deployment

Native Windows Tauri 2 hosts the bundled React application. It connects to the Axum REST backend over loopback. PostgreSQL is the single system of record. llama.cpp loads the pinned Qwen3.5-0.8B GGUF locally, using CPU inference. TechSupply data and accounts are synthetic.

```mermaid
flowchart LR
  D[Windows Tauri / React] -->|Bearer session; loopback| B[Axum modular monolith]
  B -->|SQLx; runtime role| P[(PostgreSQL)]
  B -->|allowlisted context only| A[llama.cpp / Qwen3.5-0.8B]
  M[One-shot migration] -->|migration role| P
```

Compose has a private internal network for DB and AI, plus a desktop-facing network for publishing only backend loopback. DB/AI have no published ports in normal configuration. Test override attaches PostgreSQL to a test access network and publishes 15432 on loopback only. This separate network was required by observed Docker Desktop behavior: an internal-only network did not forward the configured port to Windows. Operational database isolation is retained.

Backend startup depends on PostgreSQL and successful migrations, never AI readiness. AI is an optional Compose profile. Persistent named volumes are project scoped. `ai-ims-test` and `ai-ims-perf` use distinct volumes and service networks. Migration and runtime credentials are generated separately and excluded from source control. Runtime UID is 10001, not root.

## Modules and boundaries

| Module | Responsibility |
|---|---|
| auth | Argon2id verification, bounded login attempts, hashed opaque sessions, Actor extraction, RBAC and warehouse checks |
| users | ADMIN-controlled accounts, assignment of fixed roles and warehouse scope; session invalidation on update |
| master | Shared typed master-data operations for categories/products/suppliers/warehouses and inventory thresholds; no stock quantity update route |
| transactions | Draft document creation/editing, submit/cancel, authorized atomic posting and bounded deadlock retry |
| analytics | Authorized inventory, current valuation, historical quantity ledger, dashboard, reporting and audit read models |
| ai | Intent allowlist, scoped analytics context, bounded local inference, strict identifier validation, deterministic response/fallback and history |
| seed | Explicit demo/test-only reproducible fixtures using legitimate stock posting |
| shared lib/error/main | Configuration, SQLx pool, structured errors, CORS/body limits/request ID/timeouts, liveness/readiness and graceful shutdown |

This is one deployable backend process. Master-data resources share one cohesive module; reports/audit share analytics read models, avoiding duplicate query implementations. No MVC, distributed business services, vector search, message broker or external AI API is introduced.

## Database and money

Migration `0001_core.sql` creates roles/users/assignments, warehouses/categories/products/suppliers, inventory, documents/items/movements, audit, sessions, AI history and seed history. P1 stocktakes tables are intentionally deferred. Foreign keys retain history; master DELETE APIs deactivate. Constraints enforce unique SKU and warehouse-product positions, nonnegative inventory/cost, positive integer document quantities, and ordered thresholds. Indexes cover warehouse/date, product/category, status and audit access.

Inventory quantity is bigint. Unit purchase cost and average cost are NUMERIC(24,6), computed by PostgreSQL exact decimal arithmetic. Moving weighted average rounds half-up to 6 places at each receipt. Outbound movements preserve the current cost at posting. The frontend formats decimal monetary strings through BigInt with half-up VND display; ECharts conversions are presentation only. Ledger valuation may have sub-VND rounding residues implied by this documented policy; there is no double-entry accounting subsystem.

## Atomic posting

1. Actor is derived from a live nonexpired session and database role.
2. Backend checks approval role, document ownership where applicable, and warehouse scope.
3. A SQL transaction locks the document row. POSTED returns idempotently. Only PENDING can be posted.
4. `post_stock` validates active warehouse/supplier/products and nonempty lines; processes products in UUID order, uses INSERT ON CONFLICT to create positions, then SELECT FOR UPDATE.
5. Receipt adds quantity/recomputes decimal average. Issue checks locked available quantity and preserves average cost. Insufficient stock aborts the entire transaction.
6. Movement, captured item cost, POSTED status and audit insertion commit together. Duplicate item movement is constrained unique. Failed transactions are rolled back; cancellation never changes stock.
7. SQLSTATE 40P01/40001 retries at most 3 total attempts with bounded delay. Replay is safe through the locked POSTED state and unique movement key.

Posted/cancelled documents reject updates through the DB guard, and no API deletes documents. Ledger/audit rows are append-only through both DB triggers and runtime grants. An HTTP timeout near commit can leave the client uncertain; clients reconcile the document status and safely replay `/post`, rather than manually changing inventory.

## Authorization and sessions

One user has exactly one of ADMIN/MANAGER/STAFF. ADMIN has global scope; other users require user_warehouses membership. Global product/category/supplier metadata is shared, while balances/documents/dashboard/audit/AI are warehouse scoped. MANAGER may maintain shared master data and assigned warehouse metadata; warehouse/user/role assignment creation is ADMIN-only. STAFF cannot approve, administer accounts or call AI.

Opaque tokens consist of two independent random UUIDv4 values, are SHA256 hashed at rest and expire after 8 hours. Password hashes use Argon2id, with randomized salt. Tokens remain in desktop memory only; no localStorage or credential embedded in frontend. Logout deletes the session. User changes revoke that user's sessions. ADMIN cannot demote/deactivate their own current administrative identity.

All SQL values are bound parameters. Dynamic table names are selected only from an internal fixed resource allowlist. Request DTOs reject unknown fields, pagination is bounded, body size is 64 KiB, and AI input is 1000 characters. CORS and native CSP constrain origins/loopback connections. Login attempts are bounded at 10 per peer IP per minute; proxy-provided IP headers are not trusted. The in-memory limiter resets on backend restart, a stated limitation for this local MVP.

## Analytics semantics

Current quantity, current weighted-average valuation, alert counts and replenishment are computed from current inventory. Historical opening/closing quantities come from stock movements before the period boundaries in Asia/Ho_Chi_Minh. Inbound/outbound and daily/top charts are period filtered. Category and warehouse filters apply to both. A transaction-kind filter applies to in/out totals, never creates a falsely labeled historical closing balance. Inventory status applies only to current position metrics. Alert rates count warehouse-product positions; SKU KPI counts distinct products with positions. Zero-transaction periods retain the correctly labeled current valuation and return zero period movements.

## Local AI pipeline

Authorization → deterministic intent → authorized analytics → minimal structured context → local llama.cpp → JSON schema/identifier validator → backend rendering or labeled fallback.

Intent allowlist: summary, value, low stock, overstock, restock, top outbound, warehouse comparison, period summary and unsupported. The model chooses identifiers; it is not trusted to calculate money or quantities. The schema constrains object structure, while the backend separately validates exact expected identifiers. All user-visible business values are rendered from authorized facts. Product names and the original free-form query are not sent to the model; intent routing occurs before inference, eliminating that data-to-instruction path. No tool execution, arbitrary SQL, HTTP URL, filesystem or database secret is exposed to the model.

Timeout: 25 seconds HTTP inference, one concurrent request, max 4096 runtime context/512 output tokens, 35 seconds overall backend request timeout. Unsupported requests do not call the model. Invalid selection/offline/timeout shows degraded response and a reason, never a false model success. Raw selection correctness/fallback/latency are measured separately from final response correctness. This architecture supports a bounded question set, not general conversational forecasting.

## Operational limits

Local deployment only; no TLS/public hosting configuration. No P1 adjustment/reversal/stocktake/export/backup UI. Historical monetary valuation is not implemented; current valuation is explicitly labeled. Installer is unsigned and installation has not been inferred from generation. Single backend and in-memory limiter are appropriate to the 8-user MVP, not a highly available deployment. Native UI verification is distinct from browser E2E. See the report for exact checked artifacts and residual risks.
