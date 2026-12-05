Source: https://github.com/Cmi5124/BTL_DACNCNPM/blob/main/docs/PROMPT_CHATGPT_WEB.md
GitHub blob SHA: e84bd4fb019da104be2f7bf3104d9839eae1d3b6
Imported additively; existing local prompt/worktree was not replaced. Owner separately authorized commit/push after task completion.

# 9. ACTIVE UI UPDATE — Adaptive Granularity & Semantic Zoom (2026-12-05)

Owner phản hồi biểu đồ “Nhập – xuất theo ngày” trong kỳ 01/12/2023–30/11/2026 khó nhìn vì mật độ hiển thị quá lớn. Đây là yêu cầu bổ sung cho Master Prompt và Section 8 đang thực hiện; không khởi động lại các phase đã hoàn thành. Mục tiêu là readability và khả năng khám phá dữ liệu, không thay đổi số liệu hoặc giảm độ chi tiết của database.

## 9.1. Baseline và impact

Remote baseline đã quan sát: apps/desktop/src/lib/analyticsCharts.ts có movementOption tạo hai bar series, dataZoom slider/inside khi hơn 24 buckets, mặc định toàn range 0–100; AnalyticsViews.tsx chia sẻ MovementChart giữa DashboardView và ReportView; lib/dates.ts hiện chỉ khai báo day/month/year và daily labels DD/MM; Chart.tsx chỉ đăng ký BarChart/PieChart và chưa đăng ký LineChart. Local Codex có thể đã mở rộng week/quarter theo Section 8; kiểm tra local worktree trước khi sửa, không áp lại baseline remote lên code mới. Screenshot xác nhận vấn đề trình bày; không dùng screenshot để suy ra exact numeric values hay kết luận data integrity.

Phạm vi IMPLEMENT: chart options, granularity/date helpers, UI controls, wiring tới API analytics hiện hữu, tests và tài liệu liên quan. Đọc callers trong App.tsx, api.ts, AnalyticsViews.tsx, Chart.tsx, analyticsCharts.ts, dates.ts, style.css, existing frontend/E2E tests và contract backend nếu liên quan. Tận dụng week/quarter aggregation đang được phát triển; chỉ sửa backend nếu thiếu contract cần thiết trong Section 8. Không refactor unrelated modules, đổi schema/dataset, đổi nghiệp vụ posting, model/agent policy hoặc cài thêm chart library. Không thay đổi data range mặc định của báo cáo theo cách làm mất dữ liệu.

## 9.2. Adaptive granularity

Thêm chế độ Auto làm mặc định khi chọn khoảng thời gian mới (số ngày lịch inclusive, timezone Asia/Ho_Chi_Minh); giữ manual selection rõ ràng và tương thích với bộ lọc hiện tại.

| Inclusive range | Auto group | Default chart type |
|---|---|---|
| 1–31 days | day | grouped bar |
| 32–180 days | week (ISO Monday) | grouped bar |
| 181–365 days | month | line |
| >365 days | month | line; optional trend overlay |

User có thể chọn Auto / Ngày / Tuần / Tháng / Quý / Năm và xem toàn bộ khoảng đã chọn; không ép Auto khi user đã chọn manual, trừ khi user chọn lại Auto. Khi manual day cho cả 3 năm, cung cấp zoom + cảnh báo mật độ nhẹ hoặc overview/detail, không bỏ ngày, không truncate 31 ngày đầu. Kỳ 01/12/2023–30/11/2026 mặc định Auto phải hiển thị đủ 36 tháng, 12/2023 tới 11/2026. Week/quarter phải dùng đúng API contract hiện hành hoặc contract bổ sung đã được kiểm thử ở Section 8; không giả lập các bucket bằng cách chia đều totals. Partial week/month/quarter chỉ tính phần giao với selected reporting range.

## 9.3. Semantic zoom, visual encoding và interaction

