# TechSupply web | Đề tài 47

Xây dựng website quản lý kho hàng đồ tiêu dùng và hỗ trợ vận hành thông qua mô phỏng.

## Chuẩn bị máy Windows mới

1. Clone nhánh `codex/consumer-47-pf13` bằng Git. Mở PowerShell 7.2 trở lên tại thư mục gốc. Cần Docker Desktop chạy Linux containers và Compose, Python 3, Node.js và npm. Bản kiểm thử dùng Python 3.14 và Node.js 24.
2. Chuẩn bị Qwen theo [tệp mô tả mô hình](../../infrastructure/ai/model.json). Nếu chưa có tệp GGUF trong `models`, cần lệnh `hf` để tải đúng phiên bản. Lần đầu máy cần mạng để lấy các gói, ảnh Docker và mô hình. Khi sử dụng, dịch vụ suy luận chỉ nằm trên mạng Docker nội bộ.
3. Chạy hai lệnh sau. Script tạo cấu hình cục bộ và mật khẩu ngẫu nhiên, xác minh SHA-256 của Qwen, mở PostgreSQL thử nghiệm trên 127.0.0.1:15432 và khởi động dịch vụ AI. Không cần nạp dữ liệu lịch sử để mở demo.

```powershell
npm.cmd ci --prefix apps/desktop
pwsh -File infrastructure/scripts/setup-consumer.ps1
```

Chỉ muốn kiểm tra cấu hình thì thêm `-PrepareOnly`. Chế độ này vẫn tạo tệp cấu hình nếu thiếu, không khởi động dịch vụ hoặc tải mô hình. Nếu Docker đã chứa môi trường của bản clone khác, hãy chạy trong thư mục gốc của môi trường đó. Giữ lại tệp cấu hình và mật khẩu đi kèm dữ liệu. Không xóa volume để xử lý xung đột.

## Mở demo trên máy phát triển

