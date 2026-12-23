"""Read-only soak or recovery + concurrent approval on disposable TechSupply test clones."""
import argparse
import concurrent.futures as cf
import hashlib
import json
import math
import os
from pathlib import Path
import secrets
import subprocess
import threading
import time
from datetime import datetime, timezone
from http.client import HTTPConnection
from urllib.error import HTTPError
from urllib.request import Request, build_opener, ProxyHandler
from uuid import UUID

ROOT = Path(__file__).resolve().parents[2]
DB = 'ai_ims_test_consumer_47'
SOURCE = 'ai-ims-test-postgres-1'
MIG = 'ai_ims_migrator'
NETWORK = 'ai-ims-test_test_access'
BASE = 'ai-ims-test-47-' + secrets.token_hex(5)
OUT = ROOT / 'artifacts/consumer-47-qa' / BASE
KEY = secrets.token_hex(24)
CONTAINERS = {}
SERVER = {}
TABLES = ['inventory', 'inventory_locations', 'stock_transactions', 'stock_transaction_items',
          'stock_movements', 'location_movements', 'warehouse_locations', 'products',
          'transaction_item_allocations', 'warehouses', 'product_storage_profiles']
T0 = time.monotonic()


def stamp():
    return datetime.now(timezone.utc).isoformat(timespec='milliseconds')


def log(event, **extra):
    record = dict(at=stamp(), elapsed=round(time.monotonic()-T0, 3), event=event, **extra)
    line = json.dumps(record, ensure_ascii=False)
    with (OUT / 'run.jsonl').open('a', encoding='utf8') as file:
        file.write(line+'\n')
    print(line, flush=True)


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def docker(*args, data=None, env=None, binary=False, timeout=60):
    proc = subprocess.run(['docker', *args], input=data, capture_output=True,
                          env=env, timeout=timeout)
    if proc.returncode:
        reason = proc.stderr.decode(errors='replace').replace(KEY, '[redacted]')
        raise RuntimeError('docker ' + args[0] + ' ' + reason[:450])
    return proc.stdout if binary else proc.stdout.decode().strip()


def info(name, prop):
    return docker('inspect', name, '--format', '{{'+prop+'}}')


def owned(name):
    require(name.startswith(BASE+'-') and name in CONTAINERS and
            info(name, '.Id') == CONTAINERS[name] and
            info(name, 'index .Config.Labels "techsupply.qa"') == BASE,
            'Refusing to modify non-test service')


def start(name, args, env):
    require(name.startswith(BASE+'-') and name not in CONTAINERS, 'Invalid test target')
    cid = docker('run', '-d', '--rm', '--name', name, '--network', NETWORK,
                 '--label', 'techsupply.qa='+BASE, *args, env=dict(os.environ, **env))
    CONTAINERS[name] = cid
    owned(name)


def stop(name):
    owned(name)
    docker('stop', '--time', '12', CONTAINERS[name], timeout=30)
    del CONTAINERS[name]


def sql(name, statement):
    if name != SOURCE:
        owned(name)
    else:
        require(statement.startswith('SELECT '), 'Source must be read-only')
    return docker('exec', '-i', name, 'psql', '-X', '-qAt', '-v', 'ON_ERROR_STOP=1',
                  '-U', MIG, '-d', DB, data=statement.encode())


def dump(name):
    require(sql(name, 'SELECT current_database()') == DB, 'Unexpected DB')
    data = docker('exec', name, 'pg_dump', '-Fc', '-U', MIG, '-d', DB,
                  '--exclude-table-data=public.web_identities', '--exclude-table-data=public.sessions', '--exclude-table-data=public.ai_messages',
                  '--exclude-table-data=public.ai_conversations', binary=True)
    require(data.startswith(b'PGDMP'), 'Invalid logical backup')
    return data


