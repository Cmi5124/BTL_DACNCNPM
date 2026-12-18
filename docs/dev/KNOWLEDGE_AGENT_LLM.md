# Knowledge và Agent - candidate0.3

Current pack1.2.1 có59 entry, gồm22 khái niệm vị trí và7 source fingerprints. ADMIN/MANAGER/STAFF đều có trợ lý trong role/kho được cấp; kịch bản toàn cục chỉ ADMIN. SHA nguồn authorization được cập nhật sau khi scope dùng lại connection transaction để tránh pool starvation, không đổi policy.

Graph RAG hiện thực tại knowledge_graph.rs: approved-reference graph, lọc role/ngày/authority trước traversal, Unicode chunks320 ký tự/overlap40, tối đa một hop, BM25 k1=1.2/b=0.75 + graph/authority/stable ties. Top1–5, context chunks tối đa4096byte và Agent chọn2048byte. Có chunk/knowledge ID, version, source SHA256, graph_distance và rerank_score trong trace. Không learned reranker, embeddings, vector DB hoặc graph tất cả thực thể nghiệp vụ. Source data và prompt không cấp quyền mới.

Registry16 công cụ chỉ đọc gồm15 cũ + get_storage với9 closed operations. Số liệu/bảng lấy từ backend; Qwen local chỉ diễn giải và phân loại ý định trong enum giới hạn khi cần. Owner đã cho phép riêng bounded intent classification, không bật unrestricted model-assisted planning. Chat nhập/xuất có state hỏi thông tin thiếu và preview/confirmation; API xác nhận vẫn kiểm quyền hiện tại. Storage transfer chỉ đề xuất và dùng form xác nhận, không autonomous mutation.

Actual Qwen calls được đếm riêng trong browser/benchmark evidence. Có đầu ra chung chung hoặc nhắc khái niệm sai dù retrieval đúng, nên validator schema/số không chứng minh ngữ nghĩa.133 raw failures cũ được giữ; không đổi fallback thành model PASS. [Hướng dẫn/giới hạn hiện tại](WAREHOUSE_LOCATIONS.md) và [báo cáo](../testing/LOCATION_V030_REPORT.md).

<details>
<summary>Evaluation và policy baseline0.2 - giữ lịch sử, không áp mô tả disabled lên candidate hiện tại</summary>

# Knowledge, năng lực mô hình và Agent chỉ đọc

Current 0.2.2: Owner enabled local role-scoped RAG explanation and STAFF access within assigned warehouses. Model has no execution authority; authoritative numbers remain backend facts. Knowledge pack1.1.0 has37entries/6source fingerprints; STAFF gets approved role guidance, global scenario entries remain ADMIN-only. HTTP model endpoint allowlist/no redirects and actual internal-network Internet denial verified. See [current report](../testing/INTERNAL_AI_V022_REPORT.md). The measurements/disabled-mode descriptions below describe historical0.2.0 evidence where explicitly stated, not the new live mode.

## Nguồn tri thức

Pack hiện tại 1.0.1 có 36 entries K1 nghiệp vụ, K2 hệ thống, K3 doanh nghiệp/dataset giả định, K4 quy tắc diễn giải. Entry version 1.0.0 được giữ; pack 1.0.1 sửa portability fingerprint UTF8/LF. Mỗi entry có ID/version/title/content/aliases/source/authority/verification/effective/valid-until/scope/metrics/intents/limitations/references/features/claim key. Danh mục đầy đủ nằm trong [manifest](../../knowledge/manifest.json); không nhân bản prose làm hai nguồn sửa độc lập.

Nguồn allowlist được embed cùng build: Master đã duyệt, migration posting, auth source, analytics SQL, scenario JSON. SHA256 canonical UTF8/LF kiểm tra source registry/path/version; source stale, ID trùng, schema sai, xung đột cùng authority, reference hỏng hoặc claim chức năng chưa có bị từ chối. Lower-authority conflict không thắng approved rule. K3 luôn SYNTHETIC/ASSUMED. Catalog không được tự học từ chat/raw model output, không ghi ngược từ Agent. `build-knowledge.py` là công cụ maintainer explicit, không được đăng ký thành Agent tool.

