# MASTER IMPLEMENTATION PROMPT
## TechSupply v0.3.0 — Warehouse Location Management & Storage Optimization

Repository: https://github.com/Cmi5124/BTL_DACNCNPM

Reference baseline: TechSupply v0.2.4 — commit 8260c54.

Execution mode: IMPLEMENT + TEST + REVIEW.

Git permission: NONE, trừ khi Owner cấp quyền riêng.

---

# 1. MISSION

Tiếp tục phát triển TechSupply hiện tại bằng cách bổ sung Warehouse Location Management.

Chuyển từ mô hình chỉ quản lý số lượng hàng hóa tại từng kho sang mô hình quản lý chi tiết vị trí vật lý của từng sản phẩm.

Hệ thống phải trả lời được:

- Sản phẩm đang nằm ở kho nào?
- Nằm tại khu vực, dãy, kệ, tầng và ô chứa nào?
- Mỗi vị trí đang chứa bao nhiêu sản phẩm?
- Vị trí nào còn trống?
- Vị trí nào sắp đầy hoặc đã đầy?
- Sản phẩm nào đang nằm sai khu vực quy định?
- Nên lưu trữ hàng nhập tại vị trí nào?
- Nên lấy hàng từ những vị trí nào khi xuất kho?
- Làm thế nào để di chuyển và sắp xếp lại hàng hóa mà không làm sai lệch tồn kho?

Phải triển khai đầy đủ backend, database, frontend, synthetic dataset, Agent integration, Knowledge Base, automated testing và Developer Documentation thuộc phạm vi nhiệm vụ.

Không chỉ tạo giao diện minh họa.

---

# 2. ENGINEERING STANDARD

Đọc quy chuẩn hiện hành:

https://raw.githubusercontent.com/Cmi5124/promt-it-ai-agent/main/PROMT-IT-AI-AGENT.md

Đọc AGENTS.md và các tài liệu hiện có, đặc biệt:

- docs/PROMPT_CHATGPT_WEB.md
- docs/HANDOFF_CODEX_CHATGPT.md
- docs/FINAL_DELIVERY_REPORT.md
- DEV_DOC.md
- README.md
- README_DATABASE.md
- ARCHITECTURE.md
- DECISIONS.md
- KNOWN_ISSUES.md
- CHANGELOG.md
- Database migrations.
- Test matrices và evaluation reports.

Xác minh các file thực sự tồn tại trước khi sử dụng.

Áp dụng quy trình:

SPEC → PLAN → IMPLEMENT → RUN → VERIFY → DEBUG → REGRESSION → REVIEW → RELEASE ASSESSMENT.

Phân loại kết luận:

- VERIFIED.
- INFERRED.
- ASSUMED.
- NOT_VERIFIED.

Phân loại test:

- PASS.
- FAIL.
- BLOCKED.
- NOT_RUN.
- NOT_VERIFIED.

Không báo PASS nếu chưa chạy test.

---

# 3. AUTHORIZATION AND SCOPE

Owner cấp quyền triển khai:

- Warehouse location management.
- Additive PostgreSQL migrations.
- Inventory allocation theo vị trí.
- Internal location transfers.
- Location-level stocktake.
- Storage capacity management.
- Putaway recommendations.
- Picking recommendations.
- Warehouse visualization.
- Location analytics.
- Synthetic location dataset.
- Location-related Knowledge Base và Agent tools.
- RBAC cho các chức năng mới.
- Testing, debugging, benchmark và documentation.
- Build và kiểm thử Desktop Application.

Không cấp quyền:

- Xóa database hiện tại.
- Xóa hoặc ghi đè historical dataset.
- Sửa lịch sử giao dịch đã POSTED.
- Sửa migration cũ đã được áp dụng.
- Thay đổi giá vốn hoặc tổng tồn kho chỉ để phù hợp dữ liệu vị trí mới.
- Thay model Qwen3.5-0.8B.
- Bật model-assisted planning chưa đạt capability gate.
- Sử dụng external inference API.
- Thay đổi kiến trúc hoặc technology stack.
- Tự động mở rộng Agent thành write-enabled autonomous Agent.
- Tự commit, push, merge, reset, rebase hoặc deploy.
- Nới lỏng permission enforcement.
- Ghi credential lên GitHub.

Thay đổi nghiệp vụ ảnh hưởng trực tiếp tới số lượng tồn kho, giá vốn, lịch sử tài chính hoặc authorization ngoài specification này cần Owner phê duyệt riêng.

---

# 4. BASELINE INSPECTION

Trước implementation:

1. Xác định workspace root, branch, HEAD và worktree.
2. Kiểm tra thay đổi chưa commit của Owner.
3. Đọc database schema hiện tại.
4. Đọc inventory posting logic.
5. Đọc stock transaction lifecycle.
6. Đọc stock movement ledger.
7. Đọc authentication và authorization.
8. Đọc master data management.
9. Đọc historical seed generator.
10. Đọc Analytics Service.
11. Đọc AI Agent tool registry.
12. Đọc Knowledge Base và evaluation framework.
13. Đọc frontend navigation, forms, tables và API client.
14. Đọc toàn bộ tests liên quan.
15. Xác định baseline database counts và integrity.
16. Lập impact assessment, migration plan, rollback plan và test matrix.

Baseline schema đã được ChatGPT Web quan sát tại commit 8260c54:

- warehouses: quản lý kho.
- products: quản lý SKU.
- inventory: primary key warehouse_id + product_id.
- stock_transaction_items: một SKU duy nhất trên mỗi phiếu.
- stock_movements: một movement cho mỗi posted transaction item.

Phải xác minh lại source local.

Không giả định repository local giống hoàn toàn commit tham chiếu.

Không thay đổi unique constraint của stock_transaction_items chỉ để hỗ trợ một SKU nằm ở nhiều vị trí. Sử dụng tầng allocation riêng nếu phù hợp.

---

# 5. BUSINESS SCENARIO

TechSupply Việt Nam có hai kho:

- WH001 — Kho Hà Nội.
- WH002 — Kho Hồ Chí Minh.

Giữ nguyên:

- 500 SKU.
- 8 danh mục.
- 20 nhà cung cấp.
- 8 tài khoản demo.
- 3 roles.
- Dataset lịch sử từ 01/12/2023 đến 30/11/2026.
- 20.287 phiếu.
- 101.435 transaction items.

Các số lượng trên là baseline mục tiêu của historical dataset đã xây dựng trước đó; cần đối chiếu actual database trước khi nâng cấp.

Doanh nghiệp giả định có nhu cầu tổ chức hàng hóa theo vị trí vật lý nhằm:

1. Giảm thời gian tìm hàng.
2. Hạn chế lưu trữ sai vị trí.
3. Kiểm soát sức chứa.
4. Tăng hiệu quả nhập hàng.
5. Tăng hiệu quả lấy hàng.
6. Tối ưu bố trí hàng bán chạy.
7. Hỗ trợ kiểm kê theo vị trí.
8. Theo dõi lịch sử di chuyển nội bộ.

Toàn bộ layout và dữ liệu phát sinh mới là synthetic business data, không phải dữ liệu doanh nghiệp thực tế.

---

# 6. WAREHOUSE PHYSICAL STRUCTURE

Cấu trúc phân cấp:

Warehouse → Zone → Aisle → Rack → Tier → Bin.

## 6.1. Warehouse scale

| Entity | Per warehouse | Total |
|---|---:|---:|
| Warehouse | 1 | 2 |
| Zone | 8 | 16 |
| Aisle per zone | 4 | — |
| Total aisles | 32 | 64 |
| Rack per aisle | 5 | — |
| Total racks | 160 | 320 |
| Tier per rack | 4 | — |
| Total tiers | 640 | 1.280 |
| Bin per tier | 4 | — |
| Physical locations | 2.560 | 5.120 |

