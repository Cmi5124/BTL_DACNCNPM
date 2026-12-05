"""Sanitized dictionary from actual PostgreSQL catalogs, never auth/session rows."""
import datetime as dt
import json
from pathlib import Path
import subprocess

ROOT=Path(__file__).resolve().parents[2]
CONTAINER='ai-ims-history-postgres-1'
DATABASE='ai_ims_demo_v3'
PURPOSE={
 'roles':'Các vai trò ứng dụng.', 'users':'Danh tính đăng nhập; inspector không được đọc.',
 'user_roles':'Một vai trò hiện hành cho mỗi tài khoản.', 'user_warehouses':'Phạm vi kho được phép của tài khoản.',
 'categories':'Nhóm phân loại sản phẩm.', 'products':'Danh mục SKU và giá nhập tham khảo.',
 'warehouses':'Danh mục kho.', 'suppliers':'Danh mục nhà cung cấp.',
 'inventory':'Tồn và bình quân giá vốn hiện tại theo kho/SKU.',
 'stock_transactions':'Đầu phiếu và vòng đời phê duyệt.', 'stock_transaction_items':'Các dòng SKU trên phiếu.',
 'stock_movements':'Ledger bất biến phát sinh duy nhất khi ghi sổ.', 'audit_logs':'Nhật ký thao tác bất biến; inspector không được đọc.',
 'sessions':'Phiên đăng nhập có thời hạn; inspector không được đọc.',
 'ai_conversations':'Hội thoại endpoint AI cũ; Agent mới không lưu hội thoại.',
 'ai_messages':'Nội dung/metadata endpoint AI cũ; không dùng làm tri thức tự học.',
 'seed_history':'Marker idempotence được commit cùng toàn bộ seed.',
 '_sqlx_migrations':'Metadata của SQLx; không sửa bằng tay.',
}
DESCRIPTION={
 'id':'Khóa định danh bản ghi.', 'name':'Tên hiển thị.', 'code':'Mã nghiệp vụ duy nhất.',
 'user_id':'Tài khoản liên quan.', 'role_id':'Vai trò được gán.', 'warehouse_id':'Kho liên quan/phạm vi nghiệp vụ.',
 'product_id':'SKU liên quan.', 'category_id':'Danh mục của SKU.', 'supplier_id':'Nhà cung cấp tùy chọn của phiếu nhập.',
 'transaction_id':'Phiếu cha.', 'item_id':'Dòng phiếu sinh ledger, duy nhất.', 'conversation_id':'Hội thoại cha.',
 'username':'Tên đăng nhập duy nhất.', 'display_name':'Tên người dùng hiển thị.',
 'password_hash':'Băm Argon2; dữ liệu riêng, không đưa vào ví dụ/log/model.',
 'token_hash':'Băm token phiên; dữ liệu riêng, không đưa vào ví dụ/log/model.',
 'active':'Cho phép thực hiện nghiệp vụ mới; lịch sử vẫn giữ.',
 'address':'Địa chỉ kho.', 'contact':'Thông tin liên hệ nhà cung cấp giả định.',
 'sku':'Mã định danh sản phẩm duy nhất.', 'purchase_price':'Giá tham khảo, không thay cho giá receipt lịch sử.',
 'quantity':'Số lượng nguyên; ràng buộc khác nhau giữa tồn và dòng phiếu.',
 'average_cost':'Giá vốn bình quân hiện tại; chỉ thay khi nhập.',
 'minimum_stock':'Dưới mức này là thiếu hàng.', 'target_stock':'Mục tiêu dùng để đề xuất bổ sung.',
 'maximum_stock':'Trên mức này là dư thừa.', 'kind':'IN nhập hoặc OUT xuất.',
 'status':'DRAFT, PENDING, POSTED hoặc CANCELLED.', 'notes':'Ghi chú người dùng, luôn là dữ liệu inert.',
 'created_by':'Người tạo phiếu.', 'posted_by':'Người ghi sổ.',
 'unit_cost':'Đơn giá nhập hoặc giá vốn ghi trong ledger; xem bảng/nghiệp vụ.',
 'posted_unit_cost':'Giá vốn đã chụp khi ghi sổ.', 'quantity_delta':'Biến động có dấu; IN dương, OUT âm.',
 'balance_after':'Tồn sau dòng ledger.', 'actor_id':'Người thực hiện thao tác.',
 'action':'Loại thao tác kiểm toán.', 'entity_type':'Loại đối tượng kiểm toán.', 'entity_id':'Định danh đối tượng kiểm toán.',
 'details':'Metadata kiểm toán; không đưa nội dung riêng vào tài liệu.',
 'role':'Vai trò của tin nhắn, user hoặc assistant.', 'content':'Nội dung hội thoại riêng; không lấy làm ví dụ.',
 'metadata':'Metadata xác thực kết quả AI cũ; không lấy raw traces làm ví dụ.',
 'created_at':'Thời điểm tạo thực tế.', 'updated_at':'Thời điểm cập nhật thực tế.',
 'occurred_at':'Thời điểm nghiệp vụ; tổng hợp theo Asia/Ho_Chi_Minh.',
 'posted_at':'Thời điểm ghi sổ thực tế.', 'expires_at':'Hạn phiên đăng nhập.',
 'version':'Phiên bản migration.', 'description':'Tên migration.', 'installed_on':'Thời điểm SQLx áp migration.',
 'success':'Migration áp thành công hay chưa.', 'checksum':'Checksum migration, không phải băm mật khẩu.',
 'execution_time':'Thời gian thực thi migration do SQLx quản lý.',
}
SAFE={'roles','warehouses','categories','products','suppliers','inventory','stock_transactions','stock_transaction_items','stock_movements'}


