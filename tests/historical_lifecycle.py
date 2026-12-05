"""Controlled real-seed lifecycle checks; no reset or old database mutation."""
import argparse
import datetime as dt
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import time

ROOT = Path(__file__).resolve().parents[1]
CONTAINER = 'ai-ims-history-postgres-1'
PRIMARY = 'ai_ims_demo_v3'
REPRO = 'ai_ims_v020_historical_repro'
COMPOSE = ['docker','compose','--env-file','.env.historical','-p','ai-ims-history','-f','compose.yaml','-f','compose.historical.yaml']


def sql(database, statement):
    assert database in [PRIMARY,REPRO,'postgres']
    result = subprocess.run(['docker','exec',CONTAINER,'psql','-U','ai_ims_migrator','-d',database,'-At','-v','ON_ERROR_STOP=1','-c',statement],capture_output=True,text=True,encoding='utf-8',check=True,timeout=90)
    return result.stdout.strip()


def snapshot(database):
    tables = json.loads(sql(database,"SELECT json_agg(tablename ORDER BY tablename) FROM pg_tables WHERE schemaname='public'"))
    result = {}
    for table in tables:
        assert re.fullmatch(r'[A-Za-z_][A-Za-z0-9_]*',table)
        result[table] = json.loads(sql(database,'SELECT json_build_object(\'rows\',count(*),\'md5\',md5(coalesce(string_agg(to_jsonb(t)::text,\'|\' ORDER BY to_jsonb(t)::text),\'\'))) FROM public."'+table+'" t'))
    raw = json.dumps(result,sort_keys=True,separators=(',',':')).encode()
    return {'sha256':hashlib.sha256(raw).hexdigest(),'tables':result}