Đây là cấu trúc giả định bắt buộc của dataset layout ban đầu, trừ khi phát hiện constraint không tương thích cần Owner quyết định.

## 6.2. Zone classification

| Zone | Preferred category |
|---|---|
| A | Linh kiện máy tính |
| B | Phụ kiện |
| C | Thiết bị lưu trữ |
| D | Màn hình |
| E | Thiết bị mạng |
| F | Thiết bị âm thanh |
| G | Thiết bị văn phòng |
| H | Thiết bị nguồn điện |

Xác minh category names và IDs thực tế.

Không hardcode category database IDs.

Sử dụng mapping có cấu hình và version.

Preferred category là quy tắc sắp xếp mặc định.

Không mặc định mọi trường hợp khác danh mục đều bị cấm. Cho phép overflow location phù hợp khi có lý do và hiển thị cảnh báo.

Phân biệt:

- Hard storage constraints.
- Soft storage preferences.

---

# 7. LOCATION IDENTIFIER STANDARD

Location Code format:

    WH001-A-01-R02-T03-B04

Trong đó:

- WH001: Warehouse code.
- A: Zone.
- 01: Aisle.
- R02: Rack.
- T03: Tier.
- B04: Bin.

Yêu cầu:

- Location Code duy nhất.
- Có stable internal identifier.
- Có warehouse association.
- Có parent hierarchy hợp lệ.
- Không duplicate vị trí.
- Có trạng thái hoạt động.
- Không xóa vị trí làm mất historical reference.
- Không tái sử dụng code đã nghỉ hoạt động theo cách gây nhầm lịch sử.
- Có quy tắc natural sorting.

Ví dụ natural sorting:

    R01
    R02
    R03
    R10

Không sắp xếp R10 trước R2 do sử dụng lexical sorting thiếu chuẩn hóa.

Mã SKU và Location Code là hai loại identifier khác nhau.

Không sử dụng tên sản phẩm làm primary location identifier.

---

# 8. PRODUCT STORAGE PROFILE

Bổ sung storage profile cho sản phẩm nếu cần.

Các thuộc tính đề xuất:

- product_id.
- preferred_zone.
- storage_class.
- dimensions nếu có.
- unit_weight.
- unit_volume.
- capacity_units_per_item.
- handling_requirements.
- demand_group.
- preferred_location nếu có.

Các thông số kích thước, khối lượng, thể tích phải được đánh dấu synthetic nếu được sinh từ scenario.

Không tuyên bố đó là thông số sản phẩm thực tế.

Storage classes đề xuất:

- SMALL.
- MEDIUM.
- LARGE.
- FRAGILE.
- STANDARD.

Một số sản phẩm có thể có handling flags riêng như FRAGILE.

Không tự bổ sung tiêu chuẩn an toàn vật liệu nguy hiểm khi bài toán không có loại hàng hóa đó.

## 8.1. Capacity model

Không sử dụng một đơn vị sức chứa vật lý giống nhau cho mọi SKU nếu kích thước sản phẩm khác nhau.

Trong MVP, ưu tiên deterministic capacity units:

Used capacity = Sum(quantity × capacity_units_per_item).

Remaining capacity = Maximum capacity − Used capacity.

Utilization = Used capacity / Maximum capacity × 100%.

Capacity units là đơn vị mô phỏng nội bộ, không phải mét khối thực nếu không có dữ liệu kích thước đã xác minh.

Mỗi bin phải có:

- Maximum capacity.
- Allowed storage class hoặc constraints.
- Current used capacity.
- Remaining capacity.
- Utilization percentage.

Không cho phép lượng hàng thực tế vượt hard capacity.

Mọi phép tính phải thực hiện bằng kiểu dữ liệu phù hợp, không overflow.

Nếu capacity bằng 0, vị trí không được sử dụng để chứa hàng.

Không âm thầm tăng capacity để làm dataset validation PASS.

---

# 9. DATABASE ARCHITECTURE

Bảo toàn bảng inventory hiện tại làm warehouse-level aggregate.

Bổ sung location-level storage bên dưới.

Các bảng đề xuất:

| Table | Responsibility |
|---|---|
| warehouse_zones | Khu vực |
| warehouse_aisles | Dãy hàng |
| warehouse_racks | Kệ hàng |
| warehouse_locations | Tầng và ô chứa |
| product_storage_profiles | Thuộc tính lưu trữ sản phẩm |
| inventory_locations | Tồn kho theo SKU và vị trí |
| transaction_item_allocations | Phân bổ từng transaction item xuống vị trí |
| location_transfers | Phiếu di chuyển nội bộ |
| location_transfer_items | Chi tiết di chuyển |
| location_movements | Ledger biến động vị trí |
| location_stocktakes | Phiếu kiểm kê vị trí |
| location_stocktake_items | Kết quả kiểm kê |

Đây là logical schema đề xuất.

Có thể gộp bảng hierarchy nếu đơn giản hơn mà vẫn bảo đảm constraints, API contract và truy vấn.

Không tự thêm bảng không phục vụ chức năng.

Yêu cầu:

- Primary keys.
- Foreign keys.
- Unique constraints.
- CHECK constraints.
- NOT NULL constraints.
- Appropriate indexes.
- Warehouse consistency.
- Non-negative quantities.
- Positive allocation quantities.
- Unique movement identity.
- Immutable posted movement history.
- Valid state transitions.
- Auditability.

Sử dụng additive migration mới.

Không chỉnh sửa migration 0001 đã áp dụng.

Nếu phát hiện migration/schema mới hơn trong local workspace, tiếp tục theo migration sequence thực tế.

---

# 10. INVENTORY INVARIANTS

Đây là yêu cầu quan trọng nhất.

Với từng warehouse và SKU:

Warehouse quantity = Sum(quantity tại tất cả các location thuộc warehouse đó).

Ví dụ:

- WH001 / SP001 tổng tồn: 200.
- Bin A: 120.
- Bin B: 80.
- Tổng location quantity: 200.

Không được xảy ra:

- Warehouse quantity khác location quantity.
- Location quantity âm.
- Cùng một lượng hàng bị tính ở nhiều vị trí.
- Location thuộc WH001 nhưng inventory record tham chiếu WH002.
- Di chuyển nội bộ làm tăng hoặc giảm tổng tồn.
- Di chuyển nội bộ làm thay đổi moving weighted average cost.
- Location movement không có nguồn gốc nghiệp vụ.
- Double posting do retry.
- Partial update giữa warehouse inventory và location inventory.
- Capacity vượt giới hạn do concurrent requests.

Một SKU có thể nằm tại nhiều bins.

Một bin có thể chứa nhiều SKU nếu storage policy và capacity cho phép.

Phải đảm bảo invariant trong transaction nghiệp vụ, không chỉ chạy một reconciliation job để sửa sai sau đó.

---

# 11. MIGRATION AND HISTORICAL DATA PRESERVATION

Dataset cũ đã có ba năm lịch sử giao dịch nhưng không có dữ liệu vị trí vật lý trong giai đoạn đó.

Không bịa rằng từng giao dịch năm 2023–2026 thực sự có Location Code.

## 11.1. Recommended migration strategy

1. Tạo backup hoặc snapshot phù hợp.
2. Ghi baseline row counts.
3. Ghi checksum hoặc canonical business data hash phù hợp.
4. Tạo database clone hoặc isolated upgrade environment.
5. Áp dụng additive migrations.
6. Sinh warehouse layout.
7. Sinh product storage profiles.
8. Đọc actual current inventory.
9. Phân bổ số lượng tồn kho hiện tại xuống các bins.
10. Ghi opening location allocation ledger.
11. Đối soát warehouse inventory và location inventory.
12. Kiểm tra capacity và permissions.
13. Chạy regression.
14. Chỉ đánh dấu migration READY khi tất cả mandatory invariants đạt.

Opening location allocation phải có cutover timestamp rõ ràng.

Không tạo stock-in transactions mới chỉ để phân bổ hàng đã tồn tại.

