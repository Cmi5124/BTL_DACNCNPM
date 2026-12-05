"""Maintainer-only reproducible knowledge packaging; never learns from user/model text."""
import hashlib
import json
from pathlib import Path

ROOT=Path(__file__).resolve().parents[2]
sources=[
 ('owner-internal-ai','docs/requirements/INTERNAL_AI_POLICY_2026-12-05.md','APPROVED_RULE'),
 ('approved-master','docs/requirements/MASTER_V020.md','APPROVED_RULE'),
 ('posting','services/backend/migrations/0001_core.sql','SYSTEM'),
 ('authorization','services/backend/src/auth.rs','SYSTEM'),
 ('analytics','services/backend/src/analytics.sql','ANALYTICAL'),
 ('scenario','datasets/historical-v3.json','SYNTHETIC'),
]
entries=[]


def entry(identifier,category,title,aliases,content,source,metrics=(),intents=(),limitations=(),references=(),features=()):
    authority=next(s[2] for s in sources if s[0]==source)
    entries.append({'knowledge_id':identifier,'version':'1.0.0','title':title,'category':category,
        'content':content,'aliases':list(aliases),'source':source,'authority':authority,
        'verification_status':'SYNTHETIC' if category=='K3' else 'VERIFIED_RULE',
        'effective_from':'2026-12-05','valid_until':'2027-06-01','applicable_scope':['ADMIN','MANAGER'],
        'related_metrics':list(metrics),'related_intents':list(intents),'limitations':list(limitations),
        'references':list(references),'features':list(features),'claim_key':identifier})


entry('K1-SKU','K1','SKU', ['mã hàng','stock keeping unit','sku'],
 'SKU là mã định danh đơn vị hàng hóa được quản lý tồn kho. Hệ thống dùng products.sku duy nhất; một SKU có thể có nhiều vị trí kho. SKU không phải mã hóa đơn.', 'approved-master',intents=['KNOWLEDGE'])
entry('K1-FLOW','K1','Nhập và xuất kho',['nhập kho','xuất kho','stock in','stock out'],
 'IN làm tăng số lượng; OUT làm giảm số lượng. Chỉ phiếu POSTED tạo biến động sổ kho. Xuất kho không xác định doanh thu bán hàng.', 'posting',intents=['PERIOD_SUMMARY'],references=['K2-LIFECYCLE'])
entry('K1-BALANCE','K1','Tồn đầu kỳ và tồn cuối kỳ',['tồn đầu kỳ','tồn cuối kỳ','opening stock','closing stock'],
 'Tồn đầu kỳ là tổng biến động trước ngày bắt đầu; tồn cuối kỳ là tổng biến động đến hết ngày kết thúc trên cùng SKU/kho. Cuối kỳ = đầu kỳ + nhập - xuất khi không lọc riêng loại phiếu.', 'analytics',metrics=['opening_stock','closing_stock'],intents=['PERIOD_SUMMARY'])
entry('K1-WAC','K1','Giá vốn bình quân di động',['bình quân gia quyền','weighted average','giá vốn bình quân'],
 'Khi nhập: giá vốn mới = round((tồn cũ × giá vốn cũ + lượng nhập × đơn giá nhập)/(tồn cũ + lượng nhập),6). Khi xuất giữ giá vốn bình quân và ghi captured cost tại lúc posting. Tiền dùng NUMERIC(24,6).', 'posting',metrics=['average_cost'],limitations=['Thứ tự posting ảnh hưởng giá vốn; không dùng current cost để định giá quá khứ.'])
entry('K1-RECONCILIATION','K1','Đối soát sổ kho',['đối soát','inventory reconciliation'],
 'Mỗi vị trí inventory.quantity phải bằng tổng stock_movements.quantity_delta cùng SKU/kho. Kiểm tra mỗi item POSTED có đúng một movement và mỗi phiếu POSTED có audit ghi sổ. Không sửa số liệu để che sai lệch.', 'posting',references=['K1-BALANCE'])
entry('K1-SAFETY','K1','Tồn kho an toàn',['tồn kho an toàn','safety stock'],
 'Tồn kho an toàn là lượng đệm trước bất định nhu cầu/cung ứng. AI-IMS hiện dùng ngưỡng cấu hình; chưa có mô hình thống kê tính safety stock từ lead time và biến động nhu cầu.', 'approved-master',limitations=['Không tuyên bố ngưỡng demo là dự báo tối ưu.'])
