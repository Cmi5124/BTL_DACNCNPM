# TechSupply 0.3 — sử dụng và phát triển phần vị trí kho

Đây là bản candidate chạy trên bản sao dữ liệu, API `127.0.0.1:18086`. App 0.2.5 đang dùng API18082 và database lịch sử vẫn được giữ. Mở bản native `artifacts/location-v030-20261205T102558Z/TechSupply-Candidate-0.3.0.exe` để thử; không cài đè bản đang dùng. Thông tin đăng nhập đầy đủ nằm riêng tại `.secrets/README_DATABASE.md`, không đưa vào Git hay báo cáo.

## Hàng nằm ở đâu?

Một kho được chia thành **khu → dãy → kệ → tầng → ô**. Mã `WH001-A-01-R02-T03-B04` nghĩa là kho WH001, khu A, dãy01, kệ02, tầng03, ô04. Mã có hai chữ số giúp R02 đứng trước R10; UUID và mã vị trí được giữ ổn định để lịch sử không bị gắn sang chỗ khác. Có thể ngừng một ô trống; ô còn hàng hoặc cấp cha còn hàng không được ngừng.

Một mã hàng có thể nằm ở nhiều ô, và một ô có thể chứa nhiều mã nếu đủ sức chứa và đúng điều kiện lưu trữ. Trang **Tồn kho hiện tại** vẫn trả lời tổng hàng của từng kho. Trang **Vị trí và không gian kho** chỉ rõ các ô chứa phần hàng đó. Tổng theo ô phải bằng tổng theo kho tại thời điểm commit.

Layout ban đầu có hai kho, mỗi kho tám khu, mỗi khu bốn dãy, mỗi dãy năm kệ, mỗi kệ bốn tầng × bốn ô: tổng **5.120 ô**. Đây là sơ đồ giả định có version/hash. Sức chứa và thứ tự tiếp cận cũng là giả định của bài toán, không phải phép đo thể tích hay chứng nhận bảo quản thực tế.

## Thử trong app

1. Đăng nhập, mở **Vị trí và không gian kho**, chọn kho được cấp.
2. Bấm lần lượt khu, dãy, kệ để thấy các ô. **Quay lại** đi lên một cấp. Mỗi lần chỉ tải nhánh đang xem; giao diện không nhận toàn bộ tồn của5.120 ô.
3. Mở **Danh sách ô**, tìm `SP001` hoặc mã ô đầy đủ. Mở **Xem ô** để xem số lượng, sức chứa và các biến động vật lý gần nhất.
4. Mở **Đề xuất nhập/xuất** để chọn mã hàng, số lượng và loại nghiệp vụ. Đề xuất chưa giữ chỗ hay đổi tồn. Khi duyệt, backend kiểm lại số lượng, quyền, hoạt động và sức chứa hiện tại.
5. Mở **Sử dụng không gian** để xem KPI hiện tại và bảy biểu đồ. Kỳ thời gian chỉ áp dụng cho biến động vật lý; KPI hiện tại không trở thành số liệu tồn lịch sử khi đổi ngày.

STAFF không thấy nút tạo layout, sửa sức chứa hoặc duyệt. MANAGER quản lý sức chứa và duyệt trong kho được cấp. ADMIN quản lý layout và hồ sơ lưu trữ. Giao diện ẩn nút để dễ dùng; backend vẫn kiểm quyền nếu gọi API trực tiếp.

## Nhập hoặc xuất có phân bổ

Lập phiếu nhập/xuất như trước. Trong **Chờ phê duyệt**, mở **Phân bổ vị trí**. Với mỗi dòng hàng, chọn **Điền đề xuất**, hoặc nhập các mã ô và số lượng. Có thể chia một dòng qua nhiều ô, nhưng tổng phải đúng bằng số lượng của dòng đó.

Ví dụ phiếu nhập100 chiếc có thể phân bổ60 vào ô thứ nhất và40 vào ô thứ hai. Lưu phân bổ chỉ lưu kế hoạch. Khi người có quyền bấm **Duyệt**, cùng một transaction sẽ cập nhật tổng kho, giá vốn, tồn ô, hai loại ledger và audit. Nếu một ô thiếu sức chứa hoặc một dòng xuất vượt tồn, toàn bộ phiếu thất bại; không có phiếu được ghi một nửa. Duyệt lại cùng một phiếu đã duyệt không cộng hoặc trừ thêm hàng.