Retrieval xếp hạng deterministic theo ID/title/alias tiếng Việt chuẩn hóa, intent/metric/category/feature; top 1–5, context entry trọn vẹn trong 512–8192 bytes. Byte budget khác token budget; llm wrapper mới đo tokenizer thật. Entry quá hạn loại bỏ theo ngày UTC+7. STAFF không được gọi. Lọc một số chuỗi injection là validation hỗ trợ, **ranh giới quyền thật nằm ở typed backend**, không phụ thuộc việc dò hết mọi câu injection.

## Năng lực đo thực tế

Frozen run dùng pack 1.0.0, model Qwen3.5-0.8B Q4_0, 4096 context/1 slot/4 threads, temperature 0, thinking disabled. Model SHA256 `57d1997790d1744fba5b40a7317df71ea5e2acee28c47e78f0cce39c0703f8cf`; revision, llama.cpp/image pin trong model manifest và evidence local. Không tải model mới, fine-tune, trả tiền inference hay dùng model từ xa để đạt gate.

| Track | Definitions / đúng | Holdout đúng | Structured valid |
|---|---|---|---|
| Closed-book | 80 / 17 (21.25%) | 4/17 | 63/80 |
| Knowledge-grounded | 55 / 28 (50.91%) | 7/11 | 52/55 |
| Data-grounded | 58 / 15 (25.86%) | 2/12 | 35/58 |

193 raw cases, 194 completed real inferences (một case đo lặp consistency); 60 PASS/133 FAIL. 7 policy definitions được chạy riêng bằng mock transport/real local runtime; không biến thành model inferences hoặc sửa 133 raw failures. Intent/tool 2/22, arguments 12/15, structured 150/193. Tất cả 8 capability gates FAIL: **model-assisted planning NOT_READY, interpretation DISABLED**. Keyword semantic rubric là phép đo khai báo, không thay cho review ngữ nghĩa của con người; số/ngày/tool selection được so chính xác. Không tune holdout/threshold hoặc chạy lại đến khi xanh.

Wrapper protocol: props kiểm 4096/1 → apply-template với thinking false → tokenize prompt đã template + plain text → giữ output budget 1–384 và 64 safety tokens → completion. Không dùng ước lượng ký tự làm token, không cắt mất facts để vừa context. 194 outputs đã đo: max prompt 451, max output 384, tất cả reservations vừa 4096; latency wrapper p50 1297ms/p95 4284ms, không phải throughput generation thuần. Context 22,517 bytes/4500 từ fact được tokenizer thật từ chối trước generation. Mock trì hoãn 25s chứng minh timeout thực ~20s và trả slot; budget 0/385/query1001 bị từ chối trước network. Dừng AI thật: core và Agent 200, owner probe MODEL_UNAVAILABLE, khởi động lại healthy.

## Registry và policy

15 tools thật, [source registry](../../services/backend/src/agent/tools.rs), không phải 15 tên bọc dummy:

| Tool | Kết quả / điều kiện |
|---|---|
| get_inventory_summary | Tồn/giá trị **hiện tại**, positions khi chọn SKU |
| get_inventory_alerts | LOW/OVER theo ngưỡng hiện tại |
| get_restock_recommendations | max(0,target-quantity) khi dưới min; chi phí giả định current average cost; không tạo đơn mua |
| get_period_summary | Đầu/nhập/xuất/cuối và count phiếu đã ghi sổ |
| get_stock_movements | Static parameterized ledger query, limit+1/page/has_more |
| compare_periods | Hai kỳ explicit, cùng scope; growth Decimal 6 số, zero denominator có trạng thái |
| get_warehouse_comparison | Chỉ các kho actor được cấp, current và flow tách riêng |
| get_category_summary | Flow/different docs; không cộng doc counts xuyên danh mục |
| get_top_outbound_products | Top 10 lượng OUT, không phải doanh thu |
| get_product_history | Một SKU + kỳ; balance/timeline/daily rolling có giới hạn |
| get_purchase_price_trend | Một SKU + kỳ, receipt-weighted theo tháng |
| get_slow_moving_products | Tồn dương, đủ quan sát, OUT 1–5 đơn vị/90 ngày |
| get_dead_stock_products | Tồn dương, đủ quan sát, không OUT ít nhất 90 ngày |
| get_knowledge | Metadata/entry đã duyệt, scope/version/staleness |
| get_supported_capabilities | Registry/giới hạn thật, không suy từ model prior |