- Phân biệt DataZoom (viewport trong range hiện tại) và semantic drill-down (truy vấn lại đúng granularity/range). Duy trì slider/inside zoom phù hợp; hiển thị toàn range khi mở overview, không tái xuất hiện lỗi chỉ hiện 31 ngày đầu. Zoom chỉ đổi viewport, không âm thầm thay đổi KPI/report filter.
- Cho drill-down bằng thao tác rõ ràng trên bucket hoặc chọn khoảng rồi xem chi tiết: year → quarter → month → day/ISO week; tuần có thể giao tháng/quý, phải clip theo range cha và ghi rõ boundary; không ép hierarchy tuần nằm trọn tháng. Có Back/Reset để trở về range/filters trước. Không tự phát request liên tục mỗi pixel drag; debounce/cancel hoặc chỉ fetch khi thao tác hoàn tất, bảo vệ stale response.
- Line cho monthly overview, grouped bar cho day/week detail; không stacked bar cho hai flows cần so sánh. Đăng ký LineChart trong ECharts core nếu chưa có. Dùng màu nhập/xuất hiện tại, độ tương phản, tooltip và legend nhất quán; không smooth/interpolate dữ liệu gây hiểu nhầm, không sampling làm sai totals/tooltip; zero-flow buckets vẫn xuất hiện.
- Label trục X giảm mật độ theo kích thước chart, tránh chồng chữ; label có năm hoặc year-boundary markers ở range qua nhiều năm. Tooltip đầy đủ ngày/kỳ, bao gồm năm, số lượng nhập/xuất chính xác, đơn vị hàng hóa; weekly tooltip có start/end clipped và ISO week-year. Crosshair/axis pointer phù hợp, không che nội dung; nếu có compact number axis thì tooltip vẫn hiển thị số đầy đủ.
- Header ghi reporting range, granularity thực tế (kể cả Auto), đơn vị và viewport nếu đang zoom; chart luôn phân biệt lượng hàng với số phiếu. Không gọi outbound là doanh thu.
- Trend overlay tùy chọn: trailing moving average chỉ khi dữ liệu đủ, không bật mặc định nếu làm biểu đồ rối. MA7/MA30 là cửa sổ ngày và tính trên chuỗi daily liên tục gồm ngày zero-flow; không tính trên monthly totals rồi gọi là MA7/MA30 ngày. Nếu hiển thị trend trên monthly series, dùng MA3 tháng (trailing three monthly totals), ghi rõ đơn vị, window, partial/missing periods và warm-up semantics; không cộng hoặc so sánh daily average trực tiếp với monthly total trên cùng trục khi sai đơn vị. Không thêm dự báo.
- Bảo toàn responsive desktop layout, compact login/titlebar và style hiện có. Resize/zoom event cleanup, avoid duplicate chart instances/listeners, giữ zoom hợp lý khi refresh cùng query; reset khi thay đổi query/granularity có chủ đích. Không kéo rộng toàn bộ UI để chữa mật độ chart.
- Cung cấp loading/empty/error states, keyboard-accessible group controls và text summary/table hiện có. Giữ Dashboard và Report cùng semantics; nếu chart drill-down chỉ thay chart viewport/range, ghi rõ, không làm Report table/KPI âm thầm đổi scope. Nếu drill-down cập nhật reporting range, đồng bộ tất cả thành phần theo contract và có Back.

## 9.4. Data correctness / backward compatibility

Source of truth: authorized backend analytics/ledger. Không hardcode chart points từ ảnh hoặc data minh họa ChatGPT. Aggregation phải giữ sum(IN/OUT) theo cùng range và filters, không double count tuần giao tháng, không cộng stock snapshots hoặc distinct SKU counts. Preserve warehouse/category/status/kind filters đúng semantics hiện có; không mở rộng quyền. UI không tải raw 100k items để nhóm chart. Đối chiếu direct SQL → API → chart option/rendered labels/tooltip; giữ exact decimal/integer contracts và phân biệt rounding chỉ để trình bày. Giữ chart/report cũ với range ngắn, không sửa dữ liệu seed để test đẹp hơn.

