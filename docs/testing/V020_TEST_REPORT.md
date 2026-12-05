# Current v0.2 test/regression report

Verified local scope at2026-12-05. Historical reports/machine cases remain historical; their124IDs are retained. Current grouped executions below do not mean124independently timed functions. No model-capability FAIL was converted into a PASS.

| Check | Actual execution / result | Local evidence |
|---|---|---|
| Rust unit | cargo test --locked --manifest-path services/backend/Cargo.toml --lib:12functions PASS,145.27s | artifacts/v020/backend-unit-final-v020.log |
| PostgreSQL | cargo test --locked --manifest-path services/backend/Cargo.toml --test postgres -- --test-threads=2:15functions PASS,39.96s | backend-integration-final-v020.log |
| Rust static | Clippy all-targets -Dwarnings PASS after final row-budget correction | clippy-final-budget.log |
| Frontend | Vitest23tests/4files PASS; TypeScript/Vite build PASS; large-chunk warning retained | frontend-final-unit.log, frontend-final-build.log |
| Browser baseline |8functions PASS,5explicit dedicated-config skips; source includes6workflow functions covering10E2E IDs plus density/random posting proof | regression-browser-fourth.json/log |
| Historical/browser | HA/VIS real HTTP/SQL/source arrays, full36/1096points, actual pointer zoom/drill/back/races/outage/responsive; dedicated config executions plus targeted rerun | analytics/combined.json, visualization-combined.json |
| Native | VIS22 actual line/bar/control/zoom/drill/Back; TechSupply0.2 install/open/shortcut/provenance | native/VIS22.json and native0.2report |
| Legacy AI |20IDs PASS using constrained-selector endpoint; AI18/19 validator/routing in unit group | regression-ai-first.log and backend unit |
| Lifecycle/security |14IDs PASS sequential rerun, including real DB outage/killed posting/model timeout/offline/ports/logs/ratelimit | regression-lifecycle-second.log |
| Independent math |339checks/44documents PASS, Decimal60precision/half-up6/direct SQL; final random receipt57 | regression-algorithm-first.log, test-results/algorithm-proof.json |
| Random browser posting |55generated after login; direct SQL=API=rendered55; no mocked routes | test-results/ui-report-proof.json |
| Existing25k perf |6PERF IDs PASS;80samples each core case,8actual concurrent postings; separate40/40real overlap p95~565ms | regression-performance-first.log, regression-overlap-first.log |
| Historical perf |14read rows/280samples+42warmups, zero errors,8distinct sessions;6real timing probes | performance/historical-first.json |
| Preservation |3old clusters/7DBs/72public tables restored and compared;5protected hashes same; only8documented auth sessions differ | preservation-final.json/log, preservation-schema-catalog.json |
| Dependency audit | production npm0; backend cargo-audit exits1 with2inactive optional-driver findings; desktop0/Chrono warning | npm-audit-production-final.json, cargo-audit-*-final.json |
| Delivery/static | configured-secret literal scan0matches, private paths ignored/untracked, served/source OpenAPI26paths matches, refs/security keys checked; default PG port closed | delivery-final.json; repeat publication scan after docs |

## Expanded definitions and acceptance anchors

KN120/LM200/AG160/ADV80 definitions =560; relevant holdouts30/40/32/16. Final statuses KN120PASS; LM67PASS/133FAIL (raw60/193PASS+7policy); AG160PASS; ADV80PASS. Frozen raw inference count194, separately6historical timing inferences; legacy calls reported independently. Deterministic Agent0calls. Some scenario definitions reference separately executed SQLx/runtime proofs; they are not new HTTP/inference executions. Final-budget Agent run186HTTP includes3auth+59trusted fixture writes;103policy CLI injections; all-public-table hashes unchanged during evaluated Agent work.

DQ40/HA30/DBI20/VIS22 anchors PASS with declared method per checkpoint. Knowledge Recall@5=1.0; all8general-model capability gates FAIL. Twelve Rust unit/15PostgreSQL functions and13distinct Playwright source functions were exercised across configs/reruns (login density is intentionally repeated); no fake total across functions/IDs/requests. See EVALUATION_CHECKPOINT and final report.

## Retained failures and limits

- Old verifier aliases/GUI timeout/initial ECharts getOption crash and pointer-coordinate harness misses retained, corrected/rerun without changing expected business values.
- First browser fixture raced legacy-AI temporary product-name injection; later baseline reuse saw real fixture drift. Fresh sequential8-function run passed. Root-cwd launch failed before tests and is not coverage. Response listener awaited old pre-posting zero response; fixed by awaiting that refresh before registering the new response, random expected quantity unchanged.
- First lifecycle ENV08 failed because another test writer changed its ledger-count baseline. Sequential14-ID rerun passed; no operational data was reset.
- Real HTTP found unknownWH widening and41rows under a declared20row budget. Both fixed and independently retested; per-tool row sum assertion added to every successful corpus query, stable pagination tested across pages/tiny limit/empty collections. Source validators/full Rust suites and Agent browser rerun passed after changes.
-133raw model failures remain failed, regardless policy/fallback success. No threshold, holdout or model size/revision changed to force success.

Static review/delivery checks are not a full OpenAPI conformance validator, unknown-secret detector, OS/image-CVE audit or exhaustive native security test. No current uninstall/upgrade/signing/SmartScreen/long-soak/arbitrary-scale evidence is claimed. Old native stock0.1is retained with its actual scope. Raw logs/screenshots/model outputs are local-only; public checkpoints state results and limits for independent review.
