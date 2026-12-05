"""Measure core queries that actually overlap a real local inference request."""
import concurrent.futures
import json
import math
from pathlib import Path
import statistics
import threading
import time
import urllib.request

ROOT = Path(__file__).resolve().parents[1]
config = dict(line.split('=', 1) for line in (ROOT / '.env.test').read_text().splitlines() if '=' in line)
assert config['APP_ENV'] == 'test' and config['POSTGRES_DB'] == 'ai_ims_test'
BASE = 'http://127.0.0.1:18081/api/v1'
token = ''


def call(path, body=None):
    request = urllib.request.Request(BASE + path, data=None if body is None else json.dumps(body).encode(),
                                     headers={'Content-Type': 'application/json', **({'Authorization': 'Bearer ' + token} if token else {})})
    start = time.perf_counter()
    with urllib.request.urlopen(request, timeout=40) as response:
        data = json.load(response)
    return start, time.perf_counter(), data


token = call('/auth/login', {'username': 'admin', 'password': config['SEED_PASSWORD']})[2]['token']
# Warm up before launching inference so warm-up cannot consume the entire model
# duration and accidentally turn a concurrency check into a sequential check.
for _ in range(5):
    call('/analytics')
started = threading.Event()


def ai():
    started.set()
    return call('/ai/query', {'query': 'Tổng số hàng đang tồn kho?'})


with concurrent.futures.ThreadPoolExecutor(max_workers=1) as model:
    inference = model.submit(ai)
    assert started.wait(5)
    with concurrent.futures.ThreadPoolExecutor(max_workers=8) as readers:
        queries = list(readers.map(lambda _: call('/analytics'), range(40)))
    ai_start, ai_end, answer = inference.result()
assert answer['model_status'] == 'validated', answer['model_status']
assert answer['inference_ms'] > 0
overlap = [(start, end) for start, end, _ in queries if start < ai_end and end > ai_start]
assert len(overlap) >= 8, 'No meaningful measured overlap with model request'
latencies = sorted((end - start) * 1000 for start, end in overlap)
p95 = latencies[math.ceil(len(latencies) * .95) - 1]
assert p95 < 2000, p95
result = {'id': 'PERF06', 'status': 'PASS', 'requests': len(queries), 'overlapping_requests': len(overlap), 'concurrency': 8,
          'p50_ms': statistics.median(latencies), 'p95_ms': p95, 'error_rate': 0,
          'ai_request_ms': (ai_end - ai_start) * 1000, 'inference_ms': answer['inference_ms'], 'model_status': answer['model_status'],
          'ai_interval_monotonic': [ai_start, ai_end], 'query_intervals_monotonic': [[start, end] for start, end, _ in queries],
          'method': 'Warm-up completed before inference. Every reported latency belongs to an HTTP query overlapping the real AI request interval; no mock runtime.'}
(ROOT / 'artifacts/test-results/inference-overlap.json').write_text(json.dumps(result, indent=2), encoding='utf-8')
print(json.dumps({key: value for key, value in result.items() if not key.endswith('monotonic')}))
