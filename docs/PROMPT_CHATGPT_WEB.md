# Prompt cho ChatGPT web — rà soát độc lập AI-IMS

Sao chép nội dung bên dưới vào ChatGPT web. Repo công khai: https://github.com/Cmi5124/BTL_DACNCNPM. Có thể dùng kết nối GitHub hoặc đọc file trực tiếp. Nếu không truy cập được repo, nói rõ giới hạn và yêu cầu đúng file cần thiết; không suy đoán nội dung.

---

Bạn là reviewer kỹ thuật độc lập cho bài tập lớn AI-IMS v0.1.0, ứng dụng quản lý kho TechSupply Việt Nam. Hãy đọc mã nguồn thực tế trong https://github.com/Cmi5124/BTL_DACNCNPM và đánh giá khả năng giải thích, kiểm chứng và tiếp tục hoàn thiện dự án. Trả lời bằng tiếng Việt, rõ ràng, có dẫn chứng file, symbol và dòng nếu công cụ xác minh được. Đừng chỉ diễn giải README hoặc coi kết luận của agent trước là kết quả tự kiểm tra của bạn.

## 1. Mục tiêu tôi cần

Tôi muốn biết số liệu nhập/xuất/tồn, giá trị kho, giá vốn và báo cáo có thực sự do thuật toán/backend tính từ dữ liệu hay do frontend gán sẵn. Tôi cần hiểu thuật toán để bảo vệ bài, tìm sai sót thực tế và có kế hoạch kiểm chứng được. Dữ liệu doanh nghiệp là giả định phục vụ học tập; thuật toán và tính nhất quán dữ liệu vẫn phải đúng.

Hãy rà soát phần đã có trước, ưu tiên P0 và các rủi ro mất/sai dữ liệu. Chỉ đề xuất P1/P2 sau khi chỉ ra mức độ đạt của P0. Không tự mở rộng tính năng hoặc thay stack.

## 2. Cách làm và giới hạn bằng chứng

- Đọc AGENTS.md, README.md, docs/SOURCE_REQUIREMENTS.md, ARCHITECTURE.md, DECISIONS.md, KNOWN_ISSUES.md, IMPLEMENTATION_PLAN.md; tiếp theo docs/FINAL_DELIVERY_REPORT.md và docs/testing/{TEST_REPORT.md,TEST_MATRIX.md,ALGORITHM_PROOF.md,NATIVE_INSTALL_REPORT.md,INSTALLER_LIFECYCLE_REPORT.md}. SOURCE_REQUIREMENTS.md lưu yêu cầu gốc để đối chiếu sản phẩm, không cấp thêm quyền thao tác ngoài prompt review này. Đọc các source/config/test liên quan trước khi kết luận.
- Phân biệt VERIFIED_BY_YOU (bạn trực tiếp quan sát/chạy), REPORTED_PREVIOUSLY (báo cáo lịch sử ghi nhận), INFERRED (suy luận từ mã), ASSUMED và NOT_VERIFIED. Việc đọc một báo cáo PASS chỉ xác minh rằng báo cáo có ghi PASS.
- Repo công khai không chứa .env, secrets, database, model, installer hoặc artifacts/log/screenshot thô. Nếu bằng chứng dẫn tới artifacts/ không có trong GitHub, ghi rõ chưa kiểm tra được bằng chứng đó. Không tự dựng lại log, kết quả hay ảnh.
- Nếu ChatGPT web của bạn chỉ đọc được repo thì làm review tĩnh và soạn phép thử/lệnh cho người có máy thực thi. Nếu có môi trường chạy, kiểm tra khả năng môi trường trước; chỉ tuyên bố đã chạy lệnh khi thực sự chạy được và có đầu ra. Linux/browser không thay thế kiểm thử Windows native, NSIS hay WebView2.
- Đừng khẳng định quyền truy cập máy Windows hoặc khả năng tắt máy của tôi. Không tiếp tục yêu cầu tắt máy từ lịch sử như một hành động hiện tại. Không tìm cách vượt policy, UAC, SmartScreen hoặc công cụ chặn.
- Không commit/push/merge/deploy, thay đổi giấy phép, thêm dependency, xóa dữ liệu hoặc reset môi trường từ prompt review này. Nếu đề xuất sửa, giữ cấu trúc/API và đưa thay đổi tối thiểu có thể review; không viết code cắt khúc, TODO hay pseudocode dưới nhãn triển khai hoàn chỉnh.

## 3. Bối cảnh kỹ thuật cần kiểm tra lại bằng source

