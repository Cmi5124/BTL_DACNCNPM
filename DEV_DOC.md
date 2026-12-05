# TechSupply - Hướng dẫn sử dụng và phát triển

Phiên bản 0.2.3 | Cập nhật ngày 05/12/2026

Tài liệu này dành cho người mới tiếp cận dự án: hiểu ứng dụng dùng để làm gì, thử một quy trình nhập/xuất, rồi lần theo cách code và database xử lý. Các liên kết kỹ thuật được đặt sau phần giải thích để bạn không phải đọc source ngay từ đầu.

## 1. App giải quyết việc gì?

TechSupply quản lý hàng hóa trong kho: có những mặt hàng nào, đang nằm ở kho nào, còn bao nhiêu, nhập/xuất khi nào và ai phê duyệt. Khi một phiếu được ghi sổ, app cập nhật tồn kho, giá vốn và lịch sử cùng trong một giao dịch database.

Bạn dùng Tổng quan để nắm tình hình hiện tại, Báo cáo nhập - xuất để đối soát một khoảng thời gian, còn Trợ lý dữ liệu để hỏi những câu được hỗ trợ mà không phải tự tìm từng bảng. Mọi số liệu nghiệp vụ đều lấy từ backend/PostgreSQL; frontend chỉ hiển thị.

Đây là bài toán giả định phục vụ học tập. Bộ dữ liệu lịch sử ban đầu có 500 mã sản phẩm, 8 nhóm, 2 kho và 36 tháng từ 12/2023 đến 11/2026. Khi bạn tạo thêm phiếu, số liệu hiện tại sẽ thay đổi; các con số trong tài liệu không ghi đè vào giao diện.

## 2. SKU, nhóm sản phẩm và kho khác nhau ra sao?

**SKU** là viết tắt của Stock Keeping Unit. Trong app này, đó là mã riêng của một sản phẩm, ví dụ SP001. Bạn có thể hiểu đơn giản là “mã sản phẩm”. Hai mẫu chuột khác nhau hoặc hai cấu hình khác nhau nên có hai mã riêng để không gộp nhầm tồn.

Một mã có thể tồn tại ở nhiều kho. Ví dụ SP001 có 20 chiếc ở WH001 và 30 chiếc ở WH002: có 1 mã sản phẩm, 2 vị trí tồn kho và tổng 50 đơn vị hàng. Vì vậy “bao nhiêu sản phẩm” cần phân biệt số mã với số chiếc.

**Nhóm sản phẩm** là phần trước đây mang tên “Danh mục”: Phụ kiện, Lưu trữ, Linh kiện, Màn hình... Nó gom các sản phẩm cùng loại để lọc danh sách và tổng hợp biểu đồ/báo cáo. Mỗi sản phẩm thuộc một nhóm. Tạo nhóm mới chỉ tạo cách phân loại; không làm tăng lượng hàng trong kho.

**Kho hàng** là địa điểm quản lý tồn. Nhóm trả lời “hàng thuộc loại gì”, còn kho trả lời “hàng nằm ở đâu”. Trang Nhóm sản phẩm không dùng bộ lọc kho vì các nhóm được dùng chung.

## 3. Thử app trong vài phút

1. Đăng nhập bằng tài khoản demo trong file local .secrets/README_DATABASE.md. File này có thông tin thật trên máy của bạn, không nằm trên GitHub.
2. Ở Tổng quan, chọn kho rồi chọn Kỳ lịch sử 12/2023-11/2026 để xem dữ liệu ba năm. Giá trị tồn và lượng tồn hiện tại khác với lượng nhập/xuất trong kỳ đang chọn.
3. Mở Sản phẩm để xem mã, tên và giá tham khảo. Mở Nhóm sản phẩm để biết các cách phân loại đang dùng.
4. Sang Báo cáo nhập - xuất, chọn một tháng và kiểm tra Tồn đầu kỳ + Nhập - Xuất = Tồn cuối kỳ.
5. Đặt chuột trong biểu đồ rồi cuộn để phóng to/thu nhỏ khoảng đang nhìn. Kéo biểu đồ để dịch chuyển, hoặc dùng thanh dưới biểu đồ. Nút Toàn khoảng trên biểu đồ đưa khung nhìn về ban đầu.
6. Ở biểu đồ tháng, bấm một kỳ hoặc chọn kỳ rồi bấm Xem ngày trong kỳ để mở chi tiết ngày. Thao tác này thay đổi kỳ báo cáo; nút Quay lại khôi phục kỳ và bộ lọc trước đó.
7. Thử hỏi Trợ lý dữ liệu: “hiện tại có bao nhiêu sản phẩm”, “Sản phẩm nào thiếu hàng?” hoặc “Nhập xuất tháng 11/2026”. Có thể mở nguồn và quá trình tra cứu để đối chiếu.

