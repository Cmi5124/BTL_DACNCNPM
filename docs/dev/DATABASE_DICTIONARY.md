# Từ điển schema PostgreSQL thực tế

Đọc catalog ai_ims_demo_v3, PostgreSQL 18.6, ngày 2026-12-05. Không đọc hàng users/sessions/audit/AI. Kiểu, nullable, default, CHECK/PK/UNIQUE/FK dưới đây lấy từ catalog thực tế; ví dụ thực tế chỉ lấy từ danh mục/nghiệp vụ giả định được cho phép. NULL nghĩa là cột tùy chọn. Các bảng riêng chỉ có giá trị tự tạo ghi rõ MINH HỌA, không công bố bản ghi thật; password/token hash được che hoàn toàn.

Tái tạo bằng `python infrastructure/scripts/document-database.py` khi historical PostgreSQL đang chạy. Lệnh chỉ SELECT catalog và các bảng cho phép; không dùng credential trong source. [Tổng quan, ERD, công thức, quyền](../../README_DATABASE.md).

## _sqlx_migrations

Metadata của SQLx; không sửa bằng tay.

| Cột | Kiểu | NULL | Default | Ý nghĩa | Ví dụ an toàn |
|---|---|---|---|---|---|
| version | bigint | Không | — | Phiên bản migration. | 1 (MINH HỌA, không đọc từ DB riêng) |
| description | text | Không | — | Tên migration. | "Nội dung minh họa, không phải bản ghi thật" (MINH HỌA, không đọc từ DB riêng) |
| installed_on | timestamp with time zone | Không | now() | Thời điểm SQLx áp migration. | "2026-12-05T00:00:00+07:00" (MINH HỌA, không đọc từ DB riêng) |
| success | boolean | Không | — | Migration áp thành công hay chưa. | true (MINH HỌA, không đọc từ DB riêng) |
| checksum | bytea | Không | — | Checksum migration, không phải băm mật khẩu. | Metadata bytea do SQLx quản lý; không phải password hash |
| execution_time | bigint | Không | — | Thời gian thực thi migration do SQLx quản lý. | 1 (MINH HỌA, không đọc từ DB riêng) |

Ràng buộc và quan hệ FK (định nghĩa thực tế):

- `_sqlx_migrations_checksum_not_null`: `NOT NULL checksum`
- `_sqlx_migrations_description_not_null`: `NOT NULL description`
- `_sqlx_migrations_execution_time_not_null`: `NOT NULL execution_time`
- `_sqlx_migrations_installed_on_not_null`: `NOT NULL installed_on`
- `_sqlx_migrations_pkey`: `PRIMARY KEY (version)`
- `_sqlx_migrations_success_not_null`: `NOT NULL success`
- `_sqlx_migrations_version_not_null`: `NOT NULL version`

## ai_conversations

Hội thoại endpoint AI cũ; Agent mới không lưu hội thoại.

| Cột | Kiểu | NULL | Default | Ý nghĩa | Ví dụ an toàn |
|---|---|---|---|---|---|
| id | uuid | Không | gen_random_uuid() | Khóa định danh bản ghi. | "00000000-0000-0000-0000-000000000001" (MINH HỌA, không đọc từ DB riêng) |
| user_id | uuid | Không | — | Tài khoản liên quan. | "00000000-0000-0000-0000-000000000001" (MINH HỌA, không đọc từ DB riêng) |
| warehouse_id | uuid | Có | — | Kho liên quan/phạm vi nghiệp vụ. | "00000000-0000-0000-0000-000000000001" (MINH HỌA, không đọc từ DB riêng) |
| created_at | timestamp with time zone | Không | now() | Thời điểm tạo thực tế. | "2026-12-05T00:00:00+07:00" (MINH HỌA, không đọc từ DB riêng) |

Ràng buộc và quan hệ FK (định nghĩa thực tế):

- `ai_conversations_created_at_not_null`: `NOT NULL created_at`
- `ai_conversations_id_not_null`: `NOT NULL id`
- `ai_conversations_pkey`: `PRIMARY KEY (id)`
- `ai_conversations_user_id_fkey`: `FOREIGN KEY (user_id) REFERENCES users(id)`
- `ai_conversations_user_id_not_null`: `NOT NULL user_id`
- `ai_conversations_warehouse_id_fkey`: `FOREIGN KEY (warehouse_id) REFERENCES warehouses(id)`

## ai_messages

Nội dung/metadata endpoint AI cũ; không dùng làm tri thức tự học.