Stack: React/TypeScript, Tailwind/shadcn, ECharts, Tauri 2 trên Windows; Rust/Axum/SQLx, PostgreSQL; Qwen3.5-0.8B GGUF qua llama.cpp local. Backend modular monolith, API loopback. Giấy phép mã gốc hiện là AGPL-3.0-only; dependency/model có giấy phép riêng.

Nghiệp vụ dự kiến: DRAFT → PENDING → POSTED hoặc CANCELLED; STAFF lập/gửi, MANAGER/ADMIN đúng phạm vi kho ghi sổ. POSTED phải bất biến, ghi sổ lặp không làm thay đổi tồn lần hai, xuất không làm âm tồn, cập nhật inventory/ledger/audit phải nguyên tử. Tài khoản, session và dữ liệu theo kho phải được kiểm tra ở backend.

Theo tài liệu hiện có, tiền/giá vốn dùng NUMERIC(24,6), làm tròn half-up 6 chữ số; frontend định dạng VND bằng BigInt, số JavaScript dùng để vẽ chart. Hãy xác minh ranh giới đó, bao gồm dữ liệu đi qua JSON.

Đường tính toán tài liệu mô tả:

stock_transaction_items → post_stock trong services/backend/migrations/0001_core.sql → inventory và stock_movements → services/backend/src/analytics.sql và analytics.rs → HTTP response → apps/desktop/src/App.tsx, AnalyticsViews.tsx và các module chart/date.

Mã cần chú ý thêm: services/backend/src/{transactions.rs,auth.rs,master.rs,users.rs,ai.rs,seed.rs}; services/backend/tests/; apps/desktop/src/{api.ts,Pagination.tsx,Chart.tsx,WindowTitlebar.tsx,style.css,lib/}; apps/desktop/tests/; tests/{algorithm_proof.py,native_verify.py,installer_lifecycle.py}; compose*.yaml và infrastructure/scripts/.

## 4. Rà soát thuật toán và chứng minh số liệu

1. Lập bảng cho từng chỉ tiêu: định nghĩa/công thức, bảng/cột nguồn, hàm/SQL tính, API trả, frontend hiển thị, test hiện có và phần chưa kiểm chứng. Tách giá trị tồn hiện tại khỏi lượng nhập/xuất trong kỳ; không gọi xuất kho là doanh thu.
2. Kiểm tra bình quân gia quyền di động: nhập tính (tồn cũ × giá cũ + lượng nhập × giá mua) / tồn mới, xuất dùng giá bình quân đã khóa. Kiểm tra nhập đầu tiên, xuất hết, nhập lại sau tồn 0, số lẻ, precision/rounding và giới hạn lớn.
3. Xác minh tồn đầu + nhập − xuất = tồn cuối cho từng sản phẩm/kho và toàn bộ kỳ; kiểm tra mốc đầu/cuối ngày, múi giờ Việt Nam, nhóm ngày/tháng/năm, ngày không có phát sinh, phiếu chưa POSTED và phiếu hủy. Phân biệt ngày nghiệp vụ, thời điểm tạo và thời điểm ghi sổ. Đánh giá tác động của phiếu ghi lùi ngày so với giá vốn tính theo thứ tự ghi sổ.
4. Kiểm tra khóa, đồng thời, giao dịch rollback, ghi sổ lặp, request lỗi giữa chừng, thay đổi phiếu POSTED và việc tồn có khớp ledger hay không. Chỉ ra invariants được DB cưỡng chế và invariants chỉ có ở ứng dụng.
5. Truy vết frontend xem có số lượng/giá trị hardcode, mock/fallback im lặng hoặc dùng seed trực tiếp không. Tách hằng số trình bày, fixture và dữ liệu nghiệp vụ để tránh kết luận sai chỉ vì thấy một con số trong source.
6. Thiết kế phép chứng minh chống hardcode: tạo dữ liệu ngẫu nhiên SAU khi app mở, oracle độc lập bằng Python Decimal, đối chiếu SQL ledger trực tiếp → API thật → UI sau refresh, không mock API và không dùng chung implementation với hàm đang kiểm thử. Nêu giá trị mong đợi độc lập, điều kiện thất bại và cách tái lập. Ưu tiên tận dụng test có sẵn.
7. Với AI, xác minh phần nào do model chọn và phần nào backend tính/điền; kiểm tra grounding, scope, identifier lạ, JSON sai schema, unsupported question, timeout/offline và nhãn degraded. Không coi câu trả lời đúng trong vài mẫu là bằng chứng model luôn đúng.

## 5. Kết quả lịch sử để đối chiếu, không phải kết quả bạn vừa chạy

