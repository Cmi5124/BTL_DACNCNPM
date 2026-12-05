# Owner update: AI nội bộ và phạm vi vai trò

Owner trực tiếp yêu cầu dùng model local trong trợ lý, không truy cập Internet, chỉ hỗ trợ nội dung của hệ thống. Owner làm rõ Knowledge là tri thức/dữ liệu nội bộ và câu trả lời phải nằm trong quyền tài khoản. Quyết định cuối cùng: STAFF cũng được hỗ trợ trong phạm vi role/kho được cấp. Quyết định này thay thế giới hạn ADMIN/MANAGER-only của Agent và việc tắt hoàn toàn phần diễn giải model trước đây; không thay đổi quyền nghiệp vụ hoặc kết quả đánh giá model đã ghi nhận.

Model tạo phần giải thích từ Knowledge đã lọc vai trò và dữ liệu nghiệp vụ đã lọc kho bởi backend. Số liệu đối chiếu do PostgreSQL/backend tính và hiển thị riêng. Model không tự cấp quyền, thay đổi phạm vi, ghi sổ, sửa dữ liệu, thực thi SQL/shell/file/URL hoặc tự học từ hội thoại. Không giao quyền thực thi công cụ cho văn bản model.

STAFF tra cứu các kho đã gán, đọc khái niệm và hướng dẫn dành cho STAFF; lập/gửi phiếu qua chức năng vốn có. STAFF không duyệt/ghi sổ, sửa tồn, quản lý người dùng, đọc audit hoặc dữ liệu kho khác. MANAGER tra cứu/ghi sổ theo kho được cấp. ADMIN có phạm vi quản trị hiện hành. Dữ liệu kịch bản toàn hệ thống trong Knowledge không được dùng để tiết lộ số liệu/kho ngoài phạm vi MANAGER/STAFF.

Mỗi lượt backend đọc quyền hiện hành trước khi truy xuất, trước khi gửi ngữ cảnh cho model và trước khi trả kết quả. Phiên hết hạn hoặc quyền/phạm vi thay đổi trong lúc suy luận phải chặn kết quả. Lỗi model/bận/timeout/ngữ cảnh không đủ/đầu ra không hợp lệ được thông báo đúng trạng thái và vẫn có số liệu đã xác thực nếu còn quyền.

Model chỉ giao tiếp với inference service local đã cấu hình; HTTP client không theo redirect. Container AI chỉ thuộc mạng Docker internal, không publish cổng host. Kiểm tra deny Internet thực tế trong cùng runtime; không dựa riêng vào system prompt. Các báo cáo capability cũ, bao gồm FAIL, được giữ nguyên và không được đổi thành PASS bởi việc Owner bật diễn giải nội bộ.

## Bổ sung: chuẩn bị phiếu từ chat — 0.2.3

Owner yêu cầu triển khai hỗ trợ nhập/xuất qua Agent. Agent được chuẩn bị đề xuất phiếu có kiểu từ danh mục đang hoạt động và kho được cấp. Người dùng phải mở form kiểm tra và xác nhận; khi đó ứng dụng gọi API tạo/gửi phiếu vốn có. Chỉ hỏi hoặc mở/đóng preview không tạo phiếu. Quyền STAFF lập/gửi, MANAGER/ADMIN duyệt đúng kho giữ nguyên. Model không tự gọi API ghi, tự duyệt hoặc thay đổi tồn. Câu thiếu kho/mã/số lượng phải làm rõ; mã đầu tiên phải liệt kê theo thứ tự mã và có giới hạn. Không đổi kết quả capability cũ thành PASS.
