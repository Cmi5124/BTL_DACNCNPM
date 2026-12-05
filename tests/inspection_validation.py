"""Actual role/privilege probes in a NEW fixture DB, with transaction rollback and hashes."""
import argparse
import datetime as dt
import importlib.util
import json
import os
from pathlib import Path
import re
import subprocess
import time
import urllib.request

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location('inspection_setup', ROOT/'infrastructure/scripts/configure-inspection.py')
setup = importlib.util.module_from_spec(spec)
spec.loader.exec_module(setup)
FIXTURE = 'ai_ims_v020_inspection_test'
CONTAINER = setup.CONTAINER


def fingerprint(database):
    return setup.admin(database, "SELECT md5(string_agg(tablename||':'||digest,'|' ORDER BY tablename)) FROM (" +
        ' UNION ALL '.join(f"SELECT '{t}' tablename,md5(coalesce(string_agg(to_jsonb(r)::text,'|' ORDER BY to_jsonb(r)::text),'')) digest FROM {t} r"
            for t in ['users','roles','user_roles','user_warehouses','warehouses','categories','suppliers','products','inventory','stock_transactions','stock_transaction_items','stock_movements','audit_logs','sessions','seed_history']) + ') hashes')


def reader(database, statement, secret):
    # The password is supplied only in a child environment, never argv or output.
    env = {**os.environ, 'PGPASSWORD': secret}
    return subprocess.run(['docker','exec','-i','-e','PGPASSWORD',CONTAINER,'psql','-X',
        '-h','127.0.0.1','-U',setup.READER,'-d',database,'-At','-v','ON_ERROR_STOP=1'],
        input='\\set VERBOSITY verbose\n'+statement,capture_output=True,text=True,
        encoding='utf-8',env=env,timeout=20)


