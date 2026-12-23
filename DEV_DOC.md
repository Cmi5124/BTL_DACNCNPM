# TechSupply - Hướng dẫn sử dụng và phát triển

Bản thử nghiệm 0.3.0 | Cập nhật 20/12/2026 | Đề tài 47

**Website quản lý kho hàng đồ tiêu dùng và hỗ trợ vận hành thông qua mô phỏng.** Bạn có thể xem gợi ý nhập hàng ở mục 3, xem cách khởi động ở mục 10 và kiểm tra số liệu ở mục 12. Tài liệu cũng giữ các bước dành riêng cho ứng dụng desktop và bộ dữ liệu lịch sử.

## 1. App giải quyết việc gì?

TechSupply quản lý hàng hóa trong kho: có những mặt hàng nào, đang nằm ở kho nào, còn bao nhiêu, nhập/xuất khi nào và ai phê duyệt. Khi một phiếu được ghi sổ, app cập nhật tồn kho, giá vốn và lịch sử cùng trong một giao dịch database.

Bạn dùng **Tổng quan** để nắm tình hình hiện tại, **Báo cáo nhập - xuất** để đối soát một khoảng thời gian và **Trợ lý dữ liệu** để hỏi về những kho được cấp quyền. **Điều hành kho** ưu tiên mã đang thiếu và sắp thiếu, hiển thị vị trí lấy hàng và mở phiếu nhập để kiểm tra.

Website demo dùng dữ liệu riêng gồm 48 mã hàng tiêu dùng, hai kho và 288 ô. Máy chủ đọc tồn và lượng xuất từ PostgreSQL. Trình duyệt tính mức tồn dự kiến, giới hạn lượng gợi ý theo chỗ trống và vẽ tuyến qua các kệ có hàng.

Bộ lịch sử của ứng dụng desktop dùng cho bài tập khác, gồm 500 mã sản phẩm, 8 nhóm, 2 kho và 36 tháng từ 12/2023 đến 11/2026. Cả hai bộ đều là dữ liệu giả định. Sau khi duyệt thêm phiếu, mức tồn có thể khác ví dụ trong hướng dẫn.

## 2. SKU, nhóm sản phẩm và kho khác nhau ra sao?

**SKU** là viết tắt của Stock Keeping Unit. Trong app này, đó là mã riêng của một sản phẩm, ví dụ SP001. Bạn có thể hiểu đơn giản là “mã sản phẩm”. Hai mẫu chuột khác nhau hoặc hai cấu hình khác nhau nên có hai mã riêng để không gộp nhầm tồn.

Một mã có thể tồn tại ở nhiều kho. Ví dụ SP001 có 20 chiếc ở WH001 và 30 chiếc ở WH002: có 1 mã sản phẩm, 2 vị trí tồn kho và tổng 50 đơn vị hàng. Vì vậy “bao nhiêu sản phẩm” cần phân biệt số mã với số chiếc.

**Nhóm sản phẩm** là phần trước đây mang tên “Danh mục”: Phụ kiện, Lưu trữ, Linh kiện, Màn hình... Nó gom các sản phẩm cùng loại để lọc danh sách và tổng hợp biểu đồ/báo cáo. Mỗi sản phẩm thuộc một nhóm. Tạo nhóm mới chỉ tạo cách phân loại; không làm tăng lượng hàng trong kho.

**Kho hàng** là địa điểm quản lý tồn. Nhóm trả lời “hàng thuộc loại gì”, còn kho trả lời “hàng nằm ở đâu”. Trang Nhóm sản phẩm không dùng bộ lọc kho vì các nhóm được dùng chung.

Trong candidate 0.3, một kho còn có khu, dãy, kệ, tầng và ô. Ví dụ WH001-A-01-R02-T03-B04 xác định một ô cụ thể. Một mã hàng có thể ở nhiều ô; tổng theo ô luôn phải bằng tổng theo kho. Mở **Vị trí và không gian kho** để xem bản đồ, tìm mã hàng/mã ô và đọc sức chứa. [Hướng dẫn vị trí đầy đủ](docs/dev/WAREHOUSE_LOCATIONS.md) có quy trình thử từng bước.

## 3. Thử app trong vài phút

**Trên web, xác định mặt hàng cần nhập trong kho Hà Nội.**