def db_clone(suffix, archive):
    name = BASE + '-' + suffix
    start(name, ['--tmpfs', '/var/lib/postgresql:rw,size=512m', '--memory', '768m', '--cpus', '1.5',
                 '-e', 'POSTGRES_USER='+MIG, '-e', 'POSTGRES_DB='+DB, '-e', 'POSTGRES_PASSWORD',
                 PG_IMAGE], {'POSTGRES_PASSWORD': secrets.token_hex(32)})
    for _ in range(100):
        if subprocess.run(['docker', 'exec', name, 'pg_isready', '-h', '127.0.0.1', '-U', MIG,
                           '-d', DB], capture_output=True, timeout=5).returncode == 0:
            break
        time.sleep(.25)
    require(sql(name, 'SELECT current_database()') == DB, 'Wrong destination')
    sql(name, "CREATE ROLE ai_ims_runtime LOGIN PASSWORD '"+KEY+"'; CREATE ROLE ai_ims_location_inspector NOLOGIN;")
    docker('exec', '-i', name, 'pg_restore', '-U', MIG, '-d', DB, '--exit-on-error',
           '--single-transaction', data=archive)
    require(sql(name, "SELECT count(*) FROM seed_history WHERE name='consumer-47-v1'") == '1',
            'Consumer seed missing')
    return name


def api_for(pg, *, dialogue=None):
    owned(pg)
    require(dialogue in (None, 'local', 'offline'), 'Unexpected dialogue mode')
    agent = []
    if dialogue:
        endpoint = 'http://ai:8081' if dialogue == 'local' else 'http://127.0.0.1:8081'
        agent = ['-e', 'AGENT_LLM_ENABLED=true', '-e', 'AI_URL='+endpoint]
    # Only the disposable clone gets synthetic identities. No Google traffic.
    sql(pg, (ROOT/'infrastructure/scripts/consumer-identities.sql').read_text(encoding='utf8'))
    require(sql(pg, "SELECT count(*) FROM web_identities") == '0', 'Unexpected web identities on clone')
    users = sql(pg, "INSERT INTO web_identities(user_id,gmail,google_sub,password_hash,password_changed_at) "
                    "SELECT id,'qa'||username||'@gmail.com','fixture-'||username,password_hash,now() FROM users "
                    "WHERE username IN ('admin','manager','manager2','staff') RETURNING user_id,gmail")
    settings = OUT / (pg+'-qa.json')
    settings.write_text(json.dumps(dict(google=dict(client_id="fixture.apps.googleusercontent.com",client_secret="not-a-client"),
        accounts=[dict(user_id=u,gmail=m) for u,m in (line.split('|') for line in users.splitlines())])),encoding='utf8')
    name = pg+'-api'
    url = 'postgres://ai_ims_runtime:'+KEY+'@'+pg+':5432/'+DB
    start(name, ['-e', 'APP_ENV=test', '-e', 'DATABASE_URL', '-e', 'BIND_ADDRESS=0.0.0.0:8080',
                 '--read-only', '--cap-drop', 'ALL', '--memory', '1536m', '--cpus', '2',
                 '-v', str(settings)+':/run/qa.json:ro','-e','TECHSUPPLY_WEB_AUTH_FILE=/run/qa.json',
                 '-p', '127.0.0.1::8080', *agent, API_IMAGE], {'DATABASE_URL': url})
    address = docker('port', name, '8080/tcp')
    require(address.startswith('127.0.0.1:'), 'Expected loopback')
    SERVER[name] = 'http://' + address
    for _ in range(50):
        try:
            with build_opener(ProxyHandler({})).open(SERVER[name]+'/ready', timeout=2) as r:
                if r.status == 200:
                    return name
        except OSError:
            time.sleep(.2)
    raise RuntimeError('Clone API not ready')


def api(name, route, data=None, token=None, method=None):
    req = Request(SERVER[name]+'/api/v1/'+route, method=method,
                  data=json.dumps(data).encode() if data is not None else None,
                  headers={'Content-Type': 'application/json'})
    if token:
        req.add_header('Authorization', 'Bearer '+token)
    with build_opener(ProxyHandler({})).open(req, timeout=12) as r:
        require(r.status == 200, 'HTTP status '+str(r.status))
        return json.load(r)


def login(name, user):
    password = (ROOT / '.secrets/historical/demo_login_password').read_text().strip()
    owned(name)
    return api(name, 'auth/gmail', {'gmail': 'qa'+user+'@gmail.com', 'password': password})['token']