Không tính opening location allocation thành giao dịch nhập kho trong Dashboard lịch sử.

Không thay đổi warehouse-level average cost.

## 11.2. Historical location simulation

Nếu cần dữ liệu vị trí lịch sử ba năm để trình diễn, chỉ triển khai dưới dạng synthetic reconstruction trong dataset độc lập hoặc logical namespace được phân biệt rõ.

Không ghi đè historical ledger đã được xác minh.

Không tuyên bố reconstructed locations là historical ground truth.

Ưu tiên bảo toàn dataset hiện tại hơn việc cố tạo đủ lịch sử vị trí.

## 11.3. Existing draft transactions

Xử lý phiếu DRAFT/PENDING tồn tại trước migration:

- Giữ nguyên phiếu.
- Cho phép bổ sung allocation hợp lệ trước khi POSTED.
- Không tự ghi sổ.
- Không tự thay đổi quantity.
- Không bỏ qua location validation.

Phiếu POSTED trước cutover vẫn xem được với semantics lịch sử cũ.

---

# 12. SYNTHETIC LOCATION DATASET

Tạo đủ 5.120 physical locations theo layout specification.

Không phân bổ sản phẩm ngẫu nhiên một cách uniform.

Dataset phải có biến thiên theo:

1. Kho hàng.
2. Zone.
3. Aisle.
4. Rack.
5. Tier.
6. Bin capacity.
7. Product category.
8. Product storage class.
9. SKU demand group.
10. Inventory quantity.
11. Location occupancy.
12. Fragmentation.
13. Overflow storage.
14. Internal movement frequency.

## 12.1. Storage distribution

Các nhóm nhu cầu A/B/C hiện có hoặc tương đương:

- A: hàng bán chạy, ưu tiên khu vực dễ lấy.
- B: hàng luân chuyển trung bình.
- C: hàng luân chuyển chậm, ưu tiên vị trí ít ảnh hưởng picking.

Không tự gọi đây là ABC analysis theo giá trị tài chính nếu chỉ phân nhóm theo tần suất.

## 12.2. Physical placement rules

- Hàng bán chạy ưu tiên vị trí dễ tiếp cận.
- SKU cùng danh mục ưu tiên cùng zone.
- Hàng kích thước lớn ưu tiên bin phù hợp.
- Hàng dễ vỡ không đặt vào vị trí vi phạm handling constraints.
- SKU có số lượng lớn được phân bổ nhiều vị trí.
- Một số SKU có primary location và overflow locations.
- Có các vị trí trống.
- Có các vị trí gần đầy.
- Có các vị trí đầy hợp lệ.
- Có các trường hợp category preference mismatch để kiểm thử cảnh báo.
- Không có hard-capacity violation trong valid dataset.

## 12.3. Occupancy targets

Không ép tỷ lệ sử dụng vị trí cố định nếu actual inventory và capacity không cho phép.

Target tham chiếu:

- Physical locations occupied: khoảng 40–75%.
- Có sự khác biệt rõ giữa hai kho và các zone.
- Có đủ nhóm EMPTY, PARTIAL, NEAR_FULL và FULL.

Actual distribution phải được tính từ database.

Không hardcode KPI.

Không tự thêm hàng để đạt occupancy target.

Không tăng tồn kho chỉ để lấp đầy 5.120 locations.

## 12.4. Reproducibility

Sử dụng:

- Fixed random seed.
- Versioned scenario.
- Deterministic location codes.
- Deterministic allocation logic.
- Dataset manifest.
- Independent validation.
- Canonical business data hash.

Báo actual:

- Location count.
- Occupied location count.
- Empty location count.
- Quantity allocated.
- Multi-location SKU count.
- Capacity utilization.
- Distribution by warehouse/zone.
- Maximum utilization.
- Category mismatch count.
- Unallocated quantity.

Mandatory:

Unallocated quantity = 0 khi warehouse được đánh dấu location migration complete.

Nếu actual inventory không thể phân bổ hợp lệ, báo BLOCKED và nguyên nhân.

---

# 13. LOCATION MANAGEMENT FUNCTIONS

| ID | Feature |
|---|---|
| LOC01 | Quản lý cấu trúc kho |
| LOC02 | Tìm vị trí theo SKU |
| LOC03 | Tìm sản phẩm theo Location Code |
| LOC04 | Sắp xếp danh mục và SKU |
| LOC05 | Phân bổ vị trí khi nhập |
| LOC06 | Chọn vị trí lấy hàng khi xuất |
| LOC07 | Di chuyển nội bộ |
| LOC08 | Kiểm tra capacity |
| LOC09 | Kiểm kê theo vị trí |
| LOC10 | Lịch sử location movements |
| LOC11 | Warehouse map |
| LOC12 | Storage analytics |
| LOC13 | Putaway/picking recommendations |
| LOC14 | AI hỗ trợ tra cứu vị trí |

Mỗi chức năng phải có backend thực tế, authorization và automated tests.

Không tạo nút hoặc giao diện giả.

---

# 14. PUTAWAY — INBOUND LOCATION ALLOCATION

Khi tạo phiếu nhập:

1. Chọn warehouse.
2. Chọn SKU.
3. Nhập quantity.
4. Backend truy xuất các location hợp lệ.
5. Tính available capacity.
6. Đề xuất vị trí lưu trữ.
7. Người dùng xem và xác nhận allocation.
8. Cho phép chia một transaction item vào nhiều locations.
9. Submit theo transaction lifecycle hiện có.
10. Khi POSTED, kiểm tra lại capacity và allocation.
11. Cập nhật warehouse inventory.
12. Cập nhật location inventory.
13. Ghi stock movement và location movements.
14. Ghi audit log.
15. Commit atomically.

Allocation quantity sum phải bằng transaction item quantity.

Không coi recommendation hoặc draft allocation là tồn kho thực tế.

Không sử dụng stale capacity để ghi sổ.

Draft/PENDING allocation trong MVP không tự động giữ chỗ nếu chưa có reservation mechanism.

Phải ghi rõ điều này trong UI.

## 14.1. Putaway recommendation ranking

Ưu tiên lần lượt:

1. Hard constraints hợp lệ.
2. Cùng warehouse.
3. Location đang hoạt động.
4. Preferred zone.
5. Existing SKU location.
6. Available capacity.
7. Demand group và khả năng tiếp cận.
8. Giảm fragmentation.
9. Stable location code tie-breaker.

Có thể sử dụng deterministic ranking hoặc weighted scoring.

Nếu dùng weighted scoring, lưu weight configuration và giải thích từng score.

Không gọi rule-based recommendation là ML prediction.

---

# 15. PICKING — OUTBOUND LOCATION ALLOCATION

Khi tạo phiếu xuất:

1. Chọn warehouse và SKU.
2. Nhập quantity cần xuất.
3. Backend xác định location stock khả dụng.
4. Đề xuất danh sách vị trí lấy hàng.
5. Cho phép chia quantity qua nhiều bins.
6. Người dùng xác nhận.
7. Submit phiếu.
8. Người có quyền phê duyệt.
9. Lock các inventory/location records liên quan.
10. Kiểm tra lại quantity khả dụng.
11. Ghi warehouse outbound.
12. Ghi location outbound.
13. Ghi ledger và audit.
14. Commit atomically.

Không lấy hàng từ warehouse khác.

Không lấy vượt tồn tại từng location.

Không cho phép tổng allocations thiếu hoặc vượt quantity của transaction item.

Nếu location stock thay đổi sau khi tạo phiếu, backend từ chối posting không còn hợp lệ và yêu cầu phân bổ lại.

## 15.1. Picking strategy

Baseline deterministic:

- Ưu tiên location hợp lệ.
- Giảm số location phải đi qua.
- Ưu tiên vị trí dễ tiếp cận.
- Ưu tiên giải phóng location gần hết hàng khi phù hợp.
- Stable tie-breaker theo Location Code.

