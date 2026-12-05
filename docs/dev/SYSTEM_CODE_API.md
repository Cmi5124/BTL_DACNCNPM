# Kiến trúc, code map và API phát triển

Current 0.2.2: Owner enabled local role-scoped RAG explanation and STAFF access within assigned warehouses. Model has no execution authority; authoritative numbers remain backend facts. Knowledge pack1.1.0 has37entries/6source fingerprints; STAFF gets approved role guidance, global scenario entries remain ADMIN-only. HTTP model endpoint allowlist/no redirects and actual internal-network Internet denial verified. See [current report](../testing/INTERNAL_AI_V022_REPORT.md). The measurements/disabled-mode descriptions below describe historical0.2.0 evidence where explicitly stated, not the new live mode.

VERIFIED từ source local: Rust/Axum/SQLx + PostgreSQL 18.6, Tauri 2/React/TypeScript/ECharts. Không thêm dependency sản phẩm trong v0.2.0. Tên hiển thị mới là **TechSupply**; package/binary nội bộ `ai-ims-*` và identifier `vn.techsupply.aiims` được giữ để không tự di chuyển nơi lưu dữ liệu WebView. `productName` thay tên installer/shortcut/metadata; không đồng nghĩa đã chạy upgrade installer thành công.

```mermaid
flowchart LR
 UI[App.tsx / AnalyticsViews / HistoricalInsights] --> API[api.ts / session in memory]
 API --> Router[lib.rs Axum router]
 Router --> Actor[auth.rs Actor extractor]
 Actor --> Analytics[analytics::data / validate_query]
 Analytics --> SQL[analytics.sql / 10 bound parameters]
 SQL --> PG[(PostgreSQL ledger + inventory)]
 Actor --> Tx[transactions::transition]
 Tx --> Post[post_stock / locks / atomic transaction]
 Post --> PG
 Actor --> Agent[agent::query]
 Agent --> Resolve[explicit range / authorized scope / rules]
 Resolve --> Tools[15 typed read tools / fresh session and role]
 Tools --> Analytics
 Tools --> KB[embedded approved knowledge]
```

## Nơi thay đổi

| Nhu cầu | File / điểm vào | Kiểm tra liên quan |
|---|---|---|
| Query/range/group/SKU | `src/analytics.rs`, `src/master.rs::ListQuery`, `src/analytics.sql` | PostgreSQL report proof + independent historical oracle |
| Đăng nhập/phạm vi kho | `src/auth.rs::Actor`, `src/agent/tools.rs::authorized_actor` | role/scope/revocation integration; không tin role từ DTO |
| Phiếu / ghi sổ | `src/transactions.rs`, migration `post_stock` | atomicity, retry idempotence, no oversell, cost Decimal |
| Dataset | `datasets/historical-v3.json`, `seed/historical.rs` | exact targets, deterministic hash, failure rollback, 40 DQ |
| Knowledge | `knowledge/manifest.json`, `src/knowledge.rs` | source hash/authority/version/scope/stale/budget |
| Agent | `src/agent.rs`, `src/agent/tools.rs` | 15 dispatch paths, policy injection, actual locks/timeouts, 160+80 definitions |
| Model protocol | `src/llm.rs`, owner `main::model-probe` | fixed local endpoints, actual tokenizer, 20s timeout/slot release |
| Biểu đồ | `lib/dates.ts`, `lib/analyticsCharts.ts`, `Chart.tsx` | Auto thresholds, real browser series/pointer zoom/drill/back/stale |
| UI trợ lý | `AgentAnswer.tsx`, `App.tsx::ask` | real Agent HTTP + SQL, inert malicious text, no STAFF nav |
| Native/title/bundle | `src-tauri/tauri.conf.json`, `WindowTitlebar.tsx` | Tauri build and actual WebView2/native verification |

Các đường Rust trong bảng tương đối với `services/backend`; UI tương đối với `apps/desktop`. [OpenAPI JSON](../architecture/openapi.json) được sinh bằng script đã review, không tự suy contract từ handler. API hiện có giữ nguyên; endpoint mới `POST /api/v1/agent/query`, ADMIN/MANAGER, strict DTO, max 1000 ký tự. `GET /analytics`/`reports` thêm `sku`, week/quarter và historical object; các key cũ giữ nghĩa cũ. `POST /ai/query` cũ còn nguyên để tương thích và chạy golden regression, không phải Agent mặc định trên UI mới.

## Hợp đồng dữ liệu

Tiền là `NUMERIC(24,6)` → chuỗi decimal; không dùng JS float để ghi giá vốn. Ngày nghiệp vụ UTC+7, range inclusive qua cận trên `<end+1`. Kho/danh mục/SKU giao nhau; SKU và danh mục trong recent documents phải khớp cùng dòng phiếu. Filter IN/OUT tác động flow; đầu/cuối kỳ luôn lấy cả hai chiều ledger. Distinct count theo danh mục/bucket không cộng được tùy ý.

`current_quantity`/`inventory_value` phản ánh inventory hiện tại; lịch sử lượng đầu/nhập/xuất/cuối dựng từ ledger. Không dựng historical monetary valuation bằng current average cost. Giá nhập lịch sử dùng receipt-weighted quantity theo SKU, độc lập filter IN/OUT. MA7/30 dùng ngày lịch kể cả zero flow; warm-up thiếu nguồn trả null. Sản phẩm mới chưa đủ 90 ngày không bị gán dead stock. Mẫu số so sánh bằng 0 được gắn trạng thái thay vì Infinity.

## Vòng đời biểu đồ

Auto: 1–31 ngày → day/bar; 32–180 → ISO week/bar; 181+ → month/line. Manual không bị đổi khi sửa khoảng. Không lấy mẫu bỏ điểm, không làm mượt đường; 36 tháng/1096 ngày giữ đủ dữ liệu gốc. Slider zoom chỉ viewport, không gọi API; refresh cùng query giữ viewport. Drill thay range/group và đồng bộ KPI/bảng, Back/Reset khôi phục snapshot phạm vi. API có cancellation và identity guard; lỗi/range mới không được giữ chart cũ như dữ liệu mới.

## Thêm API/logic

Đọc DTO/service/test hiện có trước. Dùng bind parameters, actor thật từ session; giữ error envelope `error.code/message`, body 64 KiB, timeout/pool/CORS giới hạn hiện tại. Nếu thêm metric phải khai báo basis/period/unit/unsupported trường hợp, có oracle độc lập (đặc biệt Decimal/calendar). Cập nhật generator OpenAPI và chạy lại; generator chỉ kiểm tra JSON/construction, chưa thay thế external OpenAPI conformance validator. Không sửa migration 0001 đã áp; thay schema cần migration mới và đánh giá riêng.