**Con lăn chỉ đổi khung nhìn biểu đồ.** Nó không đổi kỳ báo cáo, KPI hoặc dữ liệu gốc. Muốn chuyển từ tổng hợp tháng sang số liệu từng ngày, dùng thao tác xem chi tiết hoặc chọn Nhóm theo: Ngày. Đây là hai thao tác có mục đích khác nhau.

## 4. Tạo phiếu nhập và phiếu xuất

Ở Nhập kho hoặc Xuất kho, bấm Lập phiếu. Chọn ngày giờ nghiệp vụ, kho, sản phẩm và số lượng. Phiếu nhập có thêm đơn giá nhập và nhà cung cấp tùy chọn; giá vốn của phiếu xuất do backend xác định.

Ngày nghiệp vụ là thời điểm hàng thực tế nhập/xuất, dùng để xếp vào báo cáo. Ngày tạo phiếu là lúc bạn thao tác trên app; ngày ghi sổ là lúc người có quyền phê duyệt. Ba thời điểm này có thể khác nhau.

App tạo phiếu rồi gửi vào trạng thái chờ phê duyệt. ADMIN hoặc MANAGER có quyền tại kho đó mở Chờ phê duyệt và chọn Duyệt. Chỉ khi ghi sổ thành công, tồn và lịch sử biến động mới đổi. Phiếu chưa duyệt có thể bị từ chối theo quyền và trạng thái cho phép.

Nếu xuất vượt tồn, backend từ chối. App không tự sửa số lượng để cho qua. Phiếu đã ghi sổ được giữ làm lịch sử; chức năng đảo phiếu/điều chỉnh và chuyển kho chưa thuộc phần đã triển khai.

Ô Ghi chú là nội dung của phiếu hiện tại. Các chuỗi NATIVE-... trong hình phản ánh nội dung thử nghiệm từng nhập; bản sửa tắt tự động gợi ý lịch sử tại ô này, không xóa dữ liệu hay lịch sử giao dịch.

Bạn cũng có thể chuẩn bị phiếu qua Trợ lý dữ liệu. Ví dụ: “Xuất 5 mã đầu tiên số lượng 5 kho HN” hoặc “Nhập SP001 2, SP002 3 kho WH001 đơn giá 100000 nhà cung cấp số 1”. Bấm **Kiểm tra phiếu**, xem lại ngày/kho/mã/số lượng/đơn giá rồi **Tạo và gửi phê duyệt**. Đóng form thì không tạo phiếu. Chỉ phiếu được người có quyền duyệt mới làm đổi tồn. Ngày nghiệp vụ chọn trong form, không tự lấy từ bộ lọc báo cáo.

Enter gửi câu hỏi; Shift+Enter xuống dòng. Hệ thống không gửi khi Enter đang hoàn tất bộ gõ tiếng Việt.

## 5. Tồn kho và giá vốn được tính thế nào?

Ví dụ sau chỉ minh họa công thức, không phải dữ liệu ghi cứng trong app. Đầu kỳ có 10 chiếc, giá vốn 100.000 đồng/chiếc. Nhập thêm 5 chiếc với giá 130.000 đồng/chiếc. Giá vốn bình quân mới là (10 x 100.000 + 5 x 130.000) / 15 = 110.000 đồng/chiếc.

Sau đó xuất 4 chiếc: lượng tồn còn 11, giá vốn xuất là 4 x 110.000 = 440.000 đồng, giá trị tồn còn 1.210.000 đồng. Đây là giá vốn, không phải doanh thu hoặc lợi nhuận.

