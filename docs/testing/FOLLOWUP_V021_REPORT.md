# TechSupply 0.2.1 - sửa lỗi khi dùng thử

Ngày 05/12/2026, sau bản bàn giao 0.2.0 tại commit 28d438c. Đây là kết quả mới cho các thay đổi dưới đây; không ghi đè kết quả model hoặc các báo cáo lịch sử.

## Thay đổi và nguyên nhân

- Câu hỏi nguyên văn “hiện tại có bao nhiêu sản phẩm” từng trả OUT_OF_DOMAIN, không chạy công cụ, dù SQL có 500 mã/123813 đơn vị. Bổ sung nhận diện các cách hỏi số mã/mặt hàng/SKU và trả số mã phân biệt có vị trí tồn trong phạm vi được cấp, cùng lượng tồn. Không đếm toàn bộ catalog chưa có vị trí tồn và không nhầm số mã với số chiếc. Giữ nguyên 15 công cụ, chính sách quyền và 0 lần gọi model của Agent.
- Biểu đồ trước đây đặt zoomOnMouseWheel=false. Bật wheel zoom và kéo dịch chuyển, kể cả kỳ ngắn có từ hai điểm; giữ thanh zoom/reset. Zoom không đổi KPI, kỳ báo cáo, request hoặc nguồn dữ liệu. Xem chi tiết kỳ/ngày vẫn là thao tác riêng có Back.
- Theo yêu cầu bổ sung, login chỉ ghi “TechSupply” và “Quản lý nhập, xuất và tồn kho.”; bỏ nhãn TECHSUPPLY VIỆT NAM ở login và đầu các trang. Test responsive hiện có đã kiểm đúng chữ mới, không có nhãn công ty, form/invalid input ở ba kích thước.
- Đổi màn hình Danh mục thành Nhóm sản phẩm, giải thích công dụng phân loại/lọc/báo cáo, bỏ bộ lọc kho không có tác dụng trên trang nhóm, sửa placeholder tìm kiếm. Mã sản phẩm (SKU) được viết rõ trên form/bộ lọc; API field names không đổi.
- Bốn gợi ý NATIVE-... được xác minh bằng SELECT read-only trong bảng autofill của WebView, tên trường notes. Không xóa cache hoặc dữ liệu. Tắt autocomplete ở form/ô ghi chú; kiểm tra thuộc tính này qua browser thật. Chưa quan sát lại popup sau đăng nhập native mới.
- Quá trình Agent hiển thị tên công cụ/kết quả/số lần gọi model bằng tiếng Việt; raw JSON nằm trong phần kỹ thuật thu gọn, nguồn gốc vẫn có thể đối chiếu.
- Viết lại DEV_DOC.md thành hướng dẫn có ví dụ và luồng nghiệp vụ trước phần code; tạo DEV_DOC.html và PDF 7 trang có mục lục/số trang. Cả 7 trang PDF đã render, kiểm tra tiếng Việt và xem ảnh. Script xuất dùng ReportLab đã có trong runtime công cụ, không thêm dependency sản phẩm.
- SQLTools: mở đúng project/Connections. TCP và startup PostgreSQL/SCRAM tại cổng 15435 phản hồi khoảng 6 ms; inspector đăng nhập và SELECT products được 500 hàng. Source driver 0.5.8 xác nhận connectionTimeout tính bằng giây, không phải mili giây. Tăng cấu hình workspace 5 thành 30 giây, không đổi mật khẩu/quyền. Owner đã xác nhận Connect lại thấy bảng; đây là xác nhận GUI từ Owner, không giả làm thao tác đăng nhập của Codex. Nguyên nhân nội bộ chính xác của lần timeout trước không được xác lập bằng stack trace.

## File thay đổi

Backend: src/agent.rs, tests/support/agent.rs. Frontend: App.tsx, AgentAnswer.tsx, AnalyticsViews.tsx, lib/analyticsCharts.ts, lib/adaptiveCharts.test.ts; browser tests agent/visualization/workflows/login_density. Metadata 0.2.1: package/Cargo manifests và lockfiles, Tauri config, OpenAPI generator/JSON, ba historical/Agent/regression Compose overrides. Docs/tooling: README, DEV_DOC.md/html, build-readable-devdoc.py, SQLTools workspace settings, báo cáo này và handoff HO008. src/agent/tools.rs, posting, schema, dữ liệu seed và dependency sản phẩm không đổi trong đợt sửa.

## Lệnh và kết quả đã chạy