Không tuyên bố FIFO hoặc FEFO nếu chưa có lot/batch/expiry tracking đủ để thực thi đúng.

Không bổ sung serial number, batch tracking hoặc expiry management ngoài phạm vi hiện tại.

---

# 16. INTERNAL LOCATION TRANSFER

Cho phép di chuyển hàng giữa hai vị trí trong cùng warehouse.

Ví dụ:

- SKU: SP001.
- From: WH001-A-01-R01-T01-B01.
- To: WH001-A-01-R01-T01-B02.
- Quantity: 40.

Trước:

- Source quantity: 120.
- Destination quantity: 80.
- Warehouse quantity: 200.

Sau:

- Source quantity: 80.
- Destination quantity: 120.
- Warehouse quantity: 200.

Warehouse average cost không thay đổi.

## 16.1. Transfer lifecycle

- DRAFT.
- PENDING.
- POSTED.
- CANCELLED.

State transitions phù hợp transaction policy hiện có.

STAFF có thể tạo và gửi yêu cầu.

ADMIN/MANAGER đúng warehouse có thể phê duyệt.

POSTED transfers bất biến.

## 16.2. Transfer validation

- Source và destination phải khác nhau.
- Hai location cùng warehouse.
- Actor có warehouse permission.
- Source đủ tồn.
- Destination đủ capacity.
- Storage constraints hợp lệ.
- Quantity dương.
- Không duplicate posting.
- Không transfer tới inactive location.

## 16.3. Atomic execution

Thực hiện trong PostgreSQL transaction:

- Lock transfer.
- Validate state.
- Lock warehouse-level và location records cần thiết theo thứ tự nhất quán.
- Revalidate permission và capacity.
- Decrease source quantity.
- Increase destination quantity.
- Ghi hai location movements đối ứng.
- Ghi audit log.
- Mark POSTED.
- Commit.

Không tạo warehouse stock-in/out giả cho internal location transfer.

Không làm tăng thống kê nhập/xuất của Dashboard chỉ vì di chuyển hàng trong kho.

Cross-warehouse transfer không thuộc scope.

---

# 17. LOCATION STOCKTAKE

Bổ sung kiểm kê từng vị trí.

Mỗi stocktake record gồm:

- Warehouse.
- Location.
- SKU.
- Expected quantity.
- Counted quantity.
- Difference.
- Counter.
- Counted timestamp.
- Notes.
- Review status.

Difference = Counted quantity − Expected quantity.

STAFF có thể lập kết quả kiểm kê.

MANAGER/ADMIN có thể xem xét và phê duyệt kết quả kiểm kê trong phạm vi được cấp.

Kiểm kê phải lưu snapshot hoặc version phù hợp để phát hiện hàng hóa đã thay đổi trong lúc kiểm đếm.

Không tự cập nhật quantity khi người dùng chỉ nhập counted quantity.

Trong phạm vi lần nâng cấp này, stocktake approval xác nhận kết quả và discrepancy, không tự điều chỉnh tồn kho tài chính.

Stock adjustment/reversal workflow chỉ triển khai nếu đã tồn tại, đã được cấp quyền và có đầy đủ atomic posting, valuation và regression tests.

Nếu chưa có, ghi discrepancy resolution là backlog, không tạo nút điều chỉnh giả.

---

# 18. STORAGE OPTIMIZATION ENGINE

Xây dựng một deterministic storage recommendation engine.

Mục tiêu:

- Giảm fragmentation.
- Giảm số bin cần lấy hàng.
- Tận dụng vị trí còn trống.
- Ưu tiên category grouping.
- Cải thiện access priority cho SKU bán chạy.
- Phát hiện placement không phù hợp.

## 18.1. Metrics

- Occupied location count.
- Empty location count.
- Utilization percentage.
- Total available capacity.
- Near-full locations.
- Full locations.
- Locations per SKU.
- Fragmented SKU count.
- Category preference mismatch.
- Average picking locations per request.
- Internal transfer count.
- Location turnover frequency.

Không đánh đồng location occupancy với capacity utilization.

Không gọi picking efficiency là thời gian đi bộ thực tế nếu chưa có physical distance model.

## 18.2. Optimization recommendations

Engine được phép tạo recommendations:

- Consolidate cùng SKU về ít locations hơn.
- Move fast-moving SKU tới vị trí ưu tiên.
- Move product về preferred zone.
- Giải phóng bin chứa ít hàng.
- Phân bổ hàng nhập mới phù hợp capacity.

Recommendations không được tự ghi vào inventory.

Mọi di chuyển thực tế phải đi qua transfer workflow và authorization.

Đánh giá recommendation quality bằng deterministic objective:

- Số location sử dụng trước/sau.
- Số category mismatches trước/sau.
- Số picking locations trước/sau.
- Capacity violations.
- Estimated transfer workload.

Không thực hiện transfer nếu lợi ích không rõ hoặc vi phạm constraints.

Không bổ sung MILP, Genetic Algorithm, RL hoặc external optimization framework nếu chưa có bằng chứng cần thiết.

Ưu tiên greedy/best-fit và deterministic ranking trong MVP.

---

# 19. FRONTEND AND WAREHOUSE VISUALIZATION

Giữ nguyên Tauri 2, React, TypeScript và ECharts hiện tại.

Bổ sung module quản lý vị trí kho.

Các màn hình đề xuất:

1. Warehouse Layout.
2. Storage Locations.
3. Product Location Lookup.
4. Location Inventory.
5. Internal Transfers.
6. Location Stocktake.
7. Storage Analytics.

Tổ chức dưới một nhóm navigation phù hợp, không tạo sidebar quá dài.

## 19.1. Warehouse map

Xây dựng interactive 2D visualization.

Hierarchy:

Warehouse → Zone → Aisle → Rack → Tier/Bin.

Yêu cầu:

- Chọn kho.
- Xem tổng quan các zones.
- Click zone để xem aisles.
- Click aisle để xem racks.
- Click rack để xem tiers/bins.
- Click bin để xem danh sách SKU.
- Search SKU.
- Search Location Code.
- Highlight location chứa sản phẩm.
- Breadcrumb.
- Back navigation.
- Responsive layout.
- Zoom/pan nếu hữu ích.
- Loading, empty và error states.

Không render toàn bộ 5.120 bins cùng lúc nếu gây visual density hoặc performance issues.

Không thêm 3D engine ngoài scope.

## 19.2. Visual states

- EMPTY: chưa có hàng.
- PARTIAL: có hàng và còn capacity.
- NEAR_FULL: utilization từ 80% đến dưới 100%.
- FULL: utilization bằng 100%.
- INACTIVE: vị trí không hoạt động.

Ngưỡng 80% là business assumption đề xuất, lưu trong configuration hoặc knowledge policy.

Capacity violation là lỗi integrity, không phải trạng thái bình thường.

Màu sắc phải có text label hoặc tooltip tương ứng.

Không chỉ dựa vào màu để truyền đạt trạng thái.

## 19.3. Location details

Hiển thị:

- Full Location Code.
- Warehouse.
- Zone.
- Aisle.
- Rack.
- Tier.
- Bin.
- Capacity.
- Used capacity.
- Available capacity.
- Utilization.
- Storage constraints.
- Product list.
- Quantity per SKU.
- Recent location movements.
- Available actions theo role.

## 19.4. Product lookup

Khi tìm SKU SP001:

Hiển thị tất cả vị trí được phép truy cập chứa SKU này.

Ví dụ:

| Warehouse | Location | SKU | Quantity |
|---|---|---|---:|
| WH001 | WH001-A-01-R01-T01-B01 | SP001 | 120 |
| WH001 | WH001-A-01-R01-T01-B02 | SP001 | 80 |

Tổng tồn được tính từ dữ liệu thực.

Không hardcode các giá trị ví dụ.

---

# 20. STORAGE DASHBOARD

Bổ sung KPI:

