# Performance — measured local v0.2.0

Historical driver: `python tests/historical_benchmark.py`, source/runtime v0.2.0 before the two later Agent parameter/budget validation fixes; SQL, model wrapper and known-valid benchmark query semantics unchanged. Final Agent validation was rerun separately. Every latency below is an actual observation on this machine, not an SLA or correctness oracle.

Hardware: Intel(R) Core(TM) i9-14900HX, 24 physical cores / 32 logical, 34049417216 bytes RAM. Docker reports 23.46GiB available; per-container Memory/NanoCpus/CpuQuota limits0 (no per-container cap), cpuset empty. Other owner applications were active; brief native read interactions occurred early in the run. No controlled lab comparison or peak resource claim.

Dataset: 500 SKU, 20287 docs, 101435 items/movements, 1096 business days; database 114415295 bytes. API uses pool12 / acquire3s / statement10s / JIT off per connection. Eight distinct authenticated users for concurrent cases; their authorized warehouse scopes differ, while single-user cases use ADMIN/all warehouses. This matters when comparing concurrency latencies.

## Historical reads

| Workload | Warmup | Samples | Concurrent / sessions | p50 ms | p95 ms | Max ms | Req/s | Error rate |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| product_search | 3 | 32 | 1 / 1 | 5.48 | 23.94 | 25.92 | 122.76 | 0% |
| paginated_transactions | 3 | 32 | 1 / 1 | 168.44 | 207.59 | 210.03 | 5.80 | 0% |
| daily_comparable_to_old | 3 | 32 | 1 / 1 | 1481.72 | 1856.40 | 1869.64 | 0.64 | 0% |
| day_full_history | 3 | 16 | 1 / 1 | 1931.06 | 2064.69 | 2064.69 | 0.52 | 0% |
| week_full_history | 3 | 16 | 1 / 1 | 1909.52 | 1958.77 | 1958.77 | 0.52 | 0% |
| month_full_history | 3 | 16 | 1 / 1 | 1886.29 | 1986.75 | 1986.75 | 0.54 | 0% |
| quarter_full_history | 3 | 16 | 1 / 1 | 1927.90 | 1992.63 | 1992.63 | 0.54 | 0% |
| year_full_history | 3 | 16 | 1 / 1 | 1928.07 | 1994.86 | 1994.86 | 0.52 | 0% |
| concurrent_comparable_to_old | 3 | 32 | 8 / 8 | 695.91 | 1551.23 | 1734.86 | 9.15 | 0% |
| concurrent_full_three_year_report | 3 | 32 | 8 / 8 | 869.73 | 1939.36 | 2127.40 | 6.93 | 0% |
| product_historical_query | 3 | 16 | 1 / 1 | 111.37 | 123.07 | 123.07 | 9.04 | 0% |
| warehouse_comparison | 3 | 8 | 1 / 1 | 1841.82 | 1898.55 | 1898.55 | 0.54 | 0% |
| dead_stock_query | 3 | 8 | 1 / 1 | 1894.40 | 1936.45 | 1936.45 | 0.53 | 0% |
| ai_context_retrieval | 3 | 8 | 1 / 1 | 17.32 | 31.76 | 31.76 | 52.69 | 0% |

14 rows / 280 measured requests +42 warmups. Full3-year monthly report is measured both by the month row and the concurrent-full row; the other requested workload families include transactions, all5 granularities, SKU history, warehouse/dead-stock/knowledge and separate inference/overlap/seed below. No model-assisted planner ran during these tools. Current Master requires measured historical evidence, not a fabricated universal2s threshold; full daily p95 exceeds2s slightly and remains reported as measured.

## Real inference, overlap and resource limits

Fixed model Qwen3.5-0.8B Q4_0, pinned manifest/revision, CPU4threads, context4096/one slot. Five sequential owner probes (output budget128) +one overlapping probe =six completed real performance inferences. These are separate from the194 frozen capability inferences. Sequential owner-CLI wall p50 504.72ms /p95 2058.53ms; includes process/startup/template/tokenization overhead and prompt cache effects. Numeric/semantic correctness was NOT_EVALUATED in this timing-only batch.
32 core requests ran around one real inference; 8 had measured monotonic intervals intersecting the model request. Reported overlap-only p95 1820.79ms, error rate0. Do not count the later non-overlapping requests as concurrent inference evidence.

Post-workload Docker snapshot (not peaks):

- ai-ims-history-postgres-1 0.03% 849.1MiB / 23.46GiB
- ai-ims-history-backend-1 0.00% 78.67MiB / 23.46GiB
- ai-ims-history-ai-1 0.00% 480.2MiB / 23.46GiB

GPU utilization not measured; CPU inference was configured. No global PostgreSQL tuning, cache, partitioning, Redis or warehouse service was added.

## Baseline and preserved25k regression

Initial old-demo baseline actually had 501 products /5004 docs /25004 items /25003 movements including pre-existing native fixtures; it was not a pristine25000-row lab clone. p95 old products30.52ms /daily263.49ms /8-session report333.97ms. Historical comparable rows above are1856.40ms daily and1551.23ms concurrent; added historical calculations and larger ledger both contribute. No claim of pure linear scaling or same physical-cache state.

Fresh25k regression used its own new volume and exact500SKU/5000docs/25000items before mutation. Original perf volume remained intact and was later remounted. Existing targets were retained: products p95<1000ms and daily/8-session p95<2000ms; eight concurrent OUT postings had no lost stock/ledger mismatch. All6 PERF IDs PASS.

| Existing PERF | Measured outcome |
|---|---|
| PERF01 | p95 30.70ms, error rate 0% |
| PERF02 | p95 763.89ms, error rate 0% |
| PERF03 | p95 330.05ms, error rate 0% |
| PERF05 | legacy constrained selector wall 3647.83ms, status validated |
| PERF06 | p95 339.76ms, error rate 0% |
| PERF04 | 8 actual concurrent postings, quantity delta-8, ledger mismatches0 |

Stronger separate legacy overlap driver: 40/40 requests actually overlapped a real legacy selector inference, p95 564.88ms; model status validated. This structured-selector result is not evidence that the new general model planner passed its capability gates.

## Seed and query-plan evidence

Two actual independent release seeds: primary 69.482s, reproduction 71.034s, same independent business hash. Did not reseed primary for timing. Current debug unit run12functions includes two full plans and takes145.27s; a different measure from PostgreSQL seed.

Before tuning, full historical SQL EXPLAIN with JIT took5446ms; JIT compilation3786ms. Disabling JIT per application connection reduced that measured query to1712ms and all response fields except as_of were identical. Source remains parameterized SQL/NUMERIC. Existing explain evidence stays local under artifacts/v020/analytics; no numeric result or threshold was changed to improve the chart.

Evidence local: artifacts/v020/performance/historical-first.json, baseline/performance-and-model.json, regression-performance-first.log, regression-overlap-first.log and preserved test-results performance/inference-overlap JSON. Raw traces and runtime credentials are not published.
