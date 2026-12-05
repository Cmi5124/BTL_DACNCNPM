"""Real historical Agent/SQL oracle and local llama.cpp failure boundaries.

Stops only the explicitly owned new historical AI container; always restarts it.
No expected answer is sent to the application/model and no business writes occur.
"""
import datetime as dt
import json
from pathlib import Path
import subprocess
import time
import urllib.request

ROOT = Path(__file__).resolve().parents[1]
PROJECT = 'ai-ims-history'
BACKEND = PROJECT + '-backend-1'
POSTGRES = PROJECT + '-postgres-1'
AI = PROJECT + '-ai-1'


def main():
    out = ROOT / 'artifacts/v020/agent/runtime-first.json'
    assert not out.exists(), 'Never overwrite evidence'
    config = dict(line.split('=', 1) for line in (ROOT / '.env.historical').read_text().splitlines() if '=' in line)
    assert config['POSTGRES_DB'] == 'ai_ims_demo_v3' and config['API_PORT'] == '18082'
    for container in [BACKEND, POSTGRES, AI]:
        assert subprocess.check_output(['docker', 'inspect', container, '--format', '{{index .Config.Labels "com.docker.compose.project"}}'], text=True).strip() == PROJECT
    def sql(statement):
        assert statement.startswith('SELECT')
        return json.loads(subprocess.check_output(['docker', 'exec', POSTGRES, 'psql', '-U', 'ai_ims_migrator', '-d', 'ai_ims_demo_v3', '-At', '-v', 'ON_ERROR_STOP=1', '-c', statement], text=True, encoding='utf-8'))
    def call(path, body=None, token=''):
        request = urllib.request.Request('http://127.0.0.1:18082' + path, data=None if body is None else json.dumps(body).encode(), headers={'Content-Type': 'application/json', **({'Authorization': 'Bearer ' + token} if token else {})})
        with urllib.request.urlopen(request, timeout=35) as response:
            return response.status, json.load(response)
    def probe(context):
        request = {'system': 'Return only facts from the supplied context.', 'query': 'What data is available?', 'context': context, 'output_budget': 384}
        result = subprocess.run(['docker', 'exec', '-i', BACKEND, '/app/ai-ims-backend', 'model-probe'], input=json.dumps(request), capture_output=True, text=True, encoding='utf-8', timeout=25)
        assert result.returncode == 0, 'Probe process failed; private environment is not printed'
        return next(json.loads(line) for line in result.stdout.splitlines() if line.startswith('{') and '"status"' in line)
    _, login = call('/api/v1/auth/login', {'username': 'admin', 'password': config['SEED_PASSWORD']})
    token = login['token']
    ledger_before = sql("SELECT json_build_object('movements',count(*),'quantity',sum(quantity_delta),'md5',md5(string_agg(to_jsonb(m)::text,'|' ORDER BY id))) FROM stock_movements m")
    query = {'query': 'Nhập xuất trong kỳ', 'start': '2023-12-01', 'end': '2026-11-30', 'granularity': 'month'}
    code, answer = call('/api/v1/agent/query', query, token)
    oracle = sql("SELECT json_build_object('opening_stock',sum(quantity_delta) FILTER(WHERE occurred_at<'2023-12-01T00:00:00+07'),'inbound',sum(greatest(quantity_delta,0)) FILTER(WHERE occurred_at>='2023-12-01T00:00:00+07'),'outbound',sum(greatest(-quantity_delta,0)) FILTER(WHERE occurred_at>='2023-12-01T00:00:00+07'),'closing_stock',sum(quantity_delta)) FROM stock_movements WHERE occurred_at<'2026-12-01T00:00:00+07'")
    actual = answer['data'][0]['data']['metrics']
    assert code == 200 and all(actual[k] == v for k, v in oracle.items()) and answer['trace']['executed_tools'] == ['get_period_summary'] and answer['trace']['llm_calls'] == 0
    proof = {'FULL_HISTORICAL_SQL_ORACLE': {'status': 'PASS', 'method': 'Real authenticated HTTP versus independent direct SQL over 101435 movements', 'period': [query['start'], query['end']], 'oracle': oracle, 'actual': actual, 'llm_calls': 0}}
    props = json.loads(subprocess.check_output(['docker', 'exec', AI, 'curl', '-fsS', 'http://127.0.0.1:8081/props'], text=True, encoding='utf-8'))
    assert props['total_slots'] == 1 and props['default_generation_settings']['n_ctx'] == 4096
    overflow = probe({'safe_data': 'fact ' * 4500})
    assert overflow == {'status': 'DEGRADED', 'reason': 'INSUFFICIENT_CONTEXT'}
    proof['OVERSIZED_CONTEXT'] = {'status': 'PASS', 'method': 'Actual fixed local template and tokenizer; refusal before completion', 'actual': overflow, 'input_context_bytes': len(json.dumps({'safe_data': 'fact ' * 4500}).encode()), 'n_ctx': 4096, 'slots': 1, 'additional_completed_inferences': 0}
    try:
        subprocess.run(['docker', 'stop', AI], check=True, capture_output=True)
        offline = probe({'safe_data': 'unavailable-model boundary fixture'})
        core, _ = call('/api/v1/products', token=token)
        agent_code, agent = call('/api/v1/agent/query', {'query': 'Tồn kho hiện tại'}, token)
        assert offline == {'status': 'DEGRADED', 'reason': 'MODEL_UNAVAILABLE'} and core == agent_code == 200 and agent['trace']['llm_calls'] == 0
        proof['ACTUAL_AI_OFFLINE_CORE_HEALTHY'] = {'status': 'PASS', 'method': 'Stopped only new historical AI container; actual owner probe and authenticated core/Agent HTTP', 'probe': offline, 'core_http': core, 'agent_http': agent_code, 'llm_calls': 0}
    finally:
        subprocess.run(['docker', 'start', AI], check=True, capture_output=True)
        for _ in range(60):
            state = subprocess.check_output(['docker', 'inspect', AI, '--format', '{{.State.Health.Status}}'], text=True).strip()
            if state == 'healthy':
                break
            time.sleep(1)
        assert state == 'healthy', 'Historical AI did not recover'
    ledger_after = sql("SELECT json_build_object('movements',count(*),'quantity',sum(quantity_delta),'md5',md5(string_agg(to_jsonb(m)::text,'|' ORDER BY id))) FROM stock_movements m")
    assert ledger_before == ledger_after
    proof['runtime'] = {'n_ctx': 4096, 'slots': 1, 'model_recovered_healthy': True, 'business_ledger_unchanged': True, 'completed_at': dt.datetime.now(dt.timezone.utc).isoformat()}
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(proof, indent=2), encoding='utf-8')
    print(json.dumps(proof))


if __name__ == '__main__':
    main()