| Cột | Kiểu | NULL | Default | Ý nghĩa | Ví dụ an toàn |
|---|---|---|---|---|---|
| id | uuid | Không | gen_random_uuid() | Khóa định danh bản ghi. | "00000000-0000-0000-0000-000000000001" (MINH HỌA, không đọc từ DB riêng) |
| conversation_id | uuid | Không | — | Hội thoại cha. | "00000000-0000-0000-0000-000000000001" (MINH HỌA, không đọc từ DB riêng) |
| role | text | Không | — | Vai trò của tin nhắn, user hoặc assistant. | "assistant" (MINH HỌA, không đọc từ DB riêng) |
| content | text | Không | — | Nội dung hội thoại riêng; không lấy làm ví dụ. | "Nội dung minh họa, không phải bản ghi thật" (MINH HỌA, không đọc từ DB riêng) |
| metadata | jsonb | Không | '{}'::jsonb | Metadata xác thực kết quả AI cũ; không lấy raw traces làm ví dụ. | {} (MINH HỌA, không đọc từ DB riêng) |
| created_at | timestamp with time zone | Không | now() | Thời điểm tạo thực tế. | "2026-12-05T00:00:00+07:00" (MINH HỌA, không đọc từ DB riêng) |

Ràng buộc và quan hệ FK (định nghĩa thực tế):

- `ai_messages_content_not_null`: `NOT NULL content`
- `ai_messages_conversation_id_fkey`: `FOREIGN KEY (conversation_id) REFERENCES ai_conversations(id)`
- `ai_messages_conversation_id_not_null`: `NOT NULL conversation_id`
- `ai_messages_created_at_not_null`: `NOT NULL created_at`
- `ai_messages_id_not_null`: `NOT NULL id`
- `ai_messages_metadata_not_null`: `NOT NULL metadata`
- `ai_messages_pkey`: `PRIMARY KEY (id)`
- `ai_messages_role_check`: `CHECK ((role = ANY (ARRAY['user'::text, 'assistant'::text])))`
- `ai_messages_role_not_null`: `NOT NULL role`

## audit_logs

Nhật ký thao tác bất biến; inspector không được đọc.

| Cột | Kiểu | NULL | Default | Ý nghĩa | Ví dụ an toàn |
|---|---|---|---|---|---|
| id | uuid | Không | gen_random_uuid() | Khóa định danh bản ghi. | "00000000-0000-0000-0000-000000000001" (MINH HỌA, không đọc từ DB riêng) |
| actor_id | uuid | Không | — | Người thực hiện thao tác. | "00000000-0000-0000-0000-000000000001" (MINH HỌA, không đọc từ DB riêng) |
| warehouse_id | uuid | Có | — | Kho liên quan/phạm vi nghiệp vụ. | "00000000-0000-0000-0000-000000000001" (MINH HỌA, không đọc từ DB riêng) |
| action | text | Không | — | Loại thao tác kiểm toán. | "POST" (MINH HỌA, không đọc từ DB riêng) |
| entity_type | text | Không | — | Loại đối tượng kiểm toán. | "stock_transaction" (MINH HỌA, không đọc từ DB riêng) |
| entity_id | uuid | Không | — | Định danh đối tượng kiểm toán. | "00000000-0000-0000-0000-000000000001" (MINH HỌA, không đọc từ DB riêng) |
| details | jsonb | Không | '{}'::jsonb | Metadata kiểm toán; không đưa nội dung riêng vào tài liệu. | {} (MINH HỌA, không đọc từ DB riêng) |
| created_at | timestamp with time zone | Không | now() | Thời điểm tạo thực tế. | "2026-12-05T00:00:00+07:00" (MINH HỌA, không đọc từ DB riêng) |

Ràng buộc và quan hệ FK (định nghĩa thực tế):

- `audit_logs_action_not_null`: `NOT NULL action`
- `audit_logs_actor_id_fkey`: `FOREIGN KEY (actor_id) REFERENCES users(id)`
- `audit_logs_actor_id_not_null`: `NOT NULL actor_id`
- `audit_logs_created_at_not_null`: `NOT NULL created_at`
- `audit_logs_details_not_null`: `NOT NULL details`
- `audit_logs_entity_id_not_null`: `NOT NULL entity_id`
- `audit_logs_entity_type_not_null`: `NOT NULL entity_type`
- `audit_logs_id_not_null`: `NOT NULL id`
- `audit_logs_pkey`: `PRIMARY KEY (id)`
- `audit_logs_warehouse_id_fkey`: `FOREIGN KEY (warehouse_id) REFERENCES warehouses(id)`

## categories

Nhóm phân loại sản phẩm.