PostgreSQL dùng NUMERIC và quy tắc làm tròn đến 6 chữ số thập phân. Mỗi dòng ghi sổ tạo một biến động có dấu: nhập dương, xuất âm, kèm giá vốn và tồn sau dòng. Tồn hiện tại có thể đối chiếu lại bằng tổng lịch sử biến động.

Các phép ghi sổ chạy trong transaction và khóa các vị trí tồn liên quan. Nếu một dòng lỗi, toàn bộ phiếu không được ghi sổ dở dang. Nhấn ghi sổ lặp không được trừ/cộng hàng thêm lần nữa.

## 6. Đọc các màn hình và báo cáo

Tổng quan cho biết lượng và giá trị tồn hiện tại, cảnh báo thiếu/dư, phiếu chờ duyệt và hoạt động trong kỳ. Tồn kho hiện tại đi sâu vào từng cặp sản phẩm - kho, gồm giá vốn, ngưỡng tối thiểu/mục tiêu/tối đa và lượng đề xuất bổ sung.

Báo cáo nhập - xuất tập trung vào đầu kỳ, nhập trong kỳ, xuất trong kỳ và cuối kỳ. Nó có bảng theo sản phẩm/kho và bảng theo thời gian. Chỉ phiếu đã ghi sổ được tính; phiếu nháp, chờ duyệt hoặc hủy không tạo biến động tồn.

Bộ lọc loại phiếu chỉ lọc lượng nhập/xuất. Đầu kỳ và cuối kỳ vẫn dùng toàn bộ biến động để phản ánh đúng số hàng tồn. Giá trị tồn là số hiện tại; app chưa cung cấp định giá tồn kho bằng tiền tại mọi thời điểm lịch sử.

Chế độ Auto chọn ngày cho khoảng 1-31 ngày, tuần ISO cho 32-180 ngày và tháng cho khoảng dài hơn. Bạn có thể tự chọn ngày/tuần/tháng/quý/năm. Không có nội suy, làm mượt hoặc bỏ bớt ngày để làm đẹp số liệu. Ngày không phát sinh vẫn có giá trị 0.

Thiếu hàng nghĩa là tồn dưới mức tối thiểu; dư thừa là trên mức tối đa. Đề xuất bổ sung dựa trên mục tiêu tồn và giá vốn hiện tại, không tự tạo đơn mua. Hàng chậm/không luân chuyển được xét theo lịch sử và số ngày quan sát; trường hợp chưa đủ dữ liệu được ghi rõ.

## 7. Ai được làm gì?

STAFF xem dữ liệu trong phạm vi kho được cấp và lập/gửi phiếu. MANAGER có thêm quyền nghiệp vụ như ghi sổ, quản lý thông tin sản phẩm/nhóm/nhà cung cấp và định mức theo chính sách backend. ADMIN quản lý thêm người dùng, phân quyền và kho hàng.

Trợ lý dữ liệu dùng được cho ADMIN, MANAGER và STAFF; mỗi tài khoản chỉ được hỗ trợ trong quyền và các kho đang được cấp. Mỗi lần gọi công cụ, backend đọc lại phiên đăng nhập, vai trò và phạm vi kho hiện hành; thay đổi câu hỏi hoặc gửi một UUID kho không làm tăng quyền. STAFF không được gọi trợ lý dù tự gửi HTTP.

Tài khoản SQLTools ai_ims_inspector là tài khoản database riêng để đọc các bảng nghiệp vụ đã cho phép. Nó không có quyền sửa dữ liệu, quản trị quyền hoặc đọc bảng mật khẩu/phiên đăng nhập. Không dùng tài khoản migrator/runtime để duyệt dữ liệu trong VS Code.

## 8. Trợ lý dữ liệu có thật sự dùng AI không?

Backend chọn các nguồn dữ liệu qua công cụ chỉ đọc và kiểm quyền trước. Qwen local nhận câu hỏi, Knowledge phù hợp vai trò và phần dữ liệu đã lọc để tạo lời giải thích riêng. Ví dụ câu “hiện tại có bao nhiêu sản phẩm” được nhận diện thành truy vấn tồn hiện tại; backend đếm số mã phân biệt có vị trí tồn trong phạm vi được cấp, đồng thời trả lượng hàng. Mã có tồn bằng 0 vẫn là một vị trí; số này không đồng nghĩa toàn bộ danh sách sản phẩm chưa từng có vị trí tồn.

