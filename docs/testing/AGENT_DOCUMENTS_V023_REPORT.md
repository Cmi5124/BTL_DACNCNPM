# TechSupply 0.2.3 — phiếu nhập/xuất từ chat và Enter

Owner yêu cầu triển khai hỗ trợ nhập/xuất từ Agent sau khi thấy lệnh xuất bị trả tổng tồn; đồng thời yêu cầu Enter gửi câu hỏi. Phạm vi mới thay thế giới hạn chỉ tra cứu đối với bước chuẩn bị phiếu, giữ nguyên quyền nghiệp vụ, database schema, posting, giá vốn và stack. [Thiết kế và lựa chọn triển khai](../dev/AGENT_DOCUMENT_DESIGN.md).

## Cách dùng

- `Xuất 5 mã đầu tiên số lượng 5 kho HN`: liệt kê tối đa20 mã active theo SKU tăng dần trong đề xuất, cho biết kho, số lượng và tồn hiện tại. “Đầu tiên” không có nghĩa mặt hàng bán chạy; danh sách hiện rõ để kiểm tra.
- `Nhập SP001 2, SP002 3 kho WH001 đơn giá 100000 nhà cung cấp số 1`: chuẩn bị hai dòng có số lượng riêng và đơn giá chung. Có thể chọn SKU ở bộ lọc rồi ghi số lượng trong câu hỏi.
- Bấm **Kiểm tra phiếu**, xem/sửa ngày nghiệp vụ, kho, sản phẩm, số lượng và giá, rồi **Tạo và gửi phê duyệt**. Chỉ hỏi hoặc mở/đóng form không tạo phiếu. STAFF có thể tạo/gửi trong kho được cấp; ADMIN/MANAGER đúng kho duyệt qua luồng hiện có. Phiếu PENDING chưa làm đổi tồn.
- **Enter** gửi; **Shift+Enter** xuống dòng. Không gửi trong IME composition hoặc khi đang xử lý/câu trống. Nút Gửi vẫn hoạt động.

Ngày nghiệp vụ được kiểm tra trong form, không tự lấy kỳ báo cáo làm ngày phiếu. OUT không gán nhà cung cấp; app giải thích điều này nếu câu hỏi nhắc nhà cung cấp. Đơn giá nhập không ghi rõ thì lấy giá tham khảo và cảnh báo cần kiểm tra. Xuất thiếu tồn được cảnh báo; backend duyệt vẫn kiểm tra tồn live. Đơn giá chat chỉ hỗ trợ số nguyên liền chữ số; giá phức tạp nhập trong form.

## Kiến trúc và quyền

`/agent/query` trả thêm `transaction_proposal` có kiểu, lấy ID/mã/tên/giá/tồn từ danh mục live. Không thêm API ghi hoặc công cụ có quyền thực thi cho model. Nhánh chuẩn bị dùng nhận diện có giới hạn và SQL bind; Qwen local tiếp tục diễn giải các câu tra cứu như trước. Không tuyên bố model đã đạt khả năng lập kế hoạch giao dịch. Mã ngoài dạng SP... có thể chọn qua bộ lọc SKU; câu/tên sản phẩm chưa hỗ trợ được yêu cầu ghi mã rõ ràng.

Kho lấy từ câu/bộ lọc hoặc duy nhất một kho được cấp. Nhiều kho, kho mâu thuẫn, nhiều loại phiếu, mã không tồn tại/ngừng, số lượng thiếu/sai, số lượng chung mâu thuẫn từng mã, nhiều đơn giá và nhà cung cấp không rõ trả clarification. Kho ngoài quyền403; không tiết lộ tồn kho đó. Quyền được đọc trước và sau chuẩn bị. Khi xác nhận, API create/submit vốn có kiểm tra phiên/kho/creator lại; bản đề xuất cũ không cấp quyền sau khi membership bị thu hồi.

Frontend dùng lại form/API tạo/gửi phiếu. Một lượt xác nhận không gọi /post. Khi create đã trả ID nhưng submit lỗi, form giữ ID, khóa nội dung đã lưu và cho gửi lại cùng phiếu, tránh tạo trùng trong form đang mở. Đổi tài khoản ngăn các bước/phản hồi tiếp tục trên tài khoản mới. Mất phản hồi create do mạng vẫn có thể để lại nháp không rõ ID vì API hiện có chưa hỗ trợ idempotency key; cần kiểm tra lịch sử trước khi tạo lại trong tình huống đó. Đóng form sau khi create thành công/submit lỗi giữ phiếu nháp, không xóa dữ liệu.

## Kiểm chứng thực tế

Evidence local trong `artifacts/agent-documents-*` và `artifacts/agent-documents-browser-*`, không công khai raw data/credentials. Từng SQLx fixture dùng namespace test đã xác minh; browser chỉ ghi vào ai-ims-agent-test/ai_ims_test, không reset hoặc xóa fixture cũ.

