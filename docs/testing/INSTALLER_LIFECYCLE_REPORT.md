# Gỡ cài đặt và nâng cấp desktop — 05/12/2026

**Trạng thái: BLOCKED. Chưa gỡ, chưa nâng cấp và chưa tắt máy.** Công cụ Windows từ chối mở `C:\Users\ADMIN\AppData\Local\AI-IMS\uninstall.exe` với thông báo `product policy blocks this app`. Không chuyển sang một cách gọi khác để vượt chặn. Đã đề nghị người dùng tự gỡ và giữ ô Delete app data không chọn; đang chờ xác nhận đã thao tác.

## VERIFIED — đã thực hiện

- `python tests/installer_lifecycle.py baseline`: lưu dấu vân tay 17 bảng, tổng 61.587 bản ghi, toàn bộ columns/constraints và SHA256 cấu hình/secrets/model. Chỉ lưu số lượng/hash, không lưu nội dung bí mật hoặc dump nghiệp vụ. Bảng sessions đếm riêng vì đăng nhập tạo thêm session.
- `npm run tauri -- build --config <upgrade-0.1.1.json>` tại apps/desktop: exit 0, TypeScript/Vite/Rust/NSIS build xong. Có cảnh báo bundle JS lớn hơn 500 kB. Bản thử 0.1.1 chỉ đổi Tauri package version qua override; mã nghiệp vụ và schema giữ nguyên.
- Đã giữ riêng executable/installer của 0.1.0 và 0.1.1 trong artifacts/test-results/installer-lifecycle/v0.1.0 và v0.1.1. PE metadata lần lượt 0.1.0 và 0.1.1; đăng ký Windows hiện vẫn 0.1.0.
- So sánh byte/hash năm manifest với bản trước build: tất cả giữ nguyên. Đã chép lại executable 0.1.0 đã build trước đó vào đường dẫn release mặc định; bản thử 0.1.1 vẫn được giữ riêng.
- `python tests/installer_lifecycle.py after-blocked-launch`: PASS, 17 bảng/61.587 bản ghi, schema và cả 5 file được bảo vệ không thay đổi, API ready 200. Đây là đối chiếu sau lần mở uninstaller bị chặn, **không phải bằng chứng dữ liệu sau gỡ/nâng cấp**.
- Kiểm tra helper: `python -m py_compile tests/installer_lifecycle.py` exit 0; đường dẫn stage `../invalid` bị từ chối exit 2; ghi đè baseline bị từ chối exit 1; subprocess thiếu Docker trên PATH bị từ chối exit 1, không tạo evidence giả. Các kết quả và stdout/stderr lưu preflight-checks.json.

## STATIC / INFERRED — chưa chứng minh bằng chạy gỡ

Đã đọc phần uninstall của NSIS sinh ra: thao tác gỡ xóa executable, uninstaller, shortcut và đăng ký ứng dụng; checkbox Delete app data có thể xóa WebView profile khi chọn. Dữ liệu nghiệp vụ nằm trong PostgreSQL/Docker bên ngoài thư mục cài desktop, cấu hình và model nằm trong workspace. Vì vậy dự kiến gỡ client giữ dữ liệu nghiệp vụ; kết luận này vẫn cần kiểm tra sau thao tác thực tế.

## NOT_VERIFIED — phải hoàn tất trước tắt máy

1. Người dùng gỡ 0.1.0 và không chọn Delete app data.
2. Đối chiếu đủ bảng/schema/file, API; kiểm tra file/registration/shortcut đã được gỡ.
3. Cài lại installer 0.1.0 đã lưu, đăng nhập native và kiểm tra dữ liệu nghiệp vụ; đối chiếu lại snapshot.
4. Cài bản thử 0.1.1 lên 0.1.0, kiểm tra wizard, registration và PE version, đăng nhập native và đối chiếu đủ dữ liệu.
5. Lưu kết quả, đóng app và dừng đúng service AI-IMS mà không xóa volume; sau đó thực hiện yêu cầu tắt máy.

Chưa kiểm tra migration schema giữa hai bản nghiệp vụ khác nhau, downgrade, mất điện giữa cài đặt, tùy chọn xóa app data, ký số hoặc SmartScreen. Chưa có kết luận PASS về uninstall/upgrade.

## File và evidence

Thêm tests/installer_lifecycle.py và báo cáo này; không đổi source ứng dụng, API, dependency hoặc database. Helper đã được đọc/review về SELECT-only, identifier/stage validation, timeout và bảo vệ evidence. Không có thư mục Git để dùng git diff; đối chiếu năm manifest bằng byte/hash.

Evidence: baseline.json, after-blocked-launch.json, preflight-checks.json, source-build-check.json, build-0.1.1.log, registration-before-manual-uninstall.json, canonical-build-output-restored.json, status.json và hai thư mục version trong artifacts/test-results/installer-lifecycle. Không ghi đè báo cáo native/installer trước đó, vốn kiểm chứng cài đặt và nhập/xuất 0.1.0.