Các nhóm câu hỏi đang hỗ trợ: tồn/giá trị hiện tại; thiếu/dư/bổ sung; nhập-xuất-tồn và so sánh kỳ; so sánh kho/nhóm; top xuất; lịch sử mã sản phẩm/giá nhập; hàng chậm/không luân chuyển; khái niệm đã có trong bộ tri thức. Nêu rõ mã và kỳ khi cần, ví dụ “Giá nhập SP001 tháng 11/2026”.

App dùng Qwen3.5-0.8B chạy local để diễn giải có ngữ cảnh. Model không có quyền thực thi công cụ. Ứng dụng có nhánh chuẩn bị phiếu có kiểu; người dùng xác nhận form thì API tạo/gửi phiếu với quyền hiện hành. Số liệu được hiển thị riêng từ backend; phần AI giải thích không được tự thêm con số, mã hoặc ngày. Nếu model lỗi, quá thời gian hoặc đầu ra không phù hợp, app ghi rõ fallback và vẫn giữ số liệu đã xác thực. Đây không phải một chatbot tự do trả lời mọi chủ đề. Công cụ không sửa tồn, duyệt phiếu, chạy SQL tùy ý hoặc cung cấp mật khẩu.

Knowledge gồm định nghĩa/hướng dẫn đã duyệt theo vai trò và dữ liệu sống đọc từ database theo quyền kho. Kịch bản toàn hệ thống không được trả cho MANAGER/STAFF. Quyền và phạm vi được kiểm lại trước khi gửi ngữ cảnh và trước khi trả lời; AI không nhận mật khẩu, token hoặc dữ liệu kho ngoài phạm vi.

Container AI không có đường Internet, không mở cổng host. Backend chỉ gọi inference local và không theo HTTP redirect. Trợ lý không có công cụ web, SQL tùy ý, file hoặc shell. Tắt dịch vụ model vẫn có số liệu hệ thống; lúc đó app báo chưa tạo được phần giải thích AI.

Đợt đánh giá model 0.2.0 giữ nguyên 133 kết quả thất bại; ứng dụng trả lời đúng bằng quy tắc không làm những kết quả đó trở thành model đúng. Xem báo cáo đánh giá nếu cần phân biệt chất lượng model với độ đúng của backend.

## 9. Kiến trúc để người phát triển dễ lần theo

Luồng đọc dữ liệu: React hiển thị màn hình trong cửa sổ Tauri/WebView2, gọi HTTP tới Axum ở loopback. Axum xác thực tài khoản, kiểm tra bộ lọc rồi dùng SQLx truy vấn PostgreSQL. JSON trả về được React/ECharts hiển thị thành KPI, bảng và biểu đồ.

Luồng ghi dữ liệu: form tạo phiếu gọi API; backend kiểm tra dữ liệu và quyền, lưu phiếu chờ duyệt. Khi ghi sổ, hàm post_stock trong PostgreSQL cập nhật tồn, giá vốn, ledger và audit trong cùng transaction. Vì vậy việc tính tồn không nằm trong JavaScript của giao diện.

Luồng trợ lý: câu hỏi và bộ lọc được kiểm tra, các mã/kỳ được giải quyết, nguồn dữ liệu chỉ lấy qua registry đã duyệt. Sau khi lọc quyền, backend gửi phần ngữ cảnh cần thiết tới model local để tạo lời giải thích. Mỗi công cụ kiểm lại quyền trước khi đọc. Kết quả nguồn được dựng thành câu trả lời; trace giúp biết công cụ nào đã chạy, không cấp quyền mới cho công cụ.

| Muốn tìm phần nào | Đọc file nào trước |
|---|---|
| Điều hướng, form, bộ lọc | apps/desktop/src/App.tsx |
| Cách vẽ biểu đồ, zoom | apps/desktop/src/AnalyticsViews.tsx và src/lib/analyticsCharts.ts |
| Cách hiển thị câu trả lời | apps/desktop/src/AgentAnswer.tsx |
| Route HTTP và kết nối DB | services/backend/src/lib.rs |
| Công thức báo cáo | services/backend/src/analytics.rs và analytics.sql |
| Nhận diện câu hỏi, lập kế hoạch | services/backend/src/agent.rs |
| Công cụ có kiểu dữ liệu và kiểm quyền | services/backend/src/agent/tools.rs |
| Nguồn tri thức và truy xuất | services/backend/src/knowledge.rs, knowledge/manifest.json |
| Schema, ràng buộc, ghi sổ | services/backend/migrations/0001_core.sql |
| Dữ liệu lịch sử giả định | datasets/historical-v3.json, src/seed/historical.rs |