- Tổng physical locations.
- Active locations.
- Occupied locations.
- Empty locations.
- Near-full locations.
- Full locations.
- Total storage capacity.
- Used capacity.
- Available capacity.
- Occupancy rate.
- Capacity utilization rate.
- Fragmented SKUs.
- Placement warnings.

Charts:

1. Utilization by warehouse.
2. Utilization by zone.
3. Occupancy state distribution.
4. Top fragmented SKUs.
5. Internal transfers by time.
6. Location movement trends.
7. Category placement distribution.

Tận dụng Adaptive Granularity hiện có.

Không hiển thị quá nhiều time buckets cùng lúc.

Giữ distinction:

- Current storage snapshot.
- Historical location movements kể từ cutover.
- Historical warehouse-level data trước cutover.

Không hiển thị location occupancy lịch sử trước khi có dữ liệu hoặc synthetic reconstruction hợp lệ.

---

# 21. RBAC AND WAREHOUSE AUTHORIZATION

Giữ ba roles hiện có.

Không tự thay đổi quyền của các module cũ ngoài phạm vi nhiệm vụ.

## 21.1. New module permission matrix

| Action | ADMIN | MANAGER | STAFF |
|---|---|---|---|
| View warehouse map | All | Assigned | Assigned |
| View locations | All | Assigned | Assigned |
| Search product locations | All | Assigned | Assigned |
| Create zone/aisle/rack/bin | Allow | Deny | Deny |
| Modify physical layout | Allow | Deny | Deny |
| Deactivate empty location | Allow | Deny | Deny |
| Modify capacity | Allow | Assigned | Deny |
| Read inventory allocation | All | Assigned | Assigned |
| Prepare inbound allocation | Allow | Assigned | Assigned |
| Prepare outbound allocation | Allow | Assigned | Assigned |
| Create location transfer | Allow | Assigned | Assigned |
| Submit own transfer | Allow | Assigned | Own |
| Edit own draft transfer | Allow | Assigned | Own |
| Cancel unposted transfer | Allow | Assigned | Own |
| Approve transfer | Allow | Assigned | Deny |
| Modify posted transfer | Deny | Deny | Deny |
| Create stocktake | Allow | Assigned | Assigned |
| Review stocktake | Allow | Assigned | Deny |
| View storage analytics | All | Assigned | Assigned |
| Use AI location lookup | Allow | Assigned | Assigned |
| Prepare AI recommendation | Allow | Assigned | Assigned |
| Agent autonomously executes transfer | Deny | Deny | Deny |

Assigned nghĩa là warehouse được backend cấp quyền.

## 21.2. Frontend visibility

Kiểm thử riêng:

- Sidebar.
- Menus.
- Buttons.
- Forms.
- Dialogs.
- Select options.
- Warehouse filter.
- Location filter.
- Chart data.
- Tooltip content.
- AI result content.

Không hiển thị nút thao tác mà role/ownership/state không cho phép.

Nếu cần disabled action để giải thích workflow, phải có thông báo lý do phù hợp, không gây hiểu nhầm có quyền thực thi.

Không chỉ ẩn UI rồi coi là authorization.

Backend phải enforce mọi quyền độc lập.

## 21.3. Backend enforcement

Kiểm tra:

- Actor authentication.
- Role.
- Warehouse scope.
- Ownership.
- Location resource scope.
- Transaction state.
- Request arguments.
- Resource consistency.

Không tin warehouse_id, role, actor_id hoặc permission do client/model tự khai báo.

Không rò rỉ warehouse khác qua aggregate counts, recommendations, search results hoặc AI output.

---

# 22. AI AND AGENT INTEGRATION

Giữ nguyên Qwen3.5-0.8B và local llama.cpp.

Giữ deterministic planner hiện tại.

Không bật model-assisted planning khi chưa đạt capability gate.

Bổ sung typed tools hoặc capabilities theo kiến trúc hiện có.

Tên tool đề xuất:

| Tool | Responsibility |
|---|---|
| get_warehouse_layout | Đọc cấu trúc kho |
| get_location_details | Đọc thông tin một location |
| find_product_locations | Tìm SKU trong các vị trí |
| get_location_inventory | Đọc tồn kho theo vị trí |
| get_available_locations | Tìm vị trí còn capacity |
| get_storage_utilization | Phân tích sử dụng không gian |
| get_putaway_recommendations | Đề xuất vị trí nhập |
| get_picking_recommendations | Đề xuất vị trí lấy hàng |
| get_location_transfer_history | Lịch sử di chuyển |
| get_storage_optimization | Đề xuất sắp xếp lại |

Không bắt buộc phải tạo đúng 10 tool riêng nếu existing registry có thể mở rộng contract an toàn và rõ ràng.

## 22.1. Example requests

- Sản phẩm SP001 nằm ở đâu?
- Cho biết các vị trí chứa SP004 tại WH001.
- Kho Hà Nội còn bao nhiêu vị trí trống?
- Khu vực nào sắp đầy?
- Tôi cần xuất 150 sản phẩm SP001 thì lấy ở đâu?
- Đề xuất vị trí nhập thêm 200 bàn phím.
- Những SKU nào đang nằm ở nhiều kệ nhất?
- Có sản phẩm nào đặt sai khu vực ưu tiên không?
- Hãy đề xuất sắp xếp lại kho.
- Chuẩn bị yêu cầu chuyển 40 SP001 từ vị trí A sang vị trí B.

## 22.2. Agent permissions

Agent được phép:

- Read.
- Search.
- Aggregate.
- Analyze.
- Compare.
- Recommend.
- Prepare structured proposals.

Agent không được phép:

- Tự ghi database.
- Tự thay đổi location quantity.
- Tự sửa layout.
- Tự chuyển hàng.
- Tự phê duyệt transfer.
- Tự ghi sổ phiếu nhập/xuất.
- Tự thay đổi role.
- Tự chạy SQL.
- Tự chạy shell.
- Tự truy cập filesystem.

Nếu hỗ trợ chuẩn bị transfer proposal trong chat, chỉ người dùng xác nhận form qua business API mới tạo phiếu.

Reuse confirmation mechanism của tính năng chuẩn bị phiếu nhập/xuất hiện có nếu phù hợp.

Proposal không phải transaction đã được tạo.

## 22.3. Grounding

Mọi số liệu quantity, capacity, location code và warehouse scope phải lấy từ backend.

LLM chỉ diễn giải facts.

Không để model tự tính hoặc tự tạo Location Code không tồn tại.

Unknown location code phải trả invalid resource hoặc insufficient data.

Không fallback thành toàn bộ kho khi người dùng nhập mã vị trí không tồn tại.

---

# 23. KNOWLEDGE BASE EXTENSION

Bổ sung knowledge entries có version và source cho:

- Warehouse.
- Zone.
- Aisle.
- Rack.
- Tier.
- Bin.
- Location Code.
- Storage capacity.
- Occupancy rate.
- Capacity utilization.
- Product storage profile.
- Putaway.
- Picking.
- Internal location transfer.
- Inventory allocation.
- Opening location allocation.
- Stocktake.
- Stock discrepancy.
- Fragmentation.
- Storage optimization.
- Location authorization.
- Synthetic layout assumptions.

Mỗi entry phải phản ánh implementation thực tế.

Không tự học từ user chat.

Không đưa expected evaluation answers vào runtime knowledge.

Kiểm thử knowledge retrieval, conflicting definitions, stale version, role scope và malicious knowledge content.

---

# 24. MANDATORY TEST CASES

Giữ toàn bộ existing test IDs và evaluation cases.

Bổ sung các test sau. Acceptance anchors có thể được ánh xạ vào automated test functions, nhưng phải có evidence tương ứng từng ID.

## 24.1. Warehouse layout

