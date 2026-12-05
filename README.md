# TechSupply v0.2.4

Ứng dụng quản lý kho native Windows: phiếu nhập/xuất có phê duyệt, tồn kho và giá vốn bình quân, phân quyền theo kho, báo cáo lịch sử và trợ lý tra cứu/chuẩn bị phiếu có xác nhận. Dữ liệu TechSupply Việt Nam là giả định phục vụ học tập. Tên app, cửa sổ, installer và shortcut hiện là **TechSupply**; mã nội bộ AI-IMS được giữ để tương thích.

Stack giữ nguyên: Tauri 2/WebView2, React/TypeScript, Tailwind/shadcn, Lucide/ECharts; Rust/Axum/SQLx; PostgreSQL 18.6; llama.cpp/Qwen3.5-0.8B local. Không dùng inference API bên ngoài hoặc thêm dependency sản phẩm trong đợt mở rộng này.

[Hướng dẫn dễ đọc (HTML)](DEV_DOC.html) · [Developer docs (Markdown)](DEV_DOC.md) · [Database/SQLTools](README_DATABASE.md) · [Handoff Codex–ChatGPT](docs/HANDOFF_CODEX_CHATGPT.md) · [Prompt review Web](docs/PROMPT_CHATGPT_WEB.md). Repo: [Cmi5124/BTL_DACNCNPM](https://github.com/Cmi5124/BTL_DACNCNPM).

Bản 0.2.1 sửa câu hỏi đếm sản phẩm của Agent, bật zoom biểu đồ bằng con lăn, giải thích nhóm sản phẩm/SKU và viết lại DevDoc. Báo cáo 0.2.0 bên dưới giữ nguyên phạm vi lịch sử; [kết quả follow-up 0.2.1](docs/testing/FOLLOWUP_V021_REPORT.md) ghi các kiểm tra mới.

Bản 0.2.2 bật Qwen local diễn giải từ Knowledge/dữ liệu nội bộ đã lọc role và kho. STAFF cũng được hỏi trong quyền hiện có; không cấp thêm quyền nghiệp vụ. Phần AI và số liệu đối chiếu hiển thị riêng, có trạng thái gọi model/fallback thật. [Phạm vi và kiểm tra AI nội bộ](docs/testing/INTERNAL_AI_V022_REPORT.md).

Bản 0.2.3 hỗ trợ chuẩn bị phiếu nhập/xuất trong chat: nhập mã/số lượng/kho → **Kiểm tra phiếu** → xem/sửa form → **Tạo và gửi phê duyệt**. Chỉ xác nhận form mới tạo phiếu; tồn kho đổi khi ADMIN/MANAGER đúng kho duyệt. Enter gửi câu hỏi, Shift+Enter xuống dòng. [Phạm vi, ví dụ và kiểm chứng](docs/testing/AGENT_DOCUMENTS_V023_REPORT.md).

Bản 0.2.4 sửa nhận diện câu tạo phiếu có từ xen giữa, liệt kê đúng số vị trí thiếu được yêu cầu và hiển thị đủ tooltip biểu đồ tròn. Các yêu cầu nội bộ chưa rõ sẽ hỏi lại. [Kiểm tra và giới hạn 0.2.4](docs/testing/AGENT_ROUTING_TOOLTIP_V024_REPORT.md).

## Kết quả nền 0.2.0 được giữ nguyên

Dataset lịch sử độc lập: 500 SKU, 8 danh mục, 20 nhà cung cấp, 2 kho, 8 tài khoản, 36 tháng (12/2023–11/2026), 20.287 phiếu và 101.435 dòng/biến động. 40 DQ và 30 HA anchors đã đối soát với oracle SQL/Python Decimal độc lập; hai seed cho cùng business-content hash. Golden/demo/performance cũ được giữ.

Knowledge 120 definitions được kiểm tra; Agent 160 và adversarial 80 definitions có evidence HTTP/proposal/SQLx/runtime được phân loại riêng. Đây không phải số test functions hoặc số model calls. Model đã chạy thật ba tracks: 193 raw cases/194 inferences, 60 PASS/133 FAIL; 7 policy cases chạy riêng. Kết luận lịch sử: **model-assisted planning NOT_READY**. Bản 0.2.2 bật riêng diễn giải RAG local theo yêu cầu Owner; model không có quyền thực thi công cụ. Không đổi các kết quả model FAIL cũ thành PASS. [Kết quả và giới hạn](docs/dev/KNOWLEDGE_AGENT_LLM.md).

23 frontend unit tests, 12 backend unit tests, 15 PostgreSQL integration functions, Clippy và frontend/native build đã chạy thành công. Hồi quy browser hiện 8 functions PASS; lifecycle 14 IDs PASS; legacy AI golden 20 IDs PASS; 339 independent arithmetic checks PASS. VIS01–22 bao gồm smoke Tauri/WebView2 thực. Bộ cài TechSupply 0.2.0 đã cài theo tài khoản Windows, mở được cửa sổ/tên/shortcut mới. Các báo cáo baseline 0.1 vẫn là lịch sử; không suy thành v0.2 uninstall/upgrade PASS. Benchmark historical14 workloads và hồi quy25k đã hoàn tất; xem báo cáo bàn giao cuối để biết phạm vi READY_WITH_RISKS và các giới hạn.

## Môi trường

Windows 11; Docker Desktop Linux Engine/Compose; PowerShell 7 và Python; Node/npm; Rust MSVC, Visual Studio C++ Build Tools/Windows SDK; WebView2. Máy kiểm chứng: Node 24.17, npm 11.13, Rust/Cargo 1.100, Compose 5.7.1. Pin và license ở lockfiles, [DECISIONS](DECISIONS.md), [model manifest](infrastructure/ai/model.json). AI dùng CPU 4 threads, context 4096 và 1 slot; model không nằm trong Git.

## Khởi động historical

Chạy trong **PowerShell 7** tại root repo:

```powershell
./infrastructure/scripts/start-historical.ps1 -WithAI
docker compose --env-file .env.historical -p ai-ims-history -f compose.yaml -f compose.historical.yaml exec -T backend /app/ai-ims-backend seed historical
Invoke-RestMethod http://127.0.0.1:18082/ready
```

Script tạo cấu hình/secrets ngẫu nhiên lần đầu, không ghi đè file đã có. Historical seed chỉ vào database allowlist trống/đã đúng marker; không chạy trên demo cũ. Trên máy kiểm chứng, dữ liệu đã seed và validate, chạy lại idempotent. Core không cần AI; bỏ `-WithAI` nếu không dùng model. Máy mới chưa có GGUF phải chạy script `infrastructure/scripts/model.ps1` (cần hf CLI) và xác minh pin/checksum trong manifest trước khi bật service AI; không tự đổi model/quantization. Không tải lại model ở đợt hiện tại.

API mặc định desktop v0.2 là `http://127.0.0.1:18082`. VITE_API_URL có thể override lúc dev/build để chọn test/rollback. PostgreSQL và AI không publish host port mặc định. Inspection là opt-in loopback riêng.

**Tài khoản/mật khẩu demo đầy đủ và mật khẩu SQLTools inspector thật nằm trong file local-only [`.secrets/README_DATABASE.md`](.secrets/README_DATABASE.md)**, không có trên GitHub. Xem [README_DATABASE](README_DATABASE.md) để tạo bản local, kết nối SQLTools và kiểm tra quyền. Không dùng credential runtime/migrator cho SQLTools. Tài khoản: admin; manager/staff của WH001; manager2/staff2–5 của WH002. Mật khẩu shared demo do setup sinh, không ghi cứng trong UI/tài liệu công khai.

## Desktop và installer

Executable local: `apps/desktop/src-tauri/target/release/ai-ims-desktop.exe`. Installer local: `apps/desktop/src-tauri/target/release/bundle/nsis/TechSupply_0.2.4_x64-setup.exe`. Sau khi cài trên máy triển khai: `%LOCALAPPDATA%/TechSupply/ai-ims-desktop.exe`, shortcut Desktop/Start Menu **TechSupply**. Shortcut Desktop AI-IMS cũ được lưu backup trong artifacts; bản cài cũ và dữ liệu giữ cho rollback. Vì productName đổi, đây là bản cài riêng tên mới; không phải bằng chứng nâng cấp/gỡ bản AI-IMS cũ. Installer chưa ký số, chưa thử download-zone SmartScreen.

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;" + $env:PATH
$env:CARGO_BUILD_JOBS = '2'
npm ci --prefix apps/desktop
npm run tauri --prefix apps/desktop -- build
```

Lệnh build đã chạy và tạo bundle. Dependency đã cài được giữ, không chạy lại npm ci chỉ vì sửa tên. Dev `npm run tauri --prefix apps/desktop -- dev` là workflow được tài liệu hóa nhưng chưa chạy riêng trong đợt này; browser `npm run dev --prefix apps/desktop` được dùng bởi các E2E thật. Token ở bộ nhớ, reload/đóng app phải đăng nhập lại. CSP chỉ cho các API loopback 8080/18080/18082/18084 và dev WebSocket 5173.

## Báo cáo và kiểm chứng số liệu

Báo cáo lượng đầu/nhập/xuất/cuối dùng ledger và ngày nghiệp vụ UTC+7; tổng quan giữ tồn/giá trị **hiện tại**. Auto: 1–31 ngày → ngày/cột, 32–180 → tuần ISO/cột, dài hơn → tháng/đường; có manual day/week/month/quarter/year. Zoom chỉ đổi viewport; drill/Back/Reset đổi phạm vi đồng bộ KPI/bảng. 36 tháng và 1096 ngày giữ đủ điểm, không sampling bỏ dữ liệu. MA7/30 từ daily zero-filled, thiếu nguồn trả null.

Tiền NUMERIC(24,6), làm tròn half-up 6 chữ số khi nhập bình quân; OUT chụp giá vốn hiện hành. UI định dạng VND bằng BigInt, không tính đè giá vốn. Giá nhập lịch sử weighted theo receipt quantity. Không có doanh thu/lợi nhuận, forecasting hoặc historical monetary valuation; không gọi OUT là doanh thu.

Phiếu DRAFT → PENDING → POSTED/CANCELLED. STAFF lập/gửi, ADMIN/MANAGER đúng kho ghi sổ; posting atomic/locked, retry không nhân đôi, không âm tồn. POSTED và ledger/audit bất biến. Không có generic endpoint sửa quantity. Ngưỡng min≤target≤max; đề xuất chỉ khi dưới min, giả định current average cost, không tự tạo đơn mua.

API `/api/v1`, [contract baseline](docs/architecture/API_CONTRACT.md), [OpenAPI hiện tại](docs/architecture/openapi.json). Endpoint mới `/agent/query`; `/ai/query` cũ giữ tương thích và kiểm thử riêng. Số liệu nguồn và trace trên UI đến từ backend. [Algorithm proof](docs/testing/ALGORITHM_PROOF.md), [kiến trúc/call graph](docs/dev/SYSTEM_CODE_API.md).

## Kiểm thử an toàn và rollback

[Testing/setup guide](docs/dev/TESTING_AND_SETUP.md) mô tả namespace/commands/evidence thực tế. Test có mutation phải chạy tuần tự trên fixture riêng. **Không dùng reset-test.ps1, down --volumes hoặc prune để làm mất golden/demo cũ.** `compose.regression.yaml` đổi sang volume mới có tên/owner đã kiểm tra; không xóa volume gốc. SQLx tests tạo database tạm riêng.

[Schema/SQL/inspection](README_DATABASE.md) · [Knowledge/LLM/Agent](docs/dev/KNOWLEDGE_AGENT_LLM.md) · [Handoff](docs/HANDOFF_CODEX_CHATGPT.md). Logs, model outputs, screenshots, installer, database, `.env*`, secrets và artifacts chỉ giữ local; repository công khai chứa source, cấu hình mẫu, lockfiles, definitions và báo cáo đã khử secrets. Các kết quả công bố là quan sát tại revision được ghi, không phải lần chạy độc lập của người đọc.

Rollback: đóng TechSupply, giữ nguyên `.env`/volume demo cũ, chạy lại bản AI-IMS 0.1 đã giữ ở `%LOCALAPPDATA%/AI-IMS`; API cũ 8080 vẫn có namespace riêng. Không đổi identifier WebView hoặc schema cũ, không có migration down tự động. Dừng historical chỉ bằng project/env đúng, không thêm `--volumes`. Không chạy gỡ bản cũ để thực hiện rollback. P1/P2 (chuyển kho, kiểm kê, Excel, backup/restore workflow) chưa triển khai.

## Giấy phép

Copyright (C) 2026 Cmi5124. Mã nguồn/tài liệu gốc TechSupply (AI-IMS) theo **GNU Affero General Public License v3.0 only**, SPDX `AGPL-3.0-only`, xem [LICENSE](LICENSE). Không cấp phép kép Apache. Dependency/model giữ license của chúng; xem manifest, lockfiles và DECISIONS. Không đóng gói model/dependency cache vào repo.