def plans(name, token):
    warehouses = {w['code']: w['id'] for w in api(name, 'warehouses', token=token)['items']}
    sku = next(p['id'] for p in api(name, 'products', token=token)['items'] if p['sku'] == 'SP001')
    return [dict(warehouse_id=warehouses[code], product_id=sku, days=days, daily_out=10,
                 receipt=60, receipt_day=4, delay=3, demand_pct=150)
            for code, days in [('WH001',14),('WH002',90)]]


def simulate(name, token, plan):
    result = api(name,'storage/simulate',plan,token)
    return validate_simulation(result, plan)


def validate_simulation(result, plan):
    result.pop('as_of')
    require(result['warehouse_id'] == plan['warehouse_id'] and result['sku']=='SP001'
            and len(result['scenario']['timeline']) == plan['days']
            and sum(x['quantity'] for x in result['bins']) == result['opening'], 'Mismatch')
    return result


def balances(pg):
    query = ' UNION ALL '.join(
        "SELECT '"+t+"',count(*),md5(coalesce(string_agg(row_to_json(r)::text,',' ORDER BY row_to_json(r)::text),'')) FROM "+t+" r"
        for t in TABLES)
    return {t: [int(n), digest] for t,n,digest in (row.split('|') for row in sql(pg,query).splitlines())}


def profile(pg, backend, done):
    while not done.is_set():
        try:
            data = docker('stats', '--no-stream', '--format', '{{.Name}}|{{.CPUPerc}}|{{.MemUsage}}',
                          pg, backend, timeout=12)
            values = {}
            for line in data.splitlines():
                name,cpu,mem = line.split('|')
                used = mem.split('/')[0].strip()
                factor = {'GiB':1024, 'MiB':1, 'KiB':1/1024, 'B':1/1048576}
                unit = next(u for u in factor if used.endswith(u))
                values['api' if name==backend else 'pg'] = [float(cpu.rstrip('%')),round(float(used[:-len(unit)])*factor[unit],3)]
            require(len(values)==2,'Missing container stats')
            sample = dict(at=stamp(),**values)
        except Exception as exc:
            sample = dict(at=stamp(),error=type(exc).__name__)
        with (OUT/'resources.jsonl').open('a') as file:
            file.write(json.dumps(sample)+'\n')
        done.wait(28)


def quantile(values, p):
    return sorted(values)[max(0, math.ceil(len(values)*p)-1)] if values else None


def error_label(exc):
    reason = getattr(exc, 'reason', exc)
    if not isinstance(reason, BaseException):
        reason = exc
    code = getattr(exc, 'code', None) or getattr(reason, 'winerror', None) or getattr(reason, 'errno', None)
    return type(reason).__name__ + ('-' + str(code) if code else '')


class SimulationClient:
    """One sequential HTTP/1.1 lane. Record the first failure, never retry it."""

    def __init__(self, port, keep):
        self.http = HTTPConnection('127.0.0.1', port, timeout=12)
        self.keep = keep

    def close(self):
        self.http.close()

    def measure(self, token, plan, reference):
        client = self.http
        reused = client.sock is not None
        row = dict(at=stamp(), mode='keep' if self.keep else 'new', days=plan['days'], reused=reused)
        phase = 'connect'
        t = time.perf_counter()
        try:
            if not reused:
                client.connect()
            phase = 'send'
            client.request('POST', '/api/v1/storage/simulate', json.dumps(plan),
                           {'Authorization': 'Bearer '+token, 'Content-Type': 'application/json',
                            'Connection': 'keep-alive' if self.keep else 'close'})
            phase = 'headers'
            response = client.getresponse()
            row['status'] = response.status
            require(response.status == 200, 'Unexpected status')
            phase = 'body'
            result = json.load(response)
            phase = 'compare'
            require(validate_simulation(result, plan) == reference, 'Different data')
            row.update(result='ok')
        except Exception as exc:
            row.update(result=error_label(exc), phase=phase)
            self.close()
        finally:
            if not self.keep:
                self.close()
        row.update(ms=round((time.perf_counter()-t)*1000, 2))
        return row


