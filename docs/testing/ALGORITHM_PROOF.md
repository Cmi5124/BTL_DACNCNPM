# Evidence that reports are computed from the ledger

## What was actually executed

The running PostgreSQL/Axum API received transactions created after the app was built and opened. The independent Python oracle calculated balances and moving weighted average costs using its own Decimal arithmetic. Raw immutable movements were read with psql, bypassing the API. API reports were compared to both. Finally Playwright read the real API response and the rendered UI; no request route was mocked.

Latest arithmetic run: **331 assertions passed**, 44 successful documents. Latest UI run generated **86 units after login**. All three observable layers matched:

| Layer | Inbound / closing quantity |
|---|---:|
| Independent psql ledger SUM | 86 |
| Actual HTTP report response | 86 |
| Rendered inbound KPI | 86 |
| Rendered closing KPI | 86 |

Transaction ID: `4130955d-0e09-4c30-861a-adbc5d5b5df9`. The category/product IDs, exact random inputs, expected Decimal values, API snapshots, SQL rows, query and source SHA256 hashes are retained in `artifacts/test-results/algorithm-proof.json` and `ui-report-proof.json`. They contain no login token or password. Screenshot: `artifacts/test-results/ui-report-proof.png`.

## Calculation path

`stock_transaction_items` → PostgreSQL `post_stock` in services/backend/migrations/0001_core.sql → locked `inventory` plus append-only `stock_movements` → services/backend/src/analytics.sql → analytics.rs `/reports` and `/analytics` → apps/desktop/src/App.tsx HTTP fetch → AnalyticsViews.tsx KPI/table rendering. The frontend formats money/quantity and supplies chart series; it does not set inventory or report quantities. Moving weighted average is round((old quantity × old average + received quantity × purchase cost) / new quantity, 6); an issue captures the locked average cost. Business timestamps affect period quantities; backdated dates do not recalculate previous posting-time costs.

## Reproduce

Start the isolated test stack and run `python tests/algorithm_proof.py`. It refuses a non-test configuration and only creates new dedicated test records. Run `npm run e2e -- tests/zz_ui_refresh.spec.ts --reporter=list` from apps/desktop for the SQL/API/UI proof. To run the full golden suite, use the guarded reset-test.ps1 first; that resets only the verified isolated ai-ims-test volume. Each run chooses new inputs, so compare values within that run rather than expecting 86 forever.

Independent test implementations and raw observations provide reproducible evidence; they are not a mathematical proof that every future input is bug-free. A fixed screenshot or a checked-in golden constant alone would be insufficient. The original native smoke and Chromium verification are reported separately; no browser result is relabeled as native E2E.

## Additional installed-native proof

The installed Windows app created/submitted/posted the native receipt/issue scenario: opening 0, inbound 100, outbound 100, closing 0. The same four KPIs were read from native accessibility state and compared to direct SQL; report-after-fix.jpg shows the last-day bars. See [NATIVE_INSTALL_REPORT.md](NATIVE_INSTALL_REPORT.md).