1. Mở [TechSupply trên máy này](http://127.0.0.1:5174/) và chọn **Điều hành kho**. Chọn WH001 rồi bấm một mã trong **Cần theo dõi**.
2. Đối chiếu tồn, ngưỡng và lượng xuất. Ngày 19/12/2026, SP021 còn 55 gói, dưới mức tối thiểu 58. Trong 28 ngày đã xuất 86 gói. Nếu tốc độ này giữ nguyên và chưa nhập thêm, 14 ngày tới cần 43 gói và sẽ còn 12.
3. **Chuẩn bị phiếu nhập** điền trước 50 gói để đạt mức đích 105. Kiểm tra đơn giá, nhà cung cấp và phiếu đang chờ để tránh đặt trùng. Đóng hộp thoại khi chỉ muốn xem. Tồn thay đổi khi phiếu được duyệt.
4. Chọn **Hỏi trợ lý** để chuyển cả kho và mã sang màn hình hỏi đáp. Nếu đang có phiếu nhập chờ duyệt, trang điều hành dành chỗ cho phần đang chờ. STAFF được hướng dẫn liên hệ quản lý. ADMIN hoặc MANAGER có thể xem trước phiếu đang chờ trong kho được giao. Bước kiểm tra, xác nhận và phân quyền duyệt vẫn bắt buộc.
5. Chọn **Sơ đồ toàn kho** để xem cả các ô trống, bất kể mặt hàng. Chuyển **2D** và **3D**, chọn kệ trên tuyến hoặc bấm mã ô gợi ý để kiểm tra chỗ trống. Đọc [cách tính và giới hạn](docs/dev/CONSUMER_WEB.md). Kết quả thay đổi theo ngày và các giao dịch đã duyệt.

**Trên desktop, thử bộ lịch sử 36 tháng.**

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

Trên kho đã bật vị trí, mở **Phân bổ vị trí** ở phiếu chờ duyệt, điền đề xuất hoặc chia số lượng qua các ô rồi xác nhận lưu. Tổng phân bổ phải đúng mỗi dòng. Lưu kế hoạch chưa đổi tồn; duyệt mới cập nhật cả hai tầng tồn và giá vốn trong cùng transaction.

Di chuyển nội bộ chỉ đổi ô trong cùng kho, không đổi tổng kho/giá vốn hoặc lượng nhập-xuất kho. Kiểm kê chốt snapshot trước khi nhập số thực đếm; xem xét kết quả không tự sửa tồn. Tồn đổi trong lúc đếm thì phải đếm lại.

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

Trợ lý dữ liệu dùng được cho ADMIN, MANAGER và STAFF; mỗi tài khoản chỉ được hỗ trợ trong quyền và các kho đang được cấp. Mỗi lần gọi công cụ, backend đọc lại phiên đăng nhập, vai trò và phạm vi kho hiện hành; thay đổi câu hỏi hoặc gửi một UUID kho không làm tăng quyền. STAFF được tra cứu và chuẩn bị phiếu trong kho đã cấp, không được duyệt phiếu.

Tài khoản SQLTools ai_ims_inspector là tài khoản database riêng để đọc các bảng nghiệp vụ đã cho phép. Nó không có quyền sửa dữ liệu, quản trị quyền hoặc đọc bảng mật khẩu/phiên đăng nhập. Không dùng tài khoản migrator/runtime để duyệt dữ liệu trong VS Code.

## 8. Trợ lý dữ liệu có thật sự dùng AI không?

Backend chọn các nguồn dữ liệu qua công cụ chỉ đọc và kiểm quyền trước. Qwen local nhận câu hỏi, Knowledge phù hợp vai trò và phần dữ liệu đã lọc để tạo lời giải thích riêng. Ví dụ câu “hiện tại có bao nhiêu sản phẩm” được nhận diện thành truy vấn tồn hiện tại; backend đếm số mã phân biệt có vị trí tồn trong phạm vi được cấp, đồng thời trả lượng hàng. Mã có tồn bằng 0 vẫn là một vị trí; số này không đồng nghĩa toàn bộ danh sách sản phẩm chưa từng có vị trí tồn.

Các nhóm câu hỏi đang hỗ trợ: tồn/giá trị hiện tại; thiếu/dư/bổ sung; nhập-xuất-tồn và so sánh kỳ; so sánh kho/nhóm; top xuất; lịch sử mã sản phẩm/giá nhập; hàng chậm/không luân chuyển; khái niệm đã có trong bộ tri thức. Nêu rõ mã và kỳ khi cần, ví dụ “Giá nhập SP001 tháng 11/2026”.

Ứng dụng dùng Qwen3.5-4B Q4_K_M chạy cục bộ qua llama.cpp để phân loại ý định và diễn giải kết quả theo ngữ cảnh. Model không có quyền thực thi công cụ. Ứng dụng có nhánh chuẩn bị phiếu có kiểu; người dùng xác nhận form thì API tạo/gửi phiếu với quyền hiện hành. Số liệu được hiển thị riêng từ backend; phần AI giải thích không được tự thêm con số, mã hoặc ngày. Nếu model lỗi, quá thời gian hoặc đầu ra không phù hợp, app ghi rõ fallback và vẫn giữ số liệu đã xác thực. Đây không phải một chatbot tự do trả lời mọi chủ đề. Công cụ chỉ đọc không sửa tồn hoặc chạy SQL tùy ý. Luồng xác nhận riêng cho phép người có quyền tạo/gửi và duyệt/từ chối phiếu nhập/xuất sau khi xem trước; STAFF không duyệt. Agent vị trí chỉ tra cứu/đề xuất, không tự thực hiện di chuyển.

Bộ tri thức 1.2.3 có 59 mục, trong đó 22 khái niệm vị trí mới. Graph RAG duyệt tham chiếu giữa các entry đã lọc quyền, chia Unicode 320 ký tự chồng 40, rồi BM25 xếp hạng lại để chọn đoạn có nguồn/version/hash. Đây là rerank xác định, chưa có learned reranker hoặc graph toàn bộ thực thể nghiệp vụ. [Mô tả và giới hạn](docs/dev/WAREHOUSE_LOCATIONS.md).

Knowledge gồm định nghĩa/hướng dẫn đã duyệt theo vai trò và dữ liệu sống đọc từ database theo quyền kho. Kịch bản toàn hệ thống không được trả cho MANAGER/STAFF. Quyền và phạm vi được kiểm lại trước khi gửi ngữ cảnh và trước khi trả lời; AI không nhận mật khẩu, token hoặc dữ liệu kho ngoài phạm vi.

Container AI không có đường Internet, không mở cổng host. Backend gọi Qwen nội bộ. Chỉ luồng đăng nhập Google của web cần kết nối với máy chủ xác thực Google. Dữ liệu kho và câu hỏi của người dùng không đi qua luồng này. Trợ lý không có công cụ web, SQL tùy ý, file hoặc shell. Tắt dịch vụ model vẫn có số liệu hệ thống; lúc đó app báo chưa tạo được phần giải thích AI.

Đợt đánh giá model 0.2.0 giữ nguyên 133 kết quả thất bại. Khi một quy tắc xử lý đúng câu hỏi mà model đã hiểu sai, lỗi của model vẫn được tính. Xem báo cáo đánh giá nếu cần phân biệt chất lượng model với độ đúng của backend.

## 9. Kiến trúc để người phát triển dễ lần theo

Luồng đọc dữ liệu: React hiển thị màn hình trong cửa sổ Tauri/WebView2, gọi HTTP tới Axum ở loopback. Axum xác thực tài khoản, kiểm tra bộ lọc rồi dùng SQLx truy vấn PostgreSQL. JSON trả về được React/ECharts hiển thị thành KPI, bảng và biểu đồ.

Luồng ghi dữ liệu: form tạo phiếu gọi API; backend kiểm tra dữ liệu và quyền, lưu phiếu chờ duyệt. Khi ghi sổ, hàm post_stock trong PostgreSQL cập nhật tồn, giá vốn, ledger và audit trong cùng transaction. Vì vậy việc tính tồn không nằm trong JavaScript của giao diện.

Luồng trợ lý: câu hỏi và bộ lọc được kiểm tra, các mã/kỳ được giải quyết, nguồn dữ liệu chỉ lấy qua registry đã duyệt. Sau khi lọc quyền, backend gửi phần ngữ cảnh cần thiết tới model local để tạo lời giải thích. Mỗi công cụ kiểm lại quyền trước khi đọc. Kết quả nguồn được dựng thành câu trả lời; trace giúp biết công cụ nào đã chạy, không cấp quyền mới cho công cụ.

| Muốn tìm phần nào | Đọc file nào trước |
|---|---|
| Điều hướng, form, bộ lọc | apps/desktop/src/App.tsx |
| Tồn ban đầu và diễn biến theo ngày | services/backend/src/simulation.rs và POST /api/v1/storage/simulate |
| Gợi ý, sơ đồ 2D và 3D | apps/desktop/src/lib/operations.ts, SimulationView.tsx, WarehouseMap.tsx và lib/drawWarehouse.ts |
| Phương án so sánh và tuyến lấy hàng | apps/desktop/src/StudyPanel.tsx, lib/scenarios.ts và lib/warehouseRoute.ts |
| Cách vẽ biểu đồ, zoom | apps/desktop/src/AnalyticsViews.tsx và src/lib/analyticsCharts.ts |
| Cách hiển thị câu trả lời | apps/desktop/src/AgentAnswer.tsx |
| Route HTTP và kết nối DB | services/backend/src/lib.rs |
| Công thức báo cáo | services/backend/src/analytics.rs và analytics.sql |
| Nhận diện câu hỏi, lập kế hoạch | services/backend/src/agent.rs |
| Công cụ có kiểu dữ liệu và kiểm quyền | services/backend/src/agent/tools.rs |
| Nguồn tri thức và truy xuất | services/backend/src/knowledge.rs, knowledge_graph.rs, knowledge/manifest.json |
| Vị trí, phân bổ, di chuyển, kiểm kê | services/backend/src/locations.rs, location_ops.rs và migrations0002–0007 |
| Schema, ràng buộc, ghi sổ | services/backend/migrations/0001_core.sql |
| Dữ liệu lịch sử giả định | datasets/historical-v3.json, src/seed/historical.rs |

## 10. Chạy và phát triển trên máy local

**Website đề tài 47.** Trên máy Windows mới, làm theo [hướng dẫn cài đặt](docs/dev/CONSUMER_WEB.md) để chuẩn bị Docker Desktop, PowerShell 7, Python, Node.js và Qwen. Chạy các lệnh sau từ thư mục gốc. Máy đã chuẩn bị chỉ cần lệnh cuối.

```powershell
npm.cmd ci --prefix apps/desktop
pwsh -File infrastructure/scripts/setup-consumer.ps1
python infrastructure/scripts/consumer-web.py --build
```

Khi đã có ảnh backend phù hợp, bỏ cờ --build. Trình duyệt vào cổng 5174. Vite chuyển các yêu cầu API đến cổng 18087. Dữ liệu nằm trong ai_ims_test_consumer_47. Nếu trang đang chạy, mở trang hiện có. Mục [Cách mở demo](docs/dev/CONSUMER_WEB.md) liệt kê điều kiện khởi động và cách dừng.

**Xác thực trên web.** `WebLogin.tsx` gửi yêu cầu đến `web_auth.rs`. Backend chỉ cấp phiên sau khi Google xác minh Gmail hoặc email trường đã được gắn với một nhân sự còn hoạt động, hoặc sau khi kiểm tra mật khẩu web của hồ sơ đã liên kết. Bảng `web_identities` được cài riêng trong database của demo bằng `consumer-identities.sql`. Các trường duy nhất gồm mã nhân sự, email chuẩn hóa và mã định danh Google. Tài khoản và phân công kho vẫn do TechSupply quản lý. Xem [cách cấu hình và thu hồi](docs/dev/CONSUMER_WEB.md#đăng-nhập-web).

**Ứng dụng desktop và bản thử vị trí kho.**

Chạy các lệnh từ thư mục gốc dự án trong PowerShell 7. Môi trường gồm Docker Desktop Linux Engine, Node/npm, Rust MSVC/Build Tools và WebView2. Các phiên bản dependency đã khóa trong package-lock.json và Cargo.lock; không đổi stack khi chỉ sửa một lỗi UI.

Trên máy bàn giao, dữ liệu và model đã được chuẩn bị. Lệnh khởi động dưới đây dùng cấu hình đã có, không tạo lại mật khẩu hoặc xóa volume:

```powershell
./infrastructure/scripts/start-historical.ps1 -RetainedRuntime -WithAI
Invoke-RestMethod http://127.0.0.1:18082/ready
```

Nếu phát triển giao diện trên trình duyệt, dùng:

```powershell
$env:VITE_API_URL = 'http://127.0.0.1:18086'
python tests/location_candidate.py start
npm run dev --prefix apps/desktop
```

Vite phục vụ giao diện ở http://127.0.0.1:5173. API mặc định18082 thuộc app đang dùng0.2.5; source0.3 phải chọn candidate18086 như trên. Candidate dùng clone riêng, không tự migrate dữ liệu đang dùng. Helper cần clone/proof đã chuẩn bị trên máy bàn giao; không phải lệnh setup máy mới. App native và browser dùng cùng source React; bản đã cài cần build/cài lại để nhận code mới.

Riêng bản desktop lịch sử cần chuẩn bị dữ liệu theo README. Bản web tự tạo dữ liệu mẫu lần đầu trong cơ sở dữ liệu thử riêng. Trên web, [cấu hình Google cho từng nhân sự](docs/dev/CONSUMER_WEB.md#đăng-nhập-web). Mật khẩu demo của bản desktop không đăng nhập được trên web. Không đặt lại dữ liệu khi đang thử nghiệm.

Để build native, PATH phải có Cargo. Quy trình đã dùng trên máy này:

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;" + $env:PATH
python tests/location_native.py
```

Helper tạo **TechSupply Candidate** với identifier vn.techsupply.aiims.candidate030 và API18086, giữ executable/installer trong artifacts/location-v030-20261205T102558Z. Nó không cài đè TechSupply0.2.5. Identifier/source product chính vẫn giữ vn.techsupply.aiims; chưa chuyển operational sang0.3.

## 11. Đọc database trong VS Code

Mở cả thư mục BTL_DACNCNPM trong VS Code (File > Open Folder), không chỉ mở riêng một file. Bấm biểu tượng SQLTools hình database ở thanh bên trái, mở Connections > AI-IMS > AI-IMS historical (read only), rồi chọn Connect. Sau khi nhập mật khẩu, mở ai_ims_demo_v3 > public > tables để xem các bảng như products, inventory và stock_movements. Kết nối workspace trỏ tới 127.0.0.1:15435, database ai_ims_demo_v3, username ai_ims_inspector; driver hỏi mật khẩu lúc kết nối. Thông tin đầy đủ có trong file local .secrets/README_DATABASE.md.

Muốn xem bảng vị trí0.3, Refresh Connections rồi chọn **TechSupply 0.3 candidate (read only)**, cổng15432, database ai_ims_location_v030_ui_20261205, user ai_ims_location_inspector. Mật khẩu trong cùng file local. Kết nối historical cũ chỉ có schema0001 nên không thấy các bảng vị trí. Inspector mới chỉ SELECT các bảng nghiệp vụ đã duyệt; không có quyền ghi. Kết nối GUI mới chưa xác minh, còn10 probes bằng CLI và11 SQL mẫu đã chạy đạt.

Cổng inspection chỉ mở ở loopback khi bật cấu hình inspection. Backend không cần cổng database này để chạy. Nếu SQLTools không kết nối nhưng app vẫn hoạt động, kiểm tra inspection đã bật hay chưa trước khi đổi mật khẩu hoặc quyền.

README_DATABASE giải thích từng bảng, quan hệ và ví dụ SELECT. DATABASE_DICTIONARY mô tả 108 cột ban đầu. LOCATION_DATABASE_DICTIONARY bổ sung 105 cột và 196 ràng buộc của 13 bảng mới. Các ví dụ với dữ liệu riêng dùng giá trị minh họa hoặc đã che.

## 12. Kiểm tra một thay đổi và tìm lỗi

**Kiểm thử mô phỏng.** Trong [sổ kiểm thử Excel](outputs/techsupply-47-20261218-145656/TechSupply-47-Kiem-thu.xlsx), đọc Tổng hợp trước, lọc mã ca trong Nhật ký rồi mở Cách chạy để tái hiện. PF13 kiểm tra độ ổn định khi gọi trực tiếp API. PF14 kiểm tra trình duyệt trên Windows và cảm ứng giả lập. PF15 thử khôi phục dữ liệu. BL14 đọc mô phỏng khi có người duyệt phiếu. Hai ca cuối chỉ dùng bản sao riêng.

**Vì sao PF13 phải đo lại?** Ở lần đầu, 5 trong 14.360 yêu cầu gặp lỗi sau khoảng 12 giây. Công cụ cũ mở một kết nối cho mỗi lượt và chỉ ghi URLError. Khi thử riêng, lỗi mở kết nối và lỗi gửi dữ liệu cho cùng nhãn này. Không thể dùng nhãn đó để quy trách nhiệm cho PostgreSQL hay một thành phần mạng cụ thể.

Bản sửa giữ một kết nối HTTP cho mỗi luồng gửi, đọc hết phản hồi rồi mới dùng lại. Nếu gặp lỗi, công cụ ghi bước lỗi, đóng kết nối và vẫn tính lượt đó là lỗi. Lượt sau mới mở kết nối khác. Không có lần gửi lại ngầm. Xem [kết quả đối chứng và cách chạy lại](docs/testing/PF13.md).

**PF13 đã đạt khi chạy lại hai giờ.** Mỗi chế độ khớp 14.400/14.400 lượt và giữ nguyên 11 bảng nghiệp vụ. Với kết nối dùng lại, 95% lượt hoàn tất trong 35,26 ms. Mở mới từng lần cho kết quả 56,99 ms ở cùng phân vị. Cả hai đều không tái hiện lỗi, nên chưa xác định được tác nhân chính xác của năm lỗi cũ. Trong Excel, xem dòng 33 và 42–43 ở trang Tổng hợp.

**Kiểm tra website.** Trong thư mục gốc, chạy các lệnh sau để thử cách ghi lỗi PF13, kiểm tra tính toán trên giao diện và đóng gói bản web.

```powershell
python -W error tests/test_consumer_qa.py -v
npm.cmd test --prefix apps/desktop
npm.cmd run build:web --prefix apps/desktop
```

Bản web ngày 18/12/2026 đóng gói thành công. Vite cảnh báo gói JavaScript chính có kích thước 993,08 kB sau khi rút gọn, còn 319,73 kB khi nén gzip. PF13 gọi thẳng API nên không đo thời gian tải gói này trên trình duyệt.

**Kiểm tra desktop và backend.**

Khi thay đổi giao diện desktop hoặc backend, có thể chạy thêm các lệnh dưới đây. Trong đợt PF13, mình đã chạy toàn bộ 28 phép thử thư viện Rust, Clippy và bản build web. Bộ Playwright chạy lại đạt 8/8 ca trên Chromium.

```powershell
npm test --prefix apps/desktop
npm run build --prefix apps/desktop
cargo test --locked --manifest-path services/backend/Cargo.toml --lib agent --jobs 2
cargo clippy --locked --manifest-path services/backend/Cargo.toml `
  --all-targets --jobs 2 -- -D warnings
```

Integration cần DATABASE_URL và SEED_PASSWORD của namespace test; script infrastructure/scripts/test.ps1 đã có bước đọc cấu hình. SQLx tạo database riêng cho từng test. Các suite ghi fixture hoặc dừng dịch vụ phải chạy tuần tự trong môi trường test; không trỏ vào database đang demo.

Khi biểu đồ sai, so cùng kho/mã/kỳ giữa API và SQL trước khi sửa format giao diện. Khi trợ lý báo ngoài phạm vi, xem câu hỏi có được bộ điều phối nhận diện hay không, công cụ đã chạy chưa và dữ liệu nguồn ra sao. Khi chỉ browser có code mới mà app cài vẫn cũ, kiểm tra số phiên bản và build native.

Lỗi “hiện tại có bao nhiêu sản phẩm” là lỗi nhận diện câu hỏi, không phải PostgreSQL không đếm được. Test mới dùng câu hỏi nguyên văn, so với count(DISTINCT product_id) có điều kiện quyền và kiểm tra riêng sum(quantity). Các ca không có dữ liệu, STAFF và kho vượt quyền cũng được kiểm tra.

## 13. Phạm vi đã có và giới hạn

Đã có quản lý sản phẩm/nhóm/kho/nhà cung cấp, phiếu nhập/xuất và phê duyệt, tồn/định mức, lịch sử/audit, báo cáo lượng theo kỳ, phân quyền và trợ lý tra cứu/chuẩn bị phiếu có xác nhận. Dataset lịch sử, công thức giá vốn và báo cáo đã được đối soát bằng verifier độc lập; các báo cáo kỹ thuật giữ đường dẫn evidence và cách đo.

Bản desktop 0.3 có di chuyển trong cùng kho và kiểm kê ghi nhận chênh lệch. Giao diện chưa hỗ trợ điều chỉnh tài chính, đảo phiếu đã duyệt, chuyển hàng thực tế giữa hai kho, xuất Excel hay khôi phục cơ sở dữ liệu. Sổ Excel trong tài liệu là báo cáo kiểm thử riêng.

Ngày 08/12/2026, tài khoản ADMIN đã thử đọc bản đồ, tìm mã, đổi kho, kiểm tra chỉ số và dùng trợ lý trên desktop. Số liệu khớp SQL và tồn giữ nguyên. Phần giải thích Qwen bị từ chối. Các thao tác ghi, vai trò khác và toàn bộ vòng đời bộ cài chưa được xác minh trong lượt đó. Bộ cài chưa ký số.

Website đề tài 47 tự tính nguy cơ thiếu hàng trong 14 ngày từ lượng xuất của 28 ngày trọn vẹn. Khi điền phiếu, hệ thống còn xét lượng nhập đang chờ duyệt và sức chứa phù hợp. Phiếu chờ chưa làm tăng tồn. Người dùng xem gợi ý trực tiếp trên màn hình Điều hành kho. Hệ thống chưa tính doanh thu, lợi nhuận hoặc giá trị tồn tại thời điểm lịch sử tùy ý.

Các báo cáo 0.1/0.2.0 là lịch sử với phạm vi kiểm tra riêng. Bản 0.2.2 bật AI local diễn giải từ dữ liệu nội bộ và cho STAFF dùng trợ lý trong quyền/kho đã cấp. Kết quả model cũ được giữ nguyên; bật tính năng không có nghĩa mọi câu trả lời model đều đúng.

## 14. Đọc tiếp khi cần chi tiết

| Bạn cần | Tài liệu |
|---|---|
| Mô phỏng kho hàng tiêu dùng | [Hướng dẫn demo](docs/dev/CONSUMER_WEB.md) |
| Đăng nhập, sơ đồ toàn kho và trợ lý vận hành | [Kiểm thử web ngày 20/12/2026](docs/testing/CONSUMER_47_WEB_2026-12-20.md) |
| Kiểm thử tải API | [PF13](docs/testing/PF13.md) và [nhật ký Excel](outputs/techsupply-47-20261218-145656/TechSupply-47-Kiem-thu.xlsx) |
| Cài đặt, cấu hình và rollback | [README](README.md) |
| Schema, ERD, SQLTools và công thức | [README_DATABASE](README_DATABASE.md) |
| Từ điển đầy đủ từng cột | [DATABASE_DICTIONARY](docs/dev/DATABASE_DICTIONARY.md) |
| Luồng code và hợp đồng API | [SYSTEM_CODE_API](docs/dev/SYSTEM_CODE_API.md) |
| Giả định, seed và kiểm chứng dataset | [DATASET_GUIDE](docs/dev/DATASET_GUIDE.md) |
| Tri thức, model và16 công cụ Agent | [KNOWLEDGE_AGENT_LLM](docs/dev/KNOWLEDGE_AGENT_LLM.md) |
| Lệnh test, môi trường và lỗi đã gặp | [TESTING_AND_SETUP](docs/dev/TESTING_AND_SETUP.md) |
| Hiệu năng đo thật và giới hạn phép đo | [PERFORMANCE_REPORT](docs/dev/PERFORMANCE_REPORT.md) |
| Vị trí0.3: hướng dẫn, API, schema và rollback | [WAREHOUSE_LOCATIONS](docs/dev/WAREHOUSE_LOCATIONS.md) |
| Kết quả bàn giao hiện tại | [FINAL_DELIVERY_REPORT](docs/FINAL_DELIVERY_REPORT.md) |
| Trao đổi để review độc lập | [HANDOFF_CODEX_CHATGPT](docs/HANDOFF_CODEX_CHATGPT.md) |
| Những hạn chế còn lại | [KNOWN_ISSUES](KNOWN_ISSUES.md) |

Source dùng AGPL-3.0-only. Password, model, database, raw trace và installer không được đóng chung vào tài liệu công khai. Bản đọc HTML/PDF chỉ chứa nội dung hướng dẫn này; vị trí file local được nhắc đến để bạn tự mở trên máy của mình.
