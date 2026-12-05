"""Read-only, deterministic data fingerprints across desktop install lifecycle.

Only hashes/counts are saved. Authentication sessions are counted separately,
because logging in legitimately adds rows; every other public table is checked.
"""
import argparse
import datetime
import hashlib
import json
from pathlib import Path
import re
import subprocess
import urllib.request

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / 'artifacts/test-results/installer-lifecycle'
DATABASE = 'ai_ims_demo_v2'
parser = argparse.ArgumentParser()
parser.add_argument('stage')
parser.add_argument('--compare', default='baseline')
args = parser.parse_args()
for value in [args.stage, args.compare]:
    if not re.fullmatch(r'[A-Za-z0-9_-]+', value):
        parser.error('Stage must be a simple local filename.')
configuration = dict(line.split('=', 1) for line in (ROOT / '.env').read_text().splitlines() if '=' in line)
assert configuration['APP_ENV'] == 'demo' and configuration['POSTGRES_DB'] == DATABASE
OUT.mkdir(parents=True, exist_ok=True)
destination = OUT / (args.stage + '.json')
assert not destination.exists(), 'Do not overwrite previous lifecycle evidence; choose another stage.'


def sql(statement):
    result = subprocess.run(['docker', 'exec', 'ai-ims-postgres-1', 'psql', '-U', 'ai_ims_migrator', '-d', DATABASE, '-At', '-v', 'ON_ERROR_STOP=1', '-c', statement], capture_output=True, text=True, encoding='utf-8', check=True, timeout=40)
    return json.loads(result.stdout)


def digest_file(path):
    checksum = hashlib.sha256()
    with path.open('rb') as handle:
        for block in iter(lambda: handle.read(1024 * 1024), b''):
            checksum.update(block)
    return {'bytes': path.stat().st_size, 'sha256': checksum.hexdigest()}


names = sql("SELECT jsonb_agg(tablename ORDER BY tablename) FROM pg_tables WHERE schemaname='public'")
tables = {}
for name in names:
    assert re.fullmatch(r'[A-Za-z_][A-Za-z0-9_]*', name)
    if name == 'sessions':
        continue
    content = sql(f'SELECT coalesce(jsonb_agg(to_jsonb(t) ORDER BY to_jsonb(t)::text),\'[]\'::jsonb) FROM public."{name}" t')
    canonical = json.dumps(content, sort_keys=True, ensure_ascii=False, separators=(',', ':')).encode('utf-8')
    tables[name] = {'rows': len(content), 'sha256': hashlib.sha256(canonical).hexdigest()}
schema = sql("SELECT jsonb_build_object('columns',(SELECT jsonb_agg(to_jsonb(c) ORDER BY table_name,ordinal_position) FROM (SELECT table_name,column_name,ordinal_position,data_type,udt_name,is_nullable,column_default FROM information_schema.columns WHERE table_schema='public') c),'constraints',(SELECT jsonb_agg(jsonb_build_object('table',r.relname,'name',c.conname,'definition',pg_get_constraintdef(c.oid)) ORDER BY r.relname,c.conname) FROM pg_constraint c JOIN pg_class r ON r.oid=c.conrelid JOIN pg_namespace n ON n.oid=r.relnamespace WHERE n.nspname='public'))")
schema_hash = hashlib.sha256(json.dumps(schema, sort_keys=True, ensure_ascii=False).encode()).hexdigest()
protected = ['.env', '.env.test', '.secrets/migration_password', '.secrets/runtime_password', 'models/Qwen3.5-0.8B-Q4_0.gguf']
files = {relative: digest_file(ROOT / relative) for relative in protected}
with urllib.request.urlopen('http://127.0.0.1:8080/ready', timeout=10) as response:
    ready = response.status
session_count = sql('SELECT count(*) FROM sessions')
snapshot = {'stage': args.stage, 'executed_at': datetime.datetime.now(datetime.timezone.utc).isoformat(), 'database': DATABASE, 'tables': tables,
            'schema_sha256': schema_hash, 'protected_files': files, 'api_ready': ready, 'session_rows': session_count,
            'excluded_from_equality': ['sessions: expected to change when native login creates a new session'],
            'method': 'Read every row of every other public table, deterministic canonical JSON SHA256 plus row counts. No database mutation or raw business/credential dump.'}
if args.stage != args.compare:
    before = json.loads((OUT / (args.compare + '.json')).read_text(encoding='utf-8'))
    changed = [name for name in sorted(set(before['tables']) | set(tables)) if before['tables'].get(name) != tables.get(name)]
    snapshot['comparison'] = {'baseline': args.compare, 'changed_tables': changed, 'schema_unchanged': before['schema_sha256'] == schema_hash,
                              'protected_files_unchanged': before['protected_files'] == files, 'data_unchanged': not changed}
    snapshot['status'] = 'PASS' if not changed and before['schema_sha256'] == schema_hash and before['protected_files'] == files and ready == 200 else 'FAIL'
else:
    snapshot['status'] = 'BASELINE'
destination.write_text(json.dumps(snapshot, ensure_ascii=False, indent=2), encoding='utf-8')
print(json.dumps({'stage': args.stage, 'status': snapshot['status'], 'tables_checked': len(tables), 'rows_checked': sum(row['rows'] for row in tables.values()), 'session_rows': session_count, 'comparison': snapshot.get('comparison')}))
raise SystemExit(0 if snapshot['status'] in ['BASELINE', 'PASS'] else 1)