## 10. Chạy và phát triển trên máy local

Chạy các lệnh từ thư mục gốc dự án trong PowerShell 7. Môi trường gồm Docker Desktop Linux Engine, Node/npm, Rust MSVC/Build Tools và WebView2. Các phiên bản dependency đã khóa trong package-lock.json và Cargo.lock; không đổi stack khi chỉ sửa một lỗi UI.

Trên máy bàn giao, dữ liệu và model đã được chuẩn bị. Lệnh khởi động dưới đây dùng cấu hình đã có, không tạo lại mật khẩu hoặc xóa volume:

```powershell
./infrastructure/scripts/start-historical.ps1 -WithAI
Invoke-RestMethod http://127.0.0.1:18082/ready
```

Nếu phát triển giao diện trên trình duyệt, dùng:

```powershell
npm run dev --prefix apps/desktop
```

Vite phục vụ giao diện ở http://127.0.0.1:5173. API mặc định là http://127.0.0.1:18082; có thể chọn API test bằng VITE_API_URL khi dev/build. App native và browser dùng cùng source React; bản đã cài cần build/cài lại để nhận code mới.

Máy clone mới cần làm theo README để chuẩn bị model, cấu hình và seed historical lần đầu; chỉ chạy seed vào database được allowlist. Đừng dùng những lệnh reset test cho dữ liệu bạn đang thao tác. Mật khẩu nằm trong file local, không dán vào source hoặc terminal history.

