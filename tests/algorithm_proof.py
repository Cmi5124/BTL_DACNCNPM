"""Independent Decimal oracle + direct PostgreSQL ledger versus the running API.

Only creates new records in the explicitly isolated test namespace. Never updates
inventory directly and never deletes data. No production module is imported.
"""
from __future__ import annotations

import datetime as dt
from decimal import Decimal, ROUND_HALF_UP, getcontext
import hashlib
import json
from pathlib import Path
import secrets
import subprocess
import urllib.error
import urllib.parse
import urllib.request
import uuid

getcontext().prec = 60
ROOT = Path(__file__).resolve().parents[1]
CONFIG = dict(line.split('=', 1) for line in (ROOT / '.env.test').read_text().splitlines() if '=' in line)
assert CONFIG['APP_ENV'] == 'test' and CONFIG['POSTGRES_DB'] == 'ai_ims_test'
BASE = 'http://127.0.0.1:18080/api/v1'
TOKEN = ''
RUN = uuid.uuid4().hex[:12]
CHECKS = []
STEPS = []


def request(path, body=None, method=None, expected=200):
    req = urllib.request.Request(BASE + path, data=None if body is None else json.dumps(body).encode(),
                                 method=method or ('POST' if body is not None else 'GET'),
                                 headers={'Content-Type': 'application/json', **({'Authorization': 'Bearer ' + TOKEN} if TOKEN else {})})
    try:
        with urllib.request.urlopen(req, timeout=40) as response:
            code, result = response.status, json.load(response)
    except urllib.error.HTTPError as error:
        code, result = error.code, json.load(error)
    assert code == expected, (path, code, result)
    return result


def sql(query):
    result = subprocess.run(['docker', 'exec', 'ai-ims-test-postgres-1', 'psql', '-U', 'ai_ims_migrator',
                             '-d', 'ai_ims_test', '-At', '-v', 'ON_ERROR_STOP=1', '-c', query],
                            capture_output=True, text=True, check=True, encoding='utf-8')
    return json.loads(result.stdout)


def check(name, condition):
    assert condition, name
    CHECKS.append(name)