Phiếu lịch sử trước cutover giữ nguyên, không được gán ô bịa. Phiếu cũ chưa duyệt cần bổ sung phân bổ trước khi duyệt trên kho đã bật vị trí.

## Di chuyển trong cùng kho

Từ một ô đang chứa hàng, bấm **Di chuyển SP001**, chọn ô đích và số lượng. Có thể thêm nhiều dòng. Xem trước rồi xác nhận tạo phiếu nháp; gửi duyệt là thao tác riêng. STAFF chỉ sửa hoặc từ chối nháp của chính mình. MANAGER/ADMIN có quyền kho mới được duyệt.

Khi duyệt, ô nguồn giảm và ô đích tăng trong cùng transaction. Tổng kho, giá vốn và báo cáo nhập/xuất của kho không đổi. Lịch sử vị trí có một dòng chuyển đi và một dòng nhận chuyển, tổng có dấu bằng0. Chức năng này **chỉ di chuyển giữa các ô của cùng một kho**. Chuyển hàng giữa hai kho chưa có.

## Kiểm kê một ô

Bấm **Kiểm kê ô này** rồi xác nhận bắt đầu. Backend chốt số kỳ vọng và phiên bản tồn ngay lúc bắt đầu, trước khi bạn nhập số thực đếm. Nhập số thực tế, thêm mã bất ngờ tìm thấy nếu cần, xem trước và lưu. Số chênh lệch bằng thực đếm trừ kỳ vọng.

Gửi phiếu rồi người có quyền **Xem xét** để lưu nhận xét trạng thái/audit. Nếu tồn đã thay đổi trong lúc đếm, kể cả tăng rồi giảm về cùng số cũ, backend phát hiện snapshot cũ và từ chối xem xét. Lập kiểm kê mới để đếm lại. Xem xét kiểm kê **không tự sửa tồn hoặc giá vốn**; quy trình điều chỉnh tài chính chưa được triển khai.

## Đọc sức chứa và đề xuất

Sức chứa đã dùng = tổng `quantity × capacity_units_per_item`. Các mã có đơn vị sức chứa khác nhau. Còn trống = sức chứa tối đa trừ đã dùng. Tỷ lệ sử dụng sức chứa = đã dùng / tối đa ×100%; mẫu số0 trả trạng thái không xác định thay vì Infinity. Ô sức chứa0 không nhận hàng.

Tỷ lệ ô có hàng = số ô có hàng / số ô đang hoạt động ×100%. Nó khác tỷ lệ sử dụng sức chứa: nhiều ô có ít hàng có thể tạo occupancy cao nhưng utilization thấp. Ngừng khu/dãy/kệ làm các ô bên dưới không còn dùng được dù cờ hoạt động riêng của ô vẫn bật.

Putaway ưu tiên khu phù hợp, ô đã chứa cùng mã, thứ tự tiếp cận rồi mã ô ổn định; vẫn phải qua điều kiện class, hàng dễ vỡ và sức chứa. Picking ưu tiên ô có nhiều hàng để giảm số ô cần lấy, rồi thứ tự tiếp cận/mã ô. Chưa có lô, FIFO hoặc FEFO. Nếu không đủ hàng/sức chứa, kết quả ghi rõ thiếu bao nhiêu, không giả một kế hoạch đủ.

Tab tối ưu đưa ra đề xuất gom cùng mã, đưa về khu ưu tiên hoặc cải thiện lối lấy hàng cho nhóm xuất nhiều theo lịch sử. Mỗi đề xuất có lượng chuyển, sức chứa dùng/còn sau và mục tiêu cải thiện. Các ô trong một bộ đề xuất không bị dùng lặp để tránh cộng dồn khả năng trống. Đề xuất không tự thực hiện, không dự báo nhu cầu và không khẳng định tối ưu toàn cục.

## Agent và Graph RAG

Có thể hỏi “SP001 ở đâu WH001”, “bin trống WH001”, “sức chứa WH001”, “putaway SP001 5 WH001” hoặc “picking SP001 5 WH001”. Kết quả danh sách hiển thị bảng từ dữ liệu PostgreSQL đã lọc quyền. Mã ô không tồn tại trả lỗi, không đổi thành truy vấn toàn kho. Thiếu kho/mã/số lượng thì hỏi làm rõ.