Để build native, PATH phải có Cargo. Quy trình đã dùng trên máy này:

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;" + $env:PATH
npm run tauri --prefix apps/desktop -- build
```

Cấu hình build tạo executable và installer NSIS trong apps/desktop/src-tauri/target/release. Tên app/shortcut là TechSupply; identifier nội bộ vn.techsupply.aiims được giữ để tương thích. Các bước khởi tạo máy mới chi tiết ở README và TESTING_AND_SETUP.

## 11. Đọc database trong VS Code

Mở cả thư mục BTL_DACNCNPM trong VS Code (File > Open Folder), không chỉ mở riêng một file. Bấm biểu tượng SQLTools hình database ở thanh bên trái, mở Connections > AI-IMS > AI-IMS historical (read only), rồi chọn Connect. Sau khi nhập mật khẩu, mở ai_ims_demo_v3 > public > tables để xem các bảng như products, inventory và stock_movements. Kết nối workspace trỏ tới 127.0.0.1:15435, database ai_ims_demo_v3, username ai_ims_inspector; driver hỏi mật khẩu lúc kết nối. Thông tin đầy đủ có trong file local .secrets/README_DATABASE.md.

Cổng inspection chỉ mở ở loopback khi bật cấu hình inspection. Backend không cần cổng database này để chạy. Nếu SQLTools không kết nối nhưng app vẫn hoạt động, kiểm tra inspection đã bật hay chưa trước khi đổi mật khẩu hoặc quyền.

README_DATABASE giải thích từng bảng, ERD, quan hệ và ví dụ SELECT. DATABASE_DICTIONARY mô tả đủ 108 cột từ catalog thật; ví dụ của cột riêng được ghi rõ minh họa/che dữ liệu, không lấy mật khẩu hay nội dung phiên thật.

## 12. Kiểm tra một thay đổi và tìm lỗi

Với thay đổi frontend, chạy unit và type/build. Những lệnh dưới đã được chạy trong đợt sửa này:

```powershell
npm test --prefix apps/desktop
npm run build --prefix apps/desktop
cargo test --locked --manifest-path services/backend/Cargo.toml --lib agent --jobs 2
cargo clippy --locked --manifest-path services/backend/Cargo.toml --all-targets --jobs 2 -- -D warnings
```

Integration cần DATABASE_URL và SEED_PASSWORD của namespace test; script infrastructure/scripts/test.ps1 đã có bước đọc cấu hình. SQLx tạo database riêng cho từng test. Các suite ghi fixture hoặc dừng dịch vụ phải chạy tuần tự trong môi trường test; không trỏ vào database đang demo.

Khi biểu đồ sai, so cùng kho/mã/kỳ giữa API và SQL trước khi sửa format giao diện. Khi trợ lý báo ngoài phạm vi, xem câu hỏi có được bộ điều phối nhận diện hay không, công cụ đã chạy chưa và dữ liệu nguồn ra sao. Khi chỉ browser có code mới mà app cài vẫn cũ, kiểm tra số phiên bản và build native.

Lỗi “hiện tại có bao nhiêu sản phẩm” là lỗi nhận diện câu hỏi, không phải PostgreSQL không đếm được. Test mới dùng câu hỏi nguyên văn, so với count(DISTINCT product_id) có điều kiện quyền và kiểm tra riêng sum(quantity). Các ca không có dữ liệu, STAFF và kho vượt quyền cũng được kiểm tra.

## 13. Phạm vi đã có và giới hạn

Đã có quản lý sản phẩm/nhóm/kho/nhà cung cấp, phiếu nhập/xuất và phê duyệt, tồn/định mức, lịch sử/audit, báo cáo lượng theo kỳ, phân quyền và trợ lý tra cứu/chuẩn bị phiếu có xác nhận. Dataset lịch sử, công thức giá vốn và báo cáo đã được đối soát bằng verifier độc lập; các báo cáo kỹ thuật giữ đường dẫn evidence và cách đo.

Chưa có quy trình nghiệp vụ hoàn chỉnh cho kiểm kê/điều chỉnh, đảo phiếu đã ghi sổ, chuyển kho, xuất Excel hoặc backup/restore trong giao diện. Không có dự báo, doanh thu/lợi nhuận hay định giá tiền lịch sử tùy ý. Installer chưa ký số; không xem một lần mở app thành bằng chứng mọi tình huống nâng cấp/gỡ cài đặt đều đạt.

Các báo cáo 0.1/0.2.0 là lịch sử với phạm vi kiểm tra riêng. Bản 0.2.2 bật AI local diễn giải từ dữ liệu nội bộ và cho STAFF dùng trợ lý trong quyền/kho đã cấp. Kết quả model cũ được giữ nguyên; bật tính năng không có nghĩa mọi câu trả lời model đều đúng.

## 14. Đọc tiếp khi cần chi tiết

| Bạn cần | Tài liệu |
|---|---|
| Cài đặt, cấu hình và rollback | [README](README.md) |
| Schema, ERD, SQLTools và công thức | [README_DATABASE](README_DATABASE.md) |
| Từ điển đầy đủ từng cột | [DATABASE_DICTIONARY](docs/dev/DATABASE_DICTIONARY.md) |
| Luồng code và hợp đồng API | [SYSTEM_CODE_API](docs/dev/SYSTEM_CODE_API.md) |
| Giả định, seed và kiểm chứng dataset | [DATASET_GUIDE](docs/dev/DATASET_GUIDE.md) |
| Tri thức, model và 15 công cụ Agent | [KNOWLEDGE_AGENT_LLM](docs/dev/KNOWLEDGE_AGENT_LLM.md) |
| Lệnh test, môi trường và lỗi đã gặp | [TESTING_AND_SETUP](docs/dev/TESTING_AND_SETUP.md) |
| Hiệu năng đo thật và giới hạn phép đo | [PERFORMANCE_REPORT](docs/dev/PERFORMANCE_REPORT.md) |
| Kết quả bàn giao 0.2.0 | [FINAL_DELIVERY_REPORT](docs/FINAL_DELIVERY_REPORT.md) |
| Trao đổi để review độc lập | [HANDOFF_CODEX_CHATGPT](docs/HANDOFF_CODEX_CHATGPT.md) |
| Những hạn chế còn lại | [KNOWN_ISSUES](KNOWN_ISSUES.md) |

Source dùng AGPL-3.0-only. Password, model, database, raw trace và installer không được đóng chung vào tài liệu công khai. Bản đọc HTML/PDF chỉ chứa nội dung hướng dẫn này; vị trí file local được nhắc đến để bạn tự mở trên máy của mình.