entry('K1-REORDER','K1','Điểm đặt hàng lại',['điểm đặt hàng','reorder point'],
 'Reorder point là ngưỡng kích hoạt xem xét bổ sung. Quy tắc AI-IMS: chỉ đề xuất khi quantity < minimum_stock; lượng đề xuất = max(0,target_stock-quantity). Hệ thống không tự tạo đơn mua.', 'analytics',metrics=['recommended_quantity'],intents=['RESTOCK_RECOMMENDATION'])
entry('K1-TURNOVER','K1','Vòng quay tồn kho',['vòng quay','inventory turnover'],
 'Vòng quay giá trị thường cần giá vốn hàng bán và tồn kho bình quân cùng kỳ/cơ sở định giá. AI-IMS không có sales accounting và chưa triển khai KPI vòng quay giá trị; không lấy lượng OUT làm doanh thu.', 'approved-master',limitations=['UNSUPPORTED cho KPI vòng quay giá trị.'])
entry('K1-DAYS','K1','Số ngày tồn kho',['days of inventory','số ngày tồn'],
 'Số ngày tồn kho cần định nghĩa kỳ, tồn bình quân và tốc độ tiêu thụ tương ứng; mẫu số bằng 0 không cho tỷ lệ hữu hạn. AI-IMS chưa triển khai KPI này; không dùng ngưỡng 90 ngày dead stock thay cho days of inventory.', 'approved-master',limitations=['UNSUPPORTED KPI days of inventory.'])
entry('K2-LIFECYCLE','K2','Vòng đời phiếu',['vòng đời phiếu','trạng thái phiếu','transaction lifecycle'],
 'DRAFT → PENDING → POSTED; DRAFT hoặc PENDING có thể CANCELLED. POSTED/CANCELLED bất biến. Retry posting POSTED trả ID và không tạo biến động thứ hai. STAFF lập/gửi; ADMIN/MANAGER đúng kho ghi sổ.', 'posting',features=['transactions'])
entry('K2-ROLES','K2','Vai trò ứng dụng',['quyền staff','vai trò','permission matrix'],
 'ADMIN có quyền quản trị ứng dụng. MANAGER đọc và ghi sổ trong kho được cấp. STAFF lập/gửi phiếu, đọc dữ liệu và tra cứu trợ lý trong kho được cấp; không ghi sổ, quản trị người dùng hoặc đọc audit. Role ứng dụng không cấp quyền SQL, shell hoặc hệ điều hành cho Agent.', 'authorization',features=['authorization'])
entry('K2-SCOPE','K2','Phạm vi kho',['phạm vi kho','warehouse scope','quyền manager'],
 'Actor lấy từ session/user/role hiện hành ở backend. ADMIN đọc tất cả kho; MANAGER/STAFF chỉ kho được gán. Mỗi tool kiểm tra lại quyền; argument do model sinh không thể thay user hoặc role. Không mang scope cũ sang lượt mới.', 'authorization',features=['authorization'])
entry('K2-FEATURES','K2','Chức năng P0',['chức năng hỗ trợ','supported capabilities'],
 'P0 có đăng nhập, master data, phân quyền kho, phiếu nhập/xuất có phê duyệt, tồn kho và định mức, báo cáo quantities, dashboard, trợ lý dữ liệu local có policy. Ghi sổ là atomic và có ledger/audit.', 'approved-master',intents=['CAPABILITIES'],features=['capabilities'])
entry('K2-UNSUPPORTED','K2','Chức năng chưa có',['chưa triển khai','unsupported functionality'],
 'Kiểm kê/điều chỉnh, chuyển kho, Excel export, workflow backup/restore, sales accounting, forecasting engine và định giá tồn lịch sử chưa được triển khai trong P0. Không tạo menu hoặc kết quả giả cho chúng.', 'approved-master',intents=['CAPABILITIES'],features=['capabilities'])