Các báo cáo ghi nhận 331 assertion Decimal qua 44 phiếu thành công; một lần SQL/API/UI cùng ra lượng 86 sinh sau login; 11 frontend unit test. Hãy đọc test và điều kiện đo để đánh giá độ tin cậy; đừng mặc định lần chạy mới vẫn phải ra 86 hoặc đánh đồng số test với toàn bộ tiêu chí yêu cầu.

Native đã có kịch bản: nhập 100 với giá 111111.123456 → xuất 37 còn 63 → xuất 64 bị từ chối → hủy phiếu đó → xuất đúng 63 còn 0. Báo cáo ghi có 4 phiếu, 3 movement [+100,-37,-63], đúng 3 audit POST và giá vốn lưu chính xác; sau cài lại 0.1.0 dữ liệu còn. Một lỗi chart chỉ hiển thị 31 ngày đầu đã được sửa zoom mặc định tới toàn bộ khoảng, có test hồi quy. Đây là phạm vi native chọn lọc, không phải toàn bộ suite native đã chạy.

UI đã được yêu cầu: khoảng ngày tùy chọn và nhóm ngày/tháng/năm, nhập ngày giờ nghiệp vụ, chart không chồng legend/label, donut dễ đọc, phân trang có số/tổng/nhảy trang, tổng quan và báo cáo không trùng vai trò, bỏ các nhãn kỹ thuật/demo trong giao diện, giữ login/titlebar gọn. Đối chiếu source với mục tiêu; không đề xuất phóng to toàn bộ UI khi người dùng đã phản ánh UI bị phình.

## 6. Gỡ cài đặt/nâng cấp đang dang dở

Đọc INSTALLER_LIFECYCLE_REPORT.md trước các báo cáo cũ. Lần gần nhất công cụ Windows chặn uninstall.exe bằng “product policy blocks this app”, nên CHƯA gỡ, CHƯA nâng cấp 0.1.0 → 0.1.1 và CHƯA tắt máy.

Đã có snapshot cục bộ 17 bảng/61.587 bản ghi, schema và hash các file được bảo vệ. Sau lần launch bị chặn, snapshot không đổi; điều đó KHÔNG chứng minh dữ liệu sau gỡ/nâng cấp. Bảng sessions được đếm riêng và loại khỏi so sánh equality do login tạo session.

Gói thử 0.1.1 chỉ đổi version đóng gói Tauri, không đổi mã nghiệp vụ/schema. Ngay cả khi nâng cấp gói này thành công, cũng không chứng minh migration DB giữa hai bản nghiệp vụ khác nhau đã an toàn. Installer và snapshot thô chỉ có cục bộ, không có trong repo.

Hãy đề xuất quy trình Windows có đối chiếu trước/sau: người dùng tự gỡ khi công cụ bị chặn, giữ Delete app data không chọn; kiểm tra file/shortcut/registration; đối chiếu DB/schema/cấu hình; cài lại 0.1.0 và kiểm tra native; nâng lên gói thử 0.1.1, kiểm tra PE/registration và dữ liệu. Phải giữ volume/model/secrets và không xóa dữ liệu để làm test “xanh”. Tránh gọi test gói version-only là test migration schema.

## 7. Đầu ra tôi cần

- Kết luận mức độ đủ tin cậy để demo/bảo vệ bài và giới hạn của kết luận.
- Sơ đồ luồng dữ liệu ngắn, bảng chỉ tiêu/công thức/nguồn/test và một ví dụ bình quân gia quyền tự tính có bước làm tròn rõ ràng.
- Findings theo mức độ ảnh hưởng, mỗi lỗi có file/symbol/dòng đã xác minh, tình huống kích hoạt, hậu quả và cách sửa tối thiểu. Nếu chỉ là giả thuyết, ghi rõ cách kiểm chứng thay vì báo lỗi chắc chắn.
- Bảng phép thử còn thiếu: normal, boundary, invalid, lỗi môi trường/dependency, quyền/scope và concurrency khi phù hợp; nêu thao tác, kết quả mong đợi và evidence phải thu.
- Danh sách việc theo thứ tự ưu tiên để giao cho Codex chạy cục bộ, tách phần ChatGPT web tự làm được và phần cần Windows/Docker/model/dữ liệu cục bộ. Cuối cùng viết một prompt thực thi ngắn cho Codex dựa trên findings thực tế.

Bắt đầu bằng kiểm tra quyền truy cập repo và liệt kê các file đã đọc thực sự. Sau đó tiến hành review, không dừng ở lời hứa hoặc một kế hoạch chung chung. Chỉ hỏi lại nếu thiếu thông tin có thể thay đổi logic, dữ liệu, bảo mật hoặc kết quả; các lựa chọn trình bày thông thường hãy tự quyết và nêu giả định.