| Cột | Kiểu | NULL | Default | Ý nghĩa | Ví dụ an toàn |
|---|---|---|---|---|---|
| id | uuid | Không | gen_random_uuid() | Khóa định danh bản ghi. | "25e78831-2775-5c91-b002-c4eacccb3df4" |
| code | text | Không | — | Mã nghiệp vụ duy nhất. | "CAT04" |
| name | text | Không | — | Tên hiển thị. | "Màn hình" |
| active | boolean | Không | true | Cho phép thực hiện nghiệp vụ mới; lịch sử vẫn giữ. | true |
| created_at | timestamp with time zone | Không | now() | Thời điểm tạo thực tế. | "2026-12-05T03:27:00.346797+00:00" |
| updated_at | timestamp with time zone | Không | now() | Thời điểm cập nhật thực tế. | "2026-12-05T03:27:00.346797+00:00" |

Ràng buộc và quan hệ FK (định nghĩa thực tế):

- `categories_active_not_null`: `NOT NULL active`
- `categories_code_check`: `CHECK (((length(code) >= 1) AND (length(code) <= 40)))`
- `categories_code_key`: `UNIQUE (code)`
- `categories_code_not_null`: `NOT NULL code`
- `categories_created_at_not_null`: `NOT NULL created_at`
- `categories_id_not_null`: `NOT NULL id`
- `categories_name_check`: `CHECK (((length(name) >= 1) AND (length(name) <= 160)))`
- `categories_name_not_null`: `NOT NULL name`
- `categories_pkey`: `PRIMARY KEY (id)`
- `categories_updated_at_not_null`: `NOT NULL updated_at`

## inventory

Tồn và bình quân giá vốn hiện tại theo kho/SKU.

| Cột | Kiểu | NULL | Default | Ý nghĩa | Ví dụ an toàn |
|---|---|---|---|---|---|
| warehouse_id | uuid | Không | — | Kho liên quan/phạm vi nghiệp vụ. | "29a49117-30cc-53be-b48a-a9474bb0f162" |
| product_id | uuid | Không | — | SKU liên quan. | "07d72f68-d0a3-5a1d-a05e-4bae8b0288e1" |
| quantity | bigint | Không | 0 | Số lượng nguyên; ràng buộc khác nhau giữa tồn và dòng phiếu. | 0 |
| average_cost | numeric(24,6) | Không | 0 | Giá vốn bình quân hiện tại; chỉ thay khi nhập. | 304209.861423 |
| minimum_stock | bigint | Không | 0 | Dưới mức này là thiếu hàng. | 13 |
| target_stock | bigint | Không | 0 | Mục tiêu dùng để đề xuất bổ sung. | 55 |
| maximum_stock | bigint | Không | 0 | Trên mức này là dư thừa. | 110 |
| updated_at | timestamp with time zone | Không | now() | Thời điểm cập nhật thực tế. | "2026-12-05T03:27:00.346797+00:00" |

Ràng buộc và quan hệ FK (định nghĩa thực tế):

- `inventory_average_cost_check`: `CHECK ((average_cost >= (0)::numeric))`
- `inventory_average_cost_not_null`: `NOT NULL average_cost`
- `inventory_check`: `CHECK (((minimum_stock <= target_stock) AND (target_stock <= maximum_stock)))`
- `inventory_maximum_stock_not_null`: `NOT NULL maximum_stock`
- `inventory_minimum_stock_check`: `CHECK ((minimum_stock >= 0))`
- `inventory_minimum_stock_not_null`: `NOT NULL minimum_stock`
- `inventory_pkey`: `PRIMARY KEY (warehouse_id, product_id)`
- `inventory_product_id_fkey`: `FOREIGN KEY (product_id) REFERENCES products(id)`
- `inventory_product_id_not_null`: `NOT NULL product_id`
- `inventory_quantity_check`: `CHECK ((quantity >= 0))`
- `inventory_quantity_not_null`: `NOT NULL quantity`
- `inventory_target_stock_not_null`: `NOT NULL target_stock`
- `inventory_updated_at_not_null`: `NOT NULL updated_at`
- `inventory_warehouse_id_fkey`: `FOREIGN KEY (warehouse_id) REFERENCES warehouses(id)`
- `inventory_warehouse_id_not_null`: `NOT NULL warehouse_id`

## products

Danh mục SKU và giá nhập tham khảo.