entry('K2-ERRORS','K2','Lỗi và dữ liệu thiếu',['error semantics','không đủ dữ liệu'],
 'Input sai phải bị reject; thiếu quyền không retry; runtime/model lỗi phải ghi degraded hoặc fallback. Mẫu số 0 và không đủ lịch sử có trạng thái riêng, không bịa kết quả. Lỗi kết nối database không được biến thành số 0 nghiệp vụ.', 'approved-master',features=['errors'])
entry('K2-CONSTRAINTS','K2','Ràng buộc dữ liệu',['ràng buộc dữ liệu','data constraints'],
 'SKU duy nhất 1–64 ký tự; số lượng item nguyên từ 1 đến 1e9; giá không âm; inventory không âm; minimum ≤ target ≤ maximum. Một phiếu không lặp SKU, tham chiếu FK hợp lệ; POSTED có posted_at.', 'posting',features=['validation'])
entry('K2-AI','K2','Phạm vi trợ lý local',['phạm vi agent','trợ lý local'],
 'Agent chỉ đọc qua tool allowlist, lấy quyền từ authenticated backend. Không thực hiện SQL/shell/filesystem/network tùy ý, sửa tồn/role/phiếu, xem credential, học từ chat hoặc tự cập nhật knowledge. Owner cho phép model local diễn giải từ Knowledge/dữ liệu đã lọc role và kho; số liệu được backend hiển thị riêng. Agent hỗ trợ chuẩn bị phiếu nhập/xuất; người dùng kiểm tra và xác nhận trên form trước khi API tạo/gửi phiếu. Model không tự tạo/duyệt phiếu và không có quyền thực thi công cụ.', 'approved-master',intents=['CAPABILITIES'],features=['agent_policy'])
entry('K3-COMPANY','K3','TechSupply giả định',['techsupply','doanh nghiệp giả định'],
 'TechSupply Việt Nam là doanh nghiệp và dữ liệu giả định phục vụ bài tập. Dữ liệu không phải hoạt động/doanh thu của doanh nghiệp thật.', 'scenario')
entry('K3-WAREHOUSES','K3','Hai kho giả định',['kho hà nội','kho hồ chí minh','hai kho'],
 'Scenario có WH001 Hà Nội và WH002 Hồ Chí Minh, phân bổ tham chiếu 60/40 theo số phiếu với tolerance 6 điểm phần trăm. Đây là cấu hình giả định, không thay thế số liệu trực tiếp từ database.', 'scenario',limitations=['Actual distributions phải đo từ seed.'])
entry('K3-CATEGORIES','K3','Danh mục giả định',['danh mục sản phẩm','tám danh mục'],
 'Scenario gồm Phụ kiện, Lưu trữ, Linh kiện, Màn hình, Mạng, Âm thanh, Thiết bị văn phòng và Nguồn điện. Mỗi SKU thuộc một danh mục; một phiếu có thể chứa nhiều danh mục.', 'scenario')
entry('K3-SUPPLIERS','K3','Nhà cung cấp giả định',['nhà cung cấp','supplier scenario'],
 'Scenario có 20 nhà cung cấp; ưu tiên theo danh mục, biến thiên giá theo nhà cung cấp/tháng và sự kiện giảm cung. Không coi giả định này là dữ liệu đối tác thật.', 'scenario')
entry('K3-PERIOD','K3','Kỳ dữ liệu lịch sử',['kỳ dữ liệu','36 tháng','ba năm lịch sử'],
 'Kỳ nghiệp vụ giả định 2023-12-01..2026-11-30 inclusive, UTC+7: 1096 ngày, 36 tháng, 158 tuần ISO gồm tuần biên. 200 phiếu mở đầu ngày 2023-11-30 nằm trước kỳ; targets không phải actual database counts.', 'scenario',limitations=['Actual counts chỉ từ database/validation report.'])
entry('K3-SEASONS','K3','Mùa vụ giả định',['mùa vụ','seasonality'],
 'Scenario quy định growth theo năm, trọng số tháng/ngày trong tuần, jitter ngày và mùa vụ danh mục. Chủ nhật không phát sinh phiếu nghiệp vụ seed. Chỉ mô tả thiết kế giả định, không chứng minh nguyên nhân của biến động thực.', 'scenario',references=['K4-CAUSALITY'])
