# TechSupply 0.2.4 — Agent và tooltip biểu đồ

Kiểm chứng ngày 05/12/2026 (UTC+7). Baseline so sánh là feature branch `codex/techsupply-v020-historical-agent`, commit `ef1f54e2f2e3fcabc109470b319ce67fb5ddbcf3`. Source 0.2.4 được chuẩn bị để commit/push lên feature branch theo quyền Owner cấp ở lượt tiếp theo; giữ nguyên worktree gốc và prompt mới của Owner.

## Lỗi đã xác minh và cách sửa

**VERIFIED trước sửa:** API historical đang chạy trả tổng tồn/kỳ/Knowledge cho câu “tạo 1 bản xuất kho”, thay vì nhận diện yêu cầu tạo phiếu. Câu “cho t 5 vị trí thiếu đầu tiên” bị OUT_OF_DOMAIN. Hai response trước sửa được lưu riêng; không suy nguyên nhân chỉ từ ảnh.

**VERIFIED từ source:** nhận diện cũ phụ thuộc cụm từ liền nhau như “tạo phiếu”; fallback nội bộ không hiểu vẫn gọi tổng tồn và kỳ. Từ “vị trí” chưa có trong bộ nhận diện phạm vi. Tooltip richText bị giới hạn bởi canvas, còn chữ giữa vòng tròn là HTML ở phía trên canvas.

- Nhận diện nhóm động từ tạo/lập/soạn/chuẩn bị và đối tượng phiếu/bản/đơn, giữ guard câu hỏi hướng dẫn và báo cáo. Thiếu kho/mã/số lượng thì hỏi rõ; không trả tổng tồn thay cho thao tác tạo phiếu. Luồng chuẩn bị/xác nhận phiếu 0.2.3 và quyền phê duyệt giữ nguyên.
- Câu hỏi nội bộ chưa xác định được mục đích trả NEEDS_CLARIFICATION, không tự chọn truy vấn tổng tồn/kỳ. Bổ sung từ chỉ hàng/vị trí trong phạm vi kho.
- Đọc số kết quả được yêu cầu, giới hạn nguyên từ 1 đến 20; số 0, 21, phân số hoặc giới hạn mâu thuẫn bị từ chối. Mỗi vị trí cảnh báo trả SKU/kho/tồn/ngưỡng tối thiểu/đề xuất từ backend, hiển thị trực tiếp trong câu trả lời. Không tính số mới hoặc ghi đè số liệu ở frontend.
- Tooltip biểu đồ tròn chuyển sang HTML gắn vào body, giữ trong viewport và nổi trên chữ giữa vòng tròn. Tên nguồn được escape HTML; số tiền lấy chuỗi NUMERIC gốc và formatter VND hiện có, không lấy số bị rút gọn. Không đổi dữ liệu, phần trăm hoặc hình học của biểu đồ.
- Không thêm dependency, migration, endpoint hay quyền nghiệp vụ. Metadata app/backend/installer/OpenAPI nâng lên 0.2.4; compose historical và fixture dùng cùng image.

## File thay đổi

| Nhóm | File |
|---|---|
| Intent, giới hạn, câu trả lời | `services/backend/src/agent.rs`, `src/agent/interpretation.rs`, `src/agent/drafts.rs` |
| Kiểm thử backend | `services/backend/tests/support/internal_ai.rs` |
| Tooltip | `apps/desktop/src/Chart.tsx`, `AnalyticsViews.tsx`, `lib/analyticsCharts.ts`, `style.css` |
| Kiểm thử UI/unit | `apps/desktop/src/lib/analyticsCharts.test.ts`, `tests/agent_ui_followup.spec.ts`, `playwright.followup.config.ts` |
| Phiên bản | package/Cargo manifests và lockfiles của app/backend, Tauri config, footer App.tsx, compose historical/agent-test/regression, OpenAPI generator/JSON |
| Tài liệu | `README.md`, báo cáo này, mục HO-20261205-014 trong handoff |