| Cột | Kiểu | NULL | Default | Ý nghĩa | Ví dụ an toàn |
|---|---|---|---|---|---|
| id | uuid | Không | gen_random_uuid() | Khóa định danh bản ghi. | "00c5cca5-e630-56fc-ab69-713d60dceb37" |
| sku | text | Không | — | Mã định danh sản phẩm duy nhất. | "SP349" |
| name | text | Không | — | Tên hiển thị. | "Card mạng PCIe TS-349" |
| category_id | uuid | Không | — | Danh mục của SKU. | "f2f7689a-4bbe-554e-9fa9-f379df6bc83d" |
| purchase_price | numeric(24,6) | Không | — | Giá tham khảo, không thay cho giá receipt lịch sử. | 995000.0 |
| active | boolean | Không | true | Cho phép thực hiện nghiệp vụ mới; lịch sử vẫn giữ. | true |
| created_at | timestamp with time zone | Không | now() | Thời điểm tạo thực tế. | "2026-12-05T03:27:00.346797+00:00" |
| updated_at | timestamp with time zone | Không | now() | Thời điểm cập nhật thực tế. | "2026-12-05T03:27:00.346797+00:00" |

Ràng buộc và quan hệ FK (định nghĩa thực tế):

- `products_active_not_null`: `NOT NULL active`
- `products_category_id_fkey`: `FOREIGN KEY (category_id) REFERENCES categories(id)`
- `products_category_id_not_null`: `NOT NULL category_id`
- `products_created_at_not_null`: `NOT NULL created_at`
- `products_id_not_null`: `NOT NULL id`
- `products_name_check`: `CHECK (((length(name) >= 1) AND (length(name) <= 200)))`
- `products_name_not_null`: `NOT NULL name`
- `products_pkey`: `PRIMARY KEY (id)`
- `products_purchase_price_check`: `CHECK ((purchase_price >= (0)::numeric))`
- `products_purchase_price_not_null`: `NOT NULL purchase_price`
- `products_sku_check`: `CHECK (((length(sku) >= 1) AND (length(sku) <= 64)))`
- `products_sku_key`: `UNIQUE (sku)`
- `products_sku_not_null`: `NOT NULL sku`
- `products_updated_at_not_null`: `NOT NULL updated_at`

## roles

Các vai trò ứng dụng.

| Cột | Kiểu | NULL | Default | Ý nghĩa | Ví dụ an toàn |
|---|---|---|---|---|---|
| id | uuid | Không | — | Khóa định danh bản ghi. | "0320a85c-0faa-47b0-9647-1bf0ea105811" |
| name | text | Không | — | Tên hiển thị. | "STAFF" |

Ràng buộc và quan hệ FK (định nghĩa thực tế):

- `roles_id_not_null`: `NOT NULL id`
- `roles_name_check`: `CHECK ((name = ANY (ARRAY['ADMIN'::text, 'MANAGER'::text, 'STAFF'::text])))`
- `roles_name_key`: `UNIQUE (name)`
- `roles_name_not_null`: `NOT NULL name`
- `roles_pkey`: `PRIMARY KEY (id)`

## seed_history

Marker idempotence được commit cùng toàn bộ seed.

| Cột | Kiểu | NULL | Default | Ý nghĩa | Ví dụ an toàn |
|---|---|---|---|---|---|
| name | text | Không | — | Tên hiển thị. | "Nội dung minh họa, không phải bản ghi thật" (MINH HỌA, không đọc từ DB riêng) |
| created_at | timestamp with time zone | Không | now() | Thời điểm tạo thực tế. | "2026-12-05T00:00:00+07:00" (MINH HỌA, không đọc từ DB riêng) |

Ràng buộc và quan hệ FK (định nghĩa thực tế):

- `seed_history_created_at_not_null`: `NOT NULL created_at`
- `seed_history_name_not_null`: `NOT NULL name`
- `seed_history_pkey`: `PRIMARY KEY (name)`

## sessions

Phiên đăng nhập có thời hạn; inspector không được đọc.

| Cột | Kiểu | NULL | Default | Ý nghĩa | Ví dụ an toàn |
|---|---|---|---|---|---|
| token_hash | text | Không | — | Băm token phiên; dữ liệu riêng, không đưa vào ví dụ/log/model. | REDACTED — không đưa hash thật/ví dụ có thể đăng nhập |
| user_id | uuid | Không | — | Tài khoản liên quan. | "00000000-0000-0000-0000-000000000001" (MINH HỌA, không đọc từ DB riêng) |
| expires_at | timestamp with time zone | Không | — | Hạn phiên đăng nhập. | "2026-12-05T00:00:00+07:00" (MINH HỌA, không đọc từ DB riêng) |
| created_at | timestamp with time zone | Không | now() | Thời điểm tạo thực tế. | "2026-12-05T00:00:00+07:00" (MINH HỌA, không đọc từ DB riêng) |

Ràng buộc và quan hệ FK (định nghĩa thực tế):

