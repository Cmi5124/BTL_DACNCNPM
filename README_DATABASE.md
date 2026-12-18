# Database TechSupply 0.3 candidate

Database chạy trong PostgreSQL/Docker, không phải file `.db` nằm trong repo. Candidate: `ai_ims_location_v030_ui_20261205` trên `ai-ims-test-postgres-1`, cổng loopback15432; API18086. SQLTools → **TechSupply 0.3 candidate (read only)** → Connect rồi nhập mật khẩu từ `.secrets/README_DATABASE.md`. Kết nối historical cũ ở15435 vẫn vào `ai_ims_demo_v3` schema0001, nên không thấy bảng vị trí. Không dùng runtime/migrator làm user SQLTools.

Candidate hiện có31 bảng,1 view, gồm18 bảng baseline và13 bảng vị trí với105 cột/196 ràng buộc được lấy từ catalog thật. [Từ điển mới](docs/dev/LOCATION_DATABASE_DICTIONARY.md) và [hướng dẫn đầy đủ](docs/dev/WAREHOUSE_LOCATIONS.md) giải thích hierarchy, code, capacity, transaction, transfer, stocktake và migration. Eleven [SQL mẫu](docs/dev/location-readonly.sql) đã chạy thành công bằng inspector mới.

```mermaid
erDiagram
  warehouses ||--o{ warehouse_zones : contains
  warehouse_zones ||--o{ warehouse_aisles : contains
  warehouse_aisles ||--o{ warehouse_racks : contains
  warehouse_racks ||--o{ warehouse_locations : contains
  products ||--o| product_storage_profiles : defines
  warehouse_locations ||--o{ inventory_locations : holds
  products ||--o{ inventory_locations : located
  stock_transaction_items ||--o{ transaction_item_allocations : plans
  warehouse_locations ||--o{ transaction_item_allocations : receives_or_issues
  location_transfers ||--|{ location_transfer_items : contains
  location_transfer_items ||--o{ location_movements : paired_events
  location_stocktakes ||--o{ location_stocktake_items : snapshot_and_counts
```

Used capacity = SUM(quantity × capacity_units_per_item), NUMERIC; remaining = maximum - used. Không vượt cap, không âm, không dùng bin cap0. SUM vị trí phải bằng inventory theo warehouse/SKU khi commit. Duyệt nhập/xuất cập nhật cả hai tầng tồn/WAC/ledger/audit atomically. Transfer trong cùng kho chỉ có ledger vật lý, không làm tăng nhập-xuất hoặc đổi giá vốn. Kiểm kê chốt snapshot trước khi nhập số đếm; review không điều chỉnh tồn.

Migrations0002–0007 additive,0001 giữ nguyên checksum. Cutover opening chỉ phân bổ tồn hiện có, không bịa ô cho lịch sử cũ. Migration0007 sửa deadlock giữa FK đọc và posting bằng NO KEY UPDATE cho bin có identity bất biến. Operational chưa được migrate; nguồn đã phát sinh thêm giao dịch sau backup, vì vậy phải backup/clone mới trước cutover thật. [Bằng chứng dữ liệu/restore](docs/testing/LOCATION_DATA_QUALITY_REPORT.md).

Inspector mới SELECT đúng23 bảng nghiệp vụ + view capacity, không có users/sessions/audit, quyền ghi, tạo temp table hoặc EXECUTE posting.10 probes SCRAM/privileges đạt,11 SELECT mẫu đạt. Không thay inspector historical hoặc grants mặc định trên bảng tương lai. SQLTools settings chỉ có host/DB/user, hỏi password và timeout30s; kết nối GUI mới chưa được xác minh. Thiết lập bằng `python infrastructure/scripts/configure-location-inspection.py`, chỉ cho namespace UI clone đã xác minh; secrets vẫn local-only/ignored/ACL.

Kiểm dữ liệu bằng `python tests/location_schema.py` và `python tests/location_validation.py`; test ứng dụng qua `python tests/run_location_checks.py test`. Restore chỉ vào tên clone mới chưa tồn tại, không drop/restore đè. Backup private đã kiểm hash và restore; không có destructive down-migration. Dừng candidate là quay lại0.2.5 còn nguyên, không phải downgrade một database đã có giao dịch mới.