| Lệnh/kiểm tra | Kết quả đã chạy |
|---|---|
| `cargo test --locked --manifest-path services/backend/Cargo.toml --test postgres agent_stock_proposal --jobs 2` trước implementation | FAIL đúng lý do: response FORBIDDEN_ACTION thay vì proposal; log proposal-red.log |
| Cùng test sau triển khai và mở rộng boundaries | PASS; preview5mã/5đơn vị, nhập2dòng,0writes; quantity0/âm/phân số/quá giới hạn, giá có dấu phân cách, SKU/kho/NCC sai, trùng mã,21mã, scope403 và thu hồi quyền trước create |
| `cargo test --locked --manifest-path services/backend/Cargo.toml --test postgres --jobs 2 -- --test-threads=2` | 19 function PASS47.87s trước bổ sung guard số raw; test proposal rerun source cuối2.88s PASS. Không gọi đây là19 lượt model |
| `cargo test --locked --manifest-path services/backend/Cargo.toml --lib agent --jobs 2` | 7 function PASS; phân biệt write command với câu hỏi read/hướng dẫn/nhập xuất kỳ |
| `cargo test --locked --manifest-path services/backend/Cargo.toml --lib knowledge --jobs 2` | 4 function PASS; pack1.1.1/37entries/6source fingerprints, role filtering |
| `cargo clippy --locked --manifest-path services/backend/Cargo.toml --all-targets --jobs 2 -- -D warnings` | PASS source cuối; lần đầu bắt nested-if trong drafts, đã sửa, failed log giữ nguyên |
| `npm test --prefix apps/desktop` | 24 unit/4files PASS |
| `npx playwright test --config playwright.documents.config.ts` từ apps/desktop | 2 function PASS8.3s; hai kịch bản dưới đây; rerun trên backend release cuối ghi browser-release.log |
| `npm run tauri --prefix apps/desktop -- build` | TypeScript/Vite/native/NSIS0.2.3 PASS; Rust release25.50s, chunk warning còn |
| `docker compose ... build migrate`, recreate riêng historical/Agent-test backend | Linux0.2.3 build PASS; không recreate/xóa PostgreSQL volumes hoặc AI |
| `TechSupply_0.2.3_x64-setup.exe /S` | Exit0; installed/release whole payload khớp ngoại trừ một marker Tauri UNK→NSS/3bytes; business hash không đổi |

Browser OUT: Shift+Enter tạo newline, IME Enter không gửi; Enter thường gửi một request thật. Preview/open/close giữ nguyên số phiếu/biến động/tồn; xác nhận tạo đúng1PENDING/OUT,5dòng/tổng25, không đổi stock. Nút của yêu cầu đã tạo bị khóa. Browser IN: hai dòng2/3 và giá100000 đúng; mô phỏng một lỗi transport ở submit, create thật giữ một nháp; retry gửi thật cùng ID thành PENDING, không thêm nháp/movement. Các API/proposal/create đều thật; chỉ request submit lỗi đầu tiên bị fault injection có ghi rõ.

Browser đầu tiên sai giả định test rằng năm SKU đầu luôn SP001–SP005. Cluster test còn các AGE fixture cũ đứng trước SP; đã sửa oracle bằng SQL đọc actual active catalog, giữ toàn bộ fixture và failed log. Đây là lỗi harness, không thay sắp xếp sản phẩm để tạo PASS. Các probe development/model0.2.0 trước đây vẫn giữ nguyên kết quả, không chạy lại hay đổi frozen capability FAIL thành PASS.

Trước/sau cài ở historical:500products/20290documents/101437movements/123812units, complete-row hash `48ff88ecb08466ce565b66e016971615`. Các thay đổi dữ liệu do Owner dùng thử trước snapshot được giữ; không ép về số liệu seed cũ. Current local password override/SQLTools và technical credentials giữ nguyên; không ghi mật khẩu trong source. Không thêm product dependency.

Static review gồm diff, API additive schema, SQL binding/scope, giới hạn input, current role, no implicit posting và source/version/lock consistency. Chưa chạy lại full560definitions, toàn bộ unit historical planner, performance/CVE/soak, uninstall/upgrade matrix hoặc authenticated native stock flow. Không cam kết hiểu mọi câu tiếng Việt. Bản cài cũ và image0.2.2 giữ cho rollback; schema không đổi, chưa thực hiện rollback trong đợt này.

Release confirmation: browser-release.log runs the same2distinct functions on final backend and passes9.0s. Real historical ADMIN/STAFF requests prepare SP001-SP005/5each at WH001 with0model calls/0created documents; admin ambiguous warehouse clarifies and STAFF foreign warehouse403. Served OpenAPI0.2.3 equals source26paths/27schemas. Current business hash remains unchanged after these requests. Native0.2.3 login page was reopened/observed; no native authentication was automated. Human HTML/PDF were regenerated, all8PDF pages rendered and visually inspected.

Final UI review also guards closing the form during create/submit, so in-flight callbacks cannot populate another form. The same2browser functions reran with a held submit and attempted close: PASS8.2s (browser-final.log). Native/TypeScript/Vite rebuilt afterward (release21.19s), installer/S exit0 and whole-payload proof repeated as installed-proof-final.json. The final installed artifact includes that guard.