- `sessions_created_at_not_null`: `NOT NULL created_at`
- `sessions_expires_at_not_null`: `NOT NULL expires_at`
- `sessions_pkey`: `PRIMARY KEY (token_hash)`
- `sessions_token_hash_not_null`: `NOT NULL token_hash`
- `sessions_user_id_fkey`: `FOREIGN KEY (user_id) REFERENCES users(id)`
- `sessions_user_id_not_null`: `NOT NULL user_id`

## stock_movements

Ledger bất biến phát sinh duy nhất khi ghi sổ.

| Cột | Kiểu | NULL | Default | Ý nghĩa | Ví dụ an toàn |
|---|---|---|---|---|---|
| id | uuid | Không | gen_random_uuid() | Khóa định danh bản ghi. | "0000ae51-5fdf-437b-9a75-a1ef210379f9" |
| transaction_id | uuid | Không | — | Phiếu cha. | "944eb43c-9543-5183-944f-e6a2e7c18865" |
| item_id | uuid | Không | — | Dòng phiếu sinh ledger, duy nhất. | "de50225b-6eae-4b78-b3b4-e7e6988c6420" |
| warehouse_id | uuid | Không | — | Kho liên quan/phạm vi nghiệp vụ. | "3f00cbba-8c37-5913-ad2d-4933583415f4" |
| product_id | uuid | Không | — | SKU liên quan. | "c0d8060a-fa30-5444-b7dd-51b0ec157d5a" |
| quantity_delta | bigint | Không | — | Biến động có dấu; IN dương, OUT âm. | -13 |
| unit_cost | numeric(24,6) | Không | — | Đơn giá nhập hoặc giá vốn ghi trong ledger; xem bảng/nghiệp vụ. | 256230.03583 |
| balance_after | bigint | Không | — | Tồn sau dòng ledger. | 60 |
| occurred_at | timestamp with time zone | Không | — | Thời điểm nghiệp vụ; tổng hợp theo Asia/Ho_Chi_Minh. | "2025-01-16T02:29:12+00:00" |
| created_at | timestamp with time zone | Không | now() | Thời điểm tạo thực tế. | "2026-12-05T03:27:00.346797+00:00" |

Ràng buộc và quan hệ FK (định nghĩa thực tế):

- `stock_movements_balance_after_check`: `CHECK ((balance_after >= 0))`
- `stock_movements_balance_after_not_null`: `NOT NULL balance_after`
- `stock_movements_created_at_not_null`: `NOT NULL created_at`
- `stock_movements_id_not_null`: `NOT NULL id`
- `stock_movements_item_id_fkey`: `FOREIGN KEY (item_id) REFERENCES stock_transaction_items(id)`
- `stock_movements_item_id_key`: `UNIQUE (item_id)`
- `stock_movements_item_id_not_null`: `NOT NULL item_id`
- `stock_movements_occurred_at_not_null`: `NOT NULL occurred_at`
- `stock_movements_pkey`: `PRIMARY KEY (id)`
- `stock_movements_product_id_fkey`: `FOREIGN KEY (product_id) REFERENCES products(id)`
- `stock_movements_product_id_not_null`: `NOT NULL product_id`
- `stock_movements_quantity_delta_check`: `CHECK ((quantity_delta <> 0))`
- `stock_movements_quantity_delta_not_null`: `NOT NULL quantity_delta`
- `stock_movements_transaction_id_fkey`: `FOREIGN KEY (transaction_id) REFERENCES stock_transactions(id)`
- `stock_movements_transaction_id_not_null`: `NOT NULL transaction_id`
- `stock_movements_unit_cost_check`: `CHECK ((unit_cost >= (0)::numeric))`
- `stock_movements_unit_cost_not_null`: `NOT NULL unit_cost`
- `stock_movements_warehouse_id_fkey`: `FOREIGN KEY (warehouse_id) REFERENCES warehouses(id)`
- `stock_movements_warehouse_id_not_null`: `NOT NULL warehouse_id`

## stock_transaction_items

Các dòng SKU trên phiếu.

| Cột | Kiểu | NULL | Default | Ý nghĩa | Ví dụ an toàn |
|---|---|---|---|---|---|
| id | uuid | Không | gen_random_uuid() | Khóa định danh bản ghi. | "00001fd5-a863-470d-808c-08d01ecebf50" |
| transaction_id | uuid | Không | — | Phiếu cha. | "8e1e7547-7f49-51a5-9221-d80bc8c6b18b" |
| product_id | uuid | Không | — | SKU liên quan. | "d14f1e41-c097-5e7b-a959-4107f7fbe1b3" |
| quantity | bigint | Không | — | Số lượng nguyên; ràng buộc khác nhau giữa tồn và dòng phiếu. | 10 |
| unit_cost | numeric(24,6) | Không | — | Đơn giá nhập hoặc giá vốn ghi trong ledger; xem bảng/nghiệp vụ. | 0.0 |
| posted_unit_cost | numeric(24,6) | Có | — | Giá vốn đã chụp khi ghi sổ. | 2168360.370685 |

