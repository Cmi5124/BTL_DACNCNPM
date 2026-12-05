# TechSupply — Developer Documentation

V0.2.0 local implementation, baseline main/684f0be; current product name TechSupply. Source architecture/API cũ được giữ và mở rộng trong phạm vi Master. Không thêm dependency sản phẩm. Báo cáo cũ 0.1 là lịch sử, không phải kết quả chạy v0.2.

| Nội dung | Tài liệu / source |
|---|---|
| Scope/phases/quyền | [Master](docs/requirements/MASTER_V020.md), [Section8](docs/requirements/ACTIVE_HANDOFF_2026-12-05.md), [Section9](docs/requirements/ADAPTIVE_VISUALIZATION_2026-12-05.md), [plan](docs/dev/IMPLEMENTATION_V020.md) |
| Kiến trúc/code map/call graph/API | [SYSTEM_CODE_API](docs/dev/SYSTEM_CODE_API.md), [OpenAPI](docs/architecture/openapi.json), [baseline architecture](ARCHITECTURE.md) |
| Database/ERD/công thức/quyền/lifecycle | [README_DATABASE](README_DATABASE.md), [108-column dictionary](docs/dev/DATABASE_DICTIONARY.md), [sample SQL](docs/dev/database-readonly.sql) |
| Dataset/config/seed/quality/repro | [DATASET_GUIDE](docs/dev/DATASET_GUIDE.md), [scenario](datasets/historical-v3.json), [DQ checkpoint](docs/dev/HISTORICAL_DATA_CHECKPOINT.json) |
| Knowledge/catalog/authority/retrieval | [KNOWLEDGE_AGENT_LLM](docs/dev/KNOWLEDGE_AGENT_LLM.md), [manifest](knowledge/manifest.json) |
| LLM model/protocol/3 tracks/limitations | [KNOWLEDGE_AGENT_LLM](docs/dev/KNOWLEDGE_AGENT_LLM.md), [model manifest](infrastructure/ai/model.json), [evaluation checkpoint](docs/dev/EVALUATION_CHECKPOINT.json) |
| Agent registry/args/policy/budget/state | [KNOWLEDGE_AGENT_LLM](docs/dev/KNOWLEDGE_AGENT_LLM.md), [typed tools](services/backend/src/agent/tools.rs), [pipeline](services/backend/src/agent.rs) |
| Setup/VSCode/security/testing/troubleshoot | [TESTING_AND_SETUP](docs/dev/TESTING_AND_SETUP.md), [DB inspection](README_DATABASE.md) |
| Adaptive visualization/MA/drill/zoom | [SYSTEM_CODE_API](docs/dev/SYSTEM_CODE_API.md), [VIS checkpoint](docs/dev/VISUALIZATION_CHECKPOINT.json) |
| Hiệu năng/baseline/seed/overlap | [PERFORMANCE_REPORT](docs/dev/PERFORMANCE_REPORT.md) |
| Handoff/review protocol | [append-only handoff](docs/HANDOFF_CODEX_CHATGPT.md), [Web prompt](docs/PROMPT_CHATGPT_WEB.md) |
| Historical baseline tests/native/installer | [matrix](docs/testing/TEST_MATRIX.md), [native0.1](docs/testing/NATIVE_INSTALL_REPORT.md), [old lifecycle](docs/testing/INSTALLER_LIFECYCLE_REPORT.md) |
| Decisions/known limitations/license | [DECISIONS](DECISIONS.md), [KNOWN_ISSUES](KNOWN_ISSUES.md), [AGPL-3.0-only](LICENSE) |

Verified data path: React → api.ts → Axum → actual session Actor → analytics::validate_query/data → 10 bound SQL parameters → PostgreSQL JSON. Posting path giữ atomic transaction/locks/NUMERIC/immutable history. Agent thêm fresh identity/scope check mỗi tool; data/knowledge/model không cấp quyền. Inspector role chỉ SELECT business tables đã duyệt, default closed PG port; GUI SQLTools thật đã kiểm. Credentials đầy đủ chỉ ở ignored `.secrets/README_DATABASE.md`, không đưa vào repo/Sync/model/evidence công khai.

Actual current coverage: DQ40, HA30, DBI20, VIS22 anchors PASS; KN120 PASS; AG160/ADV80 definitions PASS bằng các phương pháp được ghi riêng. LM200 gồm raw193 cases (194 inferences) 60 PASS/133 FAIL và 7 policy PASS; model-assisted planner NOT_READY/interpretation tắt. Không tính fallback đúng thành raw model đúng. 12 Rust unit/15 PostgreSQL integration functions, Clippy, 23 frontend tests, type/Vite/native/NSIS build PASS. Browser regression8 functions, lifecycle14 IDs, legacy AI20 IDs và arithmetic339 checks đã chạy; xem log/report riêng để biết revision, không gọi 560 definitions là 560 functions.

Native VIS22 đã thao tác line/bar/zoom/drill/Back trên Tauri/WebView2 thật; installer TechSupply0.2 current-user cài/open/shortcut PASS, normalized payload đúng marker NSIS. Chưa rerun toàn bộ native stock lifecycle trên tên mới; không suy uninstall/version-upgrade PASS. Historical benchmark14 read workloads + six real performance inferences/actual overlap đã hoàn tất không lỗi; full preserved-volume regression/performance và source/security checks đã có evidence; publication review giữ nguyên prompt remote mới hơn.

Owner đã trực tiếp cho phép commit/push sau hoàn tất và chốt tên TechSupply; không cho phép force-push/merge/reset/rebase, public deployment, paid inference, đổi repo khác hoặc xóa data cũ. Handoff là versioned sanitized files; ChatGPT Web mặc định ANALYZE_ONLY/REVIEW, Owner mở phiên và chuyển đúng revision, không có kênh chat/automation ngầm.
