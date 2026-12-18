# Từ điển bảng vị trí — catalog PostgreSQL thật

Nguồn: candidate clone `ai_ims_location_v030_ui_20261205`, migration1–7. Chỉ metadata schema; không lấy hàng dữ liệu, password hash hoặc session. 13 bảng mới; schema public tổng31 bảng và1 view. Từ điển108 cột cũ giữ riêng trong DATABASE_DICTIONARY.md.

Quantity dùng BIGINT; phép nhân sức chứa dùng NUMERIC. `version` tăng khi lượng tồn ô thực sự đổi. `expected_quantity`/`expected_version` là snapshot kiểm kê cố định, `counted_quantity` là thực đếm, `difference` là cột generated. `cutover_batch`/`cutover_at` phân biệt tồn phân bổ đầu với nghiệp vụ nhập/xuất. ID/code/hierarchy được giữ ổn định bằng trigger ngoài các constraint liệt kê dưới.

Hướng dẫn nghiệp vụ và ERD/call graph: [WAREHOUSE_LOCATIONS](WAREHOUSE_LOCATIONS.md). View `location_capacity` trả used/maximum/remaining/utilization/occupancy_state và effective_active; chỉ dùng SELECT.

## location_setup

| Cột | Kiểu thực | Nullable | Default / generated |
|---|---|---|---|
| `warehouse_id` | uuid | NO | `—` |
| `scenario_version` | text | NO | `—` |
| `scenario_hash` | text | NO | `—` |
| `cutover_batch` | uuid | NO | `gen_random_uuid()` |
| `cutover_at` | timestamp with time zone | YES | `—` |
| `ready` | boolean | NO | `false` |
| `near_full_percent` | integer | NO | `80` |

Ràng buộc từ catalog:

- `location_cutover_balance_guard`: `TRIGGER DEFERRABLE INITIALLY DEFERRED`.
- `location_setup_check`: `CHECK (((NOT ready) OR (cutover_at IS NOT NULL)))`.
- `location_setup_cutover_batch_not_null`: `NOT NULL cutover_batch`.
- `location_setup_near_full_percent_check`: `CHECK (((near_full_percent >= 1) AND (near_full_percent <= 99)))`.
- `location_setup_near_full_percent_not_null`: `NOT NULL near_full_percent`.
- `location_setup_pkey`: `PRIMARY KEY (warehouse_id)`.
- `location_setup_ready_not_null`: `NOT NULL ready`.
- `location_setup_scenario_hash_not_null`: `NOT NULL scenario_hash`.
- `location_setup_scenario_version_not_null`: `NOT NULL scenario_version`.
- `location_setup_warehouse_id_fkey`: `FOREIGN KEY (warehouse_id) REFERENCES warehouses(id)`.
- `location_setup_warehouse_id_not_null`: `NOT NULL warehouse_id`.

## warehouse_zones

| Cột | Kiểu thực | Nullable | Default / generated |
|---|---|---|---|
| `id` | uuid | NO | `gen_random_uuid()` |
| `warehouse_id` | uuid | NO | `—` |
| `code` | text | NO | `—` |
| `name` | text | NO | `—` |
| `preferred_category_id` | uuid | YES | `—` |
| `active` | boolean | NO | `true` |

Ràng buộc từ catalog:

- `warehouse_zones_active_not_null`: `NOT NULL active`.
- `warehouse_zones_code_check`: `CHECK ((code ~ '^[A-H]$'::text))`.
- `warehouse_zones_code_not_null`: `NOT NULL code`.
- `warehouse_zones_id_not_null`: `NOT NULL id`.
- `warehouse_zones_id_warehouse_id_key`: `UNIQUE (id, warehouse_id)`.
- `warehouse_zones_name_check`: `CHECK (((length(name) >= 1) AND (length(name) <= 160)))`.
- `warehouse_zones_name_not_null`: `NOT NULL name`.
- `warehouse_zones_pkey`: `PRIMARY KEY (id)`.
- `warehouse_zones_preferred_category_id_fkey`: `FOREIGN KEY (preferred_category_id) REFERENCES categories(id)`.
- `warehouse_zones_warehouse_id_code_key`: `UNIQUE (warehouse_id, code)`.
- `warehouse_zones_warehouse_id_fkey`: `FOREIGN KEY (warehouse_id) REFERENCES warehouses(id)`.
- `warehouse_zones_warehouse_id_not_null`: `NOT NULL warehouse_id`.