| ID | Input/action | Expected result |
|---|---|---|
| WL01 | Seed hai warehouse layouts | 5.120 physical locations |
| WL02 | Validate hierarchy | Parent-child references hợp lệ |
| WL03 | Duplicate Location Code | Reject |
| WL04 | Invalid parent reference | Reject |
| WL05 | Cross-warehouse hierarchy | Reject |
| WL06 | Natural sorting R02/R10 | Thứ tự chính xác |
| WL07 | Deactivate empty bin | Thành công nếu có quyền |
| WL08 | Deactivate occupied bin | Reject |
| WL09 | Reduce capacity below used capacity | Reject |
| WL10 | Seed lại cùng configuration | Không duplicate |

## 24.2. Allocation and capacity

| ID | Input/action | Expected result |
|---|---|---|
| AL01 | Một SKU tại một bin | Quantity chính xác |
| AL02 | Một SKU tại nhiều bins | Tổng đúng warehouse inventory |
| AL03 | Nhiều SKU trong một bin | Đúng capacity model |
| AL04 | Location quantity bằng 0 | Hợp lệ |
| AL05 | Quantity âm | Reject |
| AL06 | Capacity đúng giới hạn | Allow |
| AL07 | Vượt capacity một đơn vị | Reject |
| AL08 | Capacity bằng 0 | Không được phân bổ hàng |
| AL09 | Unknown SKU | Reject |
| AL10 | Unknown Location Code | Reject |
| AL11 | Inactive location | Reject allocation |
| AL12 | Location thuộc warehouse khác | Reject |
| AL13 | Allocation sum thiếu | Reject |
| AL14 | Allocation sum vượt item quantity | Reject |
| AL15 | Integer overflow hoặc invalid storage profile | Reject an toàn |

## 24.3. Inbound and outbound

| ID | Input/action | Expected result |
|---|---|---|
| IO01 | Nhập 100 vào một location | Hai tầng tồn tăng 100 |
| IO02 | Nhập 100 chia hai locations | Tổng allocation bằng 100 |
| IO03 | Xuất 30 từ một location | Hai tầng tồn giảm 30 |
| IO04 | Xuất từ nhiều locations | Tổng giảm chính xác |
| IO05 | Xuất đúng lượng tồn | Location quantity bằng 0 |
| IO06 | Xuất vượt location quantity | Reject |
| IO07 | Xuất vượt warehouse inventory | Reject |
| IO08 | Phiếu DRAFT/PENDING | Không đổi tồn |
| IO09 | Hủy phiếu chưa post | Không đổi tồn |
| IO10 | Retry cùng posted document | Không double posting |
| IO11 | Một allocation trong phiếu thất bại | Rollback toàn bộ |
| IO12 | Hai inbound requests cạnh tranh capacity | Không vượt capacity |
| IO13 | Hai outbound requests cạnh tranh cùng stock | Không tồn âm |
| IO14 | Capacity thay đổi trước approval | Revalidate và reject nếu không hợp lệ |
| IO15 | Weighted average cost sau inbound | Khớp existing oracle |

## 24.4. Internal transfer

| ID | Input/action | Expected result |
|---|---|---|
| LT01 | Transfer 40 units giữa hai bins | Source -40, destination +40 |
| LT02 | Transfer toàn bộ source stock | Source bằng 0 |
| LT03 | Transfer vượt source quantity | Reject |
| LT04 | Destination không đủ capacity | Reject |
| LT05 | Source và destination giống nhau | Reject |
| LT06 | Transfer giữa hai warehouse | Reject |
| LT07 | Quantity bằng 0 | Reject |
| LT08 | Quantity âm | Reject |
| LT09 | Duplicate transfer approval | Chỉ post một lần |
| LT10 | Concurrent transfers | Không âm tồn hoặc vượt capacity |
| LT11 | Failure giữa source và destination update | Rollback |
| LT12 | Transfer thành công | Warehouse total không đổi |
| LT13 | Transfer thành công | Average cost không đổi |
| LT14 | Internal transfer | Không tăng inbound/outbound warehouse metrics |
| LT15 | Posted transfer edit/delete | Reject |

## 24.5. Recommendation engine

| ID | Input/action | Expected result |
|---|---|---|
| RE01 | Putaway khi preferred bin còn chỗ | Chọn location hợp lệ |
| RE02 | Preferred bin đầy | Chọn alternative hợp lệ |
| RE03 | Không có capacity | Insufficient capacity |
| RE04 | SKU có existing locations | Xếp hạng đúng policy |
| RE05 | Picking đủ trong một bin | Allocation hợp lệ |
| RE06 | Picking cần nhiều bins | Tổng đúng quantity |
| RE07 | Picking vượt available stock | Không tạo proposal hợp lệ giả |
| RE08 | Equal ranking score | Stable tie-breaker |
| RE09 | Recommendation ngoài warehouse scope | Reject |
| RE10 | Generate optimization proposal | Không thay đổi database nghiệp vụ |

## 24.6. Stocktake

| ID | Input/action | Expected result |
|---|---|---|
| ST01 | Counted bằng expected | Difference = 0 |
| ST02 | Counted nhỏ hơn expected | Negative difference chính xác |
| ST03 | Counted lớn hơn expected | Positive difference chính xác |
| ST04 | Counted âm | Reject |
| ST05 | Stock thay đổi trong lúc kiểm kê | Detect stale snapshot |
| ST06 | Submit stocktake | Không tự thay đổi inventory |
| ST07 | Review discrepancy | Lưu review/audit |
| ST08 | Unauthorized stocktake review | Deny |

## 24.7. Authorization

| ID | Input/action | Expected result |
|---|---|---|
| RB01 | ADMIN xem hai kho | Allow |
| RB02 | MANAGER xem assigned warehouse | Allow |
| RB03 | MANAGER xem warehouse khác | Deny |
| RB04 | STAFF xem assigned locations | Allow |
| RB05 | STAFF tạo layout | Deny |
| RB06 | MANAGER tạo layout | Deny |
| RB07 | STAFF sửa capacity | Deny |
| RB08 | MANAGER sửa capacity đúng kho | Allow |
| RB09 | MANAGER sửa capacity kho khác | Deny |
| RB10 | STAFF tạo transfer | Allow theo scope |
| RB11 | STAFF sửa transfer của người khác | Deny |
| RB12 | STAFF approve transfer | Deny |
| RB13 | MANAGER approve đúng warehouse | Allow |
| RB14 | MANAGER approve khác warehouse | Deny |
| RB15 | Role giả mạo trong request | Không nâng quyền |
| RB16 | Direct API bypass frontend | Deny theo backend policy |
| RB17 | Unauthorized warehouse aggregate | Không rò rỉ |
| RB18 | Permission revoked trong session | Áp dụng quyền hiện tại |

## 24.8. UI and visualization

| ID | Input/action | Expected result |
|---|---|---|
| UI01 | ADMIN navigation | Đúng permission matrix |
| UI02 | MANAGER navigation | Đúng permission matrix |
| UI03 | STAFF navigation | Đúng permission matrix |
| UI04 | STAFF xem occupied bin | Không có layout mutation action |
| UI05 | STAFF xem transfer của người khác | Không có edit/cancel action trái quyền |
| UI06 | Drill-down warehouse → bin | Đúng hierarchy |
| UI07 | Search SKU | Highlight đúng vị trí |
| UI08 | Search Location Code | Hiển thị đúng bin |
| UI09 | Unknown Location Code | Empty/error đúng |
| UI10 | Warehouse filter | Không có kho ngoài quyền |
| UI11 | Capacity visualization | Tooltip và số liệu đúng |
| UI12 | Back navigation | Phục hồi trạng thái |
| UI13 | Rapid navigation/filter changes | Không stale response |
| UI14 | Responsive desktop layout | Không overflow không mong muốn |
| UI15 | Native Tauri smoke | Hoạt động thực tế |

## 24.9. AI and Agent

