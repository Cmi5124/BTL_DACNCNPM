# Technical decisions

All implementation decisions below are within the architecture and execution scope authorized by the supplied master prompt. No architecture expansion or new external service was authorized or introduced.

| Decision | Reason / alternatives | Impact and evidence | Assumptions / approval |
|---|---|---|---|
| Native Tauri 2 + Modular Monolith | Required stack; no web-only replacement or microservices | Native MSVC executable and NSIS generated; separate browser tests | Owner authorized |
| PostgreSQL 18.6 official digest | Required PostgreSQL; exact retrieved official image version/digest | Real SQLx integration/Compose persistence checks; no SQLite backend | Owner authorized; digest in compose.yaml |
| Postgres posting function inside SQLx transaction | Centralize locked stock/cost/ledger invariants with exact NUMERIC | Concurrent posting, rollback and weighted average tests | Simpler than distributed coordination; Owner authorized |
| One fixed role per user | Roles catalog/assignment meets three-role MVP | Backend Actor queries role and scope on requests; admin assignment endpoints | ASSUMED before implementation; arbitrary custom role definitions deferred |
| Shared master module and read models | Avoid duplicated CRUD and analytics SQL | Resource allowlist and typed DTOs; business modules remain cohesive | Architecture remains Modular Monolith |
| Global product/category/supplier catalog | Two warehouses share the same business catalog | Balances/documents/AI/audit still warehouse scoped | ASSUMED and documented in initial plan |
| Argon2id; hashed opaque sessions | Revocable local sessions with no JWT claim trust | SQL sessions, 8-hour expiry, logout/user-update revocation; no frontend storage | Compared with JWT: simpler revocation; authorized SEC01–SEC05 |
| NUMERIC(24,6), half-up average cost | Exact prices and reproducible rounding | Golden value, weighted cost and precision tests; BigInt VND formatting | VND display rounds to whole units; charts not accounting |
| Structured AI identifier selection | Small model reliability and security | Initial plain JSON had 7/12 schema-invalid selections; constrained schema run achieved 12/12 valid selections, measured separately | Not unrestricted free-form reasoning; permitted by grounding requirements |
| Q4_0 of Qwen3.5-0.8B | Official pinned repository did not contain Q4_K_M | 563,036,064-byte artifact, checksum verified; real llama.cpp inference | Same required model, quantization fallback explicitly allowed |
| CPU baseline, 4 threads, one slot | Reproducible on target machine without GPU dependency | Actual inference timing/resource snapshot in evidence | GPU optional, not verified or enabled |
| Private data network + desktop network | Docker Desktop did not forward test port on internal-only network | Test override publishes loopback DB; normal DB/AI remain unexposed | No public deployment; authorized local test topology |
| Separate golden/test/performance/demo state | Test reproducibility and user data protection | SQLx isolated databases; namespace/volume ownership guards in reset script | Only explicitly named test volume can be reset |
| Exact direct versions and lockfiles | Reproducible build and dependency compatibility | npm/crates registries, licenses and MSRV queried; build and audit evidence | Registry supply-chain and transitive advisory risks tracked separately |

Primary sources verified on 2026-12-04:

- Engineering rules: https://raw.githubusercontent.com/Cmi5124/promt-it-ai-agent/main/PROMT-IT-AI-AGENT.md (1.1.0 integration candidate).
- Tauri prerequisites: https://v2.tauri.app/start/prerequisites/.
- Axum: https://docs.rs/axum/0.8.9/axum/.
- SQLx: https://docs.rs/sqlx/0.8.6/sqlx/.
- Argon2: https://docs.rs/argon2/0.5.3/argon2/.
- Model: https://huggingface.co/ggml-org/Qwen3.5-0.8B-GGUF/tree/1c0b5292de5ccd62235595d1557c0d70d46c3d9d.
- llama.cpp structured response format: https://github.com/ggml-org/llama.cpp/blob/1579b02545274244eb159d204218d8dfab37baf0/tools/server/README.md.
- npm registry https://registry.npmjs.org/ and crates registry https://crates.io/api/v1/crates/ used for exact version/license metadata. Direct Rust licenses are MIT or MIT/Apache-2.0; npm components MIT/Apache-2.0, Lucide ISC; Qwen Apache-2.0; llama.cpp MIT; PostgreSQL PostgreSQL License. Lockfiles record actual transitive resolution.

Dependency tooling: cargo-audit 0.23.0 (MIT/Apache-2.0, Rust MSRV 1.88, compatible with Rust 1.100) was installed project-locally under ignored `.tools/` for review. Its own upstream locked build warned about a yanked pin-project-lite 0.2.17; this is an audit-tool dependency warning, not a product runtime dependency change. See actual audit results before drawing security conclusions.
