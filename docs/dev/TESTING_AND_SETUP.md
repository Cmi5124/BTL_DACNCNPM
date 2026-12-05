# Phát triển, kiểm thử và xử lý lỗi

## Môi trường và kết nối

PowerShell 7 tại root repo; Docker Desktop Linux Engine đang healthy, Python, Node/npm, Rust MSVC/Build Tools và WebView2. [README](../../README.md) có lệnh start/build; [database guide](../../README_DATABASE.md) có cổng, schema, SQLTools và vị trí credentials local. Không đưa password vào arguments, log, git hoặc ảnh; các driver đọc ignored `.env` trực tiếp. Model/revision/checksum cố định ở [manifest](../../infrastructure/ai/model.json). Không đổi port đang bị dùng mà không xem ownership; các services cũ được giữ.

VS Code workspace: SQLTools + PostgreSQL driver, rust-analyzer, Even Better TOML, Container Tools; đã xác minh ID/publisher/license và cài trên máy triển khai. `.vscode/settings.json` chỉ host/port/database/inspector username, askForPassword, query limit; không credentials/connectionString/global Sync. [SQL mẫu](database-readonly.sql) đã chạy, [GUI smoke](inspection-smoke.sql) đã kết nối và chạy trong SQLTools thật. Rust analyzer liên kết cả Cargo backend và Tauri. Workspace tasks gọi pwsh/scripts hiện có; task core checks dùng `.env.test` và DB host 15432, chỉ chạy khi test namespace đúng.

## Namespace kiểm thử và thứ tự

Không dùng operational `.env` với driver mutation. Không chạy reset-test.ps1 hoặc prune. V0.2 đã dùng các volume mới `ai-ims-test_v020_regression_data` rồi `ai-ims-test_v020_regression_final_data`, giữ nguyên `ai-ims-test_postgres_data`. Override đổi mount, không xóa volume. Project `ai-ims-test`/API18080/PG15432 và `ai-ims-perf`/18081/15433 là test-only; env phải APP_ENV=test/POSTGRES_DB=ai_ims_test. Agent có project riêng `ai-ims-agent-test`/18084, không PG host port. Historical data không dùng để ghi phiếu smoke.

Các lệnh hồi quy đã chạy theo cách dưới; không chạy song song các suite cùng ghi fixture hoặc dừng cùng service:

```powershell
$env:REGRESSION_VOLUME = 'ai-ims-test_v020_regression_final_data'
$env:AI_IMS_TEST_COMPOSE_OVERRIDE = Join-Path (Get-Location) 'compose.regression.yaml'
docker compose --env-file .env.test -p ai-ims-test -f compose.yaml -f compose.test.yaml -f compose.regression.yaml up -d
docker compose --env-file .env.test -p ai-ims-test -f compose.yaml -f compose.test.yaml -f compose.regression.yaml exec -T backend /app/ai-ims-backend seed golden
python tests/verify.py ai
```

**Để chạy lại từ baseline golden sạch, chọn tên volume mới thuộc pattern đã kiểm tra**, không tái seed/reset volume có dữ liệu. Driver verify.py xác thực override đúng path, project label và volume mount; vẫn từ chối volume gốc. Golden AI phải chạy trước E2E ghi phiếu. Đợt đầu đã cho AI injection đổi tạm tên SKU trùng lúc E2E lấy danh mục, làm UI harness timeout; dữ liệu được restore, evidence giữ và E2E chạy lại tuần tự trên fixture mới. Không quy lỗi đó thành lỗi tính tồn, không xóa log fail.

Từ thư mục `apps/desktop`:

```powershell
npx playwright test
```

Sau khi E2E hoàn tất, từ root (giữ hai biến override trong cùng phiên shell):

```powershell
python tests/algorithm_proof.py
python tests/verify.py lifecycle
```

Algorithm proof ghi fixture mới; lifecycle chụp ledger rồi restart/outage/cancel transaction. Phải hoàn tất algorithm trước khi lifecycle chụp baseline. Lần chạy đồng thời đầu tiên làm ENV08 mismatch count do fixture writer khác, dù rollback/khôi phục thực tế đúng; lần tuần tự sau 14/14 PASS. SEC-T05 cố tình hết quota đăng nhập; sau suite đợi rate window, không tắt rate limit để né test.

## Rust và frontend

`infrastructure/scripts/test.ps1` đọc `.env.test`, đổi DB host sang loopback15432, chạy Cargo tests/Clippy, npm unit/build, tùy chọn E2E. SQLx macro tạo database riêng, chạy migration/fixture rồi dọn DB của test; không áp reset golden runtime. V0.2 full integration còn được chạy với migration connection tới test namespace trong cluster historical, được kiểm tra owner trước; không cấp inspector superuser. Không in URL/password.

```powershell
cargo test --locked --manifest-path services/backend/Cargo.toml --lib
cargo test --locked --manifest-path services/backend/Cargo.toml --test postgres -- --test-threads=2
cargo clippy --locked --manifest-path services/backend/Cargo.toml --all-targets -- -D warnings
npm test --prefix apps/desktop
npm run build --prefix apps/desktop
```