Các thay đổi khác đang có trong worktree từ phase trước được giữ nguyên. Không copy hoặc đưa file SQLTools `.session.sql`, secrets, models hoặc evidence private vào tài liệu công khai.

## Lệnh và kết quả thực tế

Cargo dùng toolchain local và DATABASE_URL migrator riêng lấy từ `.env.test`, endpoint loopback 15432, kiểm tra database `ai_ims_test` trước chạy. SQLx tự tạo database fixture; không reset namespace historical. Lệnh frontend chạy từ `apps/desktop`.

| Kiểm tra | Kết quả |
|---|---|
| Regression test mới trước sửa | FAIL đúng lỗi: mong NEEDS_CLARIFICATION nhưng nhận SUPPORTED; giữ log đỏ |
| Unit tooltip trước sửa | FAIL vì mất trường exact; giữ log đỏ |
| `cargo test --locked --manifest-path services/backend/Cargo.toml --test postgres --jobs 2 -- --test-threads=2` | 20 function PASS, 54.04s; sau sửa logic, trước chỉnh dấu câu cuối |
| `cargo test --locked --manifest-path services/backend/Cargo.toml --lib agent --jobs 2` | 7 function PASS |
| `cargo test --locked --manifest-path services/backend/Cargo.toml --test postgres agent_colloquial_requests_remain_typed_and_scoped --jobs 2` | Source cuối PASS, 10.74s; 3 câu tạo phiếu, 3 câu cảnh báo, invalid 0/21/1.5, STAFF đúng kho, câu chưa rõ và zero business writes |
| `cargo clippy --locked --manifest-path services/backend/Cargo.toml --all-targets --jobs 2 -- -D warnings` | Source cuối PASS, 3.34s |
| `npm test` | 26 unit tests PASS; gồm formatter đủ số tiền, escape HTML và exact source |
| `npm run tauri -- build` | TypeScript/Vite, release Windows và NSIS 0.2.4 PASS; Cargo release 39.68s |
| `npx playwright test --config playwright.followup.config.ts -g 'colloquial'` | Source cuối 1 function PASS, 16.5s; 2 câu chính xác như ảnh, Enter gửi, đối soát SQL trực tiếp, zero transaction POST |
| `npx playwright test --config playwright.followup.config.ts -g 'donut tooltip'` | 1 function PASS, 5.9s; 2 tên ở viewport 1440/1000, đủ tiền, không overflow, z-index trên center, nhãn HTML độc hại không chạy |
| Docker build image và recreate backend historical/agent-test | PASS; chỉ backend, không reseed hoặc xóa volume |
| Installer `TechSupply_0.2.4_x64-setup.exe /S` | Exit 0, payload đã đối chiếu, mở cửa sổ native TechSupply 0.2.4 thành công |

Hai browser functions dùng API historical thật, không mock business response. Tooltip hostile-label case chỉ thay option hiển thị trong trình duyệt, không sửa database. Screenshots Agent và tooltip đã xem trực tiếp. Lần chạy SQLx với cargo không có trong PATH và lần gọi browser với đường dẫn evidence sai chưa thực thi test; đã chạy lại bằng đường dẫn đúng. Không coi lỗi harness là PASS hoặc che log lỗi.

**Model vẫn bật.** Trong case cảnh báo cuối, có 1 inference Qwen thật; output giải thích không hợp lệ, `model_status=degraded`, `MODEL_EXPLANATION_INVALID`. Danh sách 5 dòng backend vẫn đúng SQL và hiển thị đầy đủ, notice fallback vẫn hiện. Test chức năng routing/data PASS không phải model capability PASS. Các kết quả raw model FAIL và model-assisted-planning NOT_READY trước đây giữ nguyên.

## Native, dữ liệu và rollback