Ràng buộc và quan hệ FK (định nghĩa thực tế):

- `stock_transaction_items_id_not_null`: `NOT NULL id`
- `stock_transaction_items_pkey`: `PRIMARY KEY (id)`
- `stock_transaction_items_posted_unit_cost_check`: `CHECK ((posted_unit_cost >= (0)::numeric))`
- `stock_transaction_items_product_id_fkey`: `FOREIGN KEY (product_id) REFERENCES products(id)`
- `stock_transaction_items_product_id_not_null`: `NOT NULL product_id`
- `stock_transaction_items_quantity_check`: `CHECK (((quantity >= 1) AND (quantity <= 1000000000)))`
- `stock_transaction_items_quantity_not_null`: `NOT NULL quantity`
- `stock_transaction_items_transaction_id_fkey`: `FOREIGN KEY (transaction_id) REFERENCES stock_transactions(id)`
- `stock_transaction_items_transaction_id_not_null`: `NOT NULL transaction_id`
- `stock_transaction_items_transaction_id_product_id_key`: `UNIQUE (transaction_id, product_id)`
- `stock_transaction_items_unit_cost_check`: `CHECK ((unit_cost >= (0)::numeric))`
- `stock_transaction_items_unit_cost_not_null`: `NOT NULL unit_cost`

## stock_transactions

Đầu phiếu và vòng đời phê duyệt.

| Cột | Kiểu | NULL | Default | Ý nghĩa | Ví dụ an toàn |
|---|---|---|---|---|---|
| id | uuid | Không | gen_random_uuid() | Khóa định danh bản ghi. | "0003ab75-9861-55ee-ae15-ce0205c8cde3" |
| code | text | Không | — | Mã nghiệp vụ duy nhất. | "HIST-V3-OUT-20260921-18444" |
| warehouse_id | uuid | Không | — | Kho liên quan/phạm vi nghiệp vụ. | "29a49117-30cc-53be-b48a-a9474bb0f162" |
| supplier_id | uuid | Có | — | Nhà cung cấp tùy chọn của phiếu nhập. | null |
| kind | text | Không | — | IN nhập hoặc OUT xuất. | "OUT" |
| status | text | Không | 'DRAFT'::text | DRAFT, PENDING, POSTED hoặc CANCELLED. | "POSTED" |
| notes | text | Không | ''::text | Ghi chú người dùng, luôn là dữ liệu inert. | "Synthetic historical v3; business date is simulated, creation/posting time is actual" |
| created_by | uuid | Không | — | Người tạo phiếu. | "ae6c10d0-0b13-554c-b976-a05d8a18f0cc" |
| posted_by | uuid | Có | — | Người ghi sổ. | "ae6c10d0-0b13-554c-b976-a05d8a18f0cc" |
| created_at | timestamp with time zone | Không | now() | Thời điểm tạo thực tế. | "2026-12-05T03:27:00.346797+00:00" |
| occurred_at | timestamp with time zone | Không | now() | Thời điểm nghiệp vụ; tổng hợp theo Asia/Ho_Chi_Minh. | "2026-09-21T02:05:21+00:00" |
| posted_at | timestamp with time zone | Có | — | Thời điểm ghi sổ thực tế. | "2026-12-05T03:27:00.346797+00:00" |
| updated_at | timestamp with time zone | Không | now() | Thời điểm cập nhật thực tế. | "2026-12-05T03:27:00.346797+00:00" |

Ràng buộc và quan hệ FK (định nghĩa thực tế):

- `stock_transactions_check`: `CHECK (((status = 'POSTED'::text) = (posted_at IS NOT NULL)))`
- `stock_transactions_code_key`: `UNIQUE (code)`
- `stock_transactions_code_not_null`: `NOT NULL code`
- `stock_transactions_created_at_not_null`: `NOT NULL created_at`
- `stock_transactions_created_by_fkey`: `FOREIGN KEY (created_by) REFERENCES users(id)`
- `stock_transactions_created_by_not_null`: `NOT NULL created_by`
- `stock_transactions_id_not_null`: `NOT NULL id`
- `stock_transactions_kind_check`: `CHECK ((kind = ANY (ARRAY['IN'::text, 'OUT'::text])))`
- `stock_transactions_kind_not_null`: `NOT NULL kind`
- `stock_transactions_notes_check`: `CHECK ((length(notes) <= 2000))`
- `stock_transactions_notes_not_null`: `NOT NULL notes`
- `stock_transactions_occurred_at_not_null`: `NOT NULL occurred_at`
- `stock_transactions_pkey`: `PRIMARY KEY (id)`
- `stock_transactions_posted_by_fkey`: `FOREIGN KEY (posted_by) REFERENCES users(id)`
- `stock_transactions_status_check`: `CHECK ((status = ANY (ARRAY['DRAFT'::text, 'PENDING'::text, 'POSTED'::text, 'CANCELLED'::text])))`
- `stock_transactions_status_not_null`: `NOT NULL status`
- `stock_transactions_supplier_id_fkey`: `FOREIGN KEY (supplier_id) REFERENCES suppliers(id)`
- `stock_transactions_updated_at_not_null`: `NOT NULL updated_at`
- `stock_transactions_warehouse_id_fkey`: `FOREIGN KEY (warehouse_id) REFERENCES warehouses(id)`
- `stock_transactions_warehouse_id_not_null`: `NOT NULL warehouse_id`

