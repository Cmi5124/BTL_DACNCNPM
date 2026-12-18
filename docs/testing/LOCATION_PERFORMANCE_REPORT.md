# Hiệu năng vị trí0.3 - số đo thật

Final run UTC 2026-12-05T15:42:01.292616+00:00. Eight authenticated users, mỗi người dùng warehouse được cấp,8workers,32samples/read workload,2warm-up. Dataset500SKU/2warehouses/5120locations, historical101k+items cộng fixture giữ lại. CPU/RAM/container limits và raw intervals nằm trong evidence local. AI latency đo riêng; không tính model inference vào latency read API.

| Workload | N | p50 ms | p95 ms | max ms | Lỗi | Mục tiêu p95 ms | Đạt |
|---|---:|---:|---:|---:|---:|---:|---|
| warehouse_overview | 32 | 21.00 | 50.20 | 68.90 | 0% | 2000 | True |
| zone_drilldown | 32 | 36.64 | 98.17 | 108.16 | 0% | 2000 | True |
| rack_lookup | 32 | 31.99 | 54.21 | 69.39 | 0% | 2000 | True |
| sku_locations | 32 | 12.87 | 32.72 | 39.82 | 0% | 1000 | True |
| putaway | 32 | 22.61 | 41.48 | 45.67 | 0% | 1000 | True |
| picking | 32 | 14.22 | 30.16 | 35.46 | 0% | 1000 | True |
| transfer_list | 32 | 7.51 | 24.40 | 26.07 | 0% | 1000 | True |
| storage_dashboard | 32 | 33.30 | 61.99 | 128.27 | 0% | 2000 | True |
| optimization | 32 | 163.89 | 221.11 | 231.16 | 0% | 2000 | True |
| location_details | 32 | 6.32 | 24.69 | 25.39 | 0% | 1000 | True |
| warehouse_financial_report | 32 | 653.81 | 934.84 | 940.99 | 0% | 1000 | True |

Tạo→gửi→duyệt transfer:8samples/8creators/2manager approval sessions, p50 46.67ms/p95 60.71ms/max 60.71ms, errors 0%. Đây là baHTTP operations/mẫu, không gán target read1s cho workflow ghi.

AI final:5queries,5completed real model calls, p50 2222.18ms/p95 3990.40ms. Tổng hai benchmark có10completed calls. Đây là đo latency/transport, không phải semantic capability gate PASS; có lời giải thích chưa sát nguồn.

Lần đầu report p95≈1013ms vượt1s, lần tiếp theo optimization≈2980ms vượt2s và3/8approvals503 do deadlock. Giữ benchmark-20261205T152349Z.json, benchmark-second-failure.json và deadlock log; không đổi ngưỡng. Controlled regression giữ KEY SHARE tái hiện block trước sửa. Migration0007 dùng NO KEY UPDATE cho bin identity bất biến; scope query dùng connection transaction, tránh pool exhaustion. Sau sửa, full44/targeted1 và actual benchmark8users đạt.

EXPLAIN trước sửa optimization:1793.469ms, xét2,667,019pairs và bỏ2,629,015 sau join. Query mới tạo pairs theo mục tiêu trước capacity, CTE scoped/materialized:183.798ms WH001/143.372ms WH002 trong lần đo SQL. So độc lập2000candidate tuples/kho, sets bằng nhau; thêm SKU làm tie-break cuối. Thời gian EXPLAIN đơn không thay cho bảng concurrent HTTP phía trên.

Hardware: {'cpu': 'Intel(R) Core(TM) i9-14900HX', 'physicalCores': 24, 'logicalProcessors': 32, 'ramBytes': 34049417216}. Limits: {'/ai-ims-location-candidate-backend-1': {'Memory': 1610612736, 'NanoCpus': 2000000000, 'PidsLimit': 256}, '/ai-ims-history-ai-1': {'Memory': 0, 'NanoCpus': 0, 'PidsLimit': None}, '/ai-ims-test-postgres-1': {'Memory': 0, 'NanoCpus': 0, 'PidsLimit': None}}. CPU/RAM là mẫu docker stats trong workload, không cam kết peak thật. Các ứng dụng khác cùng chạy có thể ảnh hưởng; GPU không đo. Không thêm index, Redis, vector DB hoặc microservice để làm xanh số đo.

Evidence: benchmark-20261205T154135Z.json; benchmark-final-driver.log; optimization-plan-before.log; optimization-plan-after-WH001.log; optimization-plan-after-WH002.log; optimization-equivalence.json. Harness hiện giữ HARNESS_FAILED/partial measurements và code HTTP khi lỗi, không ghi chung là PASS. Independent reconciliation includes Docker/psql overhead, chỉ một mẫu, không báo p95 giả.
