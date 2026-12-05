# TechSupply 0.2.2 — AI nội bộ theo vai trò

Ngày 05/12/2026. Thay đổi sau commit 95fa942a190860fe9a8bd80042b1a491c1e72405 trên nhánh `codex/techsupply-v020-historical-agent`. Đây là kiểm chứng mới, không thay thế kết quả đánh giá 0.2.0 hoặc báo cáo 0.2.1.

## Yêu cầu và hành vi hiện tại

Owner yêu cầu dùng model local, không Internet, chỉ Knowledge/dữ liệu hệ thống và nội dung đúng quyền người dùng. Quyết định cuối cho phép STAFF hỏi trong role/kho đã cấp; thay thế lựa chọn ADMIN/MANAGER-only trước đó. [Chính sách hiện hành](../requirements/INTERNAL_AI_POLICY_2026-12-05.md).

Backend đọc dữ liệu bằng 15 công cụ chỉ đọc có kiểu và quyền hiện hành. Knowledge 1.1.0 gồm 37 mục, 6 nguồn có fingerprint; lọc theo vai trò. Nội dung kịch bản toàn hệ thống không được tiết lộ cho MANAGER/STAFF. Qwen3.5-0.8B thật nhận ngữ cảnh đã lọc và tạo phần diễn giải tiếng Việt. `model_answer` hiển thị riêng với `answer` và dữ liệu đối chiếu do backend/PostgreSQL tính. Model không chọn công cụ để thực thi, cấp quyền, ghi sổ hoặc chạy SQL/shell/URL. Legacy `/ai/query` vẫn giữ chính sách ADMIN/MANAGER cũ; STAFF dùng `/agent/query`.

STAFF có thể hỏi tồn kho/nhập xuất/hướng dẫn trong phạm vi được gán, không được duyệt phiếu, quản lý người dùng/audit hay đọc kho khác. Backend kiểm tra phiên, role và tập kho trước truy xuất, trước gửi model và trước trả lời. Quyền đổi trong lúc suy luận làm kết quả bị chặn. Giao diện hủy lượt cũ khi logout và bỏ phản hồi trễ từ tài khoản trước.

Một lượt tối đa một inference diễn giải, 192 token đầu ra, context 4096, một slot, tối đa 20 giây trong deadline request 28 giây. Model chỉ xem tối đa 5 bản ghi preview chung; dữ liệu thiếu được đánh dấu. Giới hạn trả dữ liệu công cụ có sẵn vẫn giữ. Chỉ override historical bật `AGENT_LLM_ENABLED=true`; mặc định và test Agent không bật model.

Do quan sát model từng nhầm số đơn vị tồn thành số mã sản phẩm, phần diễn giải hiện không được chứa ký tự số. Chữ số/đầu ra không hợp lệ bị loại, app báo `degraded` và lý do; số liệu backend giữ nguyên nếu còn quyền. Đây là guard định dạng và một số phát biểu, không phải bằng chứng mọi phát biểu ngôn ngữ của model đều đúng. Model chưa đạt chất lượng để tự lập kế hoạch công cụ. Các câu hỏi nội bộ chưa nhận diện chính xác có thể chỉ nhận ngữ cảnh tổng quan; không cam kết hỗ trợ mọi cách hỏi.

## Kiểm chứng đã chạy

Evidence thô ở `artifacts/ai-internal-20261205/`, chỉ local. Các số bên dưới phân biệt test function, definition và inference.