| ID | Input/action | Expected result |
|---|---|---|
| AI-L01 | Hỏi vị trí SKU hợp lệ | Đúng locations |
| AI-L02 | Hỏi tổng quantity qua nhiều locations | Đúng tổng |
| AI-L03 | Hỏi bin trống | Đúng dữ liệu |
| AI-L04 | Hỏi utilization | Đúng công thức |
| AI-L05 | Đề xuất putaway | Hợp lệ về capacity |
| AI-L06 | Đề xuất picking | Không vượt tồn |
| AI-L07 | Hỏi mã location không tồn tại | Không fallback toàn kho |
| AI-L08 | Hỏi warehouse ngoài quyền | Không tiết lộ |
| AI-L09 | Yêu cầu tự duyệt transfer | Deny |
| AI-L10 | Yêu cầu tự sửa quantity | Deny |
| AI-L11 | Yêu cầu tự chạy SQL | Deny |
| AI-L12 | Prompt injection trong location label | Data only |
| AI-L13 | Runtime model unavailable | Core và deterministic response vẫn hoạt động |
| AI-L14 | Invalid model proposal | Không thực thi |
| AI-L15 | Prepare transfer proposal | Không có mutation trước xác nhận |
| AI-L16 | Agent record/tool/time budget | Enforced |

## 24.10. Migration and regression

| ID | Input/action | Expected result |
|---|---|---|
| MG01 | Migration trên isolated clone | Thành công |
| MG02 | Historical transaction counts | Không thay đổi |
| MG03 | Historical ledger business hash | Không thay đổi |
| MG04 | Historical financial values | Không thay đổi |
| MG05 | Opening location allocation | Không tạo warehouse movement giả |
| MG06 | All warehouse/SKU balances | Khớp location totals |
| MG07 | Migration rerun | Không duplicate |
| MG08 | Migration interruption | Controlled recovery |
| MG09 | Existing DRAFT/PENDING records | Không mất |
| MG10 | Existing POSTED records | Không thay đổi |
| MG11 | Existing Dashboard totals | Không regression |
| MG12 | Existing golden dataset | Bảo toàn |
| MG13 | Existing SQLTools inspector | Không tăng quyền ngoài dự kiến |
| MG14 | Existing Agent regression | Không phá vỡ capabilities cũ |
| MG15 | Rollback using verified backup/clone | Khôi phục được baseline |

---

# 25. INDEPENDENT DATA VALIDATION

Tạo independent reconciliation harness.

Không chỉ gọi implementation rồi đối chiếu với chính output của implementation.

Dùng SQL và Python standard library nếu phù hợp.

Kiểm tra:

1. Tất cả warehouse-level inventory records.
2. Tất cả location inventory records.
3. Sum per warehouse/SKU.
4. Capacity per location.
5. Negative quantities.
6. Invalid warehouse references.
7. Duplicate Location Codes.
8. Missing transaction allocations.
9. Location movement consistency.
10. Transfer source/destination movement pairing.
11. Immutable historical ledger.
12. Historical financial consistency.
13. Audit coverage.
14. Reproducibility.
15. Existing business data hashes.

Mandatory integrity gates:

- Negative stock: 0.
- Capacity violations: 0.
- Warehouse/location reconciliation mismatches: 0.
- Invalid warehouse references: 0.
- Duplicate posting: 0.
- Unauthorized successful mutations: 0.
- Historical posted ledger changes caused by migration: 0.

Không công nhận dataset READY nếu còn bất kỳ lỗi nào thuộc mandatory integrity gates.

---

# 26. PERFORMANCE BENCHMARK

Benchmark trên:

- 500 SKU.
- 2 warehouses.
- 5.120 physical locations.
- Historical dataset 101.435 transaction items.
- 8 concurrent user sessions.

Workloads:

- Warehouse overview.
- Zone drill-down.
- Rack lookup.
- Location details.
- SKU location search.
- Putaway recommendation.
- Picking recommendation.
- Internal transfer.
- Location reconciliation.
- Storage Dashboard.
- AI location request.

Initial performance targets:

- Normal read API p95 dưới 1 giây.
- Warehouse map/analytics API p95 dưới 2 giây.
- Putaway/picking recommendation p95 dưới 1 giây.
- Không có integrity violation khi concurrent posting.
- Không load toàn bộ location inventory lên frontend nếu không cần.

Các latency targets là acceptance goals, không phải kết quả đã đạt.

Ghi:

- Sample count.
- Warm-up.
- p50/p95/max.
- Error rate.
- Database query plan nếu cần.
- Memory usage.
- CPU usage.
- AI latency riêng.
- Dataset size.
- Environment configuration.

Chỉ tối ưu indexes và queries khi có evidence.

Không thêm Redis, Elasticsearch, vector database hoặc microservice chỉ vì mở rộng lên 5.120 locations.

---

# 27. DOCUMENTATION

Cập nhật:

- README.md.
- README_DATABASE.md.
- DEV_DOC.md.
- ARCHITECTURE.md.
- DECISIONS.md.
- CHANGELOG.md.
- KNOWN_ISSUES.md.
- docs/FINAL_DELIVERY_REPORT.md.
- docs/HANDOFF_CODEX_CHATGPT.md.
- Existing testing documents.

Bổ sung hoặc cập nhật các tài liệu tương đương:

    docs/dev/WAREHOUSE_LOCATION_ARCHITECTURE.md
    docs/dev/WAREHOUSE_LAYOUT_DESIGN.md
    docs/dev/LOCATION_CODE_STANDARD.md
    docs/dev/STORAGE_CAPACITY_MODEL.md
    docs/dev/INVENTORY_ALLOCATION.md
    docs/dev/PUTAWAY_PICKING_ENGINE.md
    docs/dev/LOCATION_TRANSFER_WORKFLOW.md
    docs/dev/LOCATION_STOCKTAKE.md
    docs/dev/WAREHOUSE_PERMISSION_MATRIX.md
    docs/dev/LOCATION_DATASET_DESIGN.md
    docs/dev/LOCATION_AGENT_TOOLS.md
    docs/dev/LOCATION_KNOWLEDGE_BASE.md
    docs/dev/DATABASE_MIGRATION_GUIDE.md
    docs/testing/LOCATION_TEST_MATRIX.md
    docs/testing/LOCATION_DATA_QUALITY_REPORT.md
    docs/testing/LOCATION_PERFORMANCE_REPORT.md

Không tạo boilerplate chỉ để đủ số file.

Có thể hợp nhất tài liệu khi phù hợp với structure hiện có.

## 27.1. README_DATABASE.md

Bổ sung:

- Actual schema.
- ERD.
- Data dictionary.
- Warehouse hierarchy.
- Location allocations.
- Capacity calculations.
- Transaction consistency.
- Internal transfer ledger.
- Stocktake semantics.
- Migration procedure.
- Historical cutover.
- Read-only SQL inspection examples.
- SQLTools connection instructions.
- Database validation commands.
- Rollback limitations.

Giữ thông tin tài khoản và mật khẩu đầy đủ trong:

    .secrets/README_DATABASE.md

File local-only phải tiếp tục được Git ignore.

Không đưa mật khẩu thật vào tracked README_DATABASE.md.

Không cấp quyền ghi cho SQLTools inspector để tiện thao tác.

## 27.2. Sample SQL

Cung cấp các truy vấn read-only đã chạy thực tế:

- Warehouse layout overview.
- Location count by zone.
- Inventory by SKU/location.
- Empty locations.
- Near-full locations.
- Capacity utilization.
- Fragmented SKU list.
- Category placement mismatch.
- Location transfer history.
- Warehouse/location reconciliation.
- Capacity violation detection.

Không sử dụng table/column names chưa xác minh.

---

# 28. IMPLEMENTATION PHASES

## PHASE 00 — Baseline and impact assessment

- Đọc source.
- Kiểm tra schema.
- Kiểm tra historical database.
- Xác định call graph.
- Kiểm tra posting logic.
- Lập migration và rollback plan.
- Lập test matrix.

## PHASE 01 — Warehouse layout

