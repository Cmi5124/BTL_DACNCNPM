# Kiểm thử native TechSupply 0.3.0 - 08/12/2026

**PASS cho UI15: smoke ADMIN chỉ đọc trên Tauri/WebView2 thật.** Owner tự đăng nhập cửa sổ `TechSupply - Kiem thu 0.3`; Codex thao tác bằng Computer Use/Sky. Đây là kiểm thử native, không suy kết quả từ browser. Không thay code sản phẩm, cài đè bản stable, migrate, seed hoặc đổi dữ liệu nghiệp vụ.

## Môi trường và đối tượng

- Executable: `artifacts/location-v030-20261205T102558Z/TechSupply-Candidate-0.3.0.exe`, SHA256 `f551e4a04b100c8b654b8b41915279a035b0f189632fa4a39aeabf66fee625d6`; footer `TechSupply v0.3.0`, role ADMIN thực tế đã quan sát.
- API loopback 18086, database riêng `ai_ims_location_v030_ui_20261205` trên `ai-ims-test-postgres-1`. Docker Desktop trước đó tắt; chỉ khởi động lại PostgreSQL test, AI local và candidate hiện hữu. Image/compose ownership đã kiểm. Không khởi động migrate/seed hoặc rebuild historical 0.2.5.
- 63 file sản phẩm trong source checkpoint trước test đều khớp SHA256. Không dùng bản installed 0.2.5 để chứng minh tính năng 0.3.

## Các thao tác đã thực hiện

| Thao tác native | Kết quả thực tế |
|---|---|
| Mở vị trí WH001 | 8 khu, mỗi khu 320 ô |
| Drill khu A, dãy 02, kệ R03 | 4 dãy, 5 kệ, 16 ô của kệ; giao diện 4 cột đọc rõ, cuộn dọc được |
| Chi tiết WH001-A-02-R03-T04-B03 | SP001 số lượng 1, sức chứa1/360, còn 359 và lịch sử nhận chuyển ô |
| Quay lại | Trở về danh sách 5 kệ của dãy 02 |
| Lọc SP001 trong WH001 | 10 mã ô đúng tập kết quả SQL |
| Mã ô không tồn tại | 0 dòng, không chuyển sang kết quả toàn kho |
| Đổi WH001 sang WH002, giữ SP001 | 7 mã ô đúng SQL, không còn dòng WH001 |
| Tìm chính xác WH002-A-02-R03-T01-B02 | 1 dòng, dùng 5/360, còn 355 |
| Mở Sử dụng không gian WH002 | 2.560 ô, 1.072 có hàng, 1.488 trống; utilization SQL 14.465804%, UI 14,466%; occupancy 41,875% |
| Charts | 7 graphic controls đã tải; KPI, bar và donut đầu tiên được quan sát trực tiếp. Không kiểm mọi tooltip/pixel |
| Enter gửi `SP001 ở đâu WH001` | Bảng 10 ô, từng mã/số lượng và tổng 367 khớp SQL độc lập |
| Xem quá trình tra cứu | 1 yêu cầu AI, 1 phản hồi nhận được, `MODEL_EXPLANATION_INVALID`; bảng dữ liệu vẫn hiển thị đúng |

Đã lưu 14 observations của các bước này; không gọi đó là 14 framework test functions. Các lỗi geometry/outside-window của công cụ tự động hóa được phục hồi bằng quan sát lại, kích hoạt cửa sổ và bàn phím; không quy thành lỗi sản phẩm hoặc bỏ qua để ghi PASS.

## Đối soát dữ liệu và AI

Trước/sau native smoke: 500 sản phẩm, 20.294 phiếu, 101.441 stock movements, 123.808 đơn vị; business hash cùng `56b7ef3b88fbf7e9c5b3ecc8b5f8e37c`. Physical inventory quantity/version hash cùng `13b29440f4adb94a6135c5931e0f4c2b`. UI clone giữ các fixture của những đợt kiểm trước; không so nhầm với baseline clone hoặc dữ liệu operational mới hơn.

SQL chạy trong `BEGIN READ ONLY`, so tập mã ô ở cả hai kho và toàn bộ 10 cặp mã/số lượng của câu trả lời. Hash executable và 63 file checkpoint được kiểm trước khi đóng UI15. Qwen thực sự được gọi nhưng lời giải thích không đạt validator; không tính lượt này thành thành công ngữ nghĩa hoặc sửa kết quả model gates cũ.

Evidence local: `native-smoke-proof.json`, `native-observations-20261208.json`, `native-smoke-before-20261208.json`, `native-capacity-oracle-20261208.json` trong thư mục artifacts nêu trên. Raw observations không publish; không chứa mật khẩu hoặc token. `tests/location_delivery.py` chỉ đóng UI15 khi có proof hợp lệ, hash executable/observations khớp, đủ case và fingerprint trước/sau bằng nhau; thiếu proof vẫn BLOCKED.

## Giới hạn và tài liệu cập nhật

Chưa chạy native mutation, các role khác, installer 0.3 install/upgrade/uninstall, SQLTools GUI mới, mọi tooltip hoặc kiểm thử dài hạn. Operational chưa cutover. Model reliability và unsigned installer vẫn là rủi ro. 137 requirement anchors hiện có PASS theo phạm vi ghi ở [ma trận](LOCATION_TEST_MATRIX.md); không đồng nghĩa mọi tính năng hoặc mọi câu hỏi model đều đạt.

Chỉ cập nhật bộ tổng hợp evidence và tài liệu/checkpoint/DevDoc/handoff; source sản phẩm và dependency không đổi. Lệnh kiểm tra bổ sung: `python tests/location_delivery.py`, Python syntax và proof normal/missing/invalid probes, Git diff whitespace, doc links và secret boundary scan. Kết quả cuối được ghi ở handoff mới, không sửa các kết quả lịch sử.
