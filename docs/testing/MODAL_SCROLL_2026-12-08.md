# Sửa cuộn hộp thoại — 08/12/2026

## Phạm vi xuất bản

Nhánh `codex/fix-modal-scroll`, dựa trên bản đã xuất bản `8260c54138dcbe2b917dc4cdac1adfbf6150f325` (0.2.4), chỉ đưa lên bản sửa CSS dùng chung và tài liệu kiểm chứng. Các tính năng vị trí kho/Agent 0.3.0 và tests phụ thuộc chúng vẫn ở worktree local; không được suy ra là đã có trong nhánh này. Không đổi số phiên bản, API, quyền, schema hay dependency; không đưa installer, database, credentials hoặc raw traces lên GitHub.

## Thay đổi

`apps/desktop/src/style.css` thêm đúng bốn dòng sau import: giữ scrollbar gutter ổn định; khóa overflow của html/body khi tồn tại `[role="dialog"][aria-modal="true"]`; đặt `overscroll-behavior:contain` cho `.dialog`.

Hộp ngắn không kéo nền; hộp dài cuộn riêng và giữ nền ở cả hai biên. Đóng hộp con vẫn giữ khóa nếu hộp cha còn mở. Đóng hộp cuối cùng khôi phục cuộn trang. Không thêm JavaScript hay thay đổi xử lý phiếu.

## Bằng chứng đã chạy trên candidate local 0.3.0

Các kết quả sau thuộc source/candidate local, không phải một build 0.2.4 native mới. Bốn dòng CSS trong nhánh này giống chính xác patch đã kiểm thử; không sao chép toàn bộ stylesheet 0.3.0.

| Kiểm tra | Kết quả ghi nhận |
|---|---|
| Hai ca wheel trước sửa | FAIL đúng lỗi: nền cuộn từ 0 lên 372/404 px |
| Lần Playwright cuối, ba ca modal và một map regression | 4 PASS, 19.2 giây |
| Frontend unit suite local 0.3.0 | 32 PASS |
| TypeScript/Vite, Tauri MSVC và NSIS candidate | PASS |
| Native Tauri/WebView2 thật sau đăng nhập ADMIN | PASS: 11 checks trong 15 observations |
| SQL trước/sau native | Business fingerprint và hash toàn bộ inventory_locations không đổi |

Native đã thử wheel hai hướng trên hộp ngắn, hộp lịch sử dài, cả hai biên, preview xác nhận lồng nhau rồi Quay lại và đóng hộp cuối. Positive control sau đóng dùng cùng input wheel làm nền cuộn lại. Đây là so mốc ảnh trực tiếp, không phải automated pixel comparison; layout class native trong Chromium được ghi riêng, không tính thay cho native thật. Không lưu sức chứa hay tạo/duyệt phiếu.

Local evidence: `artifacts/modal-scroll-20261208T093653Z/`, gồm browser-final.log, frontend-unit.log, native-build.log, native-observations.json, native-wheel-proof.json và native-final-review.json. Native executable SHA256: `71c31dc18e2f04890f22e19ac7efbb8dbb73b51922425132b6af7148607b7867`. Artifacts được ignore, không có trong GitHub.

Lệnh local: `npx.cmd playwright test --config playwright.location.config.ts --grep "modal wheel|legacy editor modal|warehouse map drill-down"`, `npm.cmd test`. Build dùng `npm.cmd run tauri -- build --config` với file `artifacts/modal-scroll-20261208T093653Z/native-candidate-config.json`, thêm `--bundles nsis --ci`, API loopback 18086.

## Giới hạn

Chưa kiểm thử install/upgrade/uninstall cho candidate sửa cuộn; không suy ra mọi role, mọi luồng ghi hoặc mọi phiên bản WebView2 cũ đều đạt. Không chạy lại backend/model suite cho thay đổi CSS. Bản 0.3.0 đầy đủ chưa được xuất bản trong hotfix này. Các kiểm tra trên chính checkout xuất bản được ghi bổ sung bên dưới sau khi thực thi.


## Kiểm tra trên checkout xuất bản

Đã chạy trên chính nhánh hotfix, sau `npm.cmd ci --offline --no-audit --no-fund` (72 packages, không sửa lockfile):

- `npm.cmd test`: 26/26 PASS, 4 files, 468 ms.
- `npm.cmd run build`: TypeScript và Vite PASS. Vẫn có cảnh báo bundle lớn hơn 500 kB; không đổi cấu trúc bundle trong hotfix này.
- `npx.cmd playwright test tests/login_density.spec.ts`: 1 function PASS, 5.2 giây; ba kích thước/scale desktop và form invalid input. Đây là regression giao diện đăng nhập, không tính thành ca modal/native.

Không chạy lại native executable 0.2.4 hoặc backend suite trên checkout này. Bằng chứng wheel/native ở phần trước giữ đúng phạm vi candidate local 0.3.0. Owner đã cho phép commit/push riêng bản sửa cuộn; không merge vào main hay triển khai công khai.