<details>
<summary>Schema và SQLTools historical0.2.5 - thông tin baseline giữ riêng</summary>

# TechSupply — database và SQLTools

VERIFIED 2026-12-05: PostgreSQL 18.6, schema từ `services/backend/migrations/0001_core.sql`. Historical dataset có database/volume riêng; không thay thế hoặc xóa golden/demo cũ. Đây là tài liệu công khai đã bỏ secrets.

## Kết nối local

| Mục | Giá trị |
|---|---|
| Docker project / container | `ai-ims-history` / `ai-ims-history-postgres-1` |
| Database lịch sử | `ai_ims_demo_v3` |
| Host / cổng inspection | `127.0.0.1:15435`, chỉ có khi bật inspection |
| SQLTools username | `ai_ims_inspector` |
| SQLTools connection | `AI-IMS historical (read only)` |
| API lịch sử hiện tại | `http://127.0.0.1:18082` |
| Named volume | `ai-ims-history_postgres_data` |

**Mật khẩu inspector thật và tài khoản/mật khẩu demo ứng dụng nằm tại [`.secrets/README_DATABASE.md`](.secrets/README_DATABASE.md).** Mở file này riêng trong VS Code trên máy triển khai; không chụp/chia sẻ nội dung. File bị Git ignore, không tracked và có ACL theo tài khoản Windows hiện tại. Nếu file chưa tồn tại trên máy mới, chạy setup/start historical, migration/seed rồi configure inspection theo thứ tự bên dưới. Không dùng mật khẩu ví dụ hoặc thay bằng credential runtime/migrator.

```powershell
./infrastructure/scripts/start-historical.ps1
docker compose --env-file .env.historical -p ai-ims-history -f compose.yaml -f compose.historical.yaml exec -T backend /app/ai-ims-backend seed historical
./infrastructure/scripts/start-inspection.ps1
```

Các lệnh trên đã chạy trên máy triển khai. `start-historical.ps1` tạo cấu hình lần đầu mà không ghi đè `.env.historical`, build/migrate/start; seed là bước explicit riêng. Historical seed từ chối database ngoài allowlist, database đã chứa dữ liệu khác hoặc config không hợp lệ. Đừng chạy seed historical trên golden/demo cũ.

VS Code: mở folder repo → SQLTools → connection nêu trên → Connect → nhập password từ bản local khi được hỏi → mở [SQL mẫu](docs/dev/database-readonly.sql) → Run Query. `.vscode/settings.json` chỉ lưu host/database/username, `askForPassword: true`, không lưu password/URL chứa password. Tắt lưu mật khẩu khi có lựa chọn; không bật Sync cho secrets. Cổng được cấu hình tại `INSPECTION_PORT` trong `.env.historical`; nếu Owner thay cổng, sửa trường `port` trong workspace connection tương ứng. Không thay global settings.

Tắt cổng inspection:

```powershell
./infrastructure/scripts/stop-inspection.ps1
```

Lệnh này tái tạo container PostgreSQL bằng config mặc định, giữ named volume, bỏ cổng host. Có gián đoạn kết nối ngắn; backend pool tự kết nối lại. Inspector role/grants vẫn tồn tại trong network riêng. **Không dùng `down --volumes`, reset hoặc prune.**

## Schema và quan hệ

Từ điển đầy đủ **18 bảng / 108 cột / 179 ràng buộc catalog** nằm tại [DATABASE_DICTIONARY.md](docs/dev/DATABASE_DICTIONARY.md): kiểu chính xác, nullable, default, ý nghĩa, ví dụ nghiệp vụ an toàn, PK/UNIQUE/CHECK/FK. Được tạo từ PostgreSQL đang chạy bằng `python infrastructure/scripts/document-database.py`; không đọc hàng users/sessions/audit/AI và không công bố password hash/token.