1. Bật Docker Desktop. Bản này dùng lại môi trường test và dịch vụ AI nội bộ đã cấu hình trên máy. Cần có hai container `ai-ims-test-postgres-1`, `ai-ims-history-ai-1`, tệp `.env.test`, mật khẩu demo local và các gói đã khóa của `apps/desktop`.
2. Từ thư mục dự án chạy `python infrastructure/scripts/consumer-web.py --build` lần đầu hoặc sau khi sửa Rust. Những lần sau bỏ `--build`. Nếu API đã chạy, chỉ cần `npm.cmd run web` từ `apps/desktop`.
3. Mở [TechSupply trên máy này](http://127.0.0.1:5174/). Dùng `admin` để xem cả hai kho. `manager` và `staff` xem Hà Nội. Tài khoản thêm số 2 ở cuối xem TP.HCM. Mở tệp `.secrets/historical/demo_login_password` ở máy đã khởi tạo để xem mật khẩu demo. Không đưa mật khẩu vào báo cáo hoặc Git.
4. Chọn **Mô phỏng vận hành**, chọn kho, mặt hàng và bài toán. Nhập số ngày, nhu cầu, lượng hàng và ngày nhập. Đổi độ trễ hoặc tỷ lệ nhu cầu rồi bấm **Chạy mô phỏng**.
5. Dùng **Phát**, thanh ngày hoặc chọn điểm trên biểu đồ. Kéo để xoay 3D, cuộn để thu phóng, giữ Shift khi kéo để di chuyển. Bấm ô hoặc dùng danh sách kệ và ô. Chuyển sang **2D** để thấy tuyến lấy hàng. Hai góc nhìn dùng chung ngày.

Dữ liệu mẫu gồm 48 mã hàng tiêu dùng, hai kho, 288 ô và 70 phiếu ban đầu. Ví dụ tại WH001, SP001 có 91 đơn vị. Với nhu cầu 10 mỗi ngày ở mức 150%, 14 ngày cần 210. Lô 60 dự kiến ngày 4 trễ 3 ngày sẽ về ngày 7. Nếu chưa có nghiệp vụ mới, ngày 11 thiếu lần đầu, tổng thiếu 59. Đổi mức nhu cầu về 100% và giao đúng hẹn để kiểm tra trường hợp còn 11 đơn vị.

## Đọc kết quả

Máy chủ đọc tồn, định mức, sức chứa và lượng xuất của 28 ngày trọn vẹn gần nhất theo giờ Việt Nam. Mỗi lượt mô phỏng xét một mã tại một kho, có một lô nhập. Gốc giao đúng hẹn với nhu cầu 100%. Kịch bản thử dùng nhu cầu nhân tỷ lệ, làm tròn lũy kế, nhận hàng trước rồi xuất. Tồn cuối bằng đầu ngày cộng nhận thực tế trừ xuất thực tế. Hàng giao ngoài kỳ được tính chờ giao. Hàng về nhưng không đủ chỗ được tách riêng. Nhu cầu không đáp ứng không cộng dồn thành đơn chờ.

Sơ đồ phát lại thay đổi từng ô của kịch bản thử. Các phép so sánh riêng trong khung phân tích không sửa dòng thời gian. Mặt bằng, kích thước, tải trọng, hạn lô, chi phí và năng suất là giả định cho phép thử, chưa được đo tại kho thật.

| Bài toán | Cách thử và giới hạn |
|---|---|
| 01. Bố trí lô | Đổi kích thước kiện và ô. Thử sáu hướng đồng nhất trong ô trống tương thích ở ngày 0. Lấy giới hạn nhỏ nhất theo không gian, tải và sức chứa. Xếp vào ô có khả năng chứa nhiều nhất trước. Chưa trộn nhiều kiểu kiện. |
| 02. Lấy hàng | Chọn tối đa tám kệ. Thuật toán Held–Karp so các thứ tự qua mặt trước kệ theo lối đi vuông góc, từ cửa xuất và quay về đó. Khoảng cách tính trên mặt bằng giả định, chưa xét tắc đường. |
| 03. Thiếu hàng | So ngày xuống dưới tồn tối thiểu với ngày không đủ đáp ứng. Dùng nút lấy trung bình 28 ngày nếu cần. Đây là dự báo theo kịch bản nhu cầu. |
| 04. Hạn dùng | FIFO lấy lô nhập trước. FEFO lấy lô hết hạn sớm. Hàng dùng được hết ngày hạn. Tồn đầu và lượng nhận được coi là hai lô. |
| 05. Lượng nhập | So không nhập, nửa lô, cả lô, một lô rưỡi và phần nhu cầu trừ tồn. Xếp hạng theo chi phí lưu kho cuối ngày, thiếu hàng và phí đặt một lần. Chưa gồm giá mua. |
| 06. Nhân sự | Thử năm mức nhân lực lấy hàng gần số đã chọn. Đơn đến từng giờ được lấy rồi đóng gói trong cùng giờ nếu còn công suất. |
| 07. Quá tải | Ca tám giờ có hệ số 65%, 100%, hai giờ cao điểm tùy chỉnh, 80%, 105%, 110%, 60%. So hai hàng chờ cuối từng giờ. |
| 08. Gián đoạn | Nút dừng giao đẩy ngày về ra ngoài kỳ tối đa 90 ngày. Đặt nhu cầu thử 100% để tách tác động giao trễ. |
| 09. Điều chuyển | Kho còn lại phải nằm trong phạm vi được xem. Giữ tồn tối thiểu ở nguồn, giữ chỗ cho nhà cung cấp đến cùng ngày. Báo lượng nhập sau có thể bị ảnh hưởng. Chưa dự báo nhu cầu tại nguồn. |
| 10. Thất thoát | Chọn ô có tồn ngày 0. Mất tối đa bằng tồn. So ngày phát hiện theo mã ô và theo lượng của mặt hàng đang chọn, với cùng số ô kiểm mỗi ngày. |

## Phạm vi dữ liệu và kiểm tra

Vite chỉ nghe tại 127.0.0.1 cổng 5174 và chuyển tiếp API đến cổng 18087. Docker Compose dùng dự án riêng `ai-ims-consumer-47` và database `ai_ims_test_consumer_47`. Script kiểm tra môi trường và đánh dấu bộ dữ liệu để chạy lại không nạp thêm. `POST /api/v1/storage/simulate` dùng quyền theo phiên cho từng kho trong giao dịch chỉ đọc. Các màn hình lập và duyệt phiếu thông thường vẫn ghi vào database demo. Khi demo xong có thể dừng Vite và chạy `docker stop ai-ims-consumer-47-backend-1`. Giữ nguyên PostgreSQL, AI và các volume. Chưa triển khai lên CmiTeLab.

Từ thư mục gốc chạy `cargo test --locked --offline --manifest-path services/backend/Cargo.toml --lib --jobs 2`. Trong `apps/desktop` chạy `npm.cmd test -- --reporter=verbose` và `npm.cmd run build:web`. Với web và API đang chạy, dùng `.\node_modules\.bin\playwright.cmd test --config=playwright.consumer.config.ts`. Kết quả trình duyệt, ảnh và số đo ở `artifacts/consumer-47-qa`. Chạy test khi dữ liệu demo ban đầu còn nguyên và không có người khác ghi phiếu cùng lúc. Không tự đặt lại kho để chạy test.

Trước lần chạy Playwright đầu tiên, cài trình duyệt từ `apps/desktop` bằng `.\node_modules\.bin\playwright.cmd install chromium`. Tám ca dùng đủ 10 lượt đăng nhập trên cùng địa chỉ IP. Nếu vừa đăng nhập thử hoặc chạy bộ test lần trước, đợi 60 giây trước khi bắt đầu để tránh HTTP 429.

Phép đo cục bộ bỏ hai lượt làm nóng, đo từ lúc gửi đến khi nhận xong nội dung qua proxy. Dùng 20 lượt tuần tự rồi 5 đợt, mỗi đợt 6 yêu cầu chia đều hai kho. So nội dung với lượt làm nóng tương ứng, bỏ duy nhất thời điểm đọc. Các phân vị dùng thứ hạng làm tròn lên. Kết quả không thay thế kiểm thử tải trên hạ tầng triển khai.

### Chạy lại bốn ca bổ sung

Giữ web và API demo đang hoạt động. Chạy các lệnh Python sau ở thư mục gốc. Mỗi lệnh kiểm thử Docker đọc bản sao lưu từ database demo, bỏ dữ liệu phiên và hội thoại AI, rồi tạo PostgreSQL tạm trong bộ nhớ và API riêng trên cổng ngẫu nhiên tại 127.0.0.1. Các thao tác tạo phiếu, khóa bảng và dừng dịch vụ chỉ thực hiện trên bản sao. Chương trình kiểm tra tên, mã container và nhãn trước khi dừng dịch vụ tạm.

1. **BL14 và PF15** dùng `python -u infrastructure/scripts/consumer-qa.py recovery`. Nhân viên gửi phiếu xuất 5 SP001 ở WH001. Quản lý duyệt trong lúc quản trị viên đọc mô phỏng. Kiểm tra mỗi lượt trả đúng dữ liệu trước hoặc sau khi duyệt, duyệt lại không trừ thêm hàng. Sao lưu sau khi duyệt, dừng PostgreSQL tạm, kiểm tra `/ready` trả 503 rồi phục hồi vào PostgreSQL mới. So số dòng, MD5 của 11 bảng nghiệp vụ, trạng thái phiếu và mô phỏng. Thời gian phục hồi tính từ lúc yêu cầu dừng đến khi API mới sẵn sàng.
2. **PF13** dùng `python -u infrastructure/scripts/consumer-qa.py soak`. Giữ máy thức 2 giờ. Cứ 2 giây gửi đồng thời 4 yêu cầu trực tiếp đến API, xen kẽ kỳ 14 ngày tại WH001 và 90 ngày tại WH002. Đo cả thời gian nhận và kiểm tra nội dung. Cứ khoảng 30 giây đọc CPU và RAM của hai container. Tiêu chí của lần thử này là đủ 7.200 giây, ít nhất 14.256 trong 14.400 lượt dự kiến, không lỗi hoặc sai mẫu và 11 bảng không đổi. Chưa đặt giới hạn độ trễ.

PF13 mặc định dùng `--connection keep`. Bốn luồng gửi giữ bốn kết nối HTTP độc lập, mỗi luồng chờ xong phản hồi trước khi dùng lại. Thêm `--connection new` để đối chứng cùng thời lượng với một kết nối mới cho từng lượt. Hai chế độ dùng chung công cụ đo, giữ thời gian chờ 12 giây và không gửi lại lượt lỗi. Đợt mới phải chờ đợt trước hoàn tất, nên nếu có lỗi kéo dài thì số lượt thực tế có thể thấp hơn kế hoạch. Chạy `python -W error tests/test_consumer_qa.py -v` để kiểm tra cách ghi lỗi trên máy cục bộ, không cần Docker.

Khi cần chẩn đoán ngắn, chạy thêm `python -u infrastructure/scripts/consumer-qa.py transport`. Phép đo này dùng một bản sao riêng trong 30 phút. Mỗi đợt 2 giây gồm hai yêu cầu mở kết nối mới và hai yêu cầu cho phép dùng lại kết nối, cùng hai kỳ và cùng hai kho như PF13. Tệp `transport.jsonl` ghi cả cờ `reused` cho từng lượt. Đọc kết quả riêng với hai lượt đo dài.

**PF14** chạy trên Windows với Microsoft Edge đã cài và trình duyệt đi kèm Playwright. Trong PowerShell tại `apps/desktop`, dùng cùng thư mục trình duyệt cho các lệnh sau. Chỉ cần lệnh cài nếu chưa có Firefox và WebKit tương ứng.

```powershell
$env:PLAYWRIGHT_BROWSERS_PATH = Join-Path (Resolve-Path '../..') 'artifacts/consumer-47-qa/pw-engines'
.\node_modules\.bin\playwright.cmd install firefox webkit
node consumer-tests/compatibility.mjs
```

Chờ ít nhất 60 giây giữa hai lượt chạy để tránh giới hạn đăng nhập. Ba cấu hình máy tính dùng chuột. Bốn cấu hình cảm ứng dùng mô phỏng iPhone 13 dọc và ngang, iPad và Pixel 7. Kiểm tra sự kiện nhận được trên sơ đồ, kệ được chọn, mức phóng, số liệu ngày 7 và trạng thái khi chuyển góc nhìn. WebKit trên Windows có thể báo `maxTouchPoints = 0` dù đã nhận sự kiện chạm giả lập. Safari và màn hình cảm ứng thật vẫn cần thiết bị để kiểm chứng.

Mỗi lần chạy in tên thư mục riêng trong `artifacts/consumer-47-qa`. Đọc `run.jsonl` trước, rồi xem `reads.json` và `checks.json` cho BL14 và PF15, `samples.jsonl` và `resources.jsonl` cho PF13, hoặc ảnh từng cấu hình cho PF14. Log gốc dùng UTC. Nhật ký Excel dùng giờ Việt Nam (UTC+7).

Với PF13 sau sửa, đối chiếu `index` trong `connections.jsonl` với số lượt bắt đầu từ 0 ở `samples.jsonl`. Các bước lỗi gồm `connect` (kết nối), `send` (gửi), `headers` (nhận tiêu đề hoặc mã HTTP khác 200), `body` (đọc và giải mã JSON), `compare` (đối chiếu kết quả). Khi chưa nhận phản hồi thì không có mã HTTP. Tệp `checks.json` lưu số dòng và MD5 trước và sau tải. Xem [báo cáo PF13](../testing/PF13.md) và [sổ kiểm thử](../../outputs/techsupply-47-20261218-145656/TechSupply-47-Kiem-thu.xlsx).