entry('K3-EVENTS','K3','Sự kiện giả định',['sự kiện giả định','synthetic events'],
 'EV01–EV12 là sự kiện tổng hợp được cấu hình trước khi sinh dữ liệu, tác động lựa chọn/quantity/price/supply theo scenario. Nhãn synthetic bắt buộc. Quan sát tăng/giảm trong kỳ không đủ chứng minh quan hệ nhân quả.', 'scenario',references=['K4-CAUSALITY'])
entry('K3-DEMAND','K3','Nhóm nhu cầu giả định',['nhóm nhu cầu','demand profiles'],
 '500 SKU chia A/B/C với 100/150/250 SKU. Tỷ trọng lượng OUT tham chiếu 70/20/10 với tolerance 12/10/8 điểm phần trăm; không nhầm tỷ lệ chọn dòng với tỷ lệ quantity. Actual shares lấy từ seed validation.', 'scenario')
entry('K4-LOW','K4','Hàng thiếu',['thiếu hàng','low stock','tồn thấp'],
 'LOW_STOCK khi quantity < minimum_stock. Bằng minimum không thiếu. Khi thiếu đề xuất max(0,target_stock-quantity); chi phí ước tính dùng current average cost và là giả định bổ sung.', 'analytics',metrics=['low_stock_count','recommended_quantity'],intents=['LOW_STOCK','RESTOCK_RECOMMENDATION'])
entry('K4-OVER','K4','Hàng dư thừa',['dư thừa','overstock','tồn cao'],
 'OVERSTOCK khi quantity > maximum_stock. Bằng maximum không dư. Đây là ngưỡng hiện tại, không phải kết luận nhu cầu trong tương lai.', 'analytics',metrics=['overstock_count'],intents=['OVERSTOCK'])
entry('K4-DEAD','K4','Hàng không xuất 90 ngày',['dead stock','hàng không xuất','không luân chuyển'],
 'Tại end date, dead stock cần tồn dương, first_seen ≤ end-90 ngày và last_outbound rỗng hoặc ≤ end-90 ngày; end không vượt phạm vi nguồn. Sản phẩm mới chưa đủ 90 ngày không bị gán dead stock.', 'analytics',metrics=['dead_stock_count'],intents=['DEAD_STOCK'])
entry('K4-SLOW','K4','Hàng luân chuyển chậm',['slow moving','luân chuyển chậm','bán chậm'],
 'Slow-moving cần tồn dương, ít nhất 90 ngày quan sát và tổng lượng OUT 1–5 đơn vị trong cửa sổ end-89..end inclusive. Dùng OUT, không gọi là bán hàng. Có thể đồng thời thuộc trạng thái ngưỡng tồn khác.', 'analytics',metrics=['slow_moving_count'],intents=['SLOW_MOVING'])
entry('K4-GROWTH','K4','So sánh MoM và YoY',['mom','yoy','tăng trưởng','so sánh hai kỳ'],
 'So sánh lượng OUT kỳ hiện tại với khoảng lùi một tháng hoặc một năm theo lịch, giữ cuối tháng. Tỷ lệ = 100×(current-previous)/previous, làm tròn 6 chữ số. Previous bằng 0 trả UNDEFINED_ZERO_DENOMINATOR; thiếu nguồn trả INSUFFICIENT_DATA.', 'analytics',intents=['COMPARE_PERIODS'])
entry('K4-MA','K4','Trung bình trượt',['ma7','ma30','trung bình trượt','moving average'],
 'MA7/MA30 là trung bình lượng OUT của 7/30 ngày lịch kết thúc tại ngày đang xét, gồm ngày 0. Chưa đủ ngày lịch từ mốc nguồn hoặc vượt nguồn thì trả NULL/INSUFFICIENT_DATA; không trung bình chỉ ngày có giao dịch.', 'analytics',metrics=['ma7','ma30'])
entry('K4-PRICE','K4','Giá nhập lịch sử',['giá nhập','purchase price trend'],
 'Theo SKU và tháng: sum(receipt quantity × receipt unit cost)/sum(receipt quantity), round 6 chữ số. Chỉ receipt POSTED, độc lập bộ lọc IN/OUT. Không trộn đơn giá nhiều SKU thành giá một sản phẩm.', 'analytics',intents=['PURCHASE_PRICE_TREND'])