```mermaid
erDiagram
    users ||--o| user_roles : has
    roles ||--o{ user_roles : defines
    users ||--o{ user_warehouses : allowed
    warehouses ||--o{ user_warehouses : scopes
    categories ||--o{ products : groups
    warehouses ||--o{ inventory : contains
    products ||--o{ inventory : stocked
    warehouses ||--o{ stock_transactions : occurs_in
    suppliers o|--o{ stock_transactions : supplies
    users ||--o{ stock_transactions : creates
    stock_transactions ||--|{ stock_transaction_items : contains
    products ||--o{ stock_transaction_items : identifies
    stock_transaction_items ||--o| stock_movements : posts
    users ||--o{ sessions : authenticates
    users ||--o{ audit_logs : acts
    users ||--o{ ai_conversations : owns
    ai_conversations ||--o{ ai_messages : contains
```

| Table | Khóa / dữ liệu chính | Ràng buộc / inspector |
|---|---|---|
| `roles` | UUID; unique `name` | ADMIN/MANAGER/STAFF; SELECT |
| `users` | UUID; unique username; display_name; password_hash; active; timestamps | username 3–64; display 1–160; **không cấp SELECT** |
| `user_roles` | PK user_id → users; role_id → roles | một role/user; không cấp SELECT |
| `user_warehouses` | PK(user_id, warehouse_id), FKs | scope tài khoản; không cấp SELECT |
| `warehouses` | UUID; unique code; name/address/active/timestamps | code 1–40, name 1–160; SELECT |
| `categories` | UUID; unique code; name/active/timestamps | code 1–40, name 1–160; SELECT |
| `suppliers` | UUID; unique code; name/contact/active/timestamps | code 1–40, name 1–160; SELECT |
| `products` | UUID; unique SKU; category FK; name; purchase_price; active/timestamps | SKU 1–64, name 1–200, price ≥0; SELECT |
| `inventory` | PK(warehouse_id, product_id); quantity; average_cost; minimum/target/maximum; updated_at | quantity/cost ≥0; 0≤min≤target≤max; SELECT |
| `stock_transactions` | UUID; unique code; warehouse/supplier/creator/poster FKs; kind/status; notes; business/create/post/update timestamps | IN/OUT; DRAFT/PENDING/POSTED/CANCELLED; POSTED iff posted_at non-null; notes≤2000; SELECT |
| `stock_transaction_items` | UUID; transaction/product FKs; quantity; unit_cost; posted_unit_cost | unique(transaction,product); quantity 1..1e9; costs≥0; SELECT |
| `stock_movements` | UUID; unique item FK; transaction/warehouse/product FKs; quantity_delta; unit_cost; balance_after; business/create timestamps | delta≠0, cost/balance≥0; UPDATE/DELETE trigger denied; SELECT |
| `audit_logs` | UUID; actor/warehouse; action/entity/details; created_at | immutable; **không cấp SELECT** |
| `sessions` | PK token_hash; user FK; expiry/create times | **không cấp SELECT** |
| `ai_conversations` | UUID; user/warehouse; created_at | **không cấp SELECT** |
| `ai_messages` | UUID; conversation FK; role/content/metadata/time | user/assistant; **không cấp SELECT** |
| `seed_history` | PK name; created_at | marker sau toàn bộ validation trong transaction; SELECT |
| `_sqlx_migrations` | SQLx-managed migration metadata/checksum | không cấp inspector/runtime access |

UUID/FK preserve referential integrity. Tiền dùng `NUMERIC(24,6)`, quantity dùng `BIGINT`; API serialize tiền thành chuỗi thập phân. API có thêm validation độ dài, authentication và scope; quyền đọc toàn bộ hai kho của inspector chỉ dành Owner local, không thay policy tài khoản ứng dụng.

Indexes ngoài PK/UNIQUE: `products_category(category_id)`, `transaction_scope_date(warehouse_id,occurred_at DESC)`, `transaction_status(status)`, `items_product(product_id)`, `movement_scope_date(warehouse_id,occurred_at,product_id)`, `audit_scope_date(warehouse_id,created_at DESC)`, `sessions_user(user_id)`. Chưa thêm index/tuned PostgreSQL global để làm đẹp benchmark.

## Ghi sổ, migration và thời gian