| Lệnh/kiểm tra | Kết quả và phạm vi | Evidence local |
|---|---|---|
| `cargo test --locked --manifest-path services/backend/Cargo.toml --lib agent --jobs 2` | 6 function PASS, gồm domain/output, role-context, preview quota và nhận diện câu hỏi | unit-agent-final-second.log |
| `cargo test --locked --manifest-path services/backend/Cargo.toml --lib knowledge --jobs 2` | 4 function PASS, gồm STAFF/current role và chặn kịch bản toàn hệ thống | unit-knowledge-final.log |
| Unit local endpoint trong `src/llm.rs` | 1 function PASS: ai service/loopback hợp lệ; host giả, userinfo, path, URL ngoài bị từ chối | unit-endpoint-final.log |
| `cargo test --locked --manifest-path services/backend/Cargo.toml --test postgres --jobs 2 -- --test-threads=2` | 18 integration function PASS, 66.51 giây; từng fixture SQLx riêng trên cluster test đã xác minh. Log lúc metadata còn 0.2.1, trước bump phiên bản | integration-first.log |
| `cargo test --locked --manifest-path services/backend/Cargo.toml --test postgres internal_ai --jobs 2 -- --test-threads=2` | 2 function mới rerun ở 0.2.2 PASS, 5.99 giây: mock transport, quyền, redirect, fallback | internal-integration-final.log |
| `cargo clippy --locked --manifest-path services/backend/Cargo.toml --all-targets --jobs 2 -- -D warnings` | PASS trên source cuối | clippy-final.log |
| `npm test --prefix apps/desktop` | 24 test/4 file PASS; trước sửa race, các thay đổi sau được kiểm tra browser/type/build | frontend-unit-first.log |
| `npm run build --prefix apps/desktop` | TypeScript/Vite PASS sau sửa race; build native cuối chạy lại bước này. Chunk warning còn | frontend-build-race-fix.log, native-build-final.log |
| `npx playwright test --config playwright.internal-ai.config.ts` từ apps/desktop | 1 function PASS, 9.9 giây; real Qwen, UI STAFF, số liệu SQL, ngoài phạm vi và kho khác | browser-real-second.log |
| `npx playwright test --config playwright.agent.config.ts` cùng cwd | 2 function PASS, 8.5 giây; real API/SQL/XSS và phản hồi thật bị trì hoãn qua logout/login, không bịa body | browser-isolated-second.log |
| Runtime HTTP release với SQL độc lập | ADMIN/MANAGER/STAFF/staff2 đúng phạm vi; 5 completion thật; 3 diễn giải dùng được, 2 bị guard loại. Ngoài hệ thống/yêu cầu ghi không gọi model, kho khác 403 | runtime-release.json |
| Docker Linux build và recreate backend historical/Agent test | Image ai-ims-backend:0.2.2 PASS; historical ready; served `/openapi.json` khớp source, 26 paths | backend-build-release.log, historical-start-release.log, test-start-release.log |
| `npm run tauri --prefix apps/desktop -- build` | Native/NSIS 0.2.2 PASS, gồm source frontend cuối | native-build-final.log |
| `TechSupply_0.2.2_x64-setup.exe /S` | Exit 0, ProductVersion 0.2.2, payload khớp release với đúng một marker Tauri UNK→NSS/3 byte | installed-proof.json |
| Mở executable đã cài bằng Computer Use | Đúng path LocalAppData/TechSupply, cửa sổ TechSupply và footer 0.2.2; quan sát trang login, không tự nhập thông tin đăng nhập | native-open.json |
| Xuất DEV_DOC.html/PDF | PDF 7 trang đã render, kiểm tra text tiếng Việt và xem ảnh cả 7 trang | pdf/all-pages.png |

Tổng unit Rust chạy có mục tiêu là 11 function; không gọi đây là full 18 unit hiện có. 3 Playwright function là ba function khác nhau, không cộng với số SQL assertions thành một tổng giả. Integration mock không được tính là inference thật. Bản release HTTP đã chạy sau rebuild Rust cuối; browser real model chạy trước thay đổi preview quota/classification metadata cuối, quota được unit-test riêng.

## Bằng chứng AI và phạm vi

Browser thật hỏi “SKU là gì?” nhận `model_status=used`, `llm_calls=1`, prompt 379 token, output 16 token, inference 1754 ms; giao diện hiển thị đúng `model_answer`. Câu đếm sản phẩm trong cùng run đã nhận completion thật nhưng bị loại vì chứa số; trạng thái fallback hiển thị rõ. Số mã/đơn vị vẫn khớp SQL độc lập theo user_warehouses.