## warehouse_aisles

| Cột | Kiểu thực | Nullable | Default / generated |
|---|---|---|---|
| `id` | uuid | NO | `gen_random_uuid()` |
| `warehouse_id` | uuid | NO | `—` |
| `zone_id` | uuid | NO | `—` |
| `number` | smallint | NO | `—` |
| `active` | boolean | NO | `true` |

Ràng buộc từ catalog:

- `warehouse_aisles_active_not_null`: `NOT NULL active`.
- `warehouse_aisles_id_not_null`: `NOT NULL id`.
- `warehouse_aisles_id_warehouse_id_key`: `UNIQUE (id, warehouse_id)`.
- `warehouse_aisles_number_check`: `CHECK (((number >= 1) AND (number <= 99)))`.
- `warehouse_aisles_number_not_null`: `NOT NULL number`.
- `warehouse_aisles_pkey`: `PRIMARY KEY (id)`.
- `warehouse_aisles_warehouse_id_fkey`: `FOREIGN KEY (warehouse_id) REFERENCES warehouses(id)`.
- `warehouse_aisles_warehouse_id_not_null`: `NOT NULL warehouse_id`.
- `warehouse_aisles_zone_id_not_null`: `NOT NULL zone_id`.
- `warehouse_aisles_zone_id_number_key`: `UNIQUE (zone_id, number)`.
- `warehouse_aisles_zone_id_warehouse_id_fkey`: `FOREIGN KEY (zone_id, warehouse_id) REFERENCES warehouse_zones(id, warehouse_id)`.

## warehouse_racks

| Cột | Kiểu thực | Nullable | Default / generated |
|---|---|---|---|
| `id` | uuid | NO | `gen_random_uuid()` |
| `warehouse_id` | uuid | NO | `—` |
| `aisle_id` | uuid | NO | `—` |
| `number` | smallint | NO | `—` |
| `active` | boolean | NO | `true` |

Ràng buộc từ catalog:

- `warehouse_racks_active_not_null`: `NOT NULL active`.
- `warehouse_racks_aisle_id_not_null`: `NOT NULL aisle_id`.
- `warehouse_racks_aisle_id_number_key`: `UNIQUE (aisle_id, number)`.
- `warehouse_racks_aisle_id_warehouse_id_fkey`: `FOREIGN KEY (aisle_id, warehouse_id) REFERENCES warehouse_aisles(id, warehouse_id)`.
- `warehouse_racks_id_not_null`: `NOT NULL id`.
- `warehouse_racks_id_warehouse_id_key`: `UNIQUE (id, warehouse_id)`.
- `warehouse_racks_number_check`: `CHECK (((number >= 1) AND (number <= 99)))`.
- `warehouse_racks_number_not_null`: `NOT NULL number`.
- `warehouse_racks_pkey`: `PRIMARY KEY (id)`.
- `warehouse_racks_warehouse_id_fkey`: `FOREIGN KEY (warehouse_id) REFERENCES warehouses(id)`.
- `warehouse_racks_warehouse_id_not_null`: `NOT NULL warehouse_id`.

## warehouse_locations

| Cột | Kiểu thực | Nullable | Default / generated |
|---|---|---|---|
| `id` | uuid | NO | `gen_random_uuid()` |
| `warehouse_id` | uuid | NO | `—` |
| `rack_id` | uuid | NO | `—` |
| `tier` | smallint | NO | `—` |
| `bin` | smallint | NO | `—` |
| `code` | text | NO | `—` |
| `maximum_capacity` | bigint | NO | `—` |
| `allowed_storage_classes` | _text | NO | `ARRAY['SMALL'::text, 'MEDIUM'::text, 'LARGE'::text]` |
| `allows_fragile` | boolean | NO | `true` |
| `access_priority` | integer | NO | `50` |
| `active` | boolean | NO | `true` |

Ràng buộc từ catalog:

- `warehouse_locations_access_priority_check`: `CHECK (((access_priority >= 1) AND (access_priority <= 1000)))`.
- `warehouse_locations_access_priority_not_null`: `NOT NULL access_priority`.
- `warehouse_locations_active_not_null`: `NOT NULL active`.
- `warehouse_locations_allowed_storage_classes_check`: `CHECK (((cardinality(allowed_storage_classes) > 0) AND (array_position(allowed_storage_classes, NULL::text) IS NULL) AND (allowed_storage_classes <@ ARRAY['SMALL'::text, 'MEDIUM'::text, 'LARGE'::text])))`.
- `warehouse_locations_allowed_storage_classes_not_null`: `NOT NULL allowed_storage_classes`.
- `warehouse_locations_allows_fragile_not_null`: `NOT NULL allows_fragile`.
- `warehouse_locations_bin_check`: `CHECK (((bin >= 1) AND (bin <= 99)))`.
- `warehouse_locations_bin_not_null`: `NOT NULL bin`.
- `warehouse_locations_code_check`: `CHECK (((length(code) >= 10) AND (length(code) <= 120)))`.
- `warehouse_locations_code_key`: `UNIQUE (code)`.
- `warehouse_locations_code_not_null`: `NOT NULL code`.
- `warehouse_locations_id_not_null`: `NOT NULL id`.
- `warehouse_locations_id_warehouse_id_key`: `UNIQUE (id, warehouse_id)`.
- `warehouse_locations_maximum_capacity_check`: `CHECK (((maximum_capacity >= 0) AND (maximum_capacity <= '1000000000000'::bigint)))`.
- `warehouse_locations_maximum_capacity_not_null`: `NOT NULL maximum_capacity`.
- `warehouse_locations_pkey`: `PRIMARY KEY (id)`.
- `warehouse_locations_rack_id_not_null`: `NOT NULL rack_id`.
- `warehouse_locations_rack_id_tier_bin_key`: `UNIQUE (rack_id, tier, bin)`.
- `warehouse_locations_rack_id_warehouse_id_fkey`: `FOREIGN KEY (rack_id, warehouse_id) REFERENCES warehouse_racks(id, warehouse_id)`.
- `warehouse_locations_tier_check`: `CHECK (((tier >= 1) AND (tier <= 99)))`.
- `warehouse_locations_tier_not_null`: `NOT NULL tier`.
- `warehouse_locations_warehouse_id_fkey`: `FOREIGN KEY (warehouse_id) REFERENCES warehouses(id)`.
- `warehouse_locations_warehouse_id_not_null`: `NOT NULL warehouse_id`.

## product_storage_profiles

| Cột | Kiểu thực | Nullable | Default / generated |
|---|---|---|---|
| `product_id` | uuid | NO | `—` |
| `preferred_zone` | text | NO | `—` |
| `storage_class` | text | NO | `—` |
| `capacity_units_per_item` | bigint | NO | `—` |
| `fragile` | boolean | NO | `false` |
| `demand_group` | text | NO | `—` |
| `synthetic` | boolean | NO | `true` |
| `scenario_version` | text | NO | `—` |
| `updated_at` | timestamp with time zone | NO | `now()` |

Ràng buộc từ catalog:

- `product_storage_profiles_capacity_units_per_item_check`: `CHECK (((capacity_units_per_item >= 1) AND (capacity_units_per_item <= 1000000)))`.
- `product_storage_profiles_capacity_units_per_item_not_null`: `NOT NULL capacity_units_per_item`.
- `product_storage_profiles_demand_group_check`: `CHECK ((demand_group = ANY (ARRAY['A'::text, 'B'::text, 'C'::text])))`.
- `product_storage_profiles_demand_group_not_null`: `NOT NULL demand_group`.
- `product_storage_profiles_fragile_not_null`: `NOT NULL fragile`.
- `product_storage_profiles_pkey`: `PRIMARY KEY (product_id)`.
- `product_storage_profiles_preferred_zone_check`: `CHECK ((preferred_zone ~ '^[A-H]$'::text))`.
- `product_storage_profiles_preferred_zone_not_null`: `NOT NULL preferred_zone`.
- `product_storage_profiles_product_id_fkey`: `FOREIGN KEY (product_id) REFERENCES products(id)`.
- `product_storage_profiles_product_id_not_null`: `NOT NULL product_id`.
- `product_storage_profiles_scenario_version_not_null`: `NOT NULL scenario_version`.
- `product_storage_profiles_storage_class_check`: `CHECK ((storage_class = ANY (ARRAY['SMALL'::text, 'MEDIUM'::text, 'LARGE'::text])))`.
- `product_storage_profiles_storage_class_not_null`: `NOT NULL storage_class`.
- `product_storage_profiles_synthetic_not_null`: `NOT NULL synthetic`.
- `product_storage_profiles_updated_at_not_null`: `NOT NULL updated_at`.

## inventory_locations