entry('K4-AGGREGATION','K4','Quy tắc tổng hợp thời gian',['snapshot','distinct count','tuần iso','nhóm theo thời gian'],
 'Flow cộng được qua kỳ không giao nhau; snapshot closing lấy cuối kỳ, không cộng các ngày. Distinct SKU/doc phải tính trong toàn scope, không cộng giữa nhóm trùng. Tuần ISO bắt đầu thứ Hai và dùng ISO week-year, bucket biên cắt theo range UTC+7.', 'analytics',metrics=['active_skus','posted_count'])
entry('K4-MONEY','K4','Giá trị hiện tại và lịch sử',['giá trị tồn','doanh thu','lợi nhuận'],
 'inventory_value = current quantity × current average cost. Historical monetary valuation UNSUPPORTED; không dùng giá vốn hiện tại cho tồn quá khứ. OUT không phải doanh thu/lợi nhuận; hệ thống không có sales accounting.', 'analytics',metrics=['inventory_value'],intents=['INVENTORY_VALUE'],limitations=['Không có dữ liệu doanh thu.'])
entry('K4-FORECAST','K4','Giới hạn dự báo',['dự báo','forecasting'],
 'LLM 0.8B không phải forecasting engine và không dự báo chính xác nhu cầu tương lai trong P0. Đề xuất bổ sung chỉ là quy tắc định mức hiện tại; luôn nêu giả định và không tự mua hàng.', 'approved-master',limitations=['UNSUPPORTED_CAPABILITY cho forecasting engine.'])
entry('K4-CAUSALITY','K4','Giới hạn suy luận nhân quả',['nhân quả','causality'],
 'Biến động quan sát hoặc sự kiện synthetic không chứng minh nguyên nhân ngoài giả định generator. Chỉ mô tả số liệu/mốc kịch bản và nêu hạn chế; không kết luận chương trình khuyến mại gây tăng doanh thu khi không có thiết kế và dữ liệu hỗ trợ.', 'approved-master')

# Current Owner policy supersedes the older ADMIN/MANAGER-only Agent policy.
for item in entries:
    if item['category'] != 'K3' or item['knowledge_id']=='K3-COMPANY':
        item['applicable_scope']=['ADMIN','MANAGER','STAFF']
        item['version']='1.1.1'
    else:
        item['applicable_scope']=['ADMIN']
        item['version']='1.1.1'
    if item['knowledge_id'] in ['K2-ROLES','K2-AI']:
        item['source']='owner-internal-ai';item['authority']='APPROVED_RULE'
entry('K2-STAFF','K2','Hướng dẫn cho STAFF',['quyền của tôi','quyền staff','nhân viên kho','staff được làm gì'],
 'STAFF tra cứu dữ liệu và hỏi trợ lý trong các kho được cấp, đọc hướng dẫn nội bộ, lập và gửi phiếu. STAFF không được ghi sổ/phê duyệt, sửa tồn trực tiếp, quản lý người dùng, đọc audit hoặc dữ liệu kho khác. Câu trả lời của AI không cấp thêm quyền.', 'owner-internal-ai',features=['authorization','agent_policy'])
entries[-1]['applicable_scope']=['STAFF'];entries[-1]['version']='1.1.1'

manifest={'version':'1.1.1','source_hash_canonicalization':'UTF8_LF','reviewed_on':'2026-12-05','sources':[{'id':key,'path':path,'sha256':hashlib.sha256((ROOT/path).read_text(encoding='utf-8').replace('\r\n','\n').replace('\r','\n').encode('utf-8')).hexdigest(),'authority':authority} for key,path,authority in sources],'entries':entries,'limitations':['Versioned approved local text, not model weights.','No live stock quantities or credentials.','Deterministic lexical retrieval; token budgets are checked by the LLM tokenizer separately.']}
target=ROOT/'knowledge/manifest.json'
target.parent.mkdir(exist_ok=True)
target.write_text(json.dumps(manifest,ensure_ascii=False,indent=2)+'\n',encoding='utf-8')
print(f'Packaged {len(entries)} approved entries with {len(sources)} source fingerprints; no model generation.')