def transport(pg, name):
    """Compare new and persistent sockets without retrying a failed request."""
    cases = plans(name, login(name, 'admin'))
    tokens = [login(name, 'staff'), login(name, 'manager2')]
    reference = [simulate(name, token, plan) for token, plan in zip(tokens, cases, strict=True)]
    original = balances(pg)
    port = int(SERVER[name].rsplit(':', 1)[1])
    clients = [SimulationClient(port, lane >= 2) for lane in range(4)]
    records = []

    def probe(lane):
        i = lane % 2
        return clients[lane].measure(tokens[i], cases[i], reference[i])

    log('transport start', seconds=1800, interval=2, concurrent=4, days=[14, 90])
    try:
        with cf.ThreadPoolExecutor(max_workers=4) as pool, (OUT/'transport.jsonl').open('a') as raw:
            begin = time.monotonic()
            deadline = begin+1800
            wave = begin
            while time.monotonic() < deadline:
                if time.monotonic() < wave:
                    time.sleep(max(0, min(deadline, wave)-time.monotonic()))
                    continue
                batch = list(pool.map(probe, range(4)))
                records.extend(batch)
                raw.writelines(json.dumps(item)+'\n' for item in batch)
                raw.flush()
                wave = max(wave+2, time.monotonic())
            duration = time.monotonic()-begin
    finally:
        for client in clients:
            client.close()
    same = original == balances(pg)
    failures = [r for r in records if r['result'] != 'ok']
    log('transport end', seconds=round(duration, 3), requests=len(records), errors=len(failures),
        reused=sum(r['reused'] for r in records), same_tables=same)
    require(not failures and same and duration >= 1800 and len(records) >= 3564
            and any(r['reused'] for r in records), 'Check transport log')


def soak(pg, name, connection='keep'):
    cases = plans(name, login(name, 'admin'))
    tokens = [login(name, 'staff'), login(name, 'manager2')]
    reference = [simulate(name, token, plan) for token, plan in zip(tokens, cases, strict=True)]
    original=balances(pg)
    port = int(SERVER[name].rsplit(':', 1)[1])
    clients = [SimulationClient(port, connection == 'keep') for _ in range(4)]
    log('PF13 start',seconds=7200,interval=2,concurrent=4,days=[14,90],
        openings=[x['opening'] for x in reference],connection=connection,timeout=12,retries=0)
    end=threading.Event()
    monitor=threading.Thread(target=profile,args=(pg,name,end),daemon=True)
    monitor.start()

    def run(index):
        lane = index % len(clients)
        i = lane % len(cases)
        return dict(index=index, lane=lane, **clients[lane].measure(tokens[i], cases[i], reference[i]))

    reused = 0
    try:
        with (cf.ThreadPoolExecutor(max_workers=4) as executor,
              (OUT/'samples.jsonl').open('a') as raw,
              (OUT/'connections.jsonl').open('a') as trace):
            start_time=time.monotonic()
            deadline=start_time+7200
            samples=[]
            next_wave=start_time
            minute=1
            chunk=[]
            while time.monotonic()<deadline:
                now=time.monotonic()
                if now<next_wave:
                    time.sleep(min(next_wave-now,deadline-now))
                    continue
                # Wait for all four lanes before reusing any connection.
                rows=list(executor.map(run,range(len(samples),len(samples)+4)))
                trace.writelines(json.dumps(row)+'\n' for row in rows)
                trace.flush()
                reused += sum(row['reused'] for row in rows)
                batch=[[r['at'],r['index'],r['days'],r['ms'],r['result']] for r in rows]
                samples.extend(batch)
                chunk.extend(batch)
                raw.writelines(json.dumps(item)+'\n' for item in batch)
                raw.flush()
                next_wave=max(next_wave+2,time.monotonic())
                if next_wave>=start_time+minute*60 or next_wave>=deadline:
                    good=[item[3] for item in chunk if item[4]=='ok']
                    log('PF13 minute',minute=minute,count=len(chunk),errors=len(chunk)-len(good),
                        p50=quantile(good,.50),p95=quantile(good,.95),maximum=max(good,default=None))
                    minute+=1
                    chunk=[]
            duration=time.monotonic()-start_time
    finally:
        end.set()
        monitor.join(timeout=15)
        for client in clients:
            client.close()
    final=balances(pg)
    (OUT/'checks.json').write_text(json.dumps(dict(before=original,after=final),indent=1),encoding='utf8')
    good=[item[3] for item in samples if item[4]=='ok']
    log('PF13 end',seconds=round(duration,3),requests=len(samples),ok=len(good),errors=len(samples)-len(good),
        p50=quantile(good,.50),p95=quantile(good,.95),maximum=max(good,default=None),
        same_tables=sum(original[t]==final[t] for t in TABLES),reused=reused)
    require(len(good)==len(samples) and duration>=7200 and original==final and len(samples)>=14256,
            'Review soak log for errors, interruption or drift')


