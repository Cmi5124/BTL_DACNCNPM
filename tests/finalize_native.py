"""Validate retained native observations and generate the scoped result report."""
import datetime
from decimal import Decimal
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / 'artifacts/test-results/native-installed'


def read(name):
    return json.loads((OUT / name).read_text(encoding='utf-8-sig'))


fixture = read('fixture.json')
expected = [('baseline', 0), ('receipt-pending', 0), ('issue-pending', 0), ('receipt-posted', 100), ('issue-posted', 63), ('excessive-rejected', 63), ('excessive-cancelled', 63), ('zero-pending', 63), ('zero-posted', 0), ('after-reinstall', 0), ('final-persistence', 0)]
for name, quantity in expected:
    state = read(name + '.json')
    actual = state['inventory']['quantity'] if state['inventory'] else 0
    assert state['status'] == 'PASS' and actual == quantity
state = read('final-persistence.json')
assert [row['quantity_delta'] for row in state['movements']] == [100, -37, -63]
assert all(Decimal(row['unit_cost']) == Decimal(fixture['unit_cost']) for row in state['movements'])
assert len([row for row in state['audit'] if row['action'] == 'POST']) == 3
cancelled = [row for row in state['documents'] if row['quantity'] == 64][0]
assert cancelled['status'] == 'CANCELLED' and cancelled['posted_at'] is None
assert all(row['transaction_id'] != cancelled['id'] for row in state['movements'])
assert all(row['entity_id'] != cancelled['id'] for row in state['audit'] if row['action'] == 'POST')
assert state['documents'] == read('zero-posted.json')['documents']
assert state['movements'] == read('zero-posted.json')['movements']
rendered = read('rendered-metrics.json')
assert rendered['status'] == 'PASS' and rendered['metrics'] == {'opening': 0, 'inbound': 100, 'outbound': 100, 'closing': 0}
assert 'AppData\\Local\\AI-IMS' in rendered['window']['app']
assert 'Không đủ tồn kho' in (OUT / 'excessive-rejected.txt').read_text(encoding='utf-8')
built_path = ROOT / 'apps/desktop/src-tauri/target/release/ai-ims-desktop.exe'
installed_path = Path('C:/Users/ADMIN/AppData/Local/AI-IMS/ai-ims-desktop.exe')
built, installed = built_path.read_bytes(), installed_path.read_bytes()
assert installed.count(b'__TAURI_BUNDLE_TYPE_VAR_NSS') == 1
assert installed.replace(b'__TAURI_BUNDLE_TYPE_VAR_NSS', b'__TAURI_BUNDLE_TYPE_VAR_UNK') == built
provenance = read('binary-provenance-after-fix.json')
assert provenance['normalized_bytes_identical'] and provenance['installed_sha256'] == hashlib.sha256(installed).hexdigest()
registration = read('installation-after-fix.json')
assert registration['registration']['DisplayName'] == 'AI-IMS' and registration['registration']['DisplayVersion'] == '0.1.0'
test_log = (OUT / 'chart-zoom-after-fix.log').read_text(encoding='utf-8')
assert '11 passed' in test_log
assert '1 failed' in (OUT / 'chart-zoom-before-fix.log').read_text(encoding='utf-8')
result = {'status': 'PASS', 'executed_at': datetime.datetime.now(datetime.timezone.utc).isoformat(), 'installer': registration,
          'binary_provenance': provenance, 'fixture': fixture, 'stages': [{'stage': name, 'expected_quantity': quantity, 'status': 'PASS'} for name, quantity in expected],
          'native_ui': rendered, 'ledger_deltas': [100, -37, -63], 'post_audit_count': 3, 'failed_document_movements': 0,
          'exact_captured_cost': fixture['unit_cost'], 'native_stock_documents': 4,
          'scope': 'Stock documents created/submitted/posted/cancelled through installed WebView2 UI. One category/product fixture prepared with API. All database snapshots are read-only psql queries.',
          'fix': 'Default dataZoom showed the first 31 days only. New regression failed, then passed after displaying the whole selected range. Rebuilt NSIS installed; native 35-day report visibly shows 100/100 on Dec 5.',
          'limits': ['Not an exhaustive native rerun of all browser/AI/security cases.', 'Uninstallation, upgrade between different version numbers, signing and SmartScreen/download-zone behavior not tested.', 'Stock workflow ran on initial installed build; the only subsequent product-code change was chart zoom default. Reinstalled build verified retained documents/ledger and corrected chart.'],
          'evidence_directory': str(OUT)}
(OUT / 'final-results.json').write_text(json.dumps(result, ensure_ascii=False, indent=2), encoding='utf-8')
report = f'''# Kiểm tra installer và nhập/xuất native — 05/12/2026

**Kết quả: PASS trong phạm vi bên dưới.** Thao tác nghiệp vụ chạy trực tiếp qua app Windows đã cài tại `{installed_path}`. Không gắn nhãn kết quả Chromium thành native.

## Cài đặt installer

- Wizard NSIS báo Installation Complete; cài theo tài khoản người dùng, tạo đăng ký AI-IMS 0.1.0, uninstaller và shortcut.
- Đã cài lại thành công bản sửa biểu đồ và mở executable trong AppData/Local/AI-IMS. File đã cài khớp từng byte với bản build sau khi chuẩn hóa đúng ba byte marker Tauri `NSS`/`UNK`; không bỏ qua khác biệt khác.
- SHA256 installer cuối: `{provenance['installer_sha256']}`.
- SHA256 executable đã cài: `{provenance['installed_sha256']}`.
- Bằng chứng: `installation.json`, `installer-complete.jpg`, `installation-after-fix.json`, `binary-provenance-after-fix.json` trong artifacts/test-results/native-installed.

## Nhập/xuất trên app native

SKU riêng: **{fixture['sku']}**, kho WH001. Chuẩn bị một danh mục/sản phẩm qua API; cả bốn phiếu kho đều lập bằng UI native. Đối chiếu bằng psql chỉ đọc; không cập nhật tồn trực tiếp.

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
'''
(ROOT / 'docs/testing/NATIVE_INSTALL_REPORT.md').write_text(report, encoding='utf-8')
print(json.dumps({'status': 'PASS', 'installed': True, 'native_documents': 4, 'ledger': [100, -37, -63], 'final_quantity': 0, 'frontend_tests': 11, 'report': 'docs/testing/NATIVE_INSTALL_REPORT.md'}))
