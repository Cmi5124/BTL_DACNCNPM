# Đối soát dữ liệu vị trí0.3

VERIFIED trên restored baseline clone, migration1–7. Operational vẫn schema0001 và đã phát sinh thêm dữ liệu sau backup. `CLONE_PASS_SOURCE_ADVANCED` không phải mất dữ liệu: clone giữ baseline, nguồn mới hơn được giữ nguyên. Chưa cutover và không restore đè.

| Chỉ số baseline clone | Thực tế |
|---|---|
| locations | 5120 |
| zones | 16 |
| aisles | 64 |
| racks | 320 |
| profiles | 500 |
| occupied | 2303 |
| used_capacity | 489973 |
| total_capacity | 3123200 |
| occupancy_percent | 44.980469 |
| utilization_percent | 15.68817238729508196721311475 |
| valuation | 178363014310.355307 |
| negative | 0 |
| mismatches | 0 |
| over_capacity | 0 |
| invalid_warehouse | 0 |
| duplicate_codes | 0 |
| opening_mismatch | 0 |
| nonopening | 0 |
| bad_batch | 0 |

Business baseline:500products/20291documents/101438movements/123802units; canonical hash6b40f1b2170d752eb07f680dcfab5fcc. Independent SQL dùng SUM(quantity×profile units), so tất cả warehouse/SKU và physical ledger, không chỉ gọi lại implementation. Sau browser/benchmark, UI clone có thêm fixture có nhãn; baseline clone không được dùng để ghi UI.

Backup private15,468,576byte SHA256a2cae9b01097605c58784974314ad95d46d6265ead362ce6a43e3ae4d656ed44 đã restore vào `ai_ims_location_v030_upgrade_final7_20261205`: hash/count/finance trước-sau khớp; migration interruption chủ động rollback DDL; migrate1–7 và opening COMPLETE→ALREADY_COMPLETE, không duplicate.0001 SHA384 giữ665b6f1858b9e1aa76b015a55a5a16faa0220c17d569b6c9143e7de52e45a537aad97a30ad909356d5b71d12a9b748ac.

Original golden ai_ims_test:18 bảng đều khớp count/canonical hash với preservation-final baseline, đọc lại05/12/2026. Không reset volume cũ. Actual operational lần đối chiếu:20293docs/101441movements/123814units/hash06cd1659e00cd106b509378c012739c9; nguồn tạo hai phiếu mới NOT_VERIFIED.

Final benchmark: negative0, capacity violation0, warehouse/location mismatch0, physical ledger mismatch0, bad transfer pair0; financial business fingerprint giữ nguyên qua8concurrent transfers. WAC/exact quantity/full-document rollback/concurrent capacity/outbound và denied role tests có trong45 PostgreSQL functions. Không biến các rejection dự kiến thành data corruption.

Local evidence: clone-proof.json, opening-independent-proof.json, upgrade-proof.json, golden-preservation.json, schema-probes.log, postgres-current.log, multi-item-final.log, benchmark-20261205T154135Z.json. [Từ điển catalog](../dev/LOCATION_DATABASE_DICTIONARY.md):13 bảng mới/105 cột/196 constraints, public tổng31 bảng+1view. [11 SQL SELECT thật](../dev/location-readonly.sql) chạy bằng inspector,10 privilege probes PASS. GUI SQLTools mới chưa xác minh.