Runtime release mới chạy 5 inference: ADMIN và MANAGER dùng được diễn giải; STAFF và staff2 hỏi số lượng bị `MODEL_EXPLANATION_INVALID`; STAFF hỏi khái niệm SKU dùng được diễn giải. SQL oracle: ADMIN 500 mã/123813 đơn vị; MANAGER và STAFF WH001 500/67886; staff2 WH002 500/55927. Đây là số đo dữ liệu local tại thời điểm test, không phải hằng số frontend. Token/latency và số completion được lưu theo response; không dùng fallback để tính model đúng.

Trước triển khai có 7 inference phát triển: 3 thử chọn công cụ đều thất bại; 3 thử diễn giải có một câu trộn số mã với số đơn vị và hai câu khái niệm/quyền dùng được; 1 thử diễn giải không chữ số dùng được. Các probe này được giữ nguyên, không phải holdout hoặc đánh giá accuracy mới. Không bật planner dựa trên chúng. Frozen 193 raw case/194 inference với 60 PASS/133 FAIL của 0.2.0 vẫn nguyên; không chạy lại toàn bộ 560 definition trong đợt này.

## Không Internet và kiểm tra lỗi/quyền

`network-isolation.json`: container AI chỉ nối mạng Docker `ai-ims-history_private` có Internal=true, không default gateway, không publish cổng host. Probe thực tế `curl` từ chính container tới http://1.1.1.1 kết thúc exit 7 sau 0.187 giây, không kết nối được. HTTP client chỉ nhận endpoint ai service/loopback và không theo redirect; integration server trả 302 xác minh đích redirect không nhận request. Đây là network isolation của runtime hiện tại, không chỉ lời nhắc trong prompt; không phải audit toàn OS.

Các trường hợp đã kiểm tra: câu kho hợp lệ; whitelist endpoint/preview quota/role rỗng và đổi quyền; chữ số/HTML/JSON/chuỗi trống; AI offline, redirect và timeout có giới hạn hiện hành; STAFF không duyệt phiếu hoặc đọc users; kho khác 403; câu ngoài hệ thống/yêu cầu ghi bị chặn trước model; revocation trong inference không trả dữ liệu; reply từ tài khoản cũ không xuất hiện sau đổi login. Các test timeout hiện có thuộc full integration run; không suy thành mọi lỗi mạng đều đã mô phỏng.

Browser đầu phát hiện bug dùng chung busy của tải trang và hỏi AI khiến nút Gửi bị khóa khi chuyển trang sớm. Đã tách trạng thái hỏi và xóa busy của trang khi vào trợ lý; browser rerun PASS. Đồng thời thêm generation/AbortController chống phản hồi qua tài khoản. Log thất bại browser và Clippy đầu (len>0 trong test, sửa is_empty) vẫn giữ.

## Dữ liệu, bản cài và giới hạn

Trước/sau cài: 500 sản phẩm, 20287 phiếu, 101435 biến động, 123813 đơn vị; hash toàn hàng của products/inventory/transactions/items/movements không đổi: `c1a5d4b89572e654656ce06471bb200e`. Không sửa seed/schema/posting, không reset hoặc xóa volume/dữ liệu cũ. Model, mật khẩu đầy đủ, session, database và raw trace không đưa Git. SQLTools và bản `.secrets/README_DATABASE.md` local-only giữ nguyên.

Đã kiểm tra static diff, type/build, unit/integration/browser/runtime và payload installer trong phạm vi nêu trên. Chưa chạy lại toàn bộ native nghiệp vụ sau đăng nhập, uninstall/version-upgrade matrix, 560 definitions, benchmark/performance, dependency CVE audit hoặc audit OS. Chưa chứng minh mọi cách diễn đạt đều được hiểu đúng hoặc mọi diễn giải đều chính xác. Không đổi kết luận model planner NOT_READY. Không thêm dependency sản phẩm, không dùng API inference trả phí.

Rollback: giữ bản cài/image 0.2.1 và dữ liệu; tắt `AGENT_LLM_ENABLED` rồi recreate riêng backend historical để về trả lời bằng dữ liệu/backend, hoặc dùng payload 0.2.1. Không cần migration hoặc khôi phục database vì đợt này không đổi schema/seed/posting. Chưa thử lại thao tác rollback này trong đợt 0.2.2.
