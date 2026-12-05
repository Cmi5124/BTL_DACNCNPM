# AI-IMS v0.1.0 — TechSupply Việt Nam

Ứng dụng quản lý kho native Windows: nhập/xuất có phê duyệt, tồn kho, giá vốn bình quân, phân quyền theo kho, Dashboard và trợ lý Qwen chạy local. **Mọi dữ liệu TechSupply là dữ liệu giả lập phục vụ học tập.**

Stack: Tauri 2, React/TypeScript, Tailwind/shadcn, Lucide, ECharts; Rust/Axum/SQLx; PostgreSQL 18.6; llama.cpp/Qwen3.5-0.8B GGUF. Backend là Modular Monolith. Không dùng inference API bên ngoài.

Repo: [Cmi5124/BTL_DACNCNPM](https://github.com/Cmi5124/BTL_DACNCNPM). Để bàn giao việc rà soát cho ChatGPT web, sao chép [prompt này](docs/PROMPT_CHATGPT_WEB.md) vào cuộc trò chuyện có quyền đọc repo.

Bản công khai chứa mã nguồn, cấu hình mẫu, lockfile, test và báo cáo. `.env`, secrets, database, model GGUF, installer, screenshot/log và toàn bộ `artifacts/` chỉ giữ cục bộ; các kết quả trong báo cáo là quan sát lịch sử, không phải bằng chứng mới vừa chạy trên máy người đọc. Tình trạng gỡ/nâng cấp mới nhất nằm trong [INSTALLER_LIFECYCLE_REPORT.md](docs/testing/INSTALLER_LIFECYCLE_REPORT.md).

## Điều kiện chạy

Windows 11, Docker Desktop Linux Engine và Compose, Node.js/npm, Rust MSVC + Visual Studio C++ Build Tools + Windows SDK, WebView2. Môi trường kiểm chứng: Node 24.17, Cargo/Rust 1.100, Compose 5.7.1. Rust trên máy này nằm tại `$env:USERPROFILE\.cargo\bin`; thêm vào **PATH của phiên PowerShell** nếu cần, không phải thay cấu hình hệ điều hành.

Khoảng 1 GB cho model/cache inference; cần thêm dung lượng cho Docker/Rust/npm build caches. AI dùng CPU 4 threads, không cần GPU. Dependency trực tiếp pin chính xác, npm/Cargo lockfile được cung cấp. Nguồn/license/model: [DECISIONS.md](DECISIONS.md), [model manifest](infrastructure/ai/model.json).

## Khởi động

Chạy PowerShell tại thư mục chứa README này:

```powershell
./infrastructure/scripts/setup.ps1
./infrastructure/scripts/model.ps1
docker compose --env-file .env --profile ai up -d --build
docker compose --env-file .env exec -T backend /app/ai-ims-backend seed demo
Invoke-RestMethod http://127.0.0.1:8080/ready
```

`setup.ps1` sinh `.env` và `.secrets/` bị Git ignore; không ghi đè cấu hình hiện có. Script model tải qua `hf` CLI đã cài trên máy, xác minh revision/checksum trước khi dùng. Các lệnh Compose, model acquisition, migrate và seed tương ứng đã chạy trong phiên triển khai; xem test report về kết quả mới nhất. Script gom `start.ps1 -WithAI -Seed demo` gọi cùng các bước core; trạng thái chạy riêng script được ghi trong test report.

Migration chạy một lần qua service `migrate`, trước backend. Tài khoản runtime không phải superuser; migration credential chỉ truyền cho migration service. PostgreSQL không publish cổng host; AI chỉ truy cập qua network riêng. API bind host `127.0.0.1:8080`.

Seed chỉ chạy khi APP_ENV=demo/test, yêu cầu database trống lần đầu và chạy lại idempotent. Chọn `golden` hoặc `demo`, không trộn hai dataset. Demo gồm 500 SKU, 8 danh mục, 20 nhà cung cấp, 2 kho, 8 người dùng, 5.000 phiếu, 25.000 dòng. Opening balance có phiếu/ledger nguồn. Golden có 5 SKU và kỳ 11/2026; kỳ mặc định trên UI là 11/2026 để tái tạo dữ liệu mẫu; bộ chọn thời gian hỗ trợ ngày/tháng/năm, khoảng tùy chọn và các khoảng gần đây.

Tài khoản demo: `admin`, `manager`, `staff`, `manager2`, `staff2`, `staff3`, `staff4`, `staff5`. Mật khẩu được sinh ở `SEED_PASSWORD` trong `.env`; mở file cục bộ để lấy, không công bố hoặc đưa vào frontend. `manager`/`staff` thuộc WH001; `manager2` và staff2–5 thuộc WH002. Admin xem toàn hệ thống.

## Desktop

Chạy executable đã build tại `apps/desktop/src-tauri/target/release/ai-ims-desktop.exe` hoặc installer `apps/desktop/src-tauri/target/release/bundle/nsis/AI-IMS_0.1.0_x64-setup.exe` nếu artifacts còn trên máy. Installer đã được cài thử theo tài khoản người dùng và chạy luồng nhập/xuất trên bản đã cài; xem [báo cáo native/installer](docs/testing/NATIVE_INSTALL_REPORT.md). Installer chưa ký số; chưa thử gỡ cài đặt hay SmartScreen với file tải từ Internet.

Build hoặc chạy phát triển:

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;" + $env:PATH
$env:CARGO_BUILD_JOBS = '2'
npm ci --prefix apps/desktop
npm --prefix apps/desktop run tauri -- build
npm --prefix apps/desktop run tauri -- dev
```

`tauri build` đã chạy và tạo installer; `tauri dev` là workflow phát triển, xem trạng thái NOT_RUN nếu chưa thực thi. Browser mode `npm run dev --prefix apps/desktop` chỉ phục vụ E2E/phát triển. Bản native dùng origin `http://tauri.localhost`, kết nối API loopback; token chỉ lưu trong bộ nhớ, đóng/reload app phải đăng nhập lại.

## Báo cáo và kiểm chứng số liệu

Báo cáo nhập–xuất hiển thị tồn đầu kỳ, nhập, xuất, tồn cuối kỳ theo sản phẩm/kho hoặc nhóm ngày/tháng/năm. Phiếu có ngày giờ nghiệp vụ theo giờ Việt Nam; thời điểm lập và ghi sổ được lưu riêng. Tổng quan giữ giá trị tồn hiện tại, cảnh báo và biểu đồ. Danh sách có số trang, tổng bản ghi, số dòng và nhảy trang.

Bằng chứng độc lập: [ALGORITHM_PROOF.md](docs/testing/ALGORITHM_PROOF.md). Test tạo lượng ngẫu nhiên sau khi mở app, so sánh Python Decimal, SQL ledger, API thật và số hiển thị, không mock API. Chạy `python tests/algorithm_proof.py` trên test stack; các bản ghi mới chỉ được tạo trong namespace test.

Demo đang dùng database `ai_ims_demo_v2` gồm dữ liệu biến thiên theo sản phẩm/ngày; database `ai_ims` cũ được giữ nguyên. `infrastructure/scripts/refresh-demo.ps1` đã chạy và có kiểm tra migrate/seed/count trước khi chuyển cấu hình. Không drop database hoặc ghi sửa lịch sử cũ.

## Kiểm thử và evidence

```powershell
./infrastructure/scripts/setup.ps1 -Test
./infrastructure/scripts/reset-test.ps1 -Reset
```

**Script reset chỉ xóa volume `ai-ims-test_postgres_data` sau khi xác minh tên, project label và database test. Không dùng cho dữ liệu vận hành.** Test namespace tách biệt với `ai-ims`, test DB dùng cổng loopback 15432, API 18080. Benchmark dùng namespace/volume `ai-ims-perf`, API 18081, DB 15433. Không sử dụng `docker system prune`.

```powershell
npm test --prefix apps/desktop
npm run typecheck --prefix apps/desktop
npm run build --prefix apps/desktop
npm run e2e --prefix apps/desktop
python tests/verify.py ai
python tests/verify.py lifecycle
python tests/algorithm_proof.py
python tests/delivery_check.py
```

Chạy AI golden evaluation trước E2E vì E2E ghi thêm phiếu. Khi chạy lại toàn suite E2E, tạo lại test fixture bằng script reset. Rust integration tests tạo database riêng bằng SQLx, không sửa golden DB đang phục vụ browser. Script `infrastructure/scripts/test.ps1` cung cấp lệnh thiết lập biến môi trường và chạy kiểm thử; trạng thái thực thi script trong test report. Không truyền database password trong command line.

124 ID được liệt kê thực tế trong yêu cầu (phần tổng ghi 116): [matrix](docs/testing/TEST_MATRIX.md), [report](docs/testing/TEST_REPORT.md), [machine cases](docs/testing/cases.json). Logs/JSON/screenshot tại `artifacts/test-results/`. Xem release assessment trước khi dùng ngoài demo.

## Nghiệp vụ và API

Phiếu: DRAFT → PENDING → POSTED hoặc CANCELLED. STAFF lập/gửi phiếu; ADMIN/MANAGER đúng kho ghi sổ. POSTED bất biến, retry không cộng/trừ lần hai. Không có generic endpoint sửa số lượng tồn. Định mức phải thỏa tối thiểu ≤ mục tiêu ≤ tối đa; đề xuất nhập chỉ khi số lượng thấp hơn tối thiểu, không phải AI forecasting. Đơn giá dự kiến trên đề xuất dùng giả định giá vốn bình quân hiện tại.

Tiền dùng NUMERIC(24,6), làm tròn half-up 6 chữ số khi tính giá vốn; UI hiển thị VND nguyên bằng BigInt. Biểu đồ dùng số JavaScript để trình bày, không làm phép tính giá vốn. Tồn hiện tại/giá trị hiện tại tách khỏi lượng đầu/nhập/xuất/cuối kỳ. Không gọi xuất kho là doanh thu.

API: `/api/v1`, [contract](docs/architecture/API_CONTRACT.md), `/openapi.json`. AI chỉ chọn identifier trong structured context; backend kiểm tra và điền số liệu. Câu hỏi không hỗ trợ bị từ chối minh bạch; timeout/offline/sai schema có fallback ghi nhãn degraded. Chất lượng model trước fallback được báo riêng.

## Tắt và xử lý lỗi

```powershell
docker compose --env-file .env --profile ai down
```

Lệnh `down` giữ named volume. Không thêm `--volumes` cho môi trường demo/vận hành có dữ liệu cần giữ. Rollback: đóng desktop, dừng services dự án, giữ database/model/secrets, dùng source/image đã lưu tương thích migration; chưa có migration hạ phiên bản tự động.

Nếu Docker chưa chạy, khởi động Docker Desktop rồi kiểm tra `docker version`. Nếu API chưa ready, xem `docker compose --env-file .env logs backend migrate postgres`; không chia sẻ log có secrets. AI có thể loading khoảng vài chục giây; kiểm tra health bằng `docker compose --env-file .env ps`. Core vẫn chạy nếu bỏ profile ai. Login quá 10 lần/IP/phút trả 429; đợi 60 giây, không tắt rate limit. Khi port 8080/5173 bị dùng, xử lý tiến trình thuộc dự án hoặc cấu hình API_PORT và build-time VITE_API_URL tương ứng; CSP chỉ cho cổng 8080/18080 ở bản mặc định.

P1/P2 (kiểm kê, điều chỉnh, chuyển kho, Excel, backup/restore workflow) chưa triển khai và không có menu giả.

## Giấy phép

Copyright (C) 2026 Cmi5124. Mã nguồn và tài liệu gốc của AI-IMS được cấp phép theo **GNU Affero General Public License v3.0 only**, SPDX `AGPL-3.0-only`; xem toàn văn [LICENSE](LICENSE). Không cấp phép kép với Apache 2.0. Dependency, model và thành phần bên thứ ba giữ giấy phép tương ứng của chúng; xem [DECISIONS.md](DECISIONS.md) và lockfile. Model và dependency không được đóng gói vào repository này.