Installer local: `apps/desktop/src-tauri/target/release/bundle/nsis/TechSupply_0.2.4_x64-setup.exe`. App đã mở ở màn đăng nhập; chưa tự động đăng nhập hoặc thực hiện giao dịch native trong đợt này. Ảnh capture đầu bị cửa sổ khác che; sau activate đúng handle đã quan sát cửa sổ TechSupply và footer 0.2.4.

Trước/sau cài: 500 sản phẩm, **20.291 phiếu, 101.438 biến động, 123.802 đơn vị**; business hash đều `6b40f1b2170d752eb07f680dcfab5fcc`. Đây là dữ liệu hiện tại gồm thao tác thử của Owner, không thay bằng số seed cũ. Hash phủ products/inventory/stock_transactions/items/movements. Không đổi mật khẩu, inspector, SQLTools hay config private.

Executable build 9.419.776 bytes; installed payload bằng toàn bộ build ngoại trừ đúng 3 byte marker bundle `UNK` → `NSS` tại offset 7.130.890. Đây là marker NSIS, không bỏ qua vùng payload tùy ý. SHA256 build `4f3da549376d89083776bcc00a4be005f86ff6f0c3adc2acd7438d36ca200bae`; installed `d2ce7f8b9a8a4928c3776120e46485b3b3a6c3290727e4bd2a7ac8cf76395d96`.

Bản exe và installer 0.2.3 đã được giữ riêng trong evidence trước build. Không có migration hoặc thay schema/data để rollback. Backend image 0.2.3 được giữ, không prune. Rollback chỉ chuyển lại payload/image tương ứng, không restore đè database hiện tại.

## Giới hạn và kiểm tra tĩnh

- Nhận diện câu và dựng proposal vẫn là code có giới hạn; chưa phải model tự hiểu mọi biến thể tiếng Việt hoặc tự chạy thao tác. Không tuyên bố đã giải quyết toàn bộ hội thoại nhiều lượt.
- Giới hạn 1/20 và xung đột input/query được review trực tiếp ở guard; test mới chạy normal 5 và invalid 0/21/1.5. Các quyền chéo kho/session được bảo toàn, integration suite hiện có đã chạy; không thêm quyền từ Knowledge hoặc model.
- HTML escaping, xử lý số tiền exact, lockfiles không đổi dependency và không có migration được review bằng diff; browser có kiểm tra escape chạy thật. Backend không nhận SQL tự do từ câu hỏi.
- Không chạy lại full model evaluation/performance, uninstall hoặc toàn bộ luồng nhập/xuất native có đăng nhập. Không suy các phạm vi đó thành PASS từ build, installer hoặc browser.
- Kiểm tra tĩnh cuối: JSON/TOML, Python AST, OpenAPI references và lockfiles PASS; dependency không đổi. Quét 22 giá trị credential thực từ cấu hình private trên 27 file trong phạm vi: không có giá trị nào lọt vào. Readiness historical 18082 và fixture 18084 đều HTTP 200.
- Cảnh báo bundle JS ~935 KB vẫn còn; build thành công, chưa tách bundle ngoài phạm vi lỗi này. Bộ cài chưa ký số.
- Trong lượt kiểm thử, AGENTS.md mới ghi “Do not commit, push”, nên chưa commit/push. Sau đó Owner cấp quyền trực tiếp: “t cho phép commit với push lên GitHub nhé, đẩy bản 0.2.4 lên luôn đi”. Lượt publication dùng feature branch hiện có `codex/techsupply-v020-historical-agent`, giữ main gốc, prompt mới và các dữ liệu private; không merge/force-push hoặc publish binary/model. Kết quả push cần đối chiếu commit/remote receipt; không suy từ bước chuẩn bị.

Evidence private local: `artifacts/agent-routing-20261205T085652Z/`, `artifacts/routing-ui-2026-12-05T09-05-09-065Z/` (tooltip), `artifacts/routing-ui-2026-12-05T09-12-46-526Z/` (Agent source cuối). Không chứa credential trong báo cáo này. Handoff HO-20261205-014 nêu đường review source và những phần chưa xác minh.