`main(migrate)` → `sqlx::migrate!` → migration 0001. Không sửa migration đã áp dụng. `transactions::transition` kiểm tra actor/scope → transaction → `post_stock(uuid,uuid)`. Function khóa document, rồi product/inventory theo thứ tự UUID; kiểm tra hoạt động/quantity; cập nhật bình quân khi IN; chụp cost khi OUT; tạo ledger, POSTED, audit trong cùng transaction. Retry POSTED trả lại ID, không ghi thêm. Function là SECURITY INVOKER; bản thân nó không thay thế kiểm tra quyền ứng dụng. Inspector không có EXECUTE.

IN: `round((old_qty*old_avg + incoming_qty*unit_cost)/(old_qty+incoming_qty),6)`. OUT giữ average_cost và ghi posted_unit_cost hiện hành. PostgreSQL NUMERIC round tương ứng half-up cho số không âm. `immutable_history` chặn sửa/xóa movements/audit; `protect_document` chặn sửa POSTED/CANCELLED và transition sai. Không có API generic cập nhật quantity.

`occurred_at` là thời điểm nghiệp vụ; `created_at`/`posted_at` là thời điểm thực thi thật. Tổng hợp bằng Asia/Ho_Chi_Minh (UTC+7), range inclusive theo ngày qua cận trên `< end+1`. Opening documents ngày 2023-11-30 đứng trước kỳ 2023-12-01..2026-11-30.

## Dataset và analytics

Actual: 500 SKU / 8 categories / 20 suppliers / 2 warehouses / 8 users / 3 roles; 20,287 documents, 101,435 items và movements. Trong đó 200 opening docs, 6,697 IN và 13,390 OUT nghiệp vụ. Fixed scenario [historical-v3.json](datasets/historical-v3.json), dataset 3.0.0; SHA256 business content `265e9d8ed626042d59fe79f0731edf1871104ec4132b18e0f1e8711fddd48cb4`. Canonical hash bỏ credentials, random IDs và actual timestamps; hai database seed độc lập cho cùng hash. [Checkpoint](docs/dev/HISTORICAL_DATA_CHECKPOINT.json).

`analytics::data` kiểm tra date/granularity/SKU/scope, bind 10 parameters → `analytics.sql` → PostgreSQL JSON. Hỗ trợ day/week/month/quarter/year; tuần ISO bắt đầu thứ Hai, bucket biên được cắt theo range. Opening/closing dựng từ toàn bộ ledger; filter IN/OUT chỉ áp flow. Snapshot balances và distinct SKU/doc không được cộng xuyên bucket. `historical.daily` zero-filled; legacy `daily` giữ sparse semantics.

MA7/30 dùng ngày lịch, bao gồm ngày không phát sinh và trả NULL/INSUFFICIENT_DATA khi chưa đủ nguồn. MoM/YoY dịch range theo lịch, giữ cuối tháng; mẫu số 0 trả UNDEFINED_ZERO_DENOMINATOR, không Infinity. Dead stock cần tồn dương, lịch sử ít nhất 90 ngày và không OUT ít nhất 90 ngày; slow-moving cần 1–5 đơn vị OUT/90 ngày. Giá nhập lịch sử được weighted theo receipt quantity/SKU; `inventory_value` là giá trị **hiện tại**. Historical monetary valuation unsupported; OUT không phải doanh thu.

## Quyền và kiểm chứng

Inspector: LOGIN, NOSUPERUSER/NOCREATEDB/NOCREATEROLE/NOREPLICATION/NOBYPASSRLS/NOINHERIT; không membership; read-only mặc định, statement timeout 5s, idle-in-transaction timeout 10s. Provisioning chỉ chạm cluster `ai-ims-history`: revoke PUBLIC CONNECT/TEMP; grant CONNECT inspector chỉ database lịch sử; revoke PUBLIC CREATE/schema và EXECUTE/functions; SELECT đúng 10 bảng nêu trên. Không grant mặc định cho bảng mới. Runtime vẫn dùng credential riêng và posting grants cũ. PostgreSQL system catalogs vẫn có metadata thông thường; `pg_authid` bị từ chối.