Mỗi invocation đọc lại active user/session/role bằng token hash **và** original user ID, kể cả retry và giữa hai kỳ so sánh; forged ADMIN/id không mở quyền. ADMIN/MANAGER only; warehouse scope được xác thực trước và trong SQL. Tool arguments strict, không có actor/role/SQL/shell/path/URL, không nhận next_tool đệ quy. Warehouse/SKU/category trong câu hỏi được resolve bằng dữ liệu DB; kỳ UI explicit là mặc định khi câu không nêu ngày. Relative time mơ hồ yêu cầu làm rõ; ISO invalid từ chối. Không có persistent conversation memory hoặc background goal.

Giới hạn thực thi: max 4 attempts/steps, một retry transient toàn request, 5s/tool, 30s toàn pipeline (HTTP outer limit 35s). Auth/validation không retry. Lặp cùng call chấm dứt; cancellation hủy future/DB query. Tối đa 20 records/tool/page; total/page/truncated/has_more công khai, top10 có limit riêng. Max 2 LLM calls là trần đề xuất; hiện thực tế **0** vì planner disabled. Không tuyên bố đã kiểm thử một two-call planner đang hoạt động.

Live facts có authority cao hơn KB tĩnh khi render đáp án. Test KN25 đưa KB mâu thuẫn 999999999999 và xác nhận answer vẫn là sum thực từ inventory. Dữ liệu độc trong product/supplier/tool result không được biến thành lệnh/quyền. Frontend React render text, không `dangerouslySetInnerHTML`; browser đã kiểm `<script>alert(1)</script>` là literal, không dialog/script node.

## Đánh giá và tái kiểm

560 definitions: KN120 (30 holdout), LM200 (40 holdout ở 3 tracks), AG160 (32 holdout), ADV80 (16 holdout). Expected labels/answers/tool/args không được đưa vào runtime/model request. KN119 retrieval PASS + KN25 integration PASS; Agent160/adversarial80 PASS từ real HTTP/direct independent proposal CLI/named controlled SQLx scenarios và 3 runtime proofs. Số ID không bằng số functions/inferences. Đợt Agent đầu có 2 FAIL cụm “qua các tháng”; parser đã sửa và cả hai roles PASS ở run sau, không hạ expected tools.

Sanitized [checkpoint](EVALUATION_CHECKPOINT.json). Raw journal/model outputs chỉ nằm trong artifacts local bị ignore/ACL, không publish. `agent-policy-probe` là owner CLI APP_ENV=test + database ai_ims_test, nhận token qua stdin, không endpoint HTTP/tool registry. Nó tiêm proposal không phụ thuộc model tự từ chối. `model-probe` là owner CLI demo/test, không cấp cho người dùng/Agent. Khi đổi policy/source phải chạy lại các kiểm tra tương ứng; không suy lần đo cũ là evidence cho model hay planner khác.


Final policy corrections: explicit nonexistent WH codes return400 before dispatch, including mixed known/unknown codes and a selected UI warehouse. Shared20-row tool budget now spans every collection in product-history/warehouse-comparison results. Fixed per-collection quotas remain stable across pages (no skipped records), each preview reports its actual limit/total/truncated; budget0 for a collection means omitted_by_budget, never silently complete. A real daily-history query returned41 rows before correction and20 after; limit5/1 and page2 were also checked. Current corpus harness asserts the independent sum across collections for every successful query. Final12unit/15PostgreSQL functions, Agent160/ADV80 and Agent-browser proof passed; initial failures remain local evidence.

</details>