| Kiểm tra | Kết quả thực tế | Evidence local |
|---|---|---|
| cargo test --locked --manifest-path services/backend/Cargo.toml --lib agent --jobs 2 | 3 functions PASS, 0.01 s; 10 tests khác không chạy lại | artifacts/followup-20261205/rust-agent-unit-first.log |
| cargo test --locked --manifest-path services/backend/Cargo.toml --test postgres --jobs 2 -- --test-threads=2 | 16 functions PASS, 45.38 s; từng SQLx fixture DB riêng | rust-integration-first.log |
| cargo clippy --locked --manifest-path services/backend/Cargo.toml --all-targets --jobs 2 -- -D warnings | PASS | clippy-first.log |
| npm test --prefix apps/desktop | 24 tests/4 files PASS | frontend-unit-first.log |
| npm run build --prefix apps/desktop | TypeScript/Vite PASS; chunk warning còn | frontend-build-first.log |
| npx playwright test --config playwright.agent.config.ts, từ apps/desktop | 1 real browser function PASS, 5.2 s; câu hỏi nguyên văn so SQL scope, XSS/STAFF/nguồn | agent-browser-first.log |
| npx playwright test --config playwright.historical.config.ts, cùng cwd | 6 functions PASS, 3.1 min | historical-browser-first.log |
| npx playwright test --config playwright.historical.config.ts -g "login remains compact" | Rerun sau đổi chữ login: 1 function PASS, ba kích thước | login-copy-second.log |
| docker compose ... build migrate | Linux image ai-ims-backend:0.2.1 PASS; chỉ backend historical/Agent được cập nhật | backend-build-second.log, backend-start.log |
| npm run tauri --prefix apps/desktop -- build | Native release và NSIS 0.2.1 PASS | native-build-first.log; native-build-final.log sau đổi chữ login |
| TechSupply_0.2.1_x64-setup.exe /S | Cập nhật current-user từ TechSupply 0.2.0, exit 0, ProductVersion 0.2.1; mở lại cửa sổ native | installed-proof.json; installed-proof-final.json sau đổi chữ login |
| bundled Python chạy infrastructure/scripts/build-readable-devdoc.py | HTML + PDF 7 trang, tiếng Việt/ảnh đã kiểm tra | pdf-final/checks.json và ảnh từng trang |

Lần build Docker đầu chọn service backend không có build definition nên chỉ báo “No services to build”; không được tính là build PASS. Sau đó chọn migrate, nơi khai báo Dockerfile, và image mới được build thật. Các lệnh test không chạy reset, seed lại hoặc xóa volume cũ.

## Kiểm tra logic, biên và quyền

Unit nhận câu có/không dấu, mặt hàng/SKU/số lượng/mấy loại; câu ngoài kho vẫn OUT_OF_DOMAIN, yêu cầu xóa vẫn bị chặn, “SKU là gì” vẫn đi Knowledge. Integration so count(DISTINCT product_id) và sum(quantity) bằng SQL độc lập dưới quyền ADMIN/MANAGER, kho cụ thể và phạm vi rỗng; STAFF/kho vượt quyền/WH999/câu trống bị từ chối đúng. Hash nghiệp vụ không đổi sau truy vấn.

Browser dùng mouse.wheel thật, xác nhận thu hẹp khung nhìn, giữ đủ 1096 điểm nguồn, không phát sinh report request, không đổi KPI và không cuộn trang khi con trỏ trong plot. Reset trở lại 0-100%; các kiểm tra Auto/manual/drill/Back/refresh/MA/error/responsive cũ cũng chạy lại. Các nhãn form được cập nhật trong selectors, không giảm điều kiện kỳ vọng nghiệp vụ.

Trên historical đang chạy, câu hỏi trước/sau sửa đổi từ OUT_OF_DOMAIN sang SUPPORTED với get_inventory_summary, 0 model calls, số mã 500 và lượng tồn 123813 khớp SQL. Đây là số đo tại thời điểm thử, không phải hằng số trả lời. Evidence agent-before.json / agent-after.json.

Trước/sau cài patch: 500 products, 20287 documents, 101435 movements, tổng tồn 123813 và hash toàn bộ products/inventory/documents/items/movements không đổi. Installed payload chỉ khác release ở đúng một marker Tauri UNK -> NSS (3 byte); normalized whole-file match. Hash/đường dẫn trong installed-proof.json; không chấp nhận khác biệt tùy ý.

## Giới hạn và rollback

Chưa chạy lại corpus 560 định nghĩa, inference model, benchmark dài, toàn bộ native nhập/xuất, uninstall hoặc signing/SmartScreen. Corpus/model/performance 0.2.0 giữ revision/evidence cũ; model planning tiếp tục tắt. Wheel/form được kiểm qua Chromium thật và cùng source đã bundle native; không đổi thành tuyên bố đã thao tác wheel sau đăng nhập WebView2 0.2.1.

Chưa dùng external OpenAPI validator hoặc audit lại toàn dependency/OS trong đợt patch. JSON phục vụ ở 18082 khớp file contract 0.2.1; syntax/type/lint/build, payload provenance, secret scan/publication diff và quyền test được kiểm trong phạm vi tương ứng. Advisory/chunk/installer limitations của bản trước còn nguyên.

Rollback không cần down migration: schema và posting không đổi; image 0.2.0, installer cũ và các volume được giữ. Cài bản cũ/chọn lại image và API trong môi trường đúng phạm vi nếu cần; không reset, prune, xóa dữ liệu hoặc ghi đè worktree để rollback.