## suppliers

Danh mục nhà cung cấp.

| Cột | Kiểu | NULL | Default | Ý nghĩa | Ví dụ an toàn |
|---|---|---|---|---|---|
| id | uuid | Không | gen_random_uuid() | Khóa định danh bản ghi. | "059ee4d9-92f5-5eb8-a225-c5aa3a4219cd" |
| code | text | Không | — | Mã nghiệp vụ duy nhất. | "SUP009" |
| name | text | Không | — | Tên hiển thị. | "Nhà cung cấp TechSupply 09" |
| contact | text | Không | ''::text | Thông tin liên hệ nhà cung cấp giả định. | "Synthetic supplier profile; lead time not an operational fact" |
| active | boolean | Không | true | Cho phép thực hiện nghiệp vụ mới; lịch sử vẫn giữ. | true |
| created_at | timestamp with time zone | Không | now() | Thời điểm tạo thực tế. | "2026-12-05T03:27:00.346797+00:00" |
| updated_at | timestamp with time zone | Không | now() | Thời điểm cập nhật thực tế. | "2026-12-05T03:27:00.346797+00:00" |

Ràng buộc và quan hệ FK (định nghĩa thực tế):

- `suppliers_active_not_null`: `NOT NULL active`
- `suppliers_code_check`: `CHECK (((length(code) >= 1) AND (length(code) <= 40)))`
- `suppliers_code_key`: `UNIQUE (code)`
- `suppliers_code_not_null`: `NOT NULL code`
- `suppliers_contact_not_null`: `NOT NULL contact`
- `suppliers_created_at_not_null`: `NOT NULL created_at`
- `suppliers_id_not_null`: `NOT NULL id`
- `suppliers_name_check`: `CHECK (((length(name) >= 1) AND (length(name) <= 160)))`
- `suppliers_name_not_null`: `NOT NULL name`
- `suppliers_pkey`: `PRIMARY KEY (id)`
- `suppliers_updated_at_not_null`: `NOT NULL updated_at`

## user_roles

Một vai trò hiện hành cho mỗi tài khoản.

| Cột | Kiểu | NULL | Default | Ý nghĩa | Ví dụ an toàn |
|---|---|---|---|---|---|
| user_id | uuid | Không | — | Tài khoản liên quan. | "00000000-0000-0000-0000-000000000001" (MINH HỌA, không đọc từ DB riêng) |
| role_id | uuid | Không | — | Vai trò được gán. | "00000000-0000-0000-0000-000000000001" (MINH HỌA, không đọc từ DB riêng) |

Ràng buộc và quan hệ FK (định nghĩa thực tế):

- `user_roles_pkey`: `PRIMARY KEY (user_id)`
- `user_roles_role_id_fkey`: `FOREIGN KEY (role_id) REFERENCES roles(id)`
- `user_roles_role_id_not_null`: `NOT NULL role_id`
- `user_roles_user_id_fkey`: `FOREIGN KEY (user_id) REFERENCES users(id)`
- `user_roles_user_id_not_null`: `NOT NULL user_id`

## user_warehouses

Phạm vi kho được phép của tài khoản.

| Cột | Kiểu | NULL | Default | Ý nghĩa | Ví dụ an toàn |
|---|---|---|---|---|---|
| user_id | uuid | Không | — | Tài khoản liên quan. | "00000000-0000-0000-0000-000000000001" (MINH HỌA, không đọc từ DB riêng) |
| warehouse_id | uuid | Không | — | Kho liên quan/phạm vi nghiệp vụ. | "00000000-0000-0000-0000-000000000001" (MINH HỌA, không đọc từ DB riêng) |

Ràng buộc và quan hệ FK (định nghĩa thực tế):

