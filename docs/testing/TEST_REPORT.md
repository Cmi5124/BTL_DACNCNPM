> Historical v0.1 evidence retained. Current v0.2 executions, counts, failures and limits: [V020_TEST_REPORT.md](V020_TEST_REPORT.md). Do not infer a new execution from the old PASS rows.

# Test report — AI-IMS v0.1.0

Generated from executed local evidence at 2026-12-04T18:46:19.883628+00:00. Release assessment: **READY_WITH_RISKS**. Case results: {'PASS': 124} across 124 IDs. See [matrix](TEST_MATRIX.md) and [machine-readable cases](cases.json). Installed native receipt/issue, insufficient stock, zero balance, report and restart scenarios were verified separately; see NATIVE_INSTALL_REPORT.md.

## Algorithm and report verification

`python tests/algorithm_proof.py`: **PASS**, 331 assertions, 44 successful documents. Independent Python Decimal oracle uses precision 60 and ROUND_HALF_UP to six places; it imports no production calculation. Tests cover random receipts/issues, half-way rounding, zero balance/new receipt, maximum line quantity, captured outbound cost, DRAFT/PENDING no effects, idempotence, insufficient stock, thresholds, period grouping and direct SQL reconciliation. The final unpredictable receipt was 45 units.

The browser proof generated **86 units after login**. SQL quantity = API report inbound = rendered inbound = rendered closing = 86. It used zero mocked routes. See [algorithm proof](ALGORITHM_PROOF.md), `algorithm-proof.json`, `ui-report-proof.json`, `ui-report-proof.png` and executable tests under tests/ and apps/desktop/tests/.

## Commands and actual outcomes

| Check | Actual outcome | Evidence under artifacts/test-results |
|---|---|---|
| cargo test --manifest-path services/backend/Cargo.toml --locked --jobs 2 -- --test-threads=2 | 5 unit + 8 PostgreSQL integration groups passed | ui-refresh-rust-verified.log |
| cargo clippy --manifest-path services/backend/Cargo.toml --locked --jobs 2 --all-targets -- -D warnings | Exit 0 | ui-refresh-clippy.log |
| npm test --prefix apps/desktop | 11 tests passed | native-installed/chart-zoom-after-fix.log; vitest.json |
| npm run tauri build --prefix apps/desktop | TypeScript/Vite/native/NSIS build completed; chunk warning retained | native-installed/native-zoom-fix-build.log |
| npm run e2e --prefix apps/desktop | 7 scenarios passed covering original E2E01–10 plus UI report proof | ui-delivery-e2e.log; playwright.json |
| npm run e2e -- tests/login_density.spec.ts --reporter=list | Compact login checked at 900×650, 1440×940, and 1707×1018 at DPR 1.5 | login-density-verified.log; login-density.json |
| python tests/verify.py ai | 20 API case checks passed; AI18/19 validator tests reported separately | ai-ui-refresh-final.log; ai-results.json |
| python tests/verify.py lifecycle | 10 dependency/recovery and 4 scoped security checks passed on earlier P0 build | lifecycle-results.json |
| python tests/verify.py performance | 6 earlier P0 checks passed; PERF06 superseded by explicit overlap measurement | performance-results.json |
| python tests/report_benchmark.py | 500 products / 5000 documents / 25000 items; 0 ledger mismatches | report-benchmark.json |
| python tests/inference_overlap.py | 40/40 core queries overlapped real AI request; p95 622.6 ms; zero errors | inference-overlap.json |
| python tests/delivery_check.py | Ready/health, PE headers, OpenAPI consistency, configured-secret literal scan passed | delivery-check.json |

Rust reproduction uses generated `.env.test` SEED_PASSWORD and the migration URL rewritten from internal postgres:5432 to loopback 127.0.0.1:15432. Never print/pass credentials on the command line. SQLx creates a database per integration group. `infrastructure/scripts/test.ps1` contains the normal environment setup.

## AI evaluation, measured separately

Raw identifier-selection correctness under the JSON grammar: 100.0% across 12 selections. Validated final response correctness: 100.0%; refusal accuracy: 100.0%; fallback rate: 0.0%. Unsupported claim count in checked final numeric responses: 0. Latencies are recorded per answer in ai-evaluation.json. This measures allowlisted identifier selection and deterministic grounded answers, not unrestricted reasoning or forecasting. The original unconstrained-schema baseline is preserved in ai-evaluation-baseline.json, including its failures.

## Performance observations

New demo report benchmark used five warm-ups and 80 measured requests per workload. Product p95 43.4 ms; daily report p95 197.7 ms; monthly range with 8 concurrent requests p95 447.5 ms, zero errors. Those requests shared one session. Eight distinct sessions were measured separately in the earlier performance-results.json. PERF06 now records each monotonic query interval against the AI request interval; warm-up precedes inference. Real model inference in that overlap run: 6084 ms.

## Discovered failures and corrections

Chart legend overlapped axis; report repeated dashboard; list totals were missing; business date was absent from the form/DTO; demo quantities were uniform. Corrected with isolated tests and UI proof. Review found UTC lower-bound inconsistency and zero-value donut sectors; both corrected, including stable legend/sector colors. Native double-click was moved to the mouse-down event after testing. Owner then requested lower visual density: titlebar 44→32 px; login headline 52→40; form heading 27→22; controls 38 px. The first density test exposed a 39.5px button and passed after padding correction. Earlier invalid test environment and selector failures remain in logs; they are not counted as passing runs.

## Static checks and unverified behavior

Native smoke scope is exactly the native verification JSON. Exhaustive native case coverage, uninstall, different-version upgrade, signing and SmartScreen/download-zone behavior, exhaustive secret detection, OS/container CVE scan, external OpenAPI validator, long soak and arbitrary-scale load were not performed. Capability/CSP restriction and unchanged API call paths were reviewed statically. See [security review](SECURITY_REVIEW.md) and ../../KNOWN_ISSUES.md. Backend cargo-audit exited 1 for optional inactive rsa/SQLite driver advisories; active PostgreSQL Windows/Linux trees exclude them. Chrono maintenance warning remains. npm audit reported zero vulnerabilities at the recorded scan time. No advisory was hidden.

## Installer and native stock follow-up

See [NATIVE_INSTALL_REPORT.md](NATIVE_INSTALL_REPORT.md). Native stock sequence 0 → 100 → 63 → 0, excessive issue rejected without effects, three immutable movements and matching POST audit. Reinstalled build retained all four documents and fixed the default 31-day chart zoom that hid late-period postings. The new regression failed before the fix and all 11 frontend tests passed afterward.