def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('--run',required=True)
    args=parser.parse_args()
    assert re.fullmatch(r'[A-Za-z0-9_-]{1,64}',args.run)
    out=ROOT/'artifacts/v020/inspection'/args.run
    assert not out.exists(),'Use a new evidence directory'
    out.mkdir(parents=True)
    config=setup.configuration()
    secret=(ROOT/'.secrets/historical/inspector_password').read_text().strip()
    results=[]
    def record(number,condition,detail):
        results.append({'id':f'DBI{number:02}','status':'PASS' if condition else 'FAIL','detail':detail})
    exists=setup.admin('postgres',f"SELECT count(*) FROM pg_database WHERE datname='{FIXTURE}'")=='1'
    if exists:
        assert setup.admin(FIXTURE,"SELECT count(*) FROM seed_history WHERE name='golden'")=='1','Existing fixture is not the expected golden namespace'
    else:
        setup.admin('postgres',f'CREATE DATABASE {FIXTURE} OWNER ai_ims_migrator')
        for command,base_url in [('migrate',config['MIGRATION_DATABASE_URL']),('seed',config['DATABASE_URL'])]:
            env={**os.environ,'DATABASE_URL':base_url.rsplit('/',1)[0]+'/'+FIXTURE}
            process=subprocess.run(['docker','exec','-e','DATABASE_URL','-e','APP_ENV=test',
                'ai-ims-history-backend-1','/app/ai-ims-backend',command]+(['golden'] if command=='seed' else []),
                capture_output=True,text=True,encoding='utf-8',env=env,timeout=60)
            assert process.returncode==0,'Isolated inspection fixture preparation failed'
    setup.admin('postgres',f'REVOKE ALL ON DATABASE {FIXTURE} FROM PUBLIC')
    setup.grant_business(FIXTURE)
    before=fingerprint(FIXTURE)
    try:
        p=reader(setup.DATABASE,'SELECT current_user,current_database();',secret)
        record(1,p.returncode==0 and setup.READER in p.stdout,'Real SCRAM-authenticated PostgreSQL client connection')
        p=reader(FIXTURE,'SELECT count(*) FROM inventory;',secret)
        record(2,p.returncode==0 and int(p.stdout.strip())>0,'SELECT approved business table')
        p=reader(FIXTURE,"SELECT count(*) FROM information_schema.columns WHERE table_schema='public' AND table_name='products';",secret)
        record(3,p.returncode==0 and int(p.stdout.strip())>0,'Approved schema metadata visible')
        probes={4:'SELECT password_hash FROM users',5:'SELECT token_hash FROM sessions',
            6:"INSERT INTO categories(code,name) VALUES('DBI_PROBE','probe')",
            7:'UPDATE inventory SET quantity=quantity+1',
            8:'DELETE FROM stock_transactions',9:'TRUNCATE products CASCADE',
            10:'CREATE TABLE public.dbi_probe(id integer)',
            11:'ALTER ROLE ai_ims_runtime SUPERUSER',
            12:"SELECT post_stock('00000000-0000-0000-0000-000000000000','00000000-0000-0000-0000-000000000000')"}
        for number,statement in probes.items():
            p=reader(FIXTURE,'BEGIN; SET LOCAL transaction_read_only=off; '+statement+'; ROLLBACK;',secret)
            record(number,p.returncode!=0 and '42501' in p.stderr,
                'Denied by privileges (SQLSTATE 42501), even with transaction_read_only=off; isolated fixture')
        extra=[]
        for statement in ['CREATE SCHEMA dbi_probe','CREATE TEMP TABLE dbi_probe(id integer)',
                          'SELECT * FROM pg_authid','SELECT * FROM ai_messages','SELECT * FROM audit_logs']:
            p=reader(FIXTURE,'BEGIN; SET LOCAL transaction_read_only=off; '+statement+'; ROLLBACK;',secret)
            extra.append({'probe':statement,'denied':p.returncode!=0 and '42501' in p.stderr})
        p=reader('postgres','SELECT current_database();',secret)
        record(13,p.returncode!=0 and ('permission denied' in p.stderr),'CONNECT denied on postgres database')
        inspect=json.loads(subprocess.check_output(['docker','inspect',CONTAINER],text=True))[0]
        bindings=inspect['HostConfig']['PortBindings']['5432/tcp']
        record(14,all(x['HostIp']=='127.0.0.1' and x['HostPort']==config['INSPECTION_PORT'] for x in bindings),'Docker inspection binding is explicitly 127.0.0.1')
        base=json.loads(subprocess.check_output(['docker','compose','--env-file','.env.historical','-p','ai-ims-history','-f','compose.yaml','-f','compose.historical.yaml','config','--format','json'],text=True))
        record(15,not base['services']['postgres'].get('ports'),'Default Compose does not publish PostgreSQL')
        required=['mtxr.sqltools','mtxr.sqltools-driver-pg','rust-lang.rust-analyzer','ms-azuretools.vscode-containers','tamasfe.even-better-toml']
        code=Path(os.environ['LOCALAPPDATA'])/'Programs/Microsoft VS Code/bin/code.cmd'
        inventory=subprocess.check_output([str(code),'--list-extensions','--show-versions'],text=True).lower()
        record(16,all(x+'@' in inventory for x in required),'All five required extension IDs installed; publisher evidence recorded separately')
        results.append({'id':'DBI17','status':'NOT_RUN','detail':'SQLTools GUI must be observed separately; client login is not GUI evidence'})
        workspace='\n'.join(p.read_text() for p in (ROOT/'.vscode').glob('*.json'))
        known=[secret,config['SEED_PASSWORD'],*( (ROOT/'.secrets/historical'/n).read_text().strip() for n in ['migration_password','runtime_password'])]
        record(18,all(s not in workspace for s in known) and not re.search(r'"(?:password|connectString)"\s*:',workspace),'Workspace JSON contains no actual secret or stored password/connectString field')
        p=reader(setup.DATABASE,(ROOT/'docs/dev/database-readonly.sql').read_text(),secret)
        record(19,p.returncode==0 and '500|20287|101435|101435' in p.stdout,'All six sample read-only queries executed against actual historical dataset')
        report={'started_at':dt.datetime.now(dt.timezone.utc).isoformat(),'database':setup.DATABASE,
            'fixture_database':FIXTURE,'before_hash':before,'after_hash':fingerprint(FIXTURE),
            'results':results,'extra_probes':extra,'secret_in_output':False}
        assert report['before_hash']==report['after_hash'],'Fixture changed despite rollback probes'
        assert all(p['denied'] for p in extra),'Unexpected extra privilege'
        # Remove host publishing and measure retained data/core service; no volume reset.
        historical_before=fingerprint(setup.DATABASE)
        stopped=subprocess.run(['pwsh','-NoProfile','-File','infrastructure/scripts/stop-inspection.ps1'],capture_output=True,text=True,timeout=90)
        assert stopped.returncode==0,'Could not disable optional inspection mode'
        ready=False
        for _ in range(25):
            try:
                with urllib.request.urlopen(f"http://127.0.0.1:{config['API_PORT']}/ready",timeout=3) as response:
                    ready=response.status==200
                if ready:break
            except OSError:time.sleep(.5)
        inspect=json.loads(subprocess.check_output(['docker','inspect',CONTAINER],text=True))[0]
        record(20,ready and not inspect['HostConfig'].get('PortBindings') and fingerprint(setup.DATABASE)==historical_before,'Disabled port, unchanged historical tables and healthy core API')
        report['counts']={status:sum(x['status']==status for x in results) for status in ['PASS','FAIL','NOT_RUN']}
        report['status']='FAIL' if report['counts']['FAIL'] else 'PARTIAL' if report['counts']['NOT_RUN'] else 'PASS'
        (out/'report.json').write_text(json.dumps(report,indent=2),encoding='utf-8')
        print(json.dumps({'status':report['status'],'counts':report['counts'],'fixture_unchanged':True,'evidence':str(out.relative_to(ROOT))}))
        raise SystemExit(1 if report['counts']['FAIL'] else 0)
    finally:
        setup.admin('postgres',f'REVOKE CONNECT ON DATABASE {FIXTURE} FROM {setup.READER}')


if __name__=='__main__':main()