def approval(pg, name):
    owned(pg)
    owned(name)
    creator = login(name, 'staff')
    reviewer = login(name, 'manager')
    viewer = creator
    plan = plans(name, login(name, 'admin'))[0]
    before = simulate(name, viewer, plan)
    wh, sku = UUID(plan['warehouse_id']), UUID(plan['product_id'])
    location, code = sql(pg,
        f"SELECT l.id,l.code FROM warehouse_locations l JOIN inventory_locations i ON l.id=i.location_id "
        f"WHERE l.warehouse_id='{wh}' AND i.product_id='{sku}' AND i.quantity>=5 AND l.active "
        "ORDER BY l.code LIMIT 1").split('|')
    item = dict(product_id=str(sku), quantity=5, unit_cost='0')
    document = api(name, 'transactions', dict(kind='OUT',warehouse_id=str(wh),items=[item],
                   notes='BL14 isolated read during approval'), creator)
    doc_id = UUID(document['id'])
    path = 'transactions/' + str(doc_id)
    allocation = api(name, path+'/allocations', token=creator)
    line = UUID(allocation['items'][0]['id'])
    api(name, path+'/allocations', {'items':[dict(item_id=str(line),
        allocations=[dict(location_id=location,quantity=5)])]}, creator, 'PUT')
    require(api(name, path+'/submit', {}, creator)['status']=='PENDING','Not pending')
    require(simulate(name,viewer,plan)==before,'Draft changed stock')
    log('BL14 pending', opening=before['opening'], bin=code, delta=-5, warehouse='WH001', sku='SP001')
    lock = "relation='public.location_movements'::regclass"

    def wait_lock(cond):
        for _ in range(20):
            if sql(pg, 'SELECT EXISTS(SELECT 1 FROM pg_locks WHERE '+lock+' AND '+cond+')')=='t':
                return
            time.sleep(.03)
        raise RuntimeError('Did not observe overlap')

    def read():
        start_at = stamp()
        data = simulate(name, viewer, plan)
        return start_at,stamp(),data

    with cf.ThreadPoolExecutor(max_workers=8) as pool:
        # Only on the temporary DB. Keep the writer waiting at the physical ledger
        # after its other changes have been made but before they are committed.
        blocker=pool.submit(sql,pg,'BEGIN; LOCK TABLE location_movements IN SHARE MODE; SELECT pg_sleep(3); COMMIT;')
        wait_lock("mode='ShareLock' AND granted")
        posted=pool.submit(api,name,path+'/post',{},reviewer)
        wait_lock("mode='RowExclusiveLock' AND NOT granted")
        log('BL14 writer waiting',relation='location_movements',mode='RowExclusiveLock')
        overlapping = [f.result() for f in [pool.submit(read) for _ in range(12)]]
        wait_lock("mode='RowExclusiveLock' AND NOT granted")
        require(all(d==before for _,_,d in overlapping),'Dirty or mixed read')
        concurrent=[]
        while not posted.done() and len(concurrent)<400:
            concurrent.extend(f.result() for f in [pool.submit(read) for _ in range(4)])
            time.sleep(.06)
        blocker.result(timeout=10)
        require(posted.result(timeout=12)['status']=='POSTED','Post failed')
        after_reads=[f.result() for f in [pool.submit(read) for _ in range(12)]]
    after=after_reads[0][2]
    require(after['opening']==before['opening']-5 and all(d==after for _,_,d in after_reads),
            'Post-commit quantities inconsistent')
    require(all(d in (before,after) for _,_,d in concurrent),'Mixed snapshot')
    affected=[(a['code'],b['quantity']-a['quantity']) for a,b in zip(before['bins'],after['bins'])
              if a['quantity']!=b['quantity']]
    require(affected==[(code,-5)],'Wrong allocation')
    reads=[]
    for phase,group in [('blocked',overlapping),('race',concurrent),('committed',after_reads)]:
        for begin,end,d in group:
            reads.append(dict(phase=phase,begin=begin,end=end,opening=d['opening'],
                bin_total=sum(b['quantity'] for b in d['bins']),
                bin_qty=next(b['quantity'] for b in d['bins'] if b['code']==code),
                state='before' if d==before else 'after'))
    (OUT/'reads.json').write_text(json.dumps(reads,indent=1), encoding='utf8')
    require(api(name,path+'/post',{},reviewer)['status']=='POSTED','Repeat post failed')
    require(simulate(name,viewer,plan)==after,'Repeated write')
    ledger=sql(pg,f"SELECT (SELECT count(*) FROM stock_movements WHERE item_id='{line}'),"
                  f"(SELECT count(*) FROM location_movements WHERE transaction_item_id='{line}')")
    require(ledger=='1|1','Double posting')
    log('BL14 passed',before=before['opening'],after=after['opening'],locked=len(overlapping),
        race=len(concurrent),committed=len(after_reads),reads=len(reads),
        old=sum(r['state']=='before' for r in reads),new=sum(r['state']=='after' for r in reads),
        bin_before=reads[0]['bin_qty'],bin_after=reads[-1]['bin_qty'],ledger=ledger)
    return plan,after,path