## 9.5. Mandatory visualization tests (bổ sung, không thay thế regression/HA)

| ID | Input / action | Expected result |
|---|---|---|
| VIS01 | Auto 1 day và 31 days | day, grouped bars, exact range |
| VIS02 | Auto 32 days và 180 days | ISO week, grouped bars |
| VIS03 | Auto 181 days và 365 days | month, line |
| VIS04 | Auto 366 days và full historical range | month, line; full range không truncate |
| VIS05 | 2023-12-01..2026-11-30 | 36 month buckets; last 2026-11 visible |
| VIS06 | Manual day override trên 3-year range | đủ 1.096 daily buckets trong data; zoom/detail truy cập được đầu/cuối |
| VIS07 | Chuyển manual → Auto, đổi range | đúng effective group, không stale UI |
| VIS08 | Manual week/quarter/year và partial boundaries | API buckets đúng, không lấy ngoài range |
| VIS09 | ISO week giao năm; leap date 2024-02-29 | labels/tooltip và totals đúng |
| VIS10 | Zero-flow day/week | bucket giữ nguyên, không bỏ ngày, không bịa flow |
| VIS11 | DataZoom tới cuối kỳ và reset | truy cập bucket cuối; KPI/filter không đổi khi chỉ viewport đổi |
| VIS12 | Drill-down từ một tháng, rồi Back | child range và filters đúng; phục hồi range cha |
| VIS13 | Drill-down tuần giao tháng | clipped range đúng, không double count |
| VIS14 | Sum chart IN/OUT với SQL/API | exact match toàn range ở mọi group |
| VIS15 | Scoped user, đổi warehouse/category/kind | chart và report không leak ngoài scope |
| VIS16 | X-axis qua nhiều năm; tooltip | năm/kỳ và số đầy đủ, đúng đơn vị |
| VIS17 | MA overlay enabled/disabled; warm-up và zero days | đúng window/units, không fabricated points |
| VIS18 | Empty, invalid range, backend unavailable | empty/error đúng; không stale data giả |
| VIS19 | Rapid filter changes, zoom, resize | latest response wins; không listener/request loop |
| VIS20 | Desktop/browser viewport 900×650, 1440×940 và HiDPI nếu khả dụng | legend/axis/slider/tooltip không chồng lấn, không overflow ngoài ý muốn |
| VIS21 | Existing short-period Dashboard/Report and chart regression | không phá vỡ KPI, filters, pagination, 31-day zoom fix |
| VIS22 | Native Tauri/WebView2 smoke | chart line/bar, controls, zoom/drill thực sự hoạt động; nếu không chạy native thì BLOCKED/NOT_RUN |

Dùng unit tests cho selection/boundary/labels/option generation; integration/SQL cho aggregation; real browser E2E và native smoke cho interaction. Test trước/sau từ fixture độc lập và dữ liệu mới sinh; ảnh chụp chỉ chứng minh presentation, không thay cho exact numerical assertions. Không tuyên bố tất cả test PASS nếu chỉ có option inspection. Ghi test IDs, commands, expected/actual, evidence, trạng thái; giữ failing evidence. Chạy targeted tests, typecheck, build, relevant regression, native smoke nếu khả dụng. Không lặp lại full model evaluation chỉ vì sửa visualization, trừ khi thay đổi contract analytics ảnh hưởng AI; nếu có thì regression tương ứng.

## 9.6. Delivery

Cập nhật DevDoc/README và handoff về Auto policy, manual controls, DataZoom vs drill-down, trend semantics, source/data invariants, ảnh before/after nếu có, test coverage và known limitations. Báo actual changed files, test results, screenshot evidence, unresolved bugs và rollback. Không commit/push hoặc deploy. Tiếp tục từ phase hiện tại; không làm lại những phần đã đạt. Chỉ chỉnh chart/analytics scope cần thiết, không mở rộng feature khác.
