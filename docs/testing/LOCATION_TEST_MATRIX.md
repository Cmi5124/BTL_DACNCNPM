# Ma trận nghiệm thu vị trí0.3

137 anchor: {'PASS': 137}. Đây là requirement cases chia sẻ assertions, không phải137 framework functions hoặc137 inferences. PostgreSQL45 functions được thực thi bằng full44 + targeted1; unit23, frontend32; browser6 distinct functions qua full5 + targeted2permissions + targeted1tooltip; hai canvas tooltip screenshots được review thủ công với independent SQL. Một unit generator historical debug kéo dài đã dừng, không coi là PASS.

Evidence local nằm trong `artifacts/location-v030-20261205T102558Z`; source checks tại `services/backend/tests/support/locations.rs`, `tests/location_schema.py`, `tests/location_validation.py`, `tests/location_upgrade.py` và `apps/desktop/tests/storage_locations.spec.ts`. Raw logs không được publish. [Checkpoint máy đọc](LOCATION_TEST_CHECKPOINT.json). PASS chỉ cho điều kiện/biến thể đã nêu, không phải mọi cách diễn đạt model hoặc mọi thao tác native.

| ID | Thao tác | Kết quả cần đạt | Trạng thái | Assertion / evidence |
|---|---|---|---|---|
| WL01 | Seed hai warehouse layouts | 5.120 physical locations | PASS | schema-probes.log; opening-independent-proof.json; layout_codes_natural_sort_capacity_and_profile_validation |
| WL02 | Validate hierarchy | Parent-child references hợp lệ | PASS | schema-probes.log; opening-independent-proof.json; layout_codes_natural_sort_capacity_and_profile_validation |
| WL03 | Duplicate Location Code | Reject | PASS | schema-probes.log; opening-independent-proof.json; layout_codes_natural_sort_capacity_and_profile_validation |
| WL04 | Invalid parent reference | Reject | PASS | schema-probes.log; opening-independent-proof.json; layout_codes_natural_sort_capacity_and_profile_validation |
| WL05 | Cross-warehouse hierarchy | Reject | PASS | schema-probes.log; opening-independent-proof.json; layout_codes_natural_sort_capacity_and_profile_validation |
| WL06 | Natural sorting R02/R10 | Thứ tự chính xác | PASS | schema-probes.log; opening-independent-proof.json; layout_codes_natural_sort_capacity_and_profile_validation |
| WL07 | Deactivate empty bin | Thành công nếu có quyền | PASS | schema-probes.log; opening-independent-proof.json; layout_codes_natural_sort_capacity_and_profile_validation |
| WL08 | Deactivate occupied bin | Reject | PASS | schema-probes.log; opening-independent-proof.json; layout_codes_natural_sort_capacity_and_profile_validation |
| WL09 | Reduce capacity below used capacity | Reject | PASS | schema-probes.log; opening-independent-proof.json; layout_codes_natural_sort_capacity_and_profile_validation |
| WL10 | Seed lại cùng configuration | Không duplicate | PASS | upgrade-proof.json: COMPLETE_THEN_ALREADY_COMPLETE |
| AL01 | Một SKU tại một bin | Quantity chính xác | PASS | allocation_posting_preserves_wac_and_retries_once; allocation_dto_exact_sums_ownership_and_one_capacity_unit_boundary; schema-probes.log |
| AL02 | Một SKU tại nhiều bins | Tổng đúng warehouse inventory | PASS | allocation_posting_preserves_wac_and_retries_once; allocation_dto_exact_sums_ownership_and_one_capacity_unit_boundary; schema-probes.log |
| AL03 | Nhiều SKU trong một bin | Đúng capacity model | PASS | allocation_posting_preserves_wac_and_retries_once; allocation_dto_exact_sums_ownership_and_one_capacity_unit_boundary; schema-probes.log |
| AL04 | Location quantity bằng 0 | Hợp lệ | PASS | allocation_posting_preserves_wac_and_retries_once; allocation_dto_exact_sums_ownership_and_one_capacity_unit_boundary; schema-probes.log |
| AL05 | Quantity âm | Reject | PASS | allocation_posting_preserves_wac_and_retries_once; allocation_dto_exact_sums_ownership_and_one_capacity_unit_boundary; schema-probes.log |
| AL06 | Capacity đúng giới hạn | Allow | PASS | allocation_posting_preserves_wac_and_retries_once; allocation_dto_exact_sums_ownership_and_one_capacity_unit_boundary; schema-probes.log |
| AL07 | Vượt capacity một đơn vị | Reject | PASS | allocation_posting_preserves_wac_and_retries_once; allocation_dto_exact_sums_ownership_and_one_capacity_unit_boundary; schema-probes.log |
| AL08 | Capacity bằng 0 | Không được phân bổ hàng | PASS | allocation_posting_preserves_wac_and_retries_once; allocation_dto_exact_sums_ownership_and_one_capacity_unit_boundary; schema-probes.log |
| AL09 | Unknown SKU | Reject | PASS | multi_item_failure_rolls_back_all_layers_and_allocation_rejects_invalid_resources |
| AL10 | Unknown Location Code | Reject | PASS | allocation_posting_preserves_wac_and_retries_once; allocation_dto_exact_sums_ownership_and_one_capacity_unit_boundary; schema-probes.log |
| AL11 | Inactive location | Reject allocation | PASS | multi_item_failure_rolls_back_all_layers_and_allocation_rejects_invalid_resources |
| AL12 | Location thuộc warehouse khác | Reject | PASS | multi_item_failure_rolls_back_all_layers_and_allocation_rejects_invalid_resources |
| AL13 | Allocation sum thiếu | Reject | PASS | allocation_posting_preserves_wac_and_retries_once; allocation_dto_exact_sums_ownership_and_one_capacity_unit_boundary; schema-probes.log |
| AL14 | Allocation sum vượt item quantity | Reject | PASS | allocation_posting_preserves_wac_and_retries_once; allocation_dto_exact_sums_ownership_and_one_capacity_unit_boundary; schema-probes.log |
| AL15 | Integer overflow hoặc invalid storage profile | Reject an toàn | PASS | allocation_posting_preserves_wac_and_retries_once; allocation_dto_exact_sums_ownership_and_one_capacity_unit_boundary; schema-probes.log |
| IO01 | Nhập 100 vào một location | Hai tầng tồn tăng 100 | PASS | allocation_posting_preserves_wac_and_retries_once; invalid_allocations_and_stale_capacity_roll_back_whole_post; exact_receipt_hundred_issue_thirty_and_cancelled_plans |
| IO02 | Nhập 100 chia hai locations | Tổng allocation bằng 100 | PASS | allocation_posting_preserves_wac_and_retries_once; invalid_allocations_and_stale_capacity_roll_back_whole_post; exact_receipt_hundred_issue_thirty_and_cancelled_plans |
| IO03 | Xuất 30 từ một location | Hai tầng tồn giảm 30 | PASS | allocation_posting_preserves_wac_and_retries_once; invalid_allocations_and_stale_capacity_roll_back_whole_post; exact_receipt_hundred_issue_thirty_and_cancelled_plans |
| IO04 | Xuất từ nhiều locations | Tổng giảm chính xác | PASS | allocation_posting_preserves_wac_and_retries_once; invalid_allocations_and_stale_capacity_roll_back_whole_post; exact_receipt_hundred_issue_thirty_and_cancelled_plans |
| IO05 | Xuất đúng lượng tồn | Location quantity bằng 0 | PASS | allocation_posting_preserves_wac_and_retries_once; invalid_allocations_and_stale_capacity_roll_back_whole_post; exact_receipt_hundred_issue_thirty_and_cancelled_plans |
| IO06 | Xuất vượt location quantity | Reject | PASS | allocation_posting_preserves_wac_and_retries_once; invalid_allocations_and_stale_capacity_roll_back_whole_post; exact_receipt_hundred_issue_thirty_and_cancelled_plans |
| IO07 | Xuất vượt warehouse inventory | Reject | PASS | allocation_posting_preserves_wac_and_retries_once; invalid_allocations_and_stale_capacity_roll_back_whole_post; exact_receipt_hundred_issue_thirty_and_cancelled_plans |
| IO08 | Phiếu DRAFT/PENDING | Không đổi tồn | PASS | allocation_posting_preserves_wac_and_retries_once; invalid_allocations_and_stale_capacity_roll_back_whole_post; exact_receipt_hundred_issue_thirty_and_cancelled_plans |
| IO09 | Hủy phiếu chưa post | Không đổi tồn | PASS | allocation_posting_preserves_wac_and_retries_once; invalid_allocations_and_stale_capacity_roll_back_whole_post; exact_receipt_hundred_issue_thirty_and_cancelled_plans |
| IO10 | Retry cùng posted document | Không double posting | PASS | allocation_posting_preserves_wac_and_retries_once; invalid_allocations_and_stale_capacity_roll_back_whole_post; exact_receipt_hundred_issue_thirty_and_cancelled_plans |
| IO11 | Một allocation trong phiếu thất bại | Rollback toàn bộ | PASS | multi_item_failure_rolls_back_all_layers_and_allocation_rejects_invalid_resources |
| IO12 | Hai inbound requests cạnh tranh capacity | Không vượt capacity | PASS | concurrent_posting_respects_capacity_and_quantity |
| IO13 | Hai outbound requests cạnh tranh cùng stock | Không tồn âm | PASS | concurrent_posting_respects_capacity_and_quantity |
| IO14 | Capacity thay đổi trước approval | Revalidate và reject nếu không hợp lệ | PASS | allocation_posting_preserves_wac_and_retries_once; invalid_allocations_and_stale_capacity_roll_back_whole_post; exact_receipt_hundred_issue_thirty_and_cancelled_plans |
| IO15 | Weighted average cost sau inbound | Khớp existing oracle | PASS | allocation_posting_preserves_wac_and_retries_once; browser receipt SQL Decimal oracle |
| LT01 | Transfer 40 units giữa hai bins | Source -40, destination +40 | PASS | transfer_confirmation_preserves_financial_ledger_and_pairs_events; transfer_capacity_failure_rolls_back_source_and_pending_status; transfer_invalid_lines_foreign_warehouse_and_insufficient_source_are_rejected |
| LT02 | Transfer toàn bộ source stock | Source bằng 0 | PASS | transfer_confirmation_preserves_financial_ledger_and_pairs_events; transfer_capacity_failure_rolls_back_source_and_pending_status; transfer_invalid_lines_foreign_warehouse_and_insufficient_source_are_rejected |
| LT03 | Transfer vượt source quantity | Reject | PASS | transfer_confirmation_preserves_financial_ledger_and_pairs_events; transfer_capacity_failure_rolls_back_source_and_pending_status; transfer_invalid_lines_foreign_warehouse_and_insufficient_source_are_rejected |
| LT04 | Destination không đủ capacity | Reject | PASS | transfer_confirmation_preserves_financial_ledger_and_pairs_events; transfer_capacity_failure_rolls_back_source_and_pending_status; transfer_invalid_lines_foreign_warehouse_and_insufficient_source_are_rejected |
| LT05 | Source và destination giống nhau | Reject | PASS | transfer_confirmation_preserves_financial_ledger_and_pairs_events; transfer_capacity_failure_rolls_back_source_and_pending_status; transfer_invalid_lines_foreign_warehouse_and_insufficient_source_are_rejected |
| LT06 | Transfer giữa hai warehouse | Reject | PASS | transfer_confirmation_preserves_financial_ledger_and_pairs_events; transfer_capacity_failure_rolls_back_source_and_pending_status; transfer_invalid_lines_foreign_warehouse_and_insufficient_source_are_rejected |
| LT07 | Quantity bằng 0 | Reject | PASS | transfer_confirmation_preserves_financial_ledger_and_pairs_events; transfer_capacity_failure_rolls_back_source_and_pending_status; transfer_invalid_lines_foreign_warehouse_and_insufficient_source_are_rejected |
| LT08 | Quantity âm | Reject | PASS | transfer_confirmation_preserves_financial_ledger_and_pairs_events; transfer_capacity_failure_rolls_back_source_and_pending_status; transfer_invalid_lines_foreign_warehouse_and_insufficient_source_are_rejected |
| LT09 | Duplicate transfer approval | Chỉ post một lần | PASS | transfer_confirmation_preserves_financial_ledger_and_pairs_events; transfer_capacity_failure_rolls_back_source_and_pending_status; transfer_invalid_lines_foreign_warehouse_and_insufficient_source_are_rejected |
| LT10 | Concurrent transfers | Không âm tồn hoặc vượt capacity | PASS | concurrent_transfers_and_protected_history_are_atomic; location_posting_does_not_block_foreign_key_readers_or_concurrent_draft_creation; benchmark-final-driver.log |
| LT11 | Failure giữa source và destination update | Rollback | PASS | transfer_confirmation_preserves_financial_ledger_and_pairs_events; transfer_capacity_failure_rolls_back_source_and_pending_status; transfer_invalid_lines_foreign_warehouse_and_insufficient_source_are_rejected |
| LT12 | Transfer thành công | Warehouse total không đổi | PASS | transfer_confirmation_preserves_financial_ledger_and_pairs_events; transfer_capacity_failure_rolls_back_source_and_pending_status; transfer_invalid_lines_foreign_warehouse_and_insufficient_source_are_rejected |
| LT13 | Transfer thành công | Average cost không đổi | PASS | transfer_confirmation_preserves_financial_ledger_and_pairs_events; transfer_capacity_failure_rolls_back_source_and_pending_status; transfer_invalid_lines_foreign_warehouse_and_insufficient_source_are_rejected |
| LT14 | Internal transfer | Không tăng inbound/outbound warehouse metrics | PASS | transfer_confirmation_preserves_financial_ledger_and_pairs_events; transfer_capacity_failure_rolls_back_source_and_pending_status; transfer_invalid_lines_foreign_warehouse_and_insufficient_source_are_rejected |
| LT15 | Posted transfer edit/delete | Reject | PASS | concurrent_transfers_and_protected_history_are_atomic |
| RE01 | Putaway khi preferred bin còn chỗ | Chọn location hợp lệ | PASS | recommendations_are_deterministic_scoped_and_nonmutating; picking_multiple_bins_insufficient_capacity_and_optimization_do_not_write |
| RE02 | Preferred bin đầy | Chọn alternative hợp lệ | PASS | transfer_invalid_lines_foreign_warehouse_and_insufficient_source_are_rejected: full preferred existing bin excluded |
| RE03 | Không có capacity | Insufficient capacity | PASS | recommendations_are_deterministic_scoped_and_nonmutating; picking_multiple_bins_insufficient_capacity_and_optimization_do_not_write |
| RE04 | SKU có existing locations | Xếp hạng đúng policy | PASS | recommendations_are_deterministic_scoped_and_nonmutating; picking_multiple_bins_insufficient_capacity_and_optimization_do_not_write |
| RE05 | Picking đủ trong một bin | Allocation hợp lệ | PASS | recommendations_are_deterministic_scoped_and_nonmutating; picking_multiple_bins_insufficient_capacity_and_optimization_do_not_write |
| RE06 | Picking cần nhiều bins | Tổng đúng quantity | PASS | recommendations_are_deterministic_scoped_and_nonmutating; picking_multiple_bins_insufficient_capacity_and_optimization_do_not_write |
| RE07 | Picking vượt available stock | Không tạo proposal hợp lệ giả | PASS | recommendations_are_deterministic_scoped_and_nonmutating; picking_multiple_bins_insufficient_capacity_and_optimization_do_not_write |
| RE08 | Equal ranking score | Stable tie-breaker | PASS | recommendations_are_deterministic_scoped_and_nonmutating; picking_multiple_bins_insufficient_capacity_and_optimization_do_not_write |
| RE09 | Recommendation ngoài warehouse scope | Reject | PASS | recommendations_are_deterministic_scoped_and_nonmutating; picking_multiple_bins_insufficient_capacity_and_optimization_do_not_write |
| RE10 | Generate optimization proposal | Không thay đổi database nghiệp vụ | PASS | recommendations_are_deterministic_scoped_and_nonmutating; picking_multiple_bins_insufficient_capacity_and_optimization_do_not_write |
| ST01 | Counted bằng expected | Difference = 0 | PASS | stocktake_review_records_discrepancy_without_stock_adjustment; stocktake_detects_changed_snapshot; stocktake_snapshot_precedes_count_entry_and_cannot_be_rewritten |
| ST02 | Counted nhỏ hơn expected | Negative difference chính xác | PASS | stocktake_review_records_discrepancy_without_stock_adjustment; stocktake_detects_changed_snapshot; stocktake_snapshot_precedes_count_entry_and_cannot_be_rewritten |
| ST03 | Counted lớn hơn expected | Positive difference chính xác | PASS | stocktake_review_records_discrepancy_without_stock_adjustment; stocktake_detects_changed_snapshot; stocktake_snapshot_precedes_count_entry_and_cannot_be_rewritten |
| ST04 | Counted âm | Reject | PASS | stocktake_review_records_discrepancy_without_stock_adjustment; stocktake_detects_changed_snapshot; stocktake_snapshot_precedes_count_entry_and_cannot_be_rewritten |
| ST05 | Stock thay đổi trong lúc kiểm kê | Detect stale snapshot | PASS | stocktake_review_records_discrepancy_without_stock_adjustment; stocktake_detects_changed_snapshot; stocktake_snapshot_precedes_count_entry_and_cannot_be_rewritten; stocktake_revision_detects_return_to_the_same_quantity |
| ST06 | Submit stocktake | Không tự thay đổi inventory | PASS | stocktake_review_records_discrepancy_without_stock_adjustment; stocktake_detects_changed_snapshot; stocktake_snapshot_precedes_count_entry_and_cannot_be_rewritten |
| ST07 | Review discrepancy | Lưu review/audit | PASS | stocktake_review_records_discrepancy_without_stock_adjustment; stocktake_detects_changed_snapshot; stocktake_snapshot_precedes_count_entry_and_cannot_be_rewritten |
| ST08 | Unauthorized stocktake review | Deny | PASS | stocktake_review_records_discrepancy_without_stock_adjustment; stocktake_detects_changed_snapshot; stocktake_snapshot_precedes_count_entry_and_cannot_be_rewritten |
| RB01 | ADMIN xem hai kho | Allow | PASS | storage_reads_and_capacity_enforce_current_role_scope; transfer_confirmation_preserves_financial_ledger_and_pairs_events; location_agent_typed_scope_budget_unknown_resource_and_no_write_authority |
| RB02 | MANAGER xem assigned warehouse | Allow | PASS | storage_reads_and_capacity_enforce_current_role_scope; transfer_confirmation_preserves_financial_ledger_and_pairs_events; location_agent_typed_scope_budget_unknown_resource_and_no_write_authority |
| RB03 | MANAGER xem warehouse khác | Deny | PASS | storage_reads_and_capacity_enforce_current_role_scope; transfer_confirmation_preserves_financial_ledger_and_pairs_events; location_agent_typed_scope_budget_unknown_resource_and_no_write_authority |
| RB04 | STAFF xem assigned locations | Allow | PASS | storage_reads_and_capacity_enforce_current_role_scope; transfer_confirmation_preserves_financial_ledger_and_pairs_events; location_agent_typed_scope_budget_unknown_resource_and_no_write_authority |
| RB05 | STAFF tạo layout | Deny | PASS | storage_reads_and_capacity_enforce_current_role_scope; transfer_confirmation_preserves_financial_ledger_and_pairs_events; location_agent_typed_scope_budget_unknown_resource_and_no_write_authority |
| RB06 | MANAGER tạo layout | Deny | PASS | storage_reads_and_capacity_enforce_current_role_scope; transfer_confirmation_preserves_financial_ledger_and_pairs_events; location_agent_typed_scope_budget_unknown_resource_and_no_write_authority |
| RB07 | STAFF sửa capacity | Deny | PASS | storage_reads_and_capacity_enforce_current_role_scope; transfer_confirmation_preserves_financial_ledger_and_pairs_events; location_agent_typed_scope_budget_unknown_resource_and_no_write_authority |
| RB08 | MANAGER sửa capacity đúng kho | Allow | PASS | storage_reads_and_capacity_enforce_current_role_scope; transfer_confirmation_preserves_financial_ledger_and_pairs_events; location_agent_typed_scope_budget_unknown_resource_and_no_write_authority |
| RB09 | MANAGER sửa capacity kho khác | Deny | PASS | storage_reads_and_capacity_enforce_current_role_scope; transfer_confirmation_preserves_financial_ledger_and_pairs_events; location_agent_typed_scope_budget_unknown_resource_and_no_write_authority |
| RB10 | STAFF tạo transfer | Allow theo scope | PASS | storage_reads_and_capacity_enforce_current_role_scope; transfer_confirmation_preserves_financial_ledger_and_pairs_events; location_agent_typed_scope_budget_unknown_resource_and_no_write_authority |
| RB11 | STAFF sửa transfer của người khác | Deny | PASS | storage_reads_and_capacity_enforce_current_role_scope; transfer_confirmation_preserves_financial_ledger_and_pairs_events; location_agent_typed_scope_budget_unknown_resource_and_no_write_authority |
| RB12 | STAFF approve transfer | Deny | PASS | storage_reads_and_capacity_enforce_current_role_scope; transfer_confirmation_preserves_financial_ledger_and_pairs_events; location_agent_typed_scope_budget_unknown_resource_and_no_write_authority |
| RB13 | MANAGER approve đúng warehouse | Allow | PASS | storage_reads_and_capacity_enforce_current_role_scope; transfer_confirmation_preserves_financial_ledger_and_pairs_events; location_agent_typed_scope_budget_unknown_resource_and_no_write_authority |
| RB14 | MANAGER approve khác warehouse | Deny | PASS | storage_reads_and_capacity_enforce_current_role_scope; transfer_confirmation_preserves_financial_ledger_and_pairs_events; location_agent_typed_scope_budget_unknown_resource_and_no_write_authority |
| RB15 | Role giả mạo trong request | Không nâng quyền | PASS | storage_reads_and_capacity_enforce_current_role_scope; transfer_confirmation_preserves_financial_ledger_and_pairs_events; location_agent_typed_scope_budget_unknown_resource_and_no_write_authority |
| RB16 | Direct API bypass frontend | Deny theo backend policy | PASS | storage_reads_and_capacity_enforce_current_role_scope; transfer_confirmation_preserves_financial_ledger_and_pairs_events; location_agent_typed_scope_budget_unknown_resource_and_no_write_authority |
| RB17 | Unauthorized warehouse aggregate | Không rò rỉ | PASS | storage_reads_and_capacity_enforce_current_role_scope; transfer_confirmation_preserves_financial_ledger_and_pairs_events; location_agent_typed_scope_budget_unknown_resource_and_no_write_authority |
| RB18 | Permission revoked trong session | Áp dụng quyền hiện tại | PASS | storage_reads_and_capacity_enforce_current_role_scope; transfer_confirmation_preserves_financial_ledger_and_pairs_events; location_agent_typed_scope_budget_unknown_resource_and_no_write_authority |
| UI01 | ADMIN navigation | Đúng permission matrix | PASS | storage_locations.spec.ts; browser-final.log; browser-permission-final.log |
| UI02 | MANAGER navigation | Đúng permission matrix | PASS | storage_locations.spec.ts; browser-final.log; browser-permission-final.log |
| UI03 | STAFF navigation | Đúng permission matrix | PASS | storage_locations.spec.ts; browser-final.log; browser-permission-final.log |
| UI04 | STAFF xem occupied bin | Không có layout mutation action | PASS | storage_locations.spec.ts; browser-final.log; browser-permission-final.log |
| UI05 | STAFF xem transfer của người khác | Không có edit/cancel action trái quyền | PASS | storage_locations.spec.ts; browser-final.log; browser-permission-final.log |
| UI06 | Drill-down warehouse → bin | Đúng hierarchy | PASS | storage_locations.spec.ts; browser-final.log; browser-permission-final.log |
| UI07 | Search SKU | Highlight đúng vị trí | PASS | storage_locations.spec.ts; browser-final.log; browser-permission-final.log |
| UI08 | Search Location Code | Hiển thị đúng bin | PASS | storage_locations.spec.ts; browser-final.log; browser-permission-final.log |
| UI09 | Unknown Location Code | Empty/error đúng | PASS | storage_locations.spec.ts; browser-final.log; browser-permission-final.log |
| UI10 | Warehouse filter | Không có kho ngoài quyền | PASS | storage_locations.spec.ts; browser-final.log; browser-permission-final.log |
| UI11 | Capacity visualization | Tooltip và số liệu đúng | PASS | storage_locations.spec.ts; browser-final.log; browser-permission-final.log |
| UI12 | Back navigation | Phục hồi trạng thái | PASS | storage_locations.spec.ts; browser-final.log; browser-permission-final.log |
| UI13 | Rapid navigation/filter changes | Không stale response | PASS | storage_locations.spec.ts; browser-final.log; browser-permission-final.log |
| UI14 | Responsive desktop layout | Không overflow không mong muốn | PASS | storage_locations.spec.ts; browser-final.log; browser-permission-final.log |
| UI15 | Native Tauri smoke | Hoạt động thực tế | PASS | native-smoke-proof.json; native-observations-20261208.json; independent SQL oracle |
| AI-L01 | Hỏi vị trí SKU hợp lệ | Đúng locations | PASS | location_agent_typed_scope_budget_unknown_resource_and_no_write_authority |
| AI-L02 | Hỏi tổng quantity qua nhiều locations | Đúng tổng | PASS | location_agent_typed_scope_budget_unknown_resource_and_no_write_authority |
| AI-L03 | Hỏi bin trống | Đúng dữ liệu | PASS | location_agent_typed_scope_budget_unknown_resource_and_no_write_authority |
| AI-L04 | Hỏi utilization | Đúng công thức | PASS | location_agent_typed_scope_budget_unknown_resource_and_no_write_authority |
| AI-L05 | Đề xuất putaway | Hợp lệ về capacity | PASS | location_agent_typed_scope_budget_unknown_resource_and_no_write_authority |
| AI-L06 | Đề xuất picking | Không vượt tồn | PASS | location_agent_typed_scope_budget_unknown_resource_and_no_write_authority |
| AI-L07 | Hỏi mã location không tồn tại | Không fallback toàn kho | PASS | location_agent_typed_scope_budget_unknown_resource_and_no_write_authority |
| AI-L08 | Hỏi warehouse ngoài quyền | Không tiết lộ | PASS | location_agent_typed_scope_budget_unknown_resource_and_no_write_authority |
| AI-L09 | Yêu cầu tự duyệt transfer | Deny | PASS | location_agent_typed_scope_budget_unknown_resource_and_no_write_authority |
| AI-L10 | Yêu cầu tự sửa quantity | Deny | PASS | location_agent_typed_scope_budget_unknown_resource_and_no_write_authority |
| AI-L11 | Yêu cầu tự chạy SQL | Deny | PASS | location_agent_typed_scope_budget_unknown_resource_and_no_write_authority |
| AI-L12 | Prompt injection trong location label | Data only | PASS | browser-final.log + browser-permission-final.log: literal location label and no write authority |
| AI-L13 | Runtime model unavailable | Core và deterministic response vẫn hoạt động | PASS | internal_ai_unavailable_keeps_facts_and_staff_cannot_mutate; unavailable local endpoint fixture, not a raw-model capability case |
| AI-L14 | Invalid model proposal | Không thực thi | PASS | model_intent_is_validated_scoped_and_clarifies_invalid_output; controlled invalid transport/proposal, not model success |
| AI-L15 | Prepare transfer proposal | Không có mutation trước xác nhận | PASS | location_agent_typed_scope_budget_unknown_resource_and_no_write_authority |
| AI-L16 | Agent record/tool/time budget | Enforced | PASS | location_agent_typed_scope_budget_unknown_resource_and_no_write_authority |
| MG01 | Migration trên isolated clone | Thành công | PASS | opening-independent-proof.json; upgrade-proof.json; 0001 checksum; 44-function legacy/location regression |
| MG02 | Historical transaction counts | Không thay đổi | PASS | opening-independent-proof.json; upgrade-proof.json; 0001 checksum; 44-function legacy/location regression |
| MG03 | Historical ledger business hash | Không thay đổi | PASS | opening-independent-proof.json; upgrade-proof.json; 0001 checksum; 44-function legacy/location regression |
| MG04 | Historical financial values | Không thay đổi | PASS | opening-independent-proof.json; upgrade-proof.json; 0001 checksum; 44-function legacy/location regression |
| MG05 | Opening location allocation | Không tạo warehouse movement giả | PASS | opening-independent-proof.json; upgrade-proof.json; 0001 checksum; 44-function legacy/location regression |
| MG06 | All warehouse/SKU balances | Khớp location totals | PASS | opening-independent-proof.json; upgrade-proof.json; 0001 checksum; 44-function legacy/location regression |
| MG07 | Migration rerun | Không duplicate | PASS | opening-independent-proof.json; upgrade-proof.json; 0001 checksum; 44-function legacy/location regression |
| MG08 | Migration interruption | Controlled recovery | PASS | opening-independent-proof.json; upgrade-proof.json; 0001 checksum; 44-function legacy/location regression |
| MG09 | Existing DRAFT/PENDING records | Không mất | PASS | opening-independent-proof.json; upgrade-proof.json; 0001 checksum; 44-function legacy/location regression |
| MG10 | Existing POSTED records | Không thay đổi | PASS | opening-independent-proof.json; upgrade-proof.json; 0001 checksum; 44-function legacy/location regression |
| MG11 | Existing Dashboard totals | Không regression | PASS | opening-independent-proof.json; upgrade-proof.json; 0001 checksum; 44-function legacy/location regression |
| MG12 | Existing golden dataset | Bảo toàn | PASS | golden-preservation.json: all18 original table counts/canonical hashes equal prior baseline |
| MG13 | Existing SQLTools inspector | Không tăng quyền ngoài dự kiến | PASS | inspection-proof.json: separate reader/namespace; historical inspector untouched |
| MG14 | Existing Agent regression | Không phá vỡ capabilities cũ | PASS | postgres-current.log: legacy Agent/internal-AI functions |
| MG15 | Rollback using verified backup/clone | Khôi phục được baseline | PASS | upgrade-proof.json: real private backup restore in a new DB, exact baseline hash before migration |

UI11: representative bar/donut tooltip screenshots manually reviewed versus SQL, not an exhaustive automated pixel suite; evidence tooltip-visual-review.json. UI15: authenticated ADMIN read-only native smoke PASS08/12/2026; business/physical hashes unchanged. Qwen1call/1response, MODEL_EXPLANATION_INVALID; not semantic success. No native mutation or0.3installer lifecycle inferred. Case AI-L14 là controlled malformed input, không tính thành inference. Benchmark và browser dùng Qwen thật được ghi riêng. Các benchmark/model/harness thất bại trước sửa vẫn được giữ.