Registry có16 công cụ chỉ đọc; `get_storage` là công cụ có kiểu với chín thao tác đóng: layout, location, find_product, available, utilization, putaway, picking, transfers và optimization. Nó gọi lại dịch vụ có kiểm quyền, không có SQL tùy ý hoặc route ghi. Giới hạn chung20 dòng áp dụng cho tổng các tập con; phần bị bỏ theo budget được đánh dấu, không được trình bày như danh sách đầy đủ. Kế hoạch bị cắt phải tạo lại trong form trước khi xác nhận.

Qwen chạy local để diễn giải và có thể phân loại ý định trong enum giới hạn khi bộ nhận diện cần hỗ trợ. Qwen không quyết định role, warehouse UUID hoặc tham số ghi. Với phiếu nhập/xuất thông thường, chat có nhánh chuẩn bị, hỏi thông tin thiếu và xác nhận riêng qua API; duyệt/từ chối phải có quyền hiện hành. Với **di chuyển vị trí**, Agent chỉ đọc và chuẩn bị gợi ý, thao tác ghi dùng form xác nhận, không tự duyệt qua tool.

Graph RAG hiện là đồ thị **tham chiếu giữa các entry tri thức được duyệt**, không phải toàn bộ graph thực thể nghiệp vụ. Entry được lọc theo role/ngày/authority trước khi duyệt cạnh. Văn bản chia theo Unicode, tối đa320 ký tự/đoạn, chồng40 ký tự; duyệt tối đa một cạnh. BM25 xếp hạng lại cùng ưu tiên nguồn/cạnh và tie-break ổn định. Trả tối đa năm đoạn; Agent dùng context retrieval tối đa2048 byte, có ID/version/hash nguồn/điểm/khoảng cách để review.

Đây là rerank xác định, **không có learned reranker, embeddings hoặc vector database**. Không thêm dependency/model mới. RAG giúp chọn nguồn; nó không bảo đảm model nhỏ hiểu đúng mọi câu. Các lần chạy thật vẫn có lời giải thích chung chung hoặc nhắc khái niệm không có trong nguồn. Những lỗi ngữ nghĩa đó được ghi là hạn chế; bảng số liệu backend vẫn tách riêng. Không biến fallback thành model PASS hoặc mở planner tự do.

## Các bảng và đường đi trong code

```mermaid
flowchart TD
  UI[React / Tauri] --> API[Axum: Actor + scope + ownership]
  API --> Alloc[location_ops: allocation / transfer / stocktake]
  API --> Read[locations: map / capacity / recommendations]
  Alloc --> Tx[SQL transaction + locks]
  Tx --> Old[inventory + stock_movements + WAC]
  Tx --> Physical[inventory_locations + location_movements]
  Tx --> Audit[audit_logs]
  Agent[Agent typed get_storage] --> Read
  KB[Approved Knowledge] --> Graph[Unicode chunks + one-hop references + BM25]
  Graph --> Qwen[Qwen local: explanation only]
```

| Nhóm | Bảng mới / ý nghĩa |
|---|---|
| Thiết lập | `location_setup`: cutover, batch, scenario/hash và ready |
| Sơ đồ | `warehouse_zones`, `warehouse_aisles`, `warehouse_racks`, `warehouse_locations` |
| Điều kiện lưu trữ | `product_storage_profiles`: preferred zone, class, units, fragile, demand group |
| Tồn và phân bổ | `inventory_locations`, `transaction_item_allocations` |
| Di chuyển | `location_transfers`, `location_transfer_items` |
| Ledger vật lý | `location_movements`: OPENING/IN/OUT/TRANSFER_IN/TRANSFER_OUT, sequence, thời gian vật lý |
| Kiểm kê | `location_stocktakes`, `location_stocktake_items`: snapshot, thực đếm, difference và review |

`location_capacity` là view; không lưu số đã dùng do frontend tính. Xem [từ điển lấy từ catalog thật](LOCATION_DATABASE_DICTIONARY.md), [OpenAPI](../architecture/openapi.json) và [SQL mẫu đã chạy](location-readonly.sql).