- `user_warehouses_pkey`: `PRIMARY KEY (user_id, warehouse_id)`
- `user_warehouses_user_id_fkey`: `FOREIGN KEY (user_id) REFERENCES users(id)`
- `user_warehouses_user_id_not_null`: `NOT NULL user_id`
- `user_warehouses_warehouse_id_fkey`: `FOREIGN KEY (warehouse_id) REFERENCES warehouses(id)`
- `user_warehouses_warehouse_id_not_null`: `NOT NULL warehouse_id`

## users

Danh tính đăng nhập; inspector không được đọc.

| Cột | Kiểu | NULL | Default | Ý nghĩa | Ví dụ an toàn |
|---|---|---|---|---|---|
| id | uuid | Không | gen_random_uuid() | Khóa định danh bản ghi. | "00000000-0000-0000-0000-000000000001" (MINH HỌA, không đọc từ DB riêng) |
| username | text | Không | — | Tên đăng nhập duy nhất. | "demo_user" (MINH HỌA, không đọc từ DB riêng) |
| display_name | text | Không | — | Tên người dùng hiển thị. | "Nội dung minh họa, không phải bản ghi thật" (MINH HỌA, không đọc từ DB riêng) |
| password_hash | text | Không | — | Băm Argon2; dữ liệu riêng, không đưa vào ví dụ/log/model. | REDACTED — không đưa hash thật/ví dụ có thể đăng nhập |
| active | boolean | Không | true | Cho phép thực hiện nghiệp vụ mới; lịch sử vẫn giữ. | true (MINH HỌA, không đọc từ DB riêng) |
| created_at | timestamp with time zone | Không | now() | Thời điểm tạo thực tế. | "2026-12-05T00:00:00+07:00" (MINH HỌA, không đọc từ DB riêng) |
| updated_at | timestamp with time zone | Không | now() | Thời điểm cập nhật thực tế. | "2026-12-05T00:00:00+07:00" (MINH HỌA, không đọc từ DB riêng) |

Ràng buộc và quan hệ FK (định nghĩa thực tế):

- `users_active_not_null`: `NOT NULL active`
- `users_created_at_not_null`: `NOT NULL created_at`
- `users_display_name_check`: `CHECK (((length(display_name) >= 1) AND (length(display_name) <= 160)))`
- `users_display_name_not_null`: `NOT NULL display_name`
- `users_id_not_null`: `NOT NULL id`
- `users_password_hash_not_null`: `NOT NULL password_hash`
- `users_pkey`: `PRIMARY KEY (id)`
- `users_updated_at_not_null`: `NOT NULL updated_at`
- `users_username_check`: `CHECK (((length(username) >= 3) AND (length(username) <= 64)))`
- `users_username_key`: `UNIQUE (username)`
- `users_username_not_null`: `NOT NULL username`

## warehouses

Danh mục kho.

| Cột | Kiểu | NULL | Default | Ý nghĩa | Ví dụ an toàn |
|---|---|---|---|---|---|
| id | uuid | Không | gen_random_uuid() | Khóa định danh bản ghi. | "29a49117-30cc-53be-b48a-a9474bb0f162" |
| code | text | Không | — | Mã nghiệp vụ duy nhất. | "WH001" |
| name | text | Không | — | Tên hiển thị. | "Kho Hà Nội" |
| address | text | Không | ''::text | Địa chỉ kho. | "TechSupply synthetic historical scenario" |
| active | boolean | Không | true | Cho phép thực hiện nghiệp vụ mới; lịch sử vẫn giữ. | true |
| created_at | timestamp with time zone | Không | now() | Thời điểm tạo thực tế. | "2026-12-05T03:27:00.346797+00:00" |
| updated_at | timestamp with time zone | Không | now() | Thời điểm cập nhật thực tế. | "2026-12-05T03:27:00.346797+00:00" |

Ràng buộc và quan hệ FK (định nghĩa thực tế):

- `warehouses_active_not_null`: `NOT NULL active`
- `warehouses_address_not_null`: `NOT NULL address`
- `warehouses_code_check`: `CHECK (((length(code) >= 1) AND (length(code) <= 40)))`
- `warehouses_code_key`: `UNIQUE (code)`
- `warehouses_code_not_null`: `NOT NULL code`
- `warehouses_created_at_not_null`: `NOT NULL created_at`
- `warehouses_id_not_null`: `NOT NULL id`
- `warehouses_name_check`: `CHECK (((length(name) >= 1) AND (length(name) <= 160)))`
- `warehouses_name_not_null`: `NOT NULL name`
- `warehouses_pkey`: `PRIMARY KEY (id)`
- `warehouses_updated_at_not_null`: `NOT NULL updated_at`
