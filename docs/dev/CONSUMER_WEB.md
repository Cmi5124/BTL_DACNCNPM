# TechSupply web | Đề tài 47

Xây dựng website quản lý kho hàng đồ tiêu dùng và hỗ trợ vận hành thông qua mô phỏng.

## Chuẩn bị máy Windows mới

1. Clone nhánh `codex/consumer-47-qwen4b` bằng Git. Mở PowerShell 7.2 trở lên tại thư mục gốc. Cần Docker Desktop chạy Linux containers và Compose, Python 3, Node.js và npm. Bản kiểm thử dùng Python 3.14 và Node.js 24.
2. Chuẩn bị Qwen3.5-4B Q4_K_M theo [tệp mô tả mô hình](../../infrastructure/ai/model.json). Nếu chưa có tệp GGUF trong `models`, cần lệnh `hf` để tải khoảng 2,74 GB. Lần đầu máy cần mạng để lấy các gói, ảnh Docker và mô hình. Khi sử dụng, dịch vụ suy luận chỉ nằm trên mạng Docker nội bộ.
3. Chạy hai lệnh sau. Script tạo cấu hình cục bộ và mật khẩu ngẫu nhiên, xác minh SHA-256 của Qwen, mở PostgreSQL thử nghiệm trên 127.0.0.1:15432 và khởi động dịch vụ AI. Không cần nạp dữ liệu lịch sử để mở demo.

```powershell
npm.cmd ci --prefix apps/desktop
pwsh -File infrastructure/scripts/setup-consumer.ps1
```

Chỉ muốn kiểm tra cấu hình thì thêm `-PrepareOnly`. Chế độ này vẫn tạo tệp cấu hình nếu thiếu, không khởi động dịch vụ hoặc tải mô hình. Nếu Docker đã chứa môi trường của bản clone khác, hãy chạy trong thư mục gốc của môi trường đó. Giữ lại tệp cấu hình và mật khẩu đi kèm dữ liệu. Không xóa volume để xử lý xung đột.

## Mở demo trên máy phát triển

Khi nâng cấp từ bản 0.8B, chạy lại `pwsh -File infrastructure/scripts/setup-consumer.ps1` trước khi mở demo. Script kiểm tra SHA-256 và áp dụng cấu hình mới cho dịch vụ AI. Tệp 0.8B cũ vẫn còn trong `models`. Kiểm tra bằng `docker exec ai-ims-history-ai-1 curl -fsS http://127.0.0.1:8081/v1/models`. Trường `data[0].id` phải là `Qwen3.5-4B`. Cấu hình CPU dùng 8 luồng, một lượt suy luận tại một thời điểm và cửa sổ ngữ cảnh 4.096 token.