Cargo commands cần DATABASE_URL/SEED_PASSWORD được lấy riêng từ file test cho integration; không chạy bằng env production. Đã chạy: 12 unit functions (bao gồm lập hai full historical plans,145.27s), 15 PostgreSQL functions (~39s), Clippy không warning; 23 frontend tests và TypeScript/Vite build. Large JS chunk warning hiện còn, không phải type/build failure. Không thêm dependency hoặc chạy formatter toàn bộ auth/migration chỉ để đổi style vì knowledge fingerprint/migration checksum cần bảo toàn.

## Historical, inspection và Agent

Những lệnh dưới đã chạy với run IDs cụ thể trong artifacts; thay `<run>` bằng ID mới để không ghi đè evidence. Xem argparse của driver trước khi gọi thêm stage, baseline manifest hoặc evidence args.

| Phạm vi | Driver / config | Bằng chứng thực tế |
|---|---|---|
| 40 DQ / Decimal replay | `tests/historical_validation.py` | `artifacts/dataset-validation/v3-complete/` |
| Idempotence/repro/rollback | `tests/historical_lifecycle.py` | `artifacts/v020/historical-lifecycle/` |
| 30 HA / calendar oracle | `tests/historical_analytics.py` | `artifacts/v020/analytics/combined.json` + exact90-day SQLx |
| Browser lịch sử/VIS | `playwright.historical.config.ts` | per-run browser reports; no route mocks |
| Native VIS22 | Sky thao tác bản build Tauri/WebView2 | `artifacts/v020/native/VIS22.json` + screenshots |
| 20 DBI / grants | `tests/inspection_validation.py` | `artifacts/v020/inspection/combined.json`; SQLTools GUI riêng |
| KN120 | Rust example `knowledge_eval` | current retrieval119 + KN25 live-fact SQLx |
| LM200 | `tests/llm_evaluation.py` | frozen raw193/194inferences + 7 policy proofs, không suy raw FAIL thành PASS |
| AG160 / ADV80 | `tests/agent_evaluation.py`, `tests/agent_runtime_evidence.py` | second run + referenced controlled SQLx + independent runtime proofs |
| Browser Agent | `playwright.agent.config.ts` | 1 real function, SQL/response/source/trace/XSS/STAFF |
| Aggregation | `tests/aggregate_v020_evidence.py` | local combined report; sanitized EVALUATION_CHECKPOINT |
| Historical perf | `tests/historical_benchmark.py` | measured report, không phải correctness/capability oracle |

Browser configs phải chạy từ `apps/desktop`, vì credentials/report relative paths và npm webServer cần đúng cwd. Một lần chạy root đã thất bại trước khi chạy test; không tính thành coverage. `zz_ui_refresh` đã được sửa để chờ pre-posting refresh xong trước khi đặt listener response mới; trước đó UI và SQL đúng nhưng listener có thể bắt response zero cũ. Expected lượng ngẫu nhiên vẫn được giữ nguyên.

Agent owner CLI chỉ trong test database, nhận session token qua stdin và tiêm typed proposal độc lập với model. Không đưa proposal/expected vào model để nhờ nó tự từ chối. 4 controlled Agent SQLx functions kiểm 15 tools, loop/steps/retry, auth revocation, actual DB lock/5s timeout/recovery, cancellation và unavailable pool. 2 LLM-policy functions dùng mock transport để chứng minh invalid raw selection/final fallback tách biệt, timeout 20s và slot release; mock transport không phải real inference.

## Khắc phục / giới hạn

| Lỗi | Hành động |
|---|---|
| 429 đăng nhập | Đợi 60s; không bỏ rate limit. Dùng driver tuần tự và session riêng theo thiết kế benchmark |
| 503 DB/timeout | Kiểm owner/container health/log không secrets; transaction rollback phải được xác minh, không điền 0 giả |
| Model trả sai/schema sai | Giữ raw FAIL; backend chỉ render facts được kiểm. Không bật planner chưa đạt gate |
| Knowledge stale | Kiểm nguồn/manifest canonical UTF8/LF, không cập nhật hash âm thầm từ chat |
| SQLTools không thấy session/user tables | Đúng policy inspector; không grant thêm cho tiện debug |
| Native dropdown UIA click nhầm popup geometry | Reobserve/activate đúng window rồi keyboard; không tái dùng indexes/screenshot cũ |
| Binary installed SHA khác build | Tauri NSIS đổi đúng một marker UNK→NSS (3 bytes); kiểm normalized bytes **toàn file** bằng nhau, không chấp nhận khác biệt tùy ý |
| Git diff báo trailing CR | Repo có CRLF; chạy per-command `git -c core.whitespace=cr-at-eol diff --check`, không đổi global config hoặc bỏ lỗi whitespace thật |

Installer0.2 cài current-user, registry/shortcut TechSupply và normalized byte identity đã kiểm; native VIS22 trên build cùng payload. Chưa chạy lại toàn bộ native nhập/xuất trên tên mới, chưa chứng minh uninstall/cross-version upgrade hoặc SmartScreen; baseline native 0.1 được giữ với phạm vi lịch sử riêng. Không đưa blocker cũ thành nhiệm vụ mới nếu Owner chưa yêu cầu lại.

Không có paid inference, Docker prune, xóa operational data hoặc đổi repository khác. Git commit/push được Owner cho phép sau khi hoàn tất; trước publication phải review diff/secrets/remote prompt mới hơn và giữ chúng. Không force-push/merge/reset/rebase hoặc publish binary/model/raw artifacts.