`python tests/inspection_validation.py --run <unique-run-id>` tạo/đọc fixture `ai_ims_v020_inspection_test` riêng, chạy mutation probes trong BEGIN/ROLLBACK, tắt default read-only để kiểm chứng quyền thực, so sánh full-table hash trước/sau. Không thử phá dữ liệu historical/operational. Thực tế 20 DBI cases PASS, bao gồm kết nối và truy vấn SQLTools GUI thực tế; báo cáo local `artifacts/v020/inspection/combined.json`. Sáu sample SQL đã chạy thành công. DBI20 đã kiểm tra bỏ cổng, data hash giữ nguyên và API ready.

DQ01–40 đã PASS qua independent SQL/Python Decimal replay 101,435 movements; evidence local `artifacts/dataset-validation/v3-complete/`. Raw artifacts và credential document không được đưa vào handoff công khai. Lỗi alias SQL mẫu lần đầu và kết quả FAIL được giữ tại `privileges-first`; bản sửa dùng `AS business_month` đã được chạy lại.

Rollback: giữ `.env` cũ, containers/volumes ai-ims/test/perf và database ai_ims/ai_ims_demo_v2; dừng backend historical rồi chạy lại backend cũ khi cần. Desktop v0.2 hiện dùng historical API18082 sau validation; old desktop/API8080 vẫn được giữ để rollback. Không reset data và không đổi grants trên các cluster cũ.

## Các namespace trên máy triển khai

| Project/database | Mục đích | Quy tắc bảo toàn |
|---|---|---|
| ai-ims / ai_ims, ai_ims_demo_v2 | Demo cũ, API 8080 | Giữ `.env` và volume cũ; không seed historical ở đây |
| ai-ims-test / ai_ims_test | Golden cũ | Volume gốc được giữ; hồi quy v0.2 dùng volume mới explicit |
| ai-ims-perf / ai_ims_test | Performance cũ | Không reset/prune volume gốc |
| ai-ims-history / ai_ims_demo_v3 | Dataset lịch sử đã đối soát, API 18082 | Không dùng để tạo phiếu smoke test làm thay target |
| ai-ims-agent-test / ai_ims_test | Fixture golden + dữ liệu tấn công tổng hợp, API 18084 | Tách riêng project/volume/credentials; không có PG host port |
| ai_ims_v020_historical_repro | Seed tái tạo độc lập trong cluster historical | Giữ lại evidence, không dùng làm runtime |
| ai_ims_v020_inspection_test | Fixture privilege, cùng cluster historical | Không phải database cấp cho inspector; SQLx tạo DB test riêng |

`compose.regression.yaml` chỉ dùng khi đã đặt `REGRESSION_VOLUME` theo namespace được driver kiểm tra. Override đổi mount sang volume mới, không xóa volume gốc. Từng suite được chạy tuần tự nếu cùng fixture có mutation. Không chạy reset-test.ps1 để tái tạo fixture hồi quy khi cần bảo toàn dữ liệu cũ.

## Xử lý lỗi đã gặp

| Hiện tượng | Kiểm tra / xử lý |
|---|---|
| SQLTools không kết nối 15435 | Bật inspection; kiểm tra container health và loopback binding, rồi nhập đúng password inspector trong bản local |
| Password bị từ chối sau timeout GUI | Connect lại và nhập password khi được hỏi; không chép runtime URL vào workspace |
| Permission denied khi đọc sessions/users | Hành vi đúng của inspector; không tự nâng quyền để vượt kiểm tra |
| SQL mẫu báo lỗi ở alias month | Dùng mẫu hiện tại có `AS business_month`; lỗi và rerun đã được lưu riêng |
| Docker hết default address pools | Không prune mạng/volume cũ. Agent test dùng hai subnet RFC1918 được kiểm tra xung đột trước start |
| Knowledge báo source stale sau clone Windows | Pack 1.0.1 canonical hóa source UTF8/LF; migration SQL và shell có `.gitattributes` để giữ LF |
| Windows PowerShell 5 chặn script / thiếu API .NET | Các script setup hiện được chạy trong PowerShell 7; không thay execution policy toàn máy |
| Reporting query chậm trên 101k ledger | Xem benchmark và JIT per-connection; không sửa số liệu frontend hoặc thay ngưỡng kiểm thử |

</details>