| Cột | Kiểu thực | Nullable | Default / generated |
|---|---|---|---|
| `warehouse_id` | uuid | NO | `—` |
| `location_id` | uuid | NO | `—` |
| `product_id` | uuid | NO | `—` |
| `quantity` | bigint | NO | `0` |
| `version` | bigint | NO | `0` |
| `updated_at` | timestamp with time zone | NO | `now()` |

Ràng buộc từ catalog:

- `inventory_locations_location_id_not_null`: `NOT NULL location_id`.
- `inventory_locations_location_id_warehouse_id_fkey`: `FOREIGN KEY (location_id, warehouse_id) REFERENCES warehouse_locations(id, warehouse_id)`.
- `inventory_locations_pkey`: `PRIMARY KEY (location_id, product_id)`.
- `inventory_locations_product_id_fkey`: `FOREIGN KEY (product_id) REFERENCES product_storage_profiles(product_id)`.
- `inventory_locations_product_id_not_null`: `NOT NULL product_id`.
- `inventory_locations_quantity_check`: `CHECK ((quantity >= 0))`.
- `inventory_locations_quantity_not_null`: `NOT NULL quantity`.
- `inventory_locations_updated_at_not_null`: `NOT NULL updated_at`.
- `inventory_locations_version_check`: `CHECK ((version >= 0))`.
- `inventory_locations_version_not_null`: `NOT NULL version`.
- `inventory_locations_warehouse_id_fkey`: `FOREIGN KEY (warehouse_id) REFERENCES warehouses(id)`.
- `inventory_locations_warehouse_id_not_null`: `NOT NULL warehouse_id`.
- `location_balance_guard`: `TRIGGER DEFERRABLE INITIALLY DEFERRED`.
- `physical_inventory_ledger_guard`: `TRIGGER DEFERRABLE INITIALLY DEFERRED`.

## transaction_item_allocations

| Cột | Kiểu thực | Nullable | Default / generated |
|---|---|---|---|
| `item_id` | uuid | NO | `—` |
| `warehouse_id` | uuid | NO | `—` |
| `product_id` | uuid | NO | `—` |
| `location_id` | uuid | NO | `—` |
| `quantity` | bigint | NO | `—` |

Ràng buộc từ catalog:

- `transaction_item_allocations_item_id_not_null`: `NOT NULL item_id`.
- `transaction_item_allocations_item_id_product_id_fkey`: `FOREIGN KEY (item_id, product_id) REFERENCES stock_transaction_items(id, product_id)`.
- `transaction_item_allocations_location_id_not_null`: `NOT NULL location_id`.
- `transaction_item_allocations_location_id_warehouse_id_fkey`: `FOREIGN KEY (location_id, warehouse_id) REFERENCES warehouse_locations(id, warehouse_id)`.
- `transaction_item_allocations_pkey`: `PRIMARY KEY (item_id, location_id)`.
- `transaction_item_allocations_product_id_fkey`: `FOREIGN KEY (product_id) REFERENCES products(id)`.
- `transaction_item_allocations_product_id_not_null`: `NOT NULL product_id`.
- `transaction_item_allocations_quantity_check`: `CHECK (((quantity >= 1) AND (quantity <= 1000000000)))`.
- `transaction_item_allocations_quantity_not_null`: `NOT NULL quantity`.
- `transaction_item_allocations_warehouse_id_fkey`: `FOREIGN KEY (warehouse_id) REFERENCES warehouses(id)`.
- `transaction_item_allocations_warehouse_id_not_null`: `NOT NULL warehouse_id`.

## location_transfers

| Cột | Kiểu thực | Nullable | Default / generated |
|---|---|---|---|
| `id` | uuid | NO | `gen_random_uuid()` |
| `code` | text | NO | `—` |
| `warehouse_id` | uuid | NO | `—` |
| `status` | text | NO | `'DRAFT'::text` |
| `notes` | text | NO | `''::text` |
| `created_by` | uuid | NO | `—` |
| `posted_by` | uuid | YES | `—` |
| `created_at` | timestamp with time zone | NO | `now()` |
| `updated_at` | timestamp with time zone | NO | `now()` |
| `posted_at` | timestamp with time zone | YES | `—` |

Ràng buộc từ catalog:

- `location_transfers_check`: `CHECK (((status = 'POSTED'::text) = (posted_at IS NOT NULL)))`.
- `location_transfers_code_key`: `UNIQUE (code)`.
- `location_transfers_code_not_null`: `NOT NULL code`.
- `location_transfers_created_at_not_null`: `NOT NULL created_at`.
- `location_transfers_created_by_fkey`: `FOREIGN KEY (created_by) REFERENCES users(id)`.
- `location_transfers_created_by_not_null`: `NOT NULL created_by`.
- `location_transfers_id_not_null`: `NOT NULL id`.
- `location_transfers_id_warehouse_id_key`: `UNIQUE (id, warehouse_id)`.
- `location_transfers_notes_check`: `CHECK ((length(notes) <= 2000))`.
- `location_transfers_notes_not_null`: `NOT NULL notes`.
- `location_transfers_pkey`: `PRIMARY KEY (id)`.
- `location_transfers_posted_by_fkey`: `FOREIGN KEY (posted_by) REFERENCES users(id)`.
- `location_transfers_status_check`: `CHECK ((status = ANY (ARRAY['DRAFT'::text, 'PENDING'::text, 'POSTED'::text, 'CANCELLED'::text])))`.
- `location_transfers_status_not_null`: `NOT NULL status`.
- `location_transfers_updated_at_not_null`: `NOT NULL updated_at`.
- `location_transfers_warehouse_id_fkey`: `FOREIGN KEY (warehouse_id) REFERENCES warehouses(id)`.
- `location_transfers_warehouse_id_not_null`: `NOT NULL warehouse_id`.

## location_transfer_items

| Cột | Kiểu thực | Nullable | Default / generated |
|---|---|---|---|
| `id` | uuid | NO | `gen_random_uuid()` |
| `transfer_id` | uuid | NO | `—` |
| `warehouse_id` | uuid | NO | `—` |
| `product_id` | uuid | NO | `—` |
| `source_location_id` | uuid | NO | `—` |
| `destination_location_id` | uuid | NO | `—` |
| `quantity` | bigint | NO | `—` |

Ràng buộc từ catalog:

- `location_transfer_items_check`: `CHECK ((source_location_id <> destination_location_id))`.
- `location_transfer_items_destination_location_id_not_null`: `NOT NULL destination_location_id`.
- `location_transfer_items_destination_location_id_warehouse__fkey`: `FOREIGN KEY (destination_location_id, warehouse_id) REFERENCES warehouse_locations(id, warehouse_id)`.
- `location_transfer_items_id_not_null`: `NOT NULL id`.
- `location_transfer_items_pkey`: `PRIMARY KEY (id)`.
- `location_transfer_items_product_id_fkey`: `FOREIGN KEY (product_id) REFERENCES product_storage_profiles(product_id)`.
- `location_transfer_items_product_id_not_null`: `NOT NULL product_id`.
- `location_transfer_items_quantity_check`: `CHECK (((quantity >= 1) AND (quantity <= 1000000000)))`.
- `location_transfer_items_quantity_not_null`: `NOT NULL quantity`.
- `location_transfer_items_source_location_id_not_null`: `NOT NULL source_location_id`.
- `location_transfer_items_source_location_id_warehouse_id_fkey`: `FOREIGN KEY (source_location_id, warehouse_id) REFERENCES warehouse_locations(id, warehouse_id)`.
- `location_transfer_items_transfer_id_not_null`: `NOT NULL transfer_id`.
- `location_transfer_items_transfer_id_product_id_source_locat_key`: `UNIQUE (transfer_id, product_id, source_location_id, destination_location_id)`.
- `location_transfer_items_transfer_id_warehouse_id_fkey`: `FOREIGN KEY (transfer_id, warehouse_id) REFERENCES location_transfers(id, warehouse_id)`.
- `location_transfer_items_warehouse_id_not_null`: `NOT NULL warehouse_id`.

## location_movements

| Cột | Kiểu thực | Nullable | Default / generated |
|---|---|---|---|
| `id` | uuid | NO | `gen_random_uuid()` |
| `warehouse_id` | uuid | NO | `—` |
| `location_id` | uuid | NO | `—` |
| `product_id` | uuid | NO | `—` |
| `quantity_delta` | bigint | NO | `—` |
| `balance_after` | bigint | NO | `—` |
| `reason` | text | NO | `—` |
| `transaction_item_id` | uuid | YES | `—` |
| `transfer_item_id` | uuid | YES | `—` |
| `cutover_batch` | uuid | YES | `—` |
| `occurred_at` | timestamp with time zone | NO | `now()` |
| `source_business_at` | timestamp with time zone | YES | `—` |
| `event_sequence` | bigint | NO | `nextval('location_movements_event_sequence_seq'::regclass)` |