| Source | Trách nhiệm |
|---|---|
| `services/backend/migrations/0002_locations.sql` | 13 bảng, capacity, FK/constraints/invariants |
| `0003_location_posting.sql` | Bọc posting cũ, atomic location posting/transfer/review |
| `0004_location_integrity.sql` | Ledger reconciliation, event provenance, hardened search_path |
| `0005_stocktake_snapshot.sql` | Snapshot cố định lúc bắt đầu, yêu cầu ghi đủ thực đếm |
| `0006_location_identifiers.sql` | Giữ identity/codes ổn định |
| `0007_location_fk_locking.sql` | Bin lock tương thích FK readers; tránh draft-vs-approval deadlock |
| `location_seed.rs` + `datasets/locations-v1.json` | Versioned layout và opening từ tồn hiện hữu |
| `locations.rs`, `location_ops.rs` | Read/proposal và mutation riêng, typed DTOs |
| `agent/storage.rs`, `knowledge_graph.rs` | Tool chỉ đọc, Graph retrieval/rerank |
| `StorageView`, `StorageAllocation`, `StorageTransferEditor`, `StorageSetup`, `StorageCharts` | Giao diện, preview/confirm, bộ lọc có cancellation |

## Database, SQLTools và cổng

Database là PostgreSQL trong Docker, không phải file `.db` nằm trong VS Code. Kết nối **AI-IMS historical (read only)** ở15435 vẫn đọc database0.2.5 và không có bảng vị trí. Kết nối mới **TechSupply 0.3 candidate (read only)** ở15432 đọc `ai_ims_location_v030_ui_20261205`, user `ai_ims_location_inspector`. Mở folder dự án → SQLTools → Refresh Connections → Connect, tự nhập mật khẩu từ file local. Mật khẩu không lưu trong workspace settings.

Inspector mới chỉ SELECT23 bảng nghiệp vụ và view capacity; không đọc users/sessions/audit, không ghi hay gọi hàm posting. Không sửa quyền inspector lịch sử. Kiểm tra SCRAM/quyền bằng CLI đã chạy; đăng nhập/kết nối SQLTools GUI mới cần người dùng thực hiện, chưa được suy là PASS từ CLI.

## Chạy lại kiểm tra

Các lệnh từ root, dùng namespace test/clone đã có trên máy này:

```powershell
python tests/location_schema.py
python tests/location_validation.py
python tests/run_location_checks.py test
python tests/run_location_checks.py clippy
python tests/location_candidate.py build
python tests/location_candidate.py start
npx --prefix apps/desktop playwright test --config apps/desktop/playwright.location.config.ts
python tests/location_benchmark.py
python tests/location_native.py
```

Với Playwright, cách đã chạy thực tế là vào `apps/desktop` rồi `npx playwright test --config playwright.location.config.ts`. Không chạy các config dùng5173 cùng lúc. SQLx tạo DB riêng cho từng function; không reset golden volume. Benchmark tạo tám phiếu chuyển có nhãn trong UI clone và giữ lại evidence, không đụng dữ liệu operational.

## Migration, cutover và rollback

Migration0001 giữ nguyên checksum. Migrations0002–0007 là additive và đã chạy trên clone. Opening lấy đúng tồn hiện hữu tại cutover, không tạo stock movement nghiệp vụ giả và không tự suy lịch sử vị trí trước cutover. Bản sao baseline:500 mã,20.291 phiếu,101.440 dòng,101.438 ledger movements,123.802 units, giá trị178363014310.355307 VND. Independent SQL đã đối chiếu mọi warehouse/SKU, capacity và hash.

Trong lúc làm, operational tiếp tục phát sinh dữ liệu:20.293 phiếu/101.441 movements/123.814 units ở lần đọc gần nhất; nguồn tạo hai phiếu mới chưa xác minh. Không khôi phục bản sao cũ đè dữ liệu đó. Muốn cutover thật phải chốt ghi, backup mới, clone mới, migrate/seed/đối soát rồi mới đổi runtime/app; quy trình cutover operational này **chưa thực hiện**.

Backup private đã được restore vào tên clone mới, kiểm tra hash; migration lỗi có kiểm soát rollback DDL, sau đó migrate đủ bảy bản và opening hai lần không duplicate. Không có down-migration phá bảng. Trong giai đoạn hiện tại chỉ dừng candidate để quay về app/runtime0.2.5 còn nguyên. Khi đã có giao dịch trên schema mới, không tự downgrade hay restore đè.

Không có commit/push/deployment mới trong phase0.3. Xem [ma trận nghiệm thu](../testing/LOCATION_TEST_MATRIX.md), [kết quả dữ liệu](../testing/LOCATION_DATA_QUALITY_REPORT.md), [hiệu năng](../testing/LOCATION_PERFORMANCE_REPORT.md) và [bàn giao hiện tại](../testing/LOCATION_V030_REPORT.md).