def counts(database):
    return json.loads(sql(database,"SELECT json_build_object('users',(SELECT count(*) FROM users),'documents',(SELECT count(*) FROM stock_transactions),'items',(SELECT count(*) FROM stock_transaction_items),'movements',(SELECT count(*) FROM stock_movements),'seed_markers',(SELECT count(*) FROM seed_history))"))


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('stage',choices=['idempotence','reproduction'])
    parser.add_argument('--run',required=True)
    parser.add_argument('--baseline-manifest',type=Path)
    args = parser.parse_args()
    assert re.fullmatch(r'[A-Za-z0-9_-]{1,64}',args.run)
    out = ROOT/'artifacts/v020/historical-lifecycle'/args.run
    assert not out.exists(),'Choose a new evidence directory; no evidence overwritten'
    out.mkdir(parents=True)
    config = dict(line.split('=',1) for line in (ROOT/'.env.historical').read_text().splitlines() if '=' in line and not line.startswith('#'))
    assert config['APP_ENV']=='demo' and config['POSTGRES_DB']==PRIMARY
    label = subprocess.check_output(['docker','inspect',CONTAINER,'--format','{{index .Config.Labels "com.docker.compose.project"}}'],text=True).strip()
    assert label=='ai-ims-history'
    if args.stage=='idempotence':
        assert args.baseline_manifest,'Supply an independently verified primary business hash'
        manifest=json.loads(args.baseline_manifest.read_text(encoding='utf-8'))
        assert manifest['database']==PRIMARY
        before=snapshot(PRIMARY)
        result=subprocess.run(['docker','exec','ai-ims-history-backend-1','/app/ai-ims-backend','seed','historical'],capture_output=True,text=True,encoding='utf-8',timeout=60)
        (out/'command.log').write_text(result.stdout+result.stderr,encoding='utf-8')
        after=snapshot(PRIMARY)
        evidence={'database':PRIMARY,'command':['docker','exec','ai-ims-history-backend-1','/app/ai-ims-backend','seed','historical'],'exit_code':result.returncode,'before_hash':before['sha256'],'after_hash':after['sha256'],'business_hash_verified_before':manifest['deterministic_content_hash'],'before':before,'after':after,'status':'PASS' if result.returncode==0 and before==after else 'FAIL'}
        (out/'idempotence.json').write_text(json.dumps(evidence,indent=2),encoding='utf-8')
        print(json.dumps({k:evidence[k] for k in ['database','exit_code','before_hash','after_hash','status']}))
        raise SystemExit(0 if evidence['status']=='PASS' else 1)
    assert sql('postgres',"SELECT count(*) FROM pg_database WHERE datname='ai_ims_v020_historical_repro'")=='0','Reproduction database already exists; inspect instead of overwriting it'
    subprocess.run(['docker','exec',CONTAINER,'createdb','-U','ai_ims_migrator','-O','ai_ims_migrator',REPRO],check=True,capture_output=True)
    migration_env={**os.environ,'DATABASE_URL':config['MIGRATION_DATABASE_URL'].rsplit('/',1)[0]+'/'+REPRO}
    migrated=subprocess.run(COMPOSE+['run','--rm','--no-deps','-e','DATABASE_URL','migrate'],capture_output=True,text=True,encoding='utf-8',env=migration_env,timeout=120)
    (out/'migrate.log').write_text(migrated.stdout+migrated.stderr,encoding='utf-8')
    assert migrated.returncode==0,'New reproduction migration failed'
    empty={'users':0,'documents':0,'items':0,'movements':0,'seed_markers':0}
    assert counts(REPRO)==empty
    # A fixture-only constraint fails AFTER master records have been inserted
    # inside the seed transaction. No data or schema in PRIMARY is touched.
    sql(REPRO,"ALTER TABLE stock_transactions ADD CONSTRAINT historical_failure_probe CHECK (code NOT LIKE 'HIST-V3-OPEN%')")
    runtime_env={**os.environ,'DATABASE_URL':config['DATABASE_URL'].rsplit('/',1)[0]+'/'+REPRO}
    command=COMPOSE+['run','--rm','--no-deps','-e','DATABASE_URL','backend','seed','historical']
    failed=subprocess.run(command,capture_output=True,text=True,encoding='utf-8',env=runtime_env,timeout=240)
    (out/'expected-failure.log').write_text(failed.stdout+failed.stderr,encoding='utf-8')
    after=counts(REPRO)
    failure={'database':REPRO,'command':command,'exit_code':failed.returncode,'before_counts':empty,'after_counts':after,'failure_injection':'Test-only CHECK rejects the first opening document after in-transaction master inserts.','status':'PASS' if failed.returncode!=0 and after==empty else 'FAIL'}
    (out/'failure-rollback.json').write_text(json.dumps(failure,indent=2),encoding='utf-8')
    assert failure['status']=='PASS','Seed did not roll back completely; no cleanup or reseed attempted'
    sql(REPRO,'ALTER TABLE stock_transactions DROP CONSTRAINT historical_failure_probe')
    began=dt.datetime.now(dt.timezone.utc);timer=time.perf_counter()
    result=subprocess.run(command,capture_output=True,text=True,encoding='utf-8',env=runtime_env,timeout=900)
    (out/'reproduction-seed.log').write_text(result.stdout+result.stderr,encoding='utf-8')
    evidence={'database':REPRO,'command':command,'started_at':began.isoformat(),'completed_at':dt.datetime.now(dt.timezone.utc).isoformat(),'duration_seconds':time.perf_counter()-timer,'exit_code':result.returncode,'actual_counts':counts(REPRO),'status':'PASS' if result.returncode==0 else 'FAIL','independent_content_comparison':'NOT_RUN'}
    (out/'reproduction.json').write_text(json.dumps(evidence,indent=2),encoding='utf-8')
    canonical=ROOT/'artifacts/v020/historical-seed-repro.json'
    assert not canonical.exists()
    canonical.write_text(json.dumps(evidence,indent=2),encoding='utf-8')
    print(json.dumps(evidence,indent=2))
    raise SystemExit(result.returncode)


if __name__=='__main__':
    main()