def sql(statement):
    assert statement.startswith('SELECT')
    return json.loads(subprocess.check_output(['docker','exec',CONTAINER,'psql','-U','ai_ims_migrator','-d',DATABASE,'-At','-v','ON_ERROR_STOP=1','-c',statement],text=True,encoding='utf-8'))


def escape(value):
    return str(value).replace('|','&#124;').replace('\n',' ')


def illustrative(column):
    name=column['column'];kind=column['type']
    if name in ['password_hash','token_hash']:return 'REDACTED — không đưa hash thật/ví dụ có thể đăng nhập'
    if kind=='uuid':value='00000000-0000-0000-0000-000000000001'
    elif kind=='boolean':value=True
    elif 'timestamp' in kind:value='2026-12-05T00:00:00+07:00'
    elif kind in ['bigint','integer','smallint']:value=1
    elif kind in ['json','jsonb']:value={}
    elif name=='username':value='demo_user'
    elif name=='role':value='assistant'
    elif name=='action':value='POST'
    elif name=='entity_type':value='stock_transaction'
    elif name=='checksum':return 'Metadata bytea do SQLx quản lý; không phải password hash'
    else:value='Nội dung minh họa, không phải bản ghi thật'
    return json.dumps(value,ensure_ascii=False)+' (MINH HỌA, không đọc từ DB riêng)'


def main():
    owner=subprocess.check_output(['docker','inspect',CONTAINER,'--format','{{index .Config.Labels "com.docker.compose.project"}}'],text=True).strip()
    assert owner=='ai-ims-history'
    columns=sql("SELECT json_agg(json_build_object('table',c.relname,'column',a.attname,'type',format_type(a.atttypid,a.atttypmod),'nullable',NOT a.attnotnull,'default',pg_get_expr(d.adbin,d.adrelid)) ORDER BY c.relname,a.attnum) FROM pg_class c JOIN pg_namespace n ON n.oid=c.relnamespace JOIN pg_attribute a ON a.attrelid=c.oid AND a.attnum>0 AND NOT a.attisdropped LEFT JOIN pg_attrdef d ON d.adrelid=c.oid AND d.adnum=a.attnum WHERE n.nspname='public' AND c.relkind='r'")
    constraints=sql("SELECT json_agg(json_build_object('table',c.relname,'name',co.conname,'definition',pg_get_constraintdef(co.oid)) ORDER BY c.relname,co.conname) FROM pg_constraint co JOIN pg_class c ON c.oid=co.conrelid JOIN pg_namespace n ON n.oid=c.relnamespace WHERE n.nspname='public'")
    tables=sorted(set(c['table'] for c in columns));assert set(tables)==set(PURPOSE)
    assert all(c['column'] in DESCRIPTION for c in columns),'Describe each new column explicitly'
    examples={}
    for table in sorted(SAFE):
        examples[table]=sql('SELECT to_jsonb(r) FROM public."'+table+'" r ORDER BY to_jsonb(r)::text LIMIT 1')
    lines=['# Từ điển schema PostgreSQL thực tế','',f'Đọc catalog {DATABASE}, PostgreSQL 18.6, ngày {dt.datetime.now(dt.timezone.utc).date()}. Không đọc hàng users/sessions/audit/AI. Kiểu, nullable, default, CHECK/PK/UNIQUE/FK dưới đây lấy từ catalog thực tế; ví dụ thực tế chỉ lấy từ danh mục/nghiệp vụ giả định được cho phép. NULL nghĩa là cột tùy chọn. Các bảng riêng chỉ có giá trị tự tạo ghi rõ MINH HỌA, không công bố bản ghi thật; password/token hash được che hoàn toàn.','', 'Tái tạo bằng `python infrastructure/scripts/document-database.py` khi historical PostgreSQL đang chạy. Lệnh chỉ SELECT catalog và các bảng cho phép; không dùng credential trong source. [Tổng quan, ERD, công thức, quyền](../../README_DATABASE.md).','']
    for table in tables:
        lines += ['## '+table,'',PURPOSE[table],'','| Cột | Kiểu | NULL | Default | Ý nghĩa | Ví dụ an toàn |','|---|---|---|---|---|---|']
        for column in [c for c in columns if c['table']==table]:
            example=json.dumps(examples[table].get(column['column']),ensure_ascii=False) if table in examples else illustrative(column)
            lines.append('| '+' | '.join(escape(v) for v in [column['column'],column['type'],'Có' if column['nullable'] else 'Không',column['default'] or '—',DESCRIPTION[column['column']],example])+' |')
        lines += ['','Ràng buộc và quan hệ FK (định nghĩa thực tế):','']
        lines += ['- `'+escape(c['name'])+'`: `'+escape(c['definition'])+'`' for c in constraints if c['table']==table]
        lines += ['']
    target=ROOT/'docs/dev/DATABASE_DICTIONARY.md'
    target.write_bytes(('\n'.join(lines).rstrip()+'\n').encode('utf-8'))
    print(json.dumps({'tables':len(tables),'columns':len(columns),'constraints':len(constraints),'private_row_reads':0,'target':str(target.relative_to(ROOT))}))


if __name__=='__main__':main()
