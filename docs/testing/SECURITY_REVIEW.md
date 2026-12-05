# Scoped security review — 2026-12-04

Scope: newly implemented local AI-IMS P0 flows, source/configuration review, isolated PostgreSQL authorization/input/concurrency tests, browser XSS test, configured-credential scanning and dependency audit. This is not an assertion of exhaustive penetration-test coverage or container OS vulnerability scanning.

## Controls verified

Session authentication uses Argon2id and hashed random expiring tokens; backend role/scope comes from PostgreSQL. Direct STAFF user/AI calls, self-elevation payloads, cross-warehouse reads and document posting are rejected. Logout/expiry/user-update revoke access. Input DTOs reject unknown fields, prices/quantities/thresholds are checked and SQL values are bound parameters. SQL identifier interpolation uses a fixed internal resource allowlist. Browser XSS payload remains text. Login limiting and body-size limits are tested.

Stock posting is locked, atomic and idempotent, with no negative inventory. A killed connection during a movement insert leaves zero partial movement and the document PENDING. Posted history and audit are append-only. Denied document posting creates no successful audit event. No generic SQL, arbitrary query, shell or stock-quantity mutation endpoint exists. Runtime DB role is not superuser; migration credentials are not provided to the serving container. Backend image runs UID 10001.

Default published API is loopback; operational PostgreSQL and AI ports are unexposed. Test DB ports are loopback only. AI receives scoped facts/identifiers without passwords, tokens, original free-form prompt or product names. It cannot perform writes or tool calls. Model schema/identifier failures are rejected with labeled fallback. Concurrency/input/time limits and offline isolation are tested separately from model quality.

Source/frontend bundle and backend log scanning found no configured credential matches in the scanned files. Generated `.env`/`.secrets` are intentionally excluded and must remain local. No global OS security setting, other repository, public deployment, paid service or external inference API was used. Native CSP/capabilities were reviewed statically; native login/Dashboard was observed in WebView2.

## Dependency audit: actual results and triage

`npm audit --prefix apps/desktop --json`: exit 0, zero reported vulnerabilities.

`cargo-audit 0.23.0` for backend lockfile: **exit 1**, two reported vulnerabilities, plus an informational maintenance warning. No advisory was suppressed or ignored:

| Advisory | Package in lockfile | Official severity / applicability | Current build evidence |
|---|---|---|---|
| RUSTSEC-2023-0071 | rsa 0.9.10 | Medium (5.9), timing side channel in RSA; patched >=0.10 | In optional SQLx MySQL branch; absent from active Windows and Linux backend dependency trees |
| RUSTSEC-2026-0459 | libsqlite3-sys 0.30.1 | Medium (6.8), crafted SQLite DB/WAL local memory exposure; patched >=0.39 | In optional SQLx SQLite branch; absent from both active backend trees; system uses PostgreSQL only |
| RUSTSEC-2026-0543 | chrono 0.4.45 | Informational: unmaintained, no patched version specified | Active date/time dependency, recorded maintenance risk |

The backend explicitly disables SQLx default features and enables PostgreSQL, migrations, macros, UUID, chrono, decimal, JSON and Tokio/Rustls. Cargo still retains optional driver entries in the lockfile. `cargo tree` evidence shows neither vulnerable package nor SQLite/MySQL driver is compiled for Windows or Linux. **INFERRED applicability:** the two reported paths are not reachable in the current compiled PostgreSQL-only backend. This does not mean the lockfile audit passed; activating other database features would require reassessment. Replacing SQLx or forcibly editing lockfile checksums was not done.

Desktop Cargo lockfile audit: exit 0, zero reported vulnerabilities; Chrono unmaintained warning remains through transitive dependencies. Changing time libraries across the complete graph is deferred; no known Critical/High runtime issue was established by these checks.

Evidence: `cargo-audit-backend.json`, `cargo-audit-desktop.json`, `backend-active-dependencies.txt`, `backend-linux-dependencies.txt`, `npm-audit.json` under artifacts/test-results. The audit tool's own locked install warned about yanked pin-project-lite 0.2.17; the product lockfiles were scanned independently. This tool warning is not represented as a product vulnerability.

Primary advisory references: [RSA](https://rustsec.org/advisories/RUSTSEC-2023-0071.html), [SQLite](https://rustsec.org/advisories/RUSTSEC-2026-0459.html), [Chrono](https://rustsec.org/advisories/RUSTSEC-2026-0543.html).

## Residual risks and verification limits

The local single-process login limiter resets on restart and is not a distributed defense. Tokens are bearer credentials and rely on a trusted local machine; loopback HTTP is not a public deployment policy. Generated secrets use inherited user-directory ACLs; no cross-account ACL penetration test was performed. The installer is unsigned. Exhaustive native E2E, uninstaller/different-version upgrade behavior, OS/image CVE scans, long-duration soak tests and comprehensive supply-chain/license SBOM review were not performed. No claim of absence of every possible vulnerability is made.

Follow-up 2026-12-05: the per-user NSIS installer was executed, the installed binary provenance checked, and selected native receipt/issue/insufficient-stock/zero-balance/report/restart journeys passed. No security setting or permission dialog was automated. This narrows the previous native/installer verification gap but is not an exhaustive native security audit.


## V0.2 follow-up — 2026-12-05

New read-only inspector grants were tested after SET transaction_read_only=off, including CONNECT/PUBLIC/schema/function/secret-table denial;20DBI cases include actual SQLTools GUI. Typed Agent tools recheck live session/id/role/warehouse per invocation, no authority from content, with bounded retries/steps/timeouts/cancellation. Agent160/adversarial80 definitions passed using actual HTTP, direct proposal injection independent of model self-refusal and named controlled SQLx scenarios. Live SQL facts beat contradictory KB; browser malicious names remain literal. The general model planner failed its capability gates and stays disabled.

Final review found/fixed BUG-AG-SCOPE-002 (unknownWH widening) and BUG-AG-BUDGET-003 (per-list20 allowed41 total). Both have real failing HTTP evidence, source correction, independent passing HTTP checks and stronger SQLx/unit/corpus checks. No unauthorized business read/write was established by these findings, but wrong scope and over-budget output were not accepted.

Fresh npm production audit exit0/zero vulnerabilities. RustSec DB1617advisories, commit7720381ba9643c278c87f0a39c94c5e129d1522d, updated2026-12-05: backend audit exit1 for the same rsa0.9.10/SQLite0.30.1 advisories above; desktop exit0; Chrono maintenance warning remains. No ignores/suppression. Fresh active Windows/Linux normal+build trees exclude rsa/libsqlite3-sys/sqlx-mysql/sqlx-sqlite. This is an applicability assessment, not a clean backend lockfile audit. Tool DB/OS package scans, SBOM and future compatibility migration are separate scope.

Original three clusters remounted,72old public tables across7databases compared by count/canonical hash; only8documented initial benchmark auth sessions differed. Five protected env/secret/model hashes unchanged. New data/knowledge/evaluation fixtures remain separate, no prune/reset of original data. Literal configured-secret scan covers tracked+new public files, actual backend logs and ignored-path checks; publication will repeat the scan after final docs. No exhaustive unknown-secret detection claim.
