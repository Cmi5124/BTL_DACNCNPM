"""Measured read-only historical workloads; actual inference is separately counted.

No benchmark result is an algorithm correctness oracle or a model capability gate.
Authentication adds sessions; business tables remain unchanged.
"""
import concurrent.futures as futures
import datetime as dt
import json
import math
from pathlib import Path
import statistics
import subprocess
import threading
import time
import urllib.error
import urllib.parse
import urllib.request

ROOT=Path(__file__).resolve().parents[1]
PROJECT='ai-ims-history'
BACKEND=PROJECT+'-backend-1'
POSTGRES=PROJECT+'-postgres-1'
AI=PROJECT+'-ai-1'


def main():
    out=ROOT/'artifacts/v020/performance/historical-first.json'
    assert not out.exists(),'Never overwrite benchmark evidence'
    config=dict(line.split('=',1) for line in (ROOT/'.env.historical').read_text().splitlines() if '=' in line)
    assert config['POSTGRES_DB']=='ai_ims_demo_v3' and config['API_PORT']=='18082'
    for container in [POSTGRES,BACKEND,AI]:
        assert subprocess.check_output(['docker','inspect',container,'--format','{{index .Config.Labels "com.docker.compose.project"}}'],text=True).strip()==PROJECT
    def sql(statement):
        assert statement.startswith('SELECT')
        return json.loads(subprocess.check_output(['docker','exec',POSTGRES,'psql','-U','ai_ims_migrator','-d','ai_ims_demo_v3','-At','-c',statement],text=True,encoding='utf-8'))
    def snapshot():return sql("SELECT json_build_object('rows',count(*),'sum',sum(quantity_delta),'md5',md5(string_agg(to_jsonb(m)::text,'|' ORDER BY id))) FROM stock_movements m")
    def http(path,token='',body=None):
        start=time.perf_counter()
        req=urllib.request.Request('http://127.0.0.1:18082/api/v1'+path,data=None if body is None else json.dumps(body).encode(),headers={'Content-Type':'application/json',**({'Authorization':'Bearer '+token} if token else {})})
        try:
            with urllib.request.urlopen(req,timeout=35) as response:code,value=response.status,json.load(response)
        except urllib.error.HTTPError as error:code,value=error.code,{}
        return {'start':start,'end':time.perf_counter(),'http':code},value
    names=sql('SELECT json_agg(username ORDER BY username) FROM users')
    assert len(names)==8
    tokens=[]
    for name in names:
        response,data=http('/auth/login',body={'username':name,'password':config['SEED_PASSWORD']})
        assert response['http']==200;tokens.append(data['token'])
    admin=tokens[names.index('admin')]
    before=snapshot();measurements=[]
    def summary(values,elapsed):
        times=sorted((v['end']-v['start'])*1000 for v in values)
        return {'samples':len(times),'p50_ms':statistics.median(times),'p95_ms':times[math.ceil(len(times)*.95)-1],'max_ms':max(times),'requests_per_second':len(times)/elapsed,'error_rate':sum(v['http']!=200 for v in values)/len(values),'statuses':{str(c):sum(v['http']==c for v in values) for c in sorted(set(v['http'] for v in values))}}
    def measure(name,path,body=None,workers=1,count=16):
        for _ in range(3):assert http(path,admin,body)[0]['http']==200
        began=time.perf_counter()
        with futures.ThreadPoolExecutor(max_workers=workers) as pool:
            values=list(pool.map(lambda i:http(path,tokens[i%8] if workers==8 else admin,body)[0],range(count)))
        result={'workload':name,'path':path,'body':body,'warmup':3,'concurrency':workers,'distinct_sessions':8 if workers==8 else 1,**summary(values,time.perf_counter()-began)}
        measurements.append(result);print(json.dumps(result),flush=True)
    full='start=2023-12-01&end=2026-11-30'
    measure('product_search','/products?search=SP&page_size=50',count=32)
    measure('paginated_transactions','/transactions?'+full+'&page=40&page_size=50',count=32)
    measure('daily_comparable_to_old','/reports?start=2025-11-01&end=2026-11-30&granularity=day',count=32)
    for group in ['day','week','month','quarter','year']:measure(group+'_full_history','/reports?'+full+'&granularity='+group)
    measure('concurrent_comparable_to_old','/reports?start=2025-11-01&end=2026-11-30&granularity=month',workers=8,count=32)
    measure('concurrent_full_three_year_report','/reports?'+full+'&granularity=month',workers=8,count=32)
    measure('product_historical_query','/reports?'+full+'&granularity=month&sku=SP001')
    for name,question in [('warehouse_comparison','So sánh kho được cấp quyền'),('dead_stock_query','Hàng không xuất'),('ai_context_retrieval','SKU là gì')]:
        measure(name,'/agent/query',{'query':question,'start':'2023-12-01','end':'2026-11-30'},count=8)
    def probe():
        began=time.perf_counter()
        raw=subprocess.run(['docker','exec','-i',BACKEND,'/app/ai-ims-backend','model-probe'],input=json.dumps({'system':'Answer briefly using only the supplied facts.','query':'Summarize available inventory quantities.','context':{'quantity':before['sum'],'unit':'goods quantity'},'output_budget':128}),capture_output=True,text=True,encoding='utf-8',timeout=25)
        assert raw.returncode==0
        answer=next(json.loads(line) for line in raw.stdout.splitlines() if line.startswith('{') and '"status"' in line)
        assert answer['status']=='OK',answer.get('reason')
        return {'start':began,'end':time.perf_counter(),'http':200,'wrapper_latency_ms':answer['output']['latency_ms'],'prompt_tokens':answer['output']['prompt_tokens'],'output_tokens':answer['output']['output_tokens'],'correctness':'NOT_EVALUATED_PERFORMANCE_ONLY'}
    inference=[probe() for _ in range(5)]
    inference_summary=summary(inference,inference[-1]['end']-inference[0]['start'])
    signal=threading.Event()
    def active_inference():signal.set();return probe()
    with futures.ThreadPoolExecutor(max_workers=1) as pool:
        pending=pool.submit(active_inference);assert signal.wait(5)
        with futures.ThreadPoolExecutor(max_workers=8) as readers:
            core=list(readers.map(lambda i:http('/reports?start=2025-11-01&end=2026-11-30&granularity=month',tokens[i%8])[0],range(32)))
        model=pending.result()
    overlap=[v for v in core if v['start']<model['end'] and v['end']>model['start']]
    assert len(overlap)>=8,'Do not relabel a sequential measurement as overlap'
    overlapping=summary(overlap,max(v['end'] for v in overlap)-min(v['start'] for v in overlap))
    usage=subprocess.check_output(['docker','stats','--no-stream','--format','{{.Name}} {{.CPUPerc}} {{.MemUsage}}',POSTGRES,BACKEND,AI],text=True).splitlines()
    containers=json.loads(subprocess.check_output(['docker','inspect',POSTGRES,BACKEND,AI],text=True))
    limits={c['Name']:{k:c['HostConfig'].get(k) for k in ['Memory','MemorySwap','NanoCpus','CpuQuota','CpuPeriod','CpusetCpus']} for c in containers}
    hardware=json.loads(subprocess.check_output(['pwsh','-NoProfile','-Command',"$p=Get-CimInstance Win32_Processor; $s=Get-CimInstance Win32_ComputerSystem; [pscustomobject]@{cpu=$p.Name;physicalCores=$p.NumberOfCores;logicalProcessors=$p.NumberOfLogicalProcessors;ramBytes=$s.TotalPhysicalMemory}|ConvertTo-Json -Compress"],text=True))
    after=snapshot();assert before==after
    result={'completed_at':dt.datetime.now(dt.timezone.utc).isoformat(),'dataset':sql("SELECT json_build_object('products',(SELECT count(*) FROM products),'documents',(SELECT count(*) FROM stock_transactions),'items',(SELECT count(*) FROM stock_transaction_items),'movements',(SELECT count(*) FROM stock_movements),'database_bytes',pg_database_size(current_database()))"),'hardware':hardware,'docker_limits':limits,'resource_snapshot':usage,'resource_note':'Post-workload snapshot, not peak CPU/RAM. GPU not measured; concurrent user applications may influence timings.','measurements':measurements,'inference':{'completed_real_inferences':6,'warmup':0,'sequential':inference_summary,'observations':inference,'overlap_model':model,'overlapping_core':overlapping,'overlapping_requests':len(overlap),'all_core_intervals':core},'seed_generation_reference':{'primary':json.loads((ROOT/'artifacts/v020/historical-seed-first.json').read_text(encoding='utf-8'))['duration_seconds'],'reproduction':json.loads((ROOT/'artifacts/v020/historical-seed-repro.json').read_text(encoding='utf-8'))['duration_seconds'],'note':'Actual two independent release seeds already executed; not reseeded for benchmark.'},'old_baseline_reference':'artifacts/v020/baseline/performance-and-model.json','business_ledger_unchanged':True,'status':'PASS' if all(m['error_rate']==0 for m in measurements) and overlapping['error_rate']==0 else 'FAIL','threshold_note':'Historical Master requests measured evidence, not an invented universal latency threshold. Existing 25k regression has its own p95 targets.'}
    out.parent.mkdir(parents=True,exist_ok=True);out.write_text(json.dumps(result,indent=2),encoding='utf-8')
    print(json.dumps({'status':result['status'],'measurements':len(measurements),'completed_inferences':6,'overlapping_requests':len(overlap),'overlap_p95_ms':overlapping['p95_ms']}))
    raise SystemExit(result['status']!='PASS')


if __name__=='__main__':main()