def main():
    global TOKEN
    TOKEN = request('/auth/login', {'username': 'admin', 'password': CONFIG['SEED_PASSWORD']})['token']
    category = request('/categories', {'code': 'PROOF-' + RUN, 'name': 'Algorithm proof ' + RUN})['id']
    product = request('/products', {'sku': 'PROOF-' + RUN, 'name': 'Independent arithmetic oracle',
                                   'category_id': category, 'purchase_price': '123.456789'})['id']
    warehouse = str(uuid.uuid5(uuid.NAMESPACE_OID, 'WH001'))
    query = urllib.parse.urlencode({'category_id': category, 'warehouse_id': warehouse,
                                   'start': '2026-11-01', 'end': '2026-11-30'})

    def report(group='day'):
        return request('/reports?' + query + '&granularity=' + group)

    def position():
        rows = report()['inventory']
        return rows[0] if rows else {'quantity': 0, 'average_cost': '0'}

    quantity, average = 0, Decimal(0)
    inbound, outbound = 0, 0

    def post(kind, amount, price='0', date='2026-11-15T10:30:00+07:00'):
        nonlocal quantity, average, inbound, outbound
        before = report()['metrics']
        doc = request('/transactions', {'warehouse_id': warehouse, 'kind': kind, 'notes': 'PROOF ' + RUN,
                                       'occurred_at': date, 'items': [{'product_id': product, 'quantity': amount, 'unit_cost': price}]})['id']
        check('draft leaves ledger metrics unchanged', report()['metrics']['current_quantity'] == before['current_quantity'])
        request('/transactions/' + doc + '/submit', {}, 'POST')
        check('pending leaves ledger metrics unchanged', report()['metrics']['current_quantity'] == before['current_quantity'])
        captured = Decimal(price) if kind == 'IN' else average
        if kind == 'IN':
            average = ((quantity * average + amount * Decimal(price)) / (quantity + amount)).quantize(Decimal('.000001'), rounding=ROUND_HALF_UP)
            quantity += amount
            inbound += amount
        else:
            quantity -= amount
            outbound += amount
        request('/transactions/' + doc + '/post', {}, 'POST')
        actual = position()
        check('quantity agrees with independent oracle', actual['quantity'] == quantity)
        check('weighted average agrees with independent Decimal oracle', Decimal(actual['average_cost']) == average)
        detail = request('/transactions/' + doc)
        check('outbound captures current weighted cost / inbound captures purchase cost', Decimal(detail['items'][0]['posted_unit_cost']) == captured)
        request('/transactions/' + doc + '/post', {}, 'POST')
        check('duplicate post is idempotent', position()['quantity'] == quantity)
        STEPS.append({'transaction_id': doc, 'kind': kind, 'quantity': amount, 'unit_cost': price,
                      'occurred_at': date, 'expected_balance': quantity, 'expected_average_cost': str(average),
                      'api_balance': actual['quantity'], 'api_average_cost': actual['average_cost'], 'captured_cost': str(captured)})

    # Deliberate half-way rounding, zero balance, new average after zero, maximum
    # allowed line quantity, then unpredictable mixed receipts/issues.
    post('IN', 1, '.000001')
    post('IN', 1, '0')
    check('half-up tie at seventh decimal', average == Decimal('.000001'))
    post('OUT', 2)
    post('IN', 1_000_000_000, '987654321.123456')
    post('OUT', 1_000_000_000)
    post('IN', 43, '123456.654321')
    for index in range(36):
        if index % 3 == 0 and quantity:
            post('OUT', secrets.randbelow(min(quantity, 150)) + 1)
        else:
            post('IN', secrets.randbelow(150) + 1, str(Decimal(secrets.randbelow(10**12)) / Decimal(10**6)))

    failed = request('/transactions', {'warehouse_id': warehouse, 'kind': 'OUT', 'notes': 'PROOF insufficient',
                                      'items': [{'product_id': product, 'quantity': quantity + 1, 'unit_cost': '0'}]})['id']
    request('/transactions/' + failed + '/submit', {}, 'POST')
    request('/transactions/' + failed + '/post', {}, 'POST', 409)
    check('insufficient stock leaves balance unchanged', position()['quantity'] == quantity)
    check('insufficient stock leaves document pending', request('/transactions/' + failed)['status'] == 'PENDING')
    request('/transactions/' + failed + '/cancel', {}, 'POST')

    # Independently exercise threshold equality and both sides, with no direct
    # stock mutation. Choose an outflow to reach a known boundary exactly.
    if quantity > 40:
        post('OUT', quantity - 40)
    elif quantity < 40:
        post('IN', 40 - quantity, '123')
    for minimum, maximum, expected in [(40, 120, 'NORMAL'), (41, 120, 'LOW_STOCK'), (0, 39, 'OVERSTOCK')]:
        target = max(minimum, min(120, maximum))
        request(f'/inventory/{warehouse}/{product}/thresholds', {'minimum_stock': minimum, 'target_stock': target, 'maximum_stock': maximum}, 'PUT')
        actual = position()
        check('threshold boundary ' + expected, actual['stock_status'] == expected)
        check('restock exact target minus balance only when low', actual['recommended_quantity'] == (target - 40 if expected == 'LOW_STOCK' else 0))
    request(f'/inventory/{warehouse}/{product}/thresholds', {'minimum_stock': 50, 'target_stock': 40, 'maximum_stock': 120}, 'PUT', 400)

    raw_query = f"SELECT coalesce(jsonb_agg(jsonb_build_object('transaction_id',transaction_id,'quantity_delta',quantity_delta,'unit_cost',unit_cost::text,'balance_after',balance_after,'occurred_at',occurred_at) ORDER BY created_at,id),'[]') FROM stock_movements WHERE product_id='{product}' AND warehouse_id='{warehouse}'"
    ledger = sql(raw_query)
    check('one immutable movement per successful document despite retries', len(ledger) == len(STEPS))
    by_id = {row['transaction_id']: row for row in ledger}
    for step in STEPS:
        raw = by_id[step['transaction_id']]
        check('direct SQL movement matches oracle and API', raw['quantity_delta'] == (step['quantity'] if step['kind'] == 'IN' else -step['quantity']) and raw['balance_after'] == step['expected_balance'] and Decimal(raw['unit_cost']) == Decimal(step['captured_cost']))
    direct_in = sum(max(0, row['quantity_delta']) for row in ledger)
    direct_out = sum(max(0, -row['quantity_delta']) for row in ledger)
    snapshots = {}
    for group in ['day', 'week', 'month', 'quarter', 'year']:
        actual = report(group)
        snapshots[group] = actual
        metrics = actual['metrics']
        check('SQL sum = oracle = report KPI ' + group, metrics['inbound'] == direct_in == inbound and metrics['outbound'] == direct_out == outbound and metrics['closing_stock'] == quantity == direct_in - direct_out)
        check('timeline buckets sum to KPI ' + group, sum(row['inbound'] for row in actual['timeline']) == inbound and sum(row['outbound'] for row in actual['timeline']) == outbound)
        check('product report sum agrees ' + group, sum(row['closing_stock'] for row in actual['product_report']) == quantity)
        check('valuation is quantity times oracle cost ' + group, Decimal(metrics['inventory_value']) == quantity * average)
    before = report()
    unpredictable = secrets.randbelow(73) + 17
    post('IN', unpredictable, '271828.182845', '2026-11-30T23:59:59+07:00')
    after = report()
    check('unpredictable late new posting changes report exactly', after['metrics']['inbound'] - before['metrics']['inbound'] == unpredictable and after['metrics']['closing_stock'] - before['metrics']['closing_stock'] == unpredictable)
    check('Vietnam end-of-day boundary included', after['timeline'][-1]['inbound'] == unpredictable)
    for bad in ['fortnight', "day'); DROP TABLE products; --"]:
        request('/reports?' + query + '&granularity=' + urllib.parse.quote(bad), expected=400)
    request('/reports?' + query, expected=200)
    TOKEN_ADMIN = TOKEN
    TOKEN = request('/auth/login', {'username': 'staff', 'password': CONFIG['SEED_PASSWORD']})['token']
    foreign = str(uuid.uuid5(uuid.NAMESPACE_OID, 'WH002'))
    request('/reports?warehouse_id=' + foreign, expected=403)
    TOKEN = ''
    request('/reports?' + query, expected=401)
    TOKEN = TOKEN_ADMIN
    sources = ['services/backend/migrations/0001_core.sql', 'services/backend/src/analytics.sql', 'services/backend/src/analytics.rs', 'apps/desktop/src/AnalyticsViews.tsx', 'apps/desktop/src/App.tsx']
    evidence = {'status': 'PASS', 'run_id': RUN, 'executed_at': dt.datetime.now(dt.timezone.utc).isoformat(), 'checks': len(CHECKS),
                'distinct_checks': sorted(set(CHECKS)), 'successful_documents': len(STEPS), 'scope': {'database': 'ai_ims_test', 'category_id': category, 'product_id': product, 'warehouse_id': warehouse},
                'oracle': 'Python Decimal precision 60, ROUND_HALF_UP 6 places; no production function imported',
                'steps': STEPS, 'direct_sql': {'query': raw_query, 'rows_before_final_post': ledger, 'inbound': direct_in, 'outbound': direct_out},
                'snapshots': snapshots, 'unpredictable_quantity': unpredictable, 'report_before': before, 'report_after': after,
                'source_sha256': {path: hashlib.sha256((ROOT / path).read_bytes()).hexdigest() for path in sources}}
    destination = ROOT / 'artifacts/test-results/algorithm-proof.json'
    destination.write_text(json.dumps(evidence, indent=2, ensure_ascii=False), encoding='utf-8')
    print(json.dumps({'status': 'PASS', 'checks': len(CHECKS), 'documents': len(STEPS), 'new_quantity': unpredictable, 'evidence': str(destination)}))


if __name__ == '__main__':
    main()