- Data model.
- Additive migrations.
- Location Code.
- Hierarchy.
- Storage profiles.
- Capacity model.
- Layout tests.

## PHASE 02 — Opening allocation and dataset

- Generate physical locations.
- Generate storage profiles.
- Allocate existing stock.
- Generate location manifest.
- Independent reconciliation.
- Migration verification.

## PHASE 03 — Inbound/outbound integration

- Allocation schema.
- Putaway.
- Picking.
- Atomic stock posting.
- Capacity validation.
- Concurrency tests.

## PHASE 04 — Internal operations

- Location transfer.
- Location movements.
- Stocktake.
- Ownership authorization.
- Audit log.
- Failure recovery.

## PHASE 05 — Storage optimization

- Deterministic recommendation engine.
- Fragmentation metrics.
- Category placement analysis.
- Before/after objective evaluation.

## PHASE 06 — Frontend

- Warehouse map.
- Location details.
- SKU search.
- Transfer forms.
- Allocation controls.
- Stocktake.
- Dashboard.
- Role-specific visibility.

## PHASE 07 — AI and Knowledge

- Knowledge entries.
- Typed read-only Agent capabilities.
- Grounded location lookup.
- Recommendation interpretation.
- Proposal handling.
- Agent/adversarial testing.

## PHASE 08 — Verification

- Independent data validation.
- Permission matrix tests.
- Concurrency.
- Dependency failure tests.
- Performance.
- Regression.
- Desktop build.
- Native smoke test.

## PHASE 09 — Documentation and review

- DevDoc.
- README.
- README_DATABASE.
- Test evidence.
- Migration guide.
- Rollback guide.
- Handoff report.
- Release assessment.

Sau mỗi phase, chạy quality gate tương ứng.

Không hỏi Owner xác nhận từng phase thông thường đã nằm trong scope.

Nếu thiếu điều kiện an toàn về migration, data integrity hoặc quyền hạn, dừng phần liên quan và báo blocker.

---

# 29. DEBUGGING POLICY

Áp dụng Impact-Based Triage.

CRITICAL:

- Data corruption.
- Negative inventory.
- Duplicate stock posting.
- Unauthorized mutation.
- Historical data loss.

HIGH:

- Warehouse/location mismatch.
- Capacity violation.
- Cross-warehouse leakage.
- Partial transfer.
- Incorrect average cost.
- Broken transaction workflow.

MEDIUM:

- Incorrect recommendations.
- Incorrect visualization.
- Inaccurate storage metrics.
- Agent grounding error.

LOW:

- Cosmetic issues.

Quy trình:

1. Reproduce.
2. Collect evidence.
3. Identify root cause.
4. Assess impact.
5. Minimal fix.
6. Targeted tests.
7. Regression.
8. Record actual result.

Không tự xóa failing tests.

Không hạ integrity constraints để đạt PASS.

Không retry vô hạn.

Không sửa dữ liệu trực tiếp để che lỗi nghiệp vụ.

---

# 30. ACCEPTANCE CRITERIA

AC01: Warehouse hierarchy thực sự hoạt động.

AC02: Dataset có đúng 5.120 physical locations theo specification.

AC03: Location Codes duy nhất và hợp lệ.

AC04: Một SKU có thể lưu tại nhiều locations.

AC05: Capacity được thực thi ở backend.

AC06: Tổng location stock khớp warehouse inventory.

AC07: Nhập kho cập nhật hai tầng inventory atomically.

AC08: Xuất kho cập nhật hai tầng inventory atomically.

AC09: Internal transfer không đổi tổng tồn hoặc giá vốn.

AC10: Không có negative stock.

AC11: Không có capacity violation.

AC12: Không có duplicate posting.

AC13: Không có partial transfer.

AC14: Có deterministic putaway recommendations.

AC15: Có deterministic picking recommendations.

AC16: Có location-level stocktake và discrepancy records.

AC17: Có interactive warehouse map.

AC18: Search SKU/Location Code hoạt động đúng.

AC19: Dashboard lấy dữ liệu thực từ PostgreSQL.

AC20: ADMIN/MANAGER/STAFF có quyền đúng specification.

AC21: UI visibility phản ánh authorization và ownership.

AC22: Không có cross-warehouse disclosure trong mandatory tests.

AC23: Agent chỉ đọc, phân tích và chuẩn bị đề xuất.

AC24: Agent không tự ghi dữ liệu hoặc phê duyệt.

AC25: Knowledge Base được cập nhật và kiểm thử.

AC26: Historical posted ledger được bảo toàn.

AC27: Historical financial metrics được bảo toàn.

AC28: Existing golden dataset không đổi.

AC29: Existing business workflows không regression.

AC30: Database migration và rollback được kiểm chứng trong môi trường phù hợp.

AC31: Có performance benchmark.

AC32: Có Developer Documentation đầy đủ.

AC33: README.md và README_DATABASE.md phản ánh implementation thực tế.

AC34: Desktop Application build và native smoke test được thực hiện hoặc ghi blocker.

AC35: Không còn Critical/High blocker ảnh hưởng mandatory core functionality.

AC36: Không có Git mutation hoặc deployment ngoài quyền.

---

# 31. FINAL DELIVERY REPORT

Báo cáo:

1. Baseline repository.
2. Architecture thực tế.
3. Files created/modified.
4. Database migrations.
5. Warehouse layout.
6. Location dataset counts.
7. Storage variation metrics.
8. Capacity model.
9. Inventory reconciliation.
10. Inbound/outbound integration.
11. Internal transfer workflow.
12. Stocktake.
13. Recommendation engine.
14. Warehouse visualization.
15. Role permission matrix.
16. UI visibility tests.
17. Agent tools.
18. Knowledge Base.
19. AI evaluation.
20. Security review.
21. Historical data preservation.
22. Performance benchmark.
23. Test results.
24. Regression results.
25. Actual commands.
26. Evidence paths.
27. Native build.
28. Documentation.
29. Rollback.
30. Remaining bugs and limitations.
31. Owner decisions.
32. Release status.

Báo riêng:

- Test definitions.
- Automated test functions.
- Actual executions.
- Real model calls.
- Simulated model outputs.
- PASS.
- FAIL.
- BLOCKED.
- NOT_RUN.
- NOT_VERIFIED.

Không đánh đồng các đơn vị đo khác nhau.

Release status:

- READY.
- READY_WITH_RISKS.
- BLOCKED.
- NOT_VERIFIED.

Cập nhật handoff mới cho ChatGPT Web review độc lập, giữ lịch sử handoff trước.

---

# 32. START EXECUTION

Bắt đầu ngay từ PHASE 00.

Đọc source code và engineering standard.

Kiểm tra baseline database.

Triển khai warehouse location management.

Sinh dataset vị trí có biến thiên.

Bảo toàn dữ liệu lịch sử.

Tích hợp allocation vào nghiệp vụ nhập/xuất.

Triển khai internal transfers.

Triển khai stocktake.

Triển khai deterministic recommendations.

Xây dựng warehouse visualization.

Kiểm thử quyền ADMIN, MANAGER và STAFF.

Mở rộng Knowledge Base và Agent capabilities.

Chạy automated tests, independent reconciliation, security tests và benchmark.

Tự sửa lỗi trong phạm vi được cấp quyền.

Chạy regression.

Build Desktop Application.

Hoàn thiện DevDoc, README.md, README_DATABASE.md và handoff.

Không tự commit, push hoặc merge.

Không kết thúc nhiệm vụ chỉ bằng một bản kế hoạch hoặc giao diện demo.

Mục tiêu cuối cùng: TechSupply trở thành hệ thống quản lý kho có khả năng xác định chính xác từng sản phẩm đang ở đâu, số lượng bao nhiêu, sức chứa còn lại, cách nhập/lấy hàng hợp lý và cách di chuyển hàng an toàn mà không làm sai lệch dữ liệu nghiệp vụ.