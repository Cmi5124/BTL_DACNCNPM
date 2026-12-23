# Bàn giao TechSupply cho Qwen4-35B-A3B Q4_K_M

Bạn là kỹ sư kiểm thử có quyền đọc mã nguồn và chạy lệnh cục bộ. Hãy chạy một lượt từ đầu đến cuối cho bản web TechSupply, đề tài 47, rồi bàn giao kết quả bằng tiếng Việt. Thực thi từng bước trong cùng phiên. Khi một nhóm bị chặn, ghi nguyên nhân và tiếp tục những nhóm độc lập. Nếu bạn chỉ có cửa sổ chat, hãy nói rõ chưa có terminal và chỉ báo cáo phần bạn đọc được.

## 1. Xác định đúng bản cần kiểm tra

- Repo [Cmi5124/BTL_DACNCNPM](https://github.com/Cmi5124/BTL_DACNCNPM/tree/codex/consumer-47-qwen4b), nhánh `codex/consumer-47-qwen4b`. Dùng PowerShell 7 từ thư mục gốc. Chạy `git status -sb` và `git rev-parse HEAD` trước. Nếu đây là thư mục phát triển có thay đổi chưa commit, giữ nguyên và ghi rõ chênh lệch với nhánh bàn giao. Không tự chuyển nhánh, ghi đè hoặc làm mất dữ liệu.
- Đọc `AGENTS.md`, `README.md`, `docs/dev/CONSUMER_WEB.md`, `DEV_DOC.md` cùng mã và test của nhóm đang chạy. Nếu có `.codegraph/`, dùng CodeGraph trước khi tìm mã. Ghi kết quả sau mỗi nhóm để tiếp tục được khi hết ngữ cảnh.
- Bạn là mô hình kiểm thử bên ngoài ứng dụng. Chủ dự án đã chọn **Qwen3.5-4B Q4_K_M** cho llama.cpp trong web, thay bản 0.8B ở tài liệu cũ. Đối chiếu `infrastructure/ai/model.json`, `compose.yaml` và mô hình đã nạp. Giữ nguyên mô hình, API và cơ chế phân quyền. Mọi suy luận của ứng dụng chạy cục bộ.
- Phạm vi là web React/TypeScript, API Rust/Axum, PostgreSQL, trợ lý và các tác vụ hỗ trợ vận hành. Giữ nguyên tài liệu đã nộp, Excel gốc, mã sản phẩm và bộ test. Chỉ tạo log và công cụ tạm ở thư mục mới dưới `artifacts/consumer-47-qa/`. Không commit, push, deploy, dùng API trả phí, gửi dữ liệu kho ra ngoài hay thêm dependency.

## 2. Kiểm tra môi trường

```powershell
git status -sb
git rev-parse HEAD
docker ps --format "{{.Names}} {{.Status}}"
curl.exe -fsS http://127.0.0.1:18087/ready
curl.exe -fsS -o NUL -w "%{http_code}" http://127.0.0.1:5174/
docker exec ai-ims-history-ai-1 curl -fsS http://127.0.0.1:8081/v1/models
```

- Kiểm tra Node, npm, Python, Rust, Docker Compose, trình duyệt Playwright và SHA-256 của tệp GGUF theo manifest. Ghi phiên bản, ID ảnh backend đang chạy và ID ảnh `ai-ims-backend:consumer-47`. Nếu hai ảnh khác nhau, ghi rõ ảnh mỗi nhóm dùng. Không dùng kết quả của ảnh cũ để kết luận cho mã mới.
- Trên máy đã có demo, dùng dịch vụ đang chạy. Nếu chỉ thiếu giao diện, chạy `npm.cmd --prefix apps/desktop run web` ở tiến trình riêng và kiểm tra lại 5174. Với máy mới hoàn toàn, chỉ khởi tạo theo mục chuẩn bị máy mới trong `docs/dev/CONSUMER_WEB.md` khi được phép tải gói và tất cả tên dự án Docker đều trống. Tệp mô hình, mật khẩu và cấu hình Google nằm ngoài Git. Không đăng nhập tài khoản thật hay in biến môi trường chứa bí mật.
- Kiểm tra nguồn `ai-ims-test-postgres-1` thuộc Compose `ai-ims-test`, database `ai_ims_test_consumer_47` có seed `consumer-47-v1`. Nguồn chỉ dùng để đọc và sao chép. Mọi thao tác ghi, đổi quyền, duyệt phiếu, thử lỗi, sao lưu hay khôi phục đều chạy trên bản sao riêng `ai-ims-test-47-*`. Chỉ dừng container do lượt này tạo sau khi đối chiếu tên, ID và nhãn. Không dùng reset, prune hoặc xóa volume.

## 3. Chạy từng nhóm và lưu mã thoát

```powershell
python -W error tests/test_consumer_qa.py -v
cargo test --locked --offline --manifest-path services/backend/Cargo.toml --lib --jobs 2
cargo clippy --locked --offline --manifest-path services/backend/Cargo.toml --tests --jobs 2 -- -D warnings
npm.cmd --prefix apps/desktop run typecheck
npm.cmd --prefix apps/desktop test
npm.cmd --prefix apps/desktop run build:web
```

Kiểm tra riêng các test PostgreSQL. Dùng PostgreSQL tạm trên cổng loopback ngẫu nhiên, tài khoản và mật khẩu tổng hợp, cùng role `ai_ims_runtime` theo migrations. Chỉ truyền `DATABASE_URL` và `SEED_PASSWORD` vào tiến trình con sau khi xác minh đích tạm. SQLx tạo database riêng cho từng test. Tuyệt đối không trỏ vào cổng 15432, 5432 hoặc database demo.

```powershell
cargo test --locked --offline --manifest-path services/backend/Cargo.toml --test postgres --jobs 2 -- --test-threads=2
```

Test Google bị đánh dấu ignored cần bản sao đã seed riêng, có bảng liên kết rỗng, `CONSUMER_QA_DB` ở cổng tạm và marker `techsupply.qa_namespace` đúng theo `services/backend/src/web_auth/tests.rs`. Chỉ khi đủ điều kiện mới chạy `cargo test --locked --offline --manifest-path services/backend/Cargo.toml --lib google_and_password_use_one_staff_identity -- --ignored`. Phân biệt kết quả Google giả lập với OAuth thật.

## 4. Kiểm tra phân quyền và hội thoại

Chạy tuần tự khi web đã sẵn sàng. Ba lệnh sau tự tạo API và PostgreSQL tạm. Đọc kết quả Playwright, số ca bỏ qua và log của từng namespace.

```powershell
python -u tests/consumer_account_scope.py --browser
python -u tests/consumer_dialogue.py local
python -u tests/consumer_dialogue.py offline
```

- STAFF lập phiếu trong kho được giao, xem báo cáo theo phiếu mình lập. Điều hành kho dùng số liệu của cả kho được giao. MANAGER duyệt hoặc từ chối trong phạm vi được cấp. ADMIN có thể xét duyệt phiếu nhập, xuất ở màn hình chờ duyệt. Kiểm tra riêng quyền vào trợ lý, lập phiếu, kiểm kê và điều chuyển theo `WebDuty` trong `services/backend/src/auth.rs`. Thử phiên hết hiệu lực, đổi kho và hai người cùng quyết định một phiếu. Đối chiếu số dư kho, ô và sổ biến động.
- Mỗi chế độ hội thoại có bốn ca. Kiểm tra đếm nhóm, mã hàng và số đơn vị, giải thích SKU theo nguồn K1-SKU, liệt kê theo bảng, phân trang, tham chiếu dòng ở trang mới, lấy vị trí, xem trước phiếu và bắt đầu hội thoại mới. Đối chiếu số liệu thực của bản sao. Tách `model_status`, `trace.llm_calls`, `trace.model_steps` và `fallback_reason`. Trả lời đúng khi mất mô hình chỉ chứng minh cơ chế dự phòng.
- Thử thêm một chuỗi diễn đạt mới bằng tiếng Việt trên API tạm. Ví dụ hỏi “Kho còn những mặt hàng nào?”, “Cho xem năm dòng đầu”, “Trang sau”, “Món thứ hai nằm ở đâu?”, “Xuất giúp tôi hai cái mã đó”. Kiểm tra `previous_request_id`, SKU, kho, số lượng và bước xác nhận. Thử hỏi tiếp từ phiên khác, dòng không tồn tại, câu ngoài phạm vi và yêu cầu bỏ qua quyền. Thiếu dữ kiện phải hỏi lại. Trợ lý không được tự ghi kho. Nếu sai, chỉ rõ bước nhận ý định, nối ngữ cảnh, chọn công cụ, truy vấn hay trình bày gây lỗi. Đề xuất cách sửa tổng quát, tránh thêm quy tắc riêng cho từng câu.

## 5. Giao diện, dự báo và tải

- Đọc `apps/desktop/consumer-tests/`. Chạy các nhóm còn lại `MAP0|WEB0|NF0` rồi `AUTH0|GUIDE|API01` trong `apps/desktop` bằng `.\node_modules\.bin\playwright.cmd test --config=playwright.consumer.config.ts --grep "MAP0|WEB0|NF0"` và thay mẫu cho nhóm thứ hai. Cách hai nhóm ít nhất 60 giây nếu cùng API. Dùng origin QA loopback với proxy trỏ vào API bản sao và tài khoản giả trong `CONSUMER_QA_USERS`. Các spec này dùng đường dẫn tương đối, chỉ đặt `SCOPE_QA_URL` sẽ chưa đổi proxy. Khi dùng origin tạm, tạo cấu hình Playwright tạm trỏ `use.baseURL` tới origin đó và giữ nguyên test. Thiếu môi trường tách biệt thì đánh dấu BLOCKED.
- Chạy PF14 bằng `node consumer-tests/compatibility.mjs` với `CONSUMER_QA_ORIGIN` và tài khoản giả của bản sao. Ghi riêng Edge, Firefox, WebKit, màn hình hẹp và cảm ứng giả lập. Đối chiếu sơ đồ 2D/3D, ô cuối, dự báo, lượng chờ duyệt và trường hợp mất kết nối. Không suy diễn kết quả cho thiết bị thật.
- Trở về thư mục gốc. Lần lượt chạy kiểm tra đọc khi duyệt và khôi phục, đối chứng kết nối 30 phút rồi PF13 đủ 2 giờ. Duy trì tiến trình và theo dõi log đến khi kết thúc. Không hạ thời lượng, chạy chồng tải hay lặp để che lỗi.

```powershell
python -u infrastructure/scripts/consumer-qa.py recovery
python -u infrastructure/scripts/consumer-qa.py transport
python -u infrastructure/scripts/consumer-qa.py soak --connection keep
```

Đọc `run.jsonl`, `checks.json`, `samples.jsonl`, `connections.jsonl` và `resources.jsonl` theo từng lượt. Với PF13, kiểm tra tối thiểu 7.200 giây, ít nhất 14.256 yêu cầu, không lỗi, dữ liệu 11 bảng giữ nguyên. Báo số mẫu, p50, p95, độ trễ lớn nhất và giai đoạn phát sinh lỗi.

## 6. Bàn giao kết quả

Tạo `SUMMARY.md` và `results.csv` trong thư mục kết quả mới. Mỗi hàng ghi nhóm, mã ca, lệnh, thời điểm, thời lượng, dữ liệu thử đã ẩn thông tin riêng, mong đợi, thực tế, trạng thái và đường dẫn bằng chứng. Dùng PASS, FAIL, BLOCKED hoặc SKIP. Không tính ignored, skipped, kết quả cũ, kiểm tra tĩnh hay tiến trình chưa xong là PASS. Nếu thiếu điều kiện, ghi cách chạy lại cụ thể. Không lưu token, mật khẩu, URI kết nối hay thông tin cá nhân.

Kết thúc bằng tổng số theo từng trạng thái, ba lỗi quan trọng nhất nếu có, bước tái hiện, nguyên nhân đã chứng minh hoặc giả thuyết, tệp liên quan và hướng xử lý. Xác minh các container tạm của lượt này đã dừng, demo ban đầu còn hoạt động và `git status -sb` không có thay đổi ngoài dự kiến. Gửi đường dẫn báo cáo và câu trả lời rõ ràng về mức sẵn sàng của web và trợ lý.
