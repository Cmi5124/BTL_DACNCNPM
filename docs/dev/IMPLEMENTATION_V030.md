# TechSupply 0.3.0 — tiến độ và cổng kiểm tra

Specification: [Master Owner](../requirements/MASTER_V030.md). Tiếp tục local worktree hiện hữu, không reset/rebase/pull đè dữ liệu. User cho phép riêng Qwen phân loại ý định giới hạn; backend xác thực quyền/tham số. User cũng bổ sung Graph RAG, chunking, rerank; bản đầu dùng approved-reference graph + Unicode chunks + deterministic BM25, không learned reranker.

## Baseline đã xác minh

Root main/684f0be có nhiều thay đổi local; publication branch tại 8260c54 (0.2.4), Owner main 95c18c5. Giữ nguyên prompt Web mới của Owner. Git permission hiện tại NONE. Không ghi đè local worktree hoặc cập nhật remote.

Operational PostgreSQL ai_ims_demo_v3: 500 SKU, 8 danh mục, 20 nhà cung cấp, 8 tài khoản, 2 kho; actual 20291 phiếu/101440 items/101438 movements/123802 units. Actual khác mục tiêu seed lịch sử vì có giao dịch phát sinh sau seed. Không quy nguồn tạo mọi phiếu cho Owner khi chưa xác minh. Giá trị tồn chính xác 178363014310.355307 VND. Business hash 6b40f1b2170d752eb07f680dcfab5fcc. Không sửa dữ liệu để khớp counts mẫu.

Private custom backup 15468576 byte, SHA256 a2cae9b01097605c58784974314ad95d46d6265ead362ce6a43e3ae4d656ed44. Đã restore thành database ai_ims_location_v030_20261205 trên container ai-ims-test-postgres-1; hash business khớp. Không chứa backup/credential trong repo. Evidence local: artifacts/location-v030-20261205T102558Z.

## Luồng cần bảo toàn

App → API client → Axum authenticated Actor → warehouse scope/ownership → transactions::transition → transaction SQL → post_stock → inventory + stock_movements + audit. Một SKU/dòng/phiếu giữ nguyên unique constraint; thêm allocation con, không nhân bản transaction items. Analytics tiếp tục dùng warehouse ledger, không cộng internal transfer vào IN/OUT. Agent query chỉ đọc/chuẩn bị; ghi qua API xác nhận và quyền hiện hành.

## Thứ tự triển khai

| Phase | Công việc | Cổng kiểm tra |
|---|---|---|
| 00 | Baseline, schema/call paths, backup/clone, impact/rollback | Business hash/counts khớp; không mất Owner trial data |
| 01 | Additive hierarchy/profile/capacity schema | DDL clone + constraints; không sửa 0001 |
| 02 | Versioned layout 5120 bins + opening hiện tại | Independent all-SKU/capacity/hash reconciliation + rerun không duplicate |
| 03 | Allocation, putaway/picking, atomic posting | Exact sums; stale capacity/stock; WAC cũ; concurrency/rollback/idempotency |
| 04 | Transfer/stocktake/ownership/audit | Warehouse quantity/cost/metrics không đổi bởi transfer; stale snapshot; role matrix |
| 05 | Storage optimization deterministic | Nonmutating; feasible before/after; stable ties |
| 06 | Map drill-down, forms, grouped nav | Scoped paged reads, stale-response guard, responsive/native smoke |
| 07 | Location tools/Knowledge + Graph context | RBAC/direct API/injection/budget/model-unavailable |
| 08 | Anchors WL/AL/IO/LT/RE/ST/RB/UI/AI-L/MG, regression/perf | Mỗi ID có evidence; function/case/inference counts tách riêng |
| 09 | Human docs, actual SQL, handoff/review | Secrets/diff/rollback, actual limitations, release verdict |

Trạng thái hiện tại: Phase01–09 đã có implementation, evidence và docs cho candidate cô lập.45PG functions (full44+targeted1),23unit,32frontend và6browser distinct functions đạt;137anchors có137PASS trong phạm vi từng case, không phải137framework functions. Tooltip có representative manual screenshot/SQL proof; không exhaustive pixel baseline. Native build/NSIS và authenticated ADMIN read-only smoke đạt08/12/2026; xem LOCATION_NATIVE_SMOKE_2026-12-08.md. Qwen1request/1response nhưng giải thích bị từ chối, không phải semantic PASS. Chưa suy native mutation/các role khác/installer lifecycle đạt. Các lỗi FK lock/pool starvation và optimization latency đã sửa và đo lại; failed runs giữ nguyên. Operational vẫn0.2.5/schema0001, source-advanced nên cutover phải backup/clone mới. Xem LOCATION_V030_REPORT; không suy tất cả model/native/tooltip gates PASS.

## Các quyết định thiết kế

- Setup có cutover timestamp/batch/config hash; ready chỉ khi location sum khớp inventory. Opening là ledger vật lý riêng, không giả lịch sử IN/OUT hay gán bin cho giao dịch cũ.
- Code hierarchy được chuẩn hóa hai chữ số và giữ identity; không xóa hoặc tái dùng code. Constraint FK có warehouse để chặn parent khác kho.
- Capacity units là mô phỏng, khác theo danh mục/SKU; tính NUMERIC. Full/near-full khác occupancy; ngưỡng near-full nằm trong scenario có version. Không tăng cap hoặc đổi tồn để ép dataset đạt.
- Ràng buộc tổng location/warehouse deferred đến commit, khóa bin khi đổi tồn; tiếp tục kiểm concurrent posting trước cutover operational.
- Allocation là kế hoạch, không reservation. Revalidate tại approve. Transfer chỉ trong một kho; stocktake review không điều chỉnh tài chính.
- Chỉ chạy seed mới trên clone có namespace rõ ràng. Không seed/reset dữ liệu cũ. SQLTools/read-only credentials giữ local-only; không cấp thêm quyền inspector ngầm.

## Rollback

Trong thời gian triển khai, operational runtime 0.2.5 dùng schema0001, các container/volume cũ giữ nguyên. Dừng candidate clone không ảnh hưởng dữ liệu đang dùng. Khi cần kiểm tra phục hồi, restore backup vào **tên clone mới đã kiểm tra chưa tồn tại**, không drop/restore đè database cũ. Nếu sau này cutover thật có giao dịch mới, không downgrade executable rồi viết vào schema không tương thích; cần cổng kiểm tra và hướng dẫn rollback đã xác minh trước đó.

Không có authorization commit/push mới cho 0.2.5 hoặc 0.3.0. Không tắt máy theo yêu cầu lịch sử trong lúc task hiện tại đang chạy.
