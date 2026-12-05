# Kiểm tra installer và nhập/xuất native — 05/12/2026

**Kết quả: PASS trong phạm vi bên dưới.** Thao tác nghiệp vụ chạy trực tiếp qua app Windows đã cài tại `C:\Users\ADMIN\AppData\Local\AI-IMS\ai-ims-desktop.exe`. Không gắn nhãn kết quả Chromium thành native.

## Cài đặt installer

- Wizard NSIS báo Installation Complete; cài theo tài khoản người dùng, tạo đăng ký AI-IMS 0.1.0, uninstaller và shortcut.
- Đã cài lại thành công bản sửa biểu đồ và mở executable trong AppData/Local/AI-IMS. File đã cài khớp từng byte với bản build sau khi chuẩn hóa đúng ba byte marker Tauri `NSS`/`UNK`; không bỏ qua khác biệt khác.
- SHA256 installer cuối: `2d8dcbab617c6e0faa3ed272fc296c9d5ba612898c0fe4e8428375f602fa0f66`.
- SHA256 executable đã cài: `b5e9f0d002d83c7116a08ab162b55eb2bcb44658e0ddc4442129f5ab47a0c0c8`.
- Bằng chứng: `installation.json`, `installer-complete.jpg`, `installation-after-fix.json`, `binary-provenance-after-fix.json` trong artifacts/test-results/native-installed.

## Nhập/xuất trên app native

SKU riêng: **NATIVE-A727A2A8**, kho WH001. Chuẩn bị một danh mục/sản phẩm qua API; cả bốn phiếu kho đều lập bằng UI native. Đối chiếu bằng psql chỉ đọc; không cập nhật tồn trực tiếp.

| Bước | Kết quả quan sát và SQL |
|---|---|
| STAFF lập/gửi nhập 100, đơn giá 111111.123456 | PENDING; tồn 0, không movement |
| STAFF lập/gửi xuất 37 | PENDING; tồn vẫn 0; STAFF không có nút Ghi sổ |
| MANAGER ghi sổ nhập | POSTED, tồn 100, một movement +100 |
| MANAGER ghi sổ xuất 37 | POSTED, tồn 63, movement -37; native hiển thị 63 |
| Thử xuất 64 khi tồn 63 | Native báo Không đủ tồn kho; phiếu PENDING; tồn 63, không movement/audit POST thành công |
| Hủy phiếu xuất quá tồn | CANCELLED; tồn 63, lịch sử được giữ |
| Xuất đúng 63 còn lại | POSTED; tồn 0, movement -63 |
| Đóng app, cài lại và đăng nhập lại | Cùng 4 phiếu, 3 movement, tồn 0 được bảo toàn |
| Báo cáo 01/11–05/12 trên native | Đầu 0, nhập 100, xuất 100, cuối 0; 3 phiếu ghi sổ; thanh cột cuối kỳ hiện đúng |

Giá vốn ghi sổ của cả ba movement là **111111.123456** chính xác. Có đúng ba audit POST và không có movement/POST cho phiếu 64 bị từ chối. Các stage JSON lưu đầy đủ truy vấn, trạng thái, người tạo/người ghi sổ và dữ liệu thực tế.

## Lỗi phát hiện, sửa và kiểm tra lại

Native test phát hiện biểu đồ mặc định chỉ zoom 31 ngày đầu, khiến phiếu ngày 05/12 bị khuất trong khoảng 35 ngày dù KPI đúng. Sửa duy nhất giá trị zoom mặc định thành toàn bộ khoảng chọn trong `apps/desktop/src/lib/analyticsCharts.ts`; giữ slider để người dùng tự zoom. Test mới thất bại trước sửa, sau sửa **11/11 Vitest PASS**; TypeScript/Vite/native/NSIS build thành công. Bản đã cài lại hiển thị hai cột 100 tại ngày 05/12.

Ảnh: [tồn 63](../../artifacts/test-results/native-installed/inventory-63.jpg), [xuất quá tồn bị chặn](../../artifacts/test-results/native-installed/excessive-rejected.jpg), [báo cáo sau sửa](../../artifacts/test-results/native-installed/report-after-fix.jpg). Logs: `chart-zoom-before-fix.log`, `chart-zoom-after-fix.log`, `native-zoom-fix-build.log`. `final-results.json` tập hợp kết quả có máy đọc được.

## Giới hạn

Không chạy lại toàn bộ ma trận browser/AI/security bằng native. Chưa thử gỡ cài đặt, nâng cấp giữa hai số phiên bản, ký số hay SmartScreen với file tải từ Internet. Luồng bốn phiếu chạy trên bản cài ban đầu; sau đó chỉ sửa zoom biểu đồ, cài lại và xác minh dữ liệu/báo cáo. Giữ SKU và bốn phiếu thử để chủ dự án kiểm tra audit; không xóa lịch sử.