Ràng buộc từ catalog:

- `location_movements_balance_after_check`: `CHECK ((balance_after >= 0))`.
- `location_movements_balance_after_not_null`: `NOT NULL balance_after`.
- `location_movements_check`: `CHECK ((((reason = ANY (ARRAY['OPENING'::text, 'IN'::text, 'TRANSFER_IN'::text])) AND (quantity_delta > 0)) OR ((reason = ANY (ARRAY['OUT'::text, 'TRANSFER_OUT'::text])) AND (quantity_delta < 0))))`.
- `location_movements_check1`: `CHECK ((((reason = 'OPENING'::text) AND (cutover_batch IS NOT NULL) AND (transaction_item_id IS NULL) AND (transfer_item_id IS NULL)) OR ((reason = ANY (ARRAY['IN'::text, 'OUT'::text])) AND (cutover_batch IS NULL) AND (transaction_item_id IS NOT NULL) AND (transfer_item_id IS NULL)) OR ((reason = ANY (ARRAY['TRANSFER_IN'::text, 'TRANSFER_OUT'::text])) AND (cutover_batch IS NULL) AND (transaction_item_id IS NULL) AND (transfer_item_id IS NOT NULL))))`.
- `location_movements_event_sequence_key`: `UNIQUE (event_sequence)`.
- `location_movements_event_sequence_not_null`: `NOT NULL event_sequence`.
- `location_movements_id_not_null`: `NOT NULL id`.
- `location_movements_location_id_not_null`: `NOT NULL location_id`.
- `location_movements_location_id_warehouse_id_fkey`: `FOREIGN KEY (location_id, warehouse_id) REFERENCES warehouse_locations(id, warehouse_id)`.
- `location_movements_occurred_at_not_null`: `NOT NULL occurred_at`.
- `location_movements_pkey`: `PRIMARY KEY (id)`.
- `location_movements_product_id_fkey`: `FOREIGN KEY (product_id) REFERENCES products(id)`.
- `location_movements_product_id_not_null`: `NOT NULL product_id`.
- `location_movements_quantity_delta_check`: `CHECK ((quantity_delta <> 0))`.
- `location_movements_quantity_delta_not_null`: `NOT NULL quantity_delta`.
- `location_movements_reason_check`: `CHECK ((reason = ANY (ARRAY['OPENING'::text, 'IN'::text, 'OUT'::text, 'TRANSFER_IN'::text, 'TRANSFER_OUT'::text])))`.
- `location_movements_reason_not_null`: `NOT NULL reason`.
- `location_movements_transaction_item_id_fkey`: `FOREIGN KEY (transaction_item_id) REFERENCES stock_transaction_items(id)`.
- `location_movements_transfer_item_id_fkey`: `FOREIGN KEY (transfer_item_id) REFERENCES location_transfer_items(id)`.
- `location_movements_warehouse_id_not_null`: `NOT NULL warehouse_id`.
- `physical_event_balance_guard`: `TRIGGER DEFERRABLE INITIALLY DEFERRED`.

## location_stocktakes

| Cột | Kiểu thực | Nullable | Default / generated |
|---|---|---|---|
| `id` | uuid | NO | `gen_random_uuid()` |
| `code` | text | NO | `—` |
| `warehouse_id` | uuid | NO | `—` |
| `location_id` | uuid | NO | `—` |
| `status` | text | NO | `'DRAFT'::text` |
| `created_by` | uuid | NO | `—` |
| `reviewed_by` | uuid | YES | `—` |
| `notes` | text | NO | `''::text` |
| `created_at` | timestamp with time zone | NO | `now()` |
| `reviewed_at` | timestamp with time zone | YES | `—` |
| `snapshot_versions` | jsonb | NO | `'{}'::jsonb` |

Ràng buộc từ catalog:

- `location_stocktakes_check`: `CHECK (((status = 'REVIEWED'::text) = (reviewed_at IS NOT NULL)))`.
- `location_stocktakes_code_key`: `UNIQUE (code)`.
- `location_stocktakes_code_not_null`: `NOT NULL code`.
- `location_stocktakes_created_at_not_null`: `NOT NULL created_at`.
- `location_stocktakes_created_by_fkey`: `FOREIGN KEY (created_by) REFERENCES users(id)`.
- `location_stocktakes_created_by_not_null`: `NOT NULL created_by`.
- `location_stocktakes_id_not_null`: `NOT NULL id`.
- `location_stocktakes_id_warehouse_id_location_id_key`: `UNIQUE (id, warehouse_id, location_id)`.
- `location_stocktakes_location_id_not_null`: `NOT NULL location_id`.
- `location_stocktakes_location_id_warehouse_id_fkey`: `FOREIGN KEY (location_id, warehouse_id) REFERENCES warehouse_locations(id, warehouse_id)`.
- `location_stocktakes_notes_check`: `CHECK ((length(notes) <= 2000))`.
- `location_stocktakes_notes_not_null`: `NOT NULL notes`.
- `location_stocktakes_pkey`: `PRIMARY KEY (id)`.
- `location_stocktakes_reviewed_by_fkey`: `FOREIGN KEY (reviewed_by) REFERENCES users(id)`.
- `location_stocktakes_snapshot_versions_check`: `CHECK ((jsonb_typeof(snapshot_versions) = 'object'::text))`.
- `location_stocktakes_snapshot_versions_not_null`: `NOT NULL snapshot_versions`.
- `location_stocktakes_status_check`: `CHECK ((status = ANY (ARRAY['DRAFT'::text, 'PENDING'::text, 'REVIEWED'::text, 'CANCELLED'::text])))`.
- `location_stocktakes_status_not_null`: `NOT NULL status`.
- `location_stocktakes_warehouse_id_not_null`: `NOT NULL warehouse_id`.

## location_stocktake_items

| Cột | Kiểu thực | Nullable | Default / generated |
|---|---|---|---|
| `id` | uuid | NO | `gen_random_uuid()` |
| `stocktake_id` | uuid | NO | `—` |
| `warehouse_id` | uuid | NO | `—` |
| `location_id` | uuid | NO | `—` |
| `product_id` | uuid | NO | `—` |
| `expected_quantity` | bigint | NO | `—` |
| `counted_quantity` | bigint | NO | `—` |
| `expected_version` | bigint | NO | `—` |
| `difference` | numeric | YES | `—` |
| `count_recorded` | boolean | NO | `true` |

Ràng buộc từ catalog:

- `location_stocktake_items_count_recorded_not_null`: `NOT NULL count_recorded`.
- `location_stocktake_items_counted_quantity_check`: `CHECK ((counted_quantity >= 0))`.
- `location_stocktake_items_counted_quantity_not_null`: `NOT NULL counted_quantity`.
- `location_stocktake_items_expected_quantity_check`: `CHECK ((expected_quantity >= 0))`.
- `location_stocktake_items_expected_quantity_not_null`: `NOT NULL expected_quantity`.
- `location_stocktake_items_expected_version_check`: `CHECK ((expected_version >= 0))`.
- `location_stocktake_items_expected_version_not_null`: `NOT NULL expected_version`.
- `location_stocktake_items_id_not_null`: `NOT NULL id`.
- `location_stocktake_items_location_id_not_null`: `NOT NULL location_id`.
- `location_stocktake_items_pkey`: `PRIMARY KEY (id)`.
- `location_stocktake_items_product_id_fkey`: `FOREIGN KEY (product_id) REFERENCES product_storage_profiles(product_id)`.
- `location_stocktake_items_product_id_not_null`: `NOT NULL product_id`.
- `location_stocktake_items_stocktake_id_not_null`: `NOT NULL stocktake_id`.
- `location_stocktake_items_stocktake_id_product_id_key`: `UNIQUE (stocktake_id, product_id)`.
- `location_stocktake_items_stocktake_id_warehouse_id_locatio_fkey`: `FOREIGN KEY (stocktake_id, warehouse_id, location_id) REFERENCES location_stocktakes(id, warehouse_id, location_id)`.
- `location_stocktake_items_warehouse_id_not_null`: `NOT NULL warehouse_id`.

## Quyền và lịch sử

Inspector chỉ có SELECT trên bảng nghiệp vụ được duyệt, không có audit/users/sessions hoặc EXECUTE posting. Runtime không thể sửa/xóa ledger/audit. Các hàm SECURITY DEFINER dùng search_path cố định; wrapper posting kiểm role/scope trước khi gọi phần WAC cũ, và mọi cập nhật nằm trong transaction. FK/ràng buộc không thay thế việc kiểm quyền HTTP.