def recovery(pg, name):
    plan, expected, path = approval(pg, name)
    original=balances(pg)
    backup=dump(pg)
    log('PF15 backup',size=len(backup),sha256=hashlib.sha256(backup).hexdigest(),
        tables=len(original),inventory=expected['opening'])
    t=time.monotonic()
    stop(pg)
    try:
        with build_opener(ProxyHandler({})).open(SERVER[name]+'/ready',timeout=10) as response:
            raise RuntimeError('Unexpected readiness while isolated DB stopped')
    except HTTPError as exc:
        require(exc.code==503,'Readiness should report 503')
        log('PF15 unavailable',status=exc.code)
    stop(name)
    fresh=db_clone('restored',backup)
    new_api=api_for(fresh)
    ready=time.monotonic()-t
    current=balances(fresh)
    (OUT/'checks.json').write_text(json.dumps(dict(before=original,restored=current),indent=1),encoding='utf8')
    require(current==original,'Changed rows after restore')
    token=login(new_api,'manager')
    require(api(new_api,path,token=token)['status']=='POSTED','Lost approval')
    require(simulate(new_api,token,plan)==expected,'Snapshot not restored')
    log('PF15 passed',tables=len(current),ready_sec=round(ready,3),verified_sec=round(time.monotonic()-t,3),
        posted=True,opening=expected['opening'],stock_documents=current['stock_transactions'][0])


def main():
    global PG_IMAGE,API_IMAGE
    parser=argparse.ArgumentParser()
    parser.add_argument('mode',choices=['soak','recovery','transport'])
    parser.add_argument('--connection',choices=['keep','new'],help='PF13 only. Default: keep')
    args=parser.parse_args()
    if args.connection and args.mode != 'soak':
        parser.error('--connection is only valid with soak')
    OUT.mkdir(parents=True,exist_ok=False)
    require(info(SOURCE,'index .Config.Labels "com.docker.compose.project"')=='ai-ims-test','Wrong source')
    PG_IMAGE=info(SOURCE,'.Image')
    API_IMAGE=info('ai-ims-consumer-47-backend-1','.Image')
    log('start',mode=args.mode,namespace=BASE,pg=PG_IMAGE[:19],api=API_IMAGE[:19])
    try:
        pg=db_clone('primary',dump(SOURCE))
        name=api_for(pg)
        if args.mode=='soak':
            soak(pg,name,args.connection or 'keep')
        elif args.mode=='transport':
            transport(pg,name)
        else:
            recovery(pg,name)
    finally:
        for container in reversed(list(CONTAINERS)):
            active = docker('ps','-q','--no-trunc','--filter','label=techsupply.qa='+BASE).splitlines()
            if CONTAINERS[container] in active:
                stop(container)
        log('temporary services stopped')


if __name__=='__main__':
    main()
