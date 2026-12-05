"""Read-only report benchmark and ledger reconciliation on the local demo."""
import concurrent.futures
import json
import math
from pathlib import Path
import statistics
import subprocess
import time
import urllib.request

ROOT = Path(__file__).resolve().parents[1]
config = dict(line.split('=', 1) for line in (ROOT / '.env').read_text().splitlines() if '=' in line)
assert config['APP_ENV'] == 'demo' and config['POSTGRES_DB'] == 'ai_ims_demo_v2'
base = 'http://127.0.0.1:8080/api/v1'
req = urllib.request.Request(base + '/auth/login', data=json.dumps({'username': 'admin', 'password': config['SEED_PASSWORD']}).encode(), headers={'Content-Type': 'application/json'})
with urllib.request.urlopen(req, timeout=15) as response:
    token = json.load(response)['token']


def sql(query):
    return json.loads(subprocess.check_output(['docker', 'exec', 'ai-ims-postgres-1', 'psql', '-U', 'ai_ims_migrator', '-d', 'ai_ims_demo_v2', '-At', '-v', 'ON_ERROR_STOP=1', '-c', query], text=True, encoding='utf-8'))


def call(path):
    started = time.perf_counter()
    with urllib.request.urlopen(urllib.request.Request(base + path, headers={'Authorization': 'Bearer ' + token}), timeout=15) as response:
        result = json.load(response)
    return (time.perf_counter() - started) * 1000, result


dataset = sql("SELECT jsonb_build_object('products',(SELECT count(*) FROM products),'documents',(SELECT count(*) FROM stock_transactions),'items',(SELECT count(*) FROM stock_transaction_items),'ledger',(SELECT count(*) FROM stock_movements),'ledger_mismatches',(SELECT count(*) FROM inventory i WHERE quantity<>(SELECT coalesce(sum(quantity_delta),0) FROM stock_movements m WHERE m.product_id=i.product_id AND m.warehouse_id=i.warehouse_id)))")
assert dataset == {'products': 500, 'documents': 5000, 'items': 25000, 'ledger': 25000, 'ledger_mismatches': 0}, dataset
top = call('/reports')[1]['top_outbound']
assert len({row['quantity'] for row in top}) > 5, top
measurements = []
for path, workers, limit in [('/products?page_size=50', 1, 1000), ('/reports?granularity=day', 1, 2000), ('/reports?granularity=month&start=2025-11-01&end=2026-11-30', 8, 2000)]:
    for _ in range(5):
        call(path)
    with concurrent.futures.ThreadPoolExecutor(max_workers=workers) as executor:
        values = sorted(executor.map(lambda _: call(path)[0], range(80)))
    result = {'path': path, 'concurrency': workers, 'requests': 80, 'p50_ms': statistics.median(values), 'p95_ms': values[math.ceil(len(values) * .95) - 1], 'target_ms': limit, 'errors': 0}
    measurements.append(result)
    assert result['p95_ms'] < limit, result
evidence = {'status': 'PASS', 'dataset': dataset, 'top_outbound': top, 'measurements': measurements, 'sessions': 1, 'note': '8 concurrent requests share one authorized session; read-only query benchmark, no AI or posting benchmark in this run.'}
(ROOT / 'artifacts/test-results/report-benchmark.json').write_text(json.dumps(evidence, ensure_ascii=False, indent=2), encoding='utf-8')
print(json.dumps(evidence, ensure_ascii=True))
