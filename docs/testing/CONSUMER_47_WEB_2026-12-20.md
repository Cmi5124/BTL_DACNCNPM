# TechSupply trên web ngày 20/12/2026

Bản demo chạy ở [cổng 5174](http://127.0.0.1:5174/). Xem [hướng dẫn cấu hình](../dev/CONSUMER_WEB.md). Nhật ký Excel của ngày 20/12 và các công cụ tạm trong `artifacts` được giữ trên máy kiểm thử.

## Thay đổi

| Phạm vi | Tệp chính |
|---|---|
| Đăng nhập web bằng Google hoặc mật khẩu riêng sau lần xác minh đầu tiên | `apps/desktop/src/WebLogin.tsx`, `webLogin.css`, `App.tsx`, `apps/desktop/index.html` |
| Giới hạn phiên và kiểm tra danh tính ở máy chủ | `services/backend/src/lib.rs`, `auth.rs`, `web_auth.rs`, `web_auth/tests.rs` |
| Cấu hình Google và bảng liên kết riêng cho bản web | `compose.consumer.yaml`, `infrastructure/scripts/consumer-google.py`, `consumer-web.py`, `consumer-identities.sql` |
| Sơ đồ toàn kho và thanh cuộn | `apps/desktop/src/FloorPlan.tsx`, `floorPlan.css`, `WarehouseMap.tsx`, `style.css`, `lib/floorPlan.ts`, `lib/drawWarehouse.ts`, `lib/warehouseRoute.ts` |
| Trợ lý, cảnh báo và phiếu chờ | `SimulationView.tsx`, `simulation.css`, `lib/operations.ts`, `lib/operations.test.ts`, `lib/scenarios.ts`, `services/backend/src/simulation.rs`, `agent/interpretation.rs`, `knowledge/manifest.json` |
| Kiểm thử | `apps/desktop/consumer-tests/` gồm `webAuth.spec.ts`, `credentials.ts`, `guide.spec.ts`, `floorPlan.spec.ts`, `warehouse.spec.ts`, `compatibility.mjs` và `infrastructure/scripts/consumer-qa.py` |
| Hướng dẫn | `README.md`, `DEV_DOC.md`, `docs/dev/CONSUMER_WEB.md` |

## Kiểm tra đã thực hiện

| Lệnh hoặc nhóm lệnh | Kết quả |
|---|---|
| `python infrastructure/scripts/consumer-web.py --build --db-only` và `--api-only` | Dựng Docker thành công. Mã ảnh máy chủ đang chạy khớp ảnh vừa dựng. Tùy chọn Google sẵn sàng. |
| `cargo clippy --locked --offline --lib -- -D warnings`, `cargo test --offline --locked --lib` trong thư mục backend | Clippy đạt. 32 ca đạt, một ca yêu cầu cơ sở dữ liệu riêng đã chạy tách bên dưới. |
| `cargo test --offline --locked --lib google_and_password -- --ignored` | Đạt trên PostgreSQL cô lập với dịch vụ Google giả lập. Cả Gmail và Workspace đăng nhập lại bằng mật khẩu trên đúng hồ sơ. |
| `npm.cmd run typecheck`, `npm.cmd test -- --run`, `npm.cmd run build:web`, `npm.cmd run build` trong thư mục desktop | 49 ca Vitest đạt. Kiểm tra kiểu và hai bản dựng thành công. Vite cảnh báo về gói lớn hơn 500 kB. |
| `playwright.cmd test --config=playwright.consumer.config.ts --grep AUTH` | 5 ca đạt trên cổng 5174. Một số ca dùng phản hồi Google giả lập. |
| `python artifacts/bao-cao-47/floor-review/qa-check.py` với các nhóm `verified-map 'MAP0\|WEB0\|NF0'`, `verified-api API01`, `guide-ai GUIDE` | 10 + 1 + 2 ca đạt trên bản sao. Mô hình cục bộ chạy trong ca hỏi tồn. Xem trước duyệt phiếu không gọi mô hình. Công cụ tạm này nằm trong thư mục kết quả cục bộ. |
| `python -W error tests/test_consumer_qa.py -v` và `python infrastructure/scripts/consumer-qa.py recovery` | 7 ca Python đạt. BL14 và PF15 đạt trên bản sao trước thay đổi email trường. |
| `rustfmt --edition 2024 --check services/backend/src/web_auth.rs` và `git -c core.whitespace=cr-at-eol diff --check` | Đạt. Kiểm tra mặc định của Git báo CRLF ở tệp cũ. Đã so các dòng mới với bản lưu trước sửa. |

## PF14 trên bản sao ngày 20/12

Chạy `python artifacts/bao-cao-47/floor-review/qa-check.py compat` ở thư mục gốc. Công cụ cục bộ dùng tài khoản giả trên bản sao và gọi `node consumer-tests/compatibility.mjs`. Xem trang **PF14 web 20-12** của sổ kiểm thử.

- Lượt đầu đạt 6/7. WebKit giả lập iPhone 13 ngang 750 × 342 không hiển thị chi tiết ô cuối trong vùng nhìn thấy. Chiều rộng này vượt mốc 620 px của khung cố định dù bảng chi tiết đã nằm dưới sơ đồ. Nhật ký cục bộ nằm ở `artifacts/consumer-47-qa/compat-20261220T074642940Z/run.jsonl`.
- Điều chỉnh `floorPlan.css` để ghim bảng khi màn hình thấp và sơ đồ đã chuyển sang một cột. Đặt phần chọn mã và thông tin ô cạnh nhau khi đủ rộng. Chạy lại đạt 7/7 trên Firefox, Edge, WebKit và bốn cấu hình cảm ứng giả lập. Đã đối chiếu 144 ô, kệ D-2-2 và dự báo sau 14 ngày. Xem `artifacts/consumer-47-qa/compat-20261220T074748515Z/run.jsonl` và ảnh `WebKit-landscape-detail.png` cùng thư mục.
- Ba cấu hình thử không hợp lệ bị chặn trước khi mở trình duyệt. Kiểm tra cú pháp Node, bản dựng web và 49 ca Vitest đạt. Chưa kiểm tra Safari và màn hình cảm ứng thật.

## Giới hạn và khôi phục

Google Testing liệt kê bốn địa chỉ. Cấu hình khớp một quản trị viên, hai quản lý tại hai kho và một nhân viên Hà Nội. Email trường cần Google xác nhận miền Workspace. Chưa xác minh phiên đăng nhập thật của chủ tài khoản. Khóa và thông tin cá nhân chỉ nằm trong cấu hình cục bộ của ứng dụng.

Chưa chạy lại PF13 hai giờ trên phiên bản đăng nhập này. Để thu hồi quyền, thực hiện theo hướng dẫn cấu hình và khởi động lại riêng dịch vụ web. Việc khởi động lại làm hết hiệu lực các phiên web cũ. Giữ nguyên bảng dữ liệu và không nạp lại kho.
