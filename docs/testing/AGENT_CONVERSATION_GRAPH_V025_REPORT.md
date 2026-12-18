# Trợ lý hội thoại, bảng dữ liệu và Graph RAG — checkpoint local 0.2.5

Ngày 05/12/2026. Baseline so sánh: publication branch 8260c54138dcbe2b917dc4cdac1adfbf6150f325; root worktree main/684f0be được giữ nguyên. Chưa commit/push phần này. Master 0.3.0 mới đặt Git permission NONE; quyền push 0.2.4 trước đó không được suy rộng.

## Hành vi đã làm

- Các danh sách nghiệp vụ được React hiển thị thành bảng từ typed backend projections. Giữ thứ tự, số dòng, total/page/truncated và số tiền gốc; Qwen chỉ viết phần giới thiệu, không tạo lại con số hoặc từng dòng. Lượng xuất là đại diện nhu cầu, không phải số bán/doanh thu.
- Lệnh ngắn “xuất hàng”/“nhập hàng” bắt đầu một lượt lập phiếu có ngữ cảnh định kiểu. Trợ lý hỏi kho, mã hàng và số lượng còn thiếu; gợi ý lấy từ catalog/kho/tồn thực đã lọc quyền. Query/preview không tạo phiếu. Form có xác nhận mới gọi API tạo/gửi hiện hữu.
- ADMIN/MANAGER được xem trước phiếu PENDING rồi xác nhận duyệt/từ chối qua POST /api/v1/agent/confirm. Backend đọc lại phiên/role/kho, kiểm mã/trạng thái rồi gọi transition atomic cũ. STAFF bị từ chối ở backend. Model không gọi endpoint ghi.
- Theo ngoại lệ Owner chốt riêng, Qwen được phân loại một nhãn trong enum đóng khi bộ nhận diện cũ chưa hiểu ý nội bộ. Không nhận role, UUID, số lượng hoặc next-tool do model tạo. Sai JSON, timeout hoặc CLARIFY đều hỏi lại. Các gate model planning tự do vẫn NOT_READY.

## Graph RAG thực hiện thế nào?

Nguồn hiện tại là Knowledge pack 1.1.1 gồm 37 entry đã duyệt, với 4 cạnh reference có sẵn. Đây là đồ thị nguồn Knowledge, không phải khẳng định toàn bộ dữ liệu doanh nghiệp đã được biến thành entity graph. Dữ liệu sống vẫn do các công cụ SQL đã lọc quyền cung cấp.

Trình tự: kiểm quyền/ngày hiệu lực/authority → tìm seed → duyệt reference tối đa một cạnh → chia nội dung thành đoạn tối đa 320 ký tự Unicode, chồng 40 ký tự → BM25 và graph boost → chọn tối đa 5 đoạn trong ngân sách tối đa 4096 byte. Trong context Agent, ngân sách Graph là 2048 byte. Chunk giữ ID/version/source hash/điểm/khoảng cách. Query có ID/category tường minh giữ bộ lọc cứng. Nội dung nguồn không cấp quyền thực thi.

Rerank ở đây là **deterministic BM25**, không phải learned cross-encoder, embeddings hay model reranker. Không thêm dependency, dịch vụ vector hoặc external inference. Truy vấn gốc exact/alias được giữ; khi chỉ Graph tìm thấy, đáp án có entry gốc đầy đủ thay vì một đoạn policy bị cắt. Dữ kiện nghiệp vụ và quyền vẫn lấy từ backend.

## Kết quả thực đã chạy

Raw log/screenshot/HTTP response chỉ giữ local tại artifacts/agent-tables-20261205T100319Z; không đưa credential/model output riêng lên repo.

| Lệnh/kiểm tra | Kết quả quan sát | Bằng chứng local |
|---|---|---|
| cargo test --locked --test postgres -- --test-threads=1 | 22 functions PASS, 67.21s trước Graph | integration-release.log |
| Cùng suite sau Graph và sửa domain gate | 22 functions PASS | graph-regression.log |
| Knowledge/Graph unit filter | 6 functions PASS tại revision trước test reproducibility bổ sung | graph-knowledge-unit.log |
| Agent unit filter | 9 functions PASS | graph-agent-unit.log |
| cargo clippy --locked --all-targets -- -D warnings | PASS tại revision Graph trước location schema | graph-clippy.log |
| npm test | 31 tests PASS | frontend-tests-release.log |
| Playwright followup với backend/Qwen thật | 2 functions PASS, 22.5s; SQL đối chiếu từng dòng | tables-browser-release.log |
| Playwright conversation trên ai-ims-agent-test | 1 function PASS, 7.8s: STAFF chuẩn bị phiếu, ADMIN xác nhận duyệt và từ chối; SQL tồn/ledger | conversation-browser-release.log |
| Type/Vite/Tauri/NSIS 0.2.5 | Build PASS; installer /S exit0 | native-build-release.log, installer-exit-code-release.txt |
| HTTP “Nhập xuất là gì?” | SUPPORTED; 1 Qwen call; 3 chunks, metadata nguồn | graph-http-release-proof.json |
| HTTP “Thủ đô nước Pháp là gì?” | OUT_OF_DOMAIN; 0 model calls, 0 chunks | graph-http-release-proof.json |

Đã giữ log thất bại: domain gate Graph ban đầu đưa câu ngoài hệ thống vào retrieval (đã sửa); harness forged-role kỳ vọng 400 thay vì 422 (sửa expected, không nới API); browser từng gợi ý SKU thử nghiệm ngoài parser SP (đã lọc để không đưa gợi ý không dùng được). Không đổi FAIL model cũ thành PASS.

## Bảo toàn dữ liệu và giới hạn

Trước/sau cài 0.2.5: 500 products, 20291 documents, 101438 warehouse movements, 123802 units, business hash 6b40f1b2170d752eb07f680dcfab5fcc. Đã đối chiếu toàn payload installer, chỉ khác đúng marker NSIS UNK→NSS ba byte. Native authenticated workflow chưa chạy lại ở đợt này; browser integration không thay thế bằng chứng native.

Lượt hội thoại hiện dùng mã SP + chữ số; mã tự đặt khác dùng form thủ công. Không có đối thoại tự do nhiều bước vô hạn. Model nhỏ có thể diễn giải sai hoặc fallback; thử nghiệm HTTP Knowledge đã thấy lời giải thích dài và kém chính xác dù retrieval đúng, nên chưa được coi chất lượng ngôn ngữ đã đạt. Raw193 cases/194 inferences cũ vẫn 60 PASS/133 FAIL; 7 policy cases riêng, không promote unrestricted planning.

Test bố cục/vị trí kho 0.3.0, benchmark mới, uninstall/upgrade và toàn bộ native acceptance chưa được suy là PASS từ báo cáo này. Xem checkpoint riêng cho từng revision; thay đổi source sau log phải chạy lại kiểm tra liên quan.