1. Bật Docker Desktop. Bản này dùng lại môi trường test và dịch vụ AI nội bộ đã cấu hình trên máy. Cần có hai container `ai-ims-test-postgres-1`, `ai-ims-history-ai-1`, tệp `.env.test`, mật khẩu demo local và các gói đã khóa của `apps/desktop`.
2. Từ thư mục dự án chạy `python infrastructure/scripts/consumer-web.py --build` lần đầu hoặc sau khi sửa Rust. Những lần sau bỏ `--build`. Nếu API đã chạy, chỉ cần `npm.cmd run web` từ `apps/desktop`.
3. Mở [TechSupply trên máy này](http://127.0.0.1:5174/). Chọn **Tiếp tục với Google** lần đầu. Nếu chưa cấu hình, làm theo phần đăng nhập bên dưới. Trên máy thử, admin xem cả hai kho. manager và staff xem Hà Nội. Tài khoản có số 2 ở cuối xem TP.HCM.
4. Mở **Điều hành kho**. Chọn kho hoặc mặt hàng. Danh sách ưu tiên tự tính cho các mã hoạt động có dòng tồn trong kho. Dùng **Làm mới** sau khi có giao dịch hoặc qua ngày mới.
5. Chọn kệ hay ô trên sơ đồ. Cuộn để thu phóng, kéo để xoay 3D, giữ Shift và kéo để di chuyển. Hai góc nhìn cùng dùng số lượng hiện tại.

6. Mở **Sơ đồ toàn kho** để xem tất cả khu, dãy, kệ và ô của kho đã chọn. Màn hình tải từng trang 100 ô, so với cấu trúc kho và ngừng hiển thị nếu một trang lỗi hoặc lẫn kho. Bấm một ô để xem hàng đang chứa.

## Đăng nhập web

**Người dùng.** Mở bằng Chrome hoặc Edge ở đúng địa chỉ `http://127.0.0.1:5174/`. Lần đầu dùng Google với Gmail hoặc địa chỉ Google Workspace của trường đã được cấp quyền. Sau khi Google xác minh, bạn có thể đặt mật khẩu riêng cho TechSupply hoặc bỏ qua. Nếu bỏ qua, tiếp tục dùng Google. Muốn đặt hoặc đổi mật khẩu sau này, chọn **Đặt lại mật khẩu qua Google**. Mật khẩu cần ít nhất 12 ký tự và tối đa 128 byte. Khi đổi mật khẩu, các phiên cũ của tài khoản mất hiệu lực. Không nhập mật khẩu Google vào TechSupply.

**Cài đặt trên máy mới.** Bản trình diễn dùng một project riêng ở chế độ Testing, không liên kết thanh toán. Không cần dịch vụ SMS. Tạo database bằng `python infrastructure/scripts/consumer-web.py --build --db-only` trước khi liên kết tài khoản.

1. Trong [Google Auth Platform](https://console.cloud.google.com/auth/overview), tạo ứng dụng External, để Testing. Điền tên, email hỗ trợ, email liên hệ và thêm đúng người dùng thử. Chỉ dùng hai phạm vi `openid email`.
2. Trong Clients, tạo Web application. Đặt JavaScript origin là `http://127.0.0.1:5174` và redirect URI là `http://127.0.0.1:5174/`. Tải JSON vào thư mục riêng `.secrets/consumer-auth`. Trên máy mới, dùng một client riêng. Giữ kín tệp này và `settings.json`.
3. Từ thư mục gốc, dùng PowerShell để liên kết một tài khoản nhân sự đã tồn tại. Lần sau thêm nhân sự chỉ cần hai đối số `--username` và `--gmail`. Đối số `--gmail` nhận cả Gmail và email thuộc `eaut.edu.vn`. Mỗi người phải có một địa chỉ riêng. Dấu chấm trong tên hộp thư được giữ nguyên với email trường và được bỏ qua với Gmail. Các tài khoản Google ngoài danh sách không thể tự tạo quyền quản trị.

```powershell
$project = Read-Host 'Project ID'
$gmail = Read-Host 'Gmail của quản trị viên'
python infrastructure/scripts/consumer-google.py --client-file .secrets/consumer-auth/techsupply-local.json --project $project --username admin --gmail $gmail
python infrastructure/scripts/consumer-web.py --api-only
docker restart ai-ims-consumer-47-backend-1
```

4. Xem `http://127.0.0.1:5174/api/v1/auth/options`. Giá trị `google` đúng chỉ cho biết backend đã nạp cấu hình. Trường hợp đăng nhập thất bại, kiểm tra mạng, project, địa chỉ trả về, email đã cấp và trạng thái tài khoản. Nếu quá 10 lần trong 60 giây từ cùng địa chỉ, chờ đủ một phút. Khi khởi động lại backend, web yêu cầu đăng nhập lại.
5. Để thu hồi, quản trị viên vô hiệu hóa nhân sự trong hệ thống, xóa liên kết tương ứng khỏi danh sách cấu hình cục bộ và khởi động lại backend. Để khóa toàn bộ đăng nhập web, cất tệp cấu hình ra khỏi thư mục gắn vào container rồi khởi động lại. Giữ nguyên bảng liên kết và dữ liệu kho.

**Luồng API.** `POST /api/v1/auth/google/start` tạo trạng thái một lần, mã riêng cho tab và PKCE. Sau khi trở về, trình duyệt xóa tham số trên thanh địa chỉ và gửi mã ủy quyền tới `/auth/google/finish`. Backend kiểm tra trạng thái, đổi mã rồi lấy danh tính qua [Google OpenID Connect](https://developers.google.com/identity/openid-connect/openid-connect). Chỉ chấp nhận email đã xác minh, khớp cấu hình và định danh Google đã gắn. Riêng email trường, thuộc tính `hd` trong hồ sơ Google phải bằng `eaut.edu.vn` theo [hướng dẫn kiểm tra tên miền Google Workspace](https://developers.google.com/identity/gsi/web/guides/verify-google-id-token). Việc thêm tên miền không cấp quyền cho cả trường. Cửa sổ OAuth có hiệu lực 5 phút. `POST /auth/password` chỉ nhận một lần trong 5 phút sau xác minh Google của chính phiên đó. `POST /auth/gmail` kiểm tra mật khẩu riêng đã băm Argon2. Không lưu access token của Google vào PostgreSQL. `/auth/login` bị chặn ở backend web. API desktop vẫn dùng quy trình cũ.

## Cách đọc gợi ý

- Mỗi kho có danh sách riêng. Dữ liệu mẫu gồm 48 mã tiêu dùng, hai kho, 288 ô và 70 phiếu đã duyệt. Lấy lượng xuất 28 ngày trọn vẹn trước hôm nay theo giờ Việt Nam, nhân số ngày cần dự báo rồi chia 28 và làm tròn lũy kế. Ngày đầu tiên tồn dự tính thấp hơn mức tối thiểu là mốc cảnh báo. Mốc 0 nghĩa là đã thiếu. Không có lượt xuất thì chỉ xét tồn hiện tại.
- Trong 14 ngày, nếu có cảnh báo, chọn mức lớn hơn giữa tồn mục tiêu và tồn tối thiểu cộng nhu cầu 14 ngày. Giới hạn ở mức tối đa rồi trừ tồn hiện tại. Lượng đề xuất còn bị giới hạn bởi số đơn vị có thể đặt vừa từng ô đang hoạt động và tương thích. Ưu tiên ô đã có mã hàng. Mức dùng chỗ là định mức quy đổi.
- Bấm **Chuẩn bị phiếu nhập** để kiểm tra và sửa. Tồn hiện tại và dự báo cơ sở chưa cộng hàng chờ. Khi đề xuất nhập, hệ thống trừ lượng nhập chờ duyệt cùng mã tại kho khỏi cả nhu cầu bổ sung và chỗ có thể nhận. Nếu đã đủ, trang ngừng gợi ý tạo thêm phiếu. Nhân viên được nhắc liên hệ quản lý. Quản lý có thể xem trước phiếu chờ sớm nhất trong trợ lý. Bấm **Hỏi trợ lý** để kiểm tra đúng mã tại kho được chọn. Làm mới trước khi tạo phiếu nếu người khác vừa cập nhật kho. Không có thao tác duyệt hay điều chuyển tự động. Kho hỗ trợ là kho khác đầu tiên được cấp quyền, phần trên mức tối thiểu chỉ để tham khảo.
- Bản đồ là sơ đồ quy ước. Tuyến đi từ cửa xuất qua tối đa tám kệ đầu tiên có hàng và quay lại cửa. Thuật toán Held–Karp tìm thứ tự ngắn nhất trên tập kệ ấy. Không ước lượng quãng đường thực địa.
- Trình duyệt dùng dữ liệu từ analytics và phần tồn hiện tại của storage/simulate, đối chiếu kho, mã, lượng, ngưỡng và lịch sử trước khi cho mở phiếu. Phần tính theo kịch bản cũ được giữ trong mã và kiểm thử riêng. Giao diện không yêu cầu nhập giả định. Chưa có dữ liệu ngày hết hạn theo lô, ca làm hay chi phí lưu kho thực tế để khuyến nghị các nội dung đó.

## Phạm vi dữ liệu và kiểm tra

Vite chỉ nghe tại 127.0.0.1 cổng 5174 và chuyển tiếp API đến cổng 18087. Docker Compose dùng dự án riêng `ai-ims-consumer-47` và database `ai_ims_test_consumer_47`. Script kiểm tra môi trường và đánh dấu bộ dữ liệu để chạy lại không nạp thêm. `POST /api/v1/storage/simulate` dùng quyền theo phiên cho từng kho trong giao dịch chỉ đọc. Các màn hình lập và duyệt phiếu thông thường vẫn ghi vào database demo. Khi demo xong có thể dừng Vite và chạy `docker stop ai-ims-consumer-47-backend-1`. Giữ nguyên PostgreSQL, AI và các volume. Chưa triển khai lên CmiTeLab.

Từ thư mục gốc chạy `cargo test --locked --offline --manifest-path services/backend/Cargo.toml --lib --jobs 2`. Trong `apps/desktop` chạy `npm.cmd test -- --reporter=verbose` và `npm.cmd run build:web`. Với web và API đang chạy, dùng `.\node_modules\.bin\playwright.cmd test --config=playwright.consumer.config.ts`. Kết quả trình duyệt, ảnh và số đo ở `artifacts/consumer-47-qa`. Chạy test khi dữ liệu demo ban đầu còn nguyên và không có người khác ghi phiếu cùng lúc. Không tự đặt lại kho để chạy test.

Trước lần chạy Playwright đầu tiên, cài trình duyệt từ `apps/desktop` bằng `.\node_modules\.bin\playwright.cmd install chromium`. Các ca cần quyền đọc tài khoản từ `.secrets/consumer-auth/qa.json` với khóa theo tên nhân sự, mỗi khóa có `gmail` và `password` riêng cho kiểm thử. Không dùng khóa OAuth hay tài khoản cá nhân trong tệp kiểm thử. Thiếu tài khoản thì các ca tương ứng được đánh dấu bỏ qua. Chạy theo hai nhóm với tùy chọn `--grep "MAP0|WEB0|NF0"` và `--grep "AUTH0|GUIDE|API01"`. Chờ đủ 60 giây giữa hai nhóm để tránh HTTP 429. Bộ `consumer-qa.py` loại bỏ dữ liệu liên kết Google khi sao chép và chỉ tạo tài khoản giả trong container kiểm thử đã xác minh.

Phép đo cục bộ bỏ hai lượt làm nóng, đo từ lúc gửi đến khi nhận xong nội dung qua proxy. Dùng 20 lượt tuần tự rồi 5 đợt, mỗi đợt 6 yêu cầu chia đều hai kho. So nội dung với lượt làm nóng tương ứng, bỏ duy nhất thời điểm đọc. Các phân vị dùng thứ hạng làm tròn lên. Kết quả không thay thế kiểm thử tải trên hạ tầng triển khai.

### Kiểm tra hội thoại trên bản sao

Tại thư mục gốc, chạy `python -u tests/consumer_dialogue.py local` rồi `python -u tests/consumer_dialogue.py offline`. Cần web ở cổng 5174, Chromium của Playwright, ảnh backend cùng phiên bản, PostgreSQL thử nghiệm đã có dữ liệu đề tài 47 và mật khẩu thử do script thiết lập tạo. Có thể dùng biến `SCOPE_IMAGE` để chọn ảnh backend đã dựng riêng. Chế độ local kiểm tra tên tệp GGUF và mạng nội bộ của llama.cpp. Chế độ offline trỏ riêng API tạm về cổng trống trong container của nó nên dịch vụ AI đang dùng vẫn hoạt động.

Mỗi lệnh tạo PostgreSQL và API tạm, dùng danh tính giả và chạy bốn ca Playwright. Tệp `run.jsonl` nằm trong `artifacts/consumer-47-qa/<namespace>`. Kiểm tra từng ca và số lượt bỏ qua. Xem [prompt bàn giao](../PROMPT_QWEN4_35B.md) để chạy cả các nhóm khác.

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

Theo mặc định, PF14 mở cổng 5174 và dùng tài khoản thử đã liên kết. Khi chạy trên bản sao cô lập, đặt `CONSUMER_QA_ORIGIN` thành địa chỉ `http://127.0.0.1` kèm cổng tạm và truyền `CONSUMER_QA_USERS` dưới dạng JSON cùng cấu trúc với `qa.json` trong tiến trình kiểm thử. Trình chạy từ chối cổng khác nếu thiếu tài khoản thử riêng. Không lưu giá trị biến này trong nhật ký.

Chờ ít nhất 60 giây giữa hai lượt chạy trên cùng máy chủ để tránh giới hạn đăng nhập. Ba cấu hình máy tính dùng chuột. Bốn cấu hình cảm ứng dùng mô phỏng iPhone 13 dọc và ngang, iPad và Pixel 7. Kiểm tra sự kiện nhận được trên sơ đồ, kệ được chọn, mức phóng, dự báo tồn sau 14 ngày và trạng thái khi chuyển góc nhìn. Trên sơ đồ toàn kho, đối chiếu số ô với API và chọn ô cuối để kiểm tra chi tiết có nằm trong vùng nhìn thấy. WebKit trên Windows có thể báo `maxTouchPoints = 0` dù đã nhận sự kiện chạm giả lập. Safari và màn hình cảm ứng thật vẫn cần thiết bị để kiểm chứng.

Mỗi lần chạy in tên thư mục riêng trong `artifacts/consumer-47-qa`. Đọc `run.jsonl` trước, rồi xem `reads.json` và `checks.json` cho BL14 và PF15, `samples.jsonl` và `resources.jsonl` cho PF13, hoặc ảnh từng cấu hình cho PF14. Log gốc dùng UTC. Nhật ký Excel dùng giờ Việt Nam (UTC+7).

Với PF13 sau sửa, đối chiếu `index` trong `connections.jsonl` với số lượt bắt đầu từ 0 ở `samples.jsonl`. Các bước lỗi gồm `connect` (kết nối), `send` (gửi), `headers` (nhận tiêu đề hoặc mã HTTP khác 200), `body` (đọc và giải mã JSON), `compare` (đối chiếu kết quả). Khi chưa nhận phản hồi thì không có mã HTTP. Tệp `checks.json` lưu số dòng và MD5 trước và sau tải. Xem [báo cáo PF13](../testing/PF13.md) và [sổ kiểm thử](../../outputs/techsupply-47-20261218-145656/TechSupply-47-Kiem-thu.xlsx).
