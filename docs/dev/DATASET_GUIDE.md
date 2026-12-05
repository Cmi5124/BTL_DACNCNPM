# Dataset lịch sử: thiết kế, sinh và kiểm chứng

Specification nguồn: [historical-v3.json](../../datasets/historical-v3.json), dataset3.0.0/scenario1.0.0/generator0.2.0, seed2026120503. Không dùng dataset lớn làm expected answer trên frontend. Tất cả stock mutation đi qua `post_stock` hiện có; không UPDATE inventory để đạt target.

36 tháng từ 2023-12-01 đến 2026-11-30 inclusive, 1096 ngày, 158 ISO week buckets biên, UTC+7. 200 opening documents ngày2023-11-30 + 6697 IN + 13390 OUT = 20287 documents. Mỗi phiếu 5 SKU khác nhau →101435 items/ledger movements. Exact monthly IN/OUT targets nằm trong JSON để tránh hai bản spec lệch nhau. Sunday không nghiệp vụ; opening đứng trước kỳ. Created/posted timestamps là thời điểm thực thi thật, khác occurred_at lịch sử.

## Phân bổ và biến thiên

Plan dùng fixed RNG, weights và thứ tự ổn định. Phân số phân bổ ngày giữ đúng monthly document totals; weekday weights tách IN/OUT, daily jitter1500basispoints và weighted intraday windows tránh mọi phiếu cùng giờ. Warehouse allocation giả định60/40; thực đo59.94/40.06%. SKU demand A/B/C100/150/250 sản phẩm, outbound group selection weights46/27/27; thực đo lượng71.29/20.26/8.45%. Growth percentages2023/24/25/26=90/100/115/130, seasonal tháng1..12=110/72/100/95/100/105/102/115/120/110/145/135.

SKU-specific quantities/reservoirs, category peaks và warehouse preferences tạo phân bố khác nhau. Planner điều chỉnh theo available stock để không oversell; không tuyên bố mọi reference quantity range vẫn bất biến sau growth/seasonality. Supplier preference và prices được tạo nhất quán, 8 danh mục có anchor prices theo tháng. 12 synthetic events khai báo trong JSON, có event_id, intended effect, affected categories và ASSUMED_SCENARIO; đây không phải bằng chứng nhân quả kinh tế. So sánh chỉ mô tả observed quantities/prices bên cạnh giả định.

Actual daily-flow coefficient of variation0.6441; 8 category peak shares>1; 500 SKU có purchase prices thay đổi. Final exclusive position states: NORMAL602, LOW151, OUT63, OVER147, DEAD37; slow-moving60 là phân lớp có thể chồng trạng thái. Threshold-based dashboard LOW216/OVER150 có định nghĩa khác phân lớp scenario, không ép phần trăm để đẹp chart. [Measured checkpoint](HISTORICAL_DATA_CHECKPOINT.json).

## Lifecycle

`seed::run(historical)` → parse/validate versioned scenario → deterministic chronological plan → BEGIN → masters/users/scopes → draft items → unchanged posting function → reconciliation/seed marker → COMMIT. Database name allowlist chỉ gồm ai_ims_demo_v3 và ai_ims_v020_historical_repro, APP_ENV demo/test ở owner CLI. Seed trên database có dữ liệu khác bị từ chối; marker đúng idempotent, config khác không âm thầm trộn. Marker chỉ commit sau tất cả validation. Runtime giữ credential riêng migrator, inspector không được chạy posting.

Independent Python dùng Decimal precision60, round half-up6 và replay tất cả101435 ledger rows; không import production math để lập expected. Kiểm balances/captured cost/weighted average, bounds/constraints/FK/doc/ledger/audit counts, exact monthly/ISO/calendar/variation. 40 DQ anchors PASS. First verifier dùng reserved bare alias day đã được sửa thành business_day; log fail giữ lại. Exact90-day activity boundary là 6 fixtures SQLx riêng, không lấy target từ generator.

Hai database seed độc lập có business-content SHA256 `265e9d8ed626042d59fe79f0731edf1871104ec4132b18e0f1e8711fddd48cb4`. Hash canonical bỏ random IDs, credentials và timestamps thực tế theo manifest đã khai báo; không hash toàn dump rồi gọi reproducible. Full-table hash trước/sau seed idempotent bằng nhau. Injected CHECK failure trên first opening sau khi masters đã tạo chứng minh transaction rollback tất cả counts0 trên fixture riêng. Primary seed69.482s, reproduction71.034s release; debug unit test hai plans136.35s là phép đo khác, không trộn thành PostgreSQL seed latency.

Actual primary không bị thêm phiếu native/E2E. Native visualization chỉ đọc; posting smoke/API tests chạy fixture riêng. Khi cần dữ liệu bài toán khác, đổi spec/version và seed database mới, giữ version trước để rollback. Không sửa migration0.1 đã áp, không drop golden/demo/performance cũ, không dùng reset/prune để tạo biểu đồ trông thật hơn.
