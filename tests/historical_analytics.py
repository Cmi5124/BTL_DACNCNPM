"""Independent calendar/Decimal ledger oracle versus the REAL authorized HTTP API."""
import argparse
import calendar
from collections import defaultdict
import datetime as dt
from decimal import Decimal, ROUND_HALF_UP
import json
from pathlib import Path
import re
import subprocess
import time
import urllib.error
import urllib.parse
import urllib.request

ROOT=Path(__file__).resolve().parents[1]
START,END=dt.date(2023,12,1),dt.date(2026,11,30)
MICRO=Decimal('0.000001')


def sql(statement):
    assert statement.startswith(('SELECT','WITH'))
    return json.loads(subprocess.check_output(['docker','exec','ai-ims-history-postgres-1','psql',
        '-U','ai_ims_migrator','-d','ai_ims_demo_v3','-At','-v','ON_ERROR_STOP=1','-c',statement],text=True,encoding='utf-8'))


def dates(first,last):
    while first<=last:
        yield first
        first+=dt.timedelta(days=1)


def bucket(day,group):
    if group=='day':return day
    if group=='week':return day-dt.timedelta(days=day.weekday())
    if group=='month':return day.replace(day=1)
    if group=='quarter':return day.replace(month=(day.month-1)//3*3+1,day=1)
    return day.replace(month=1,day=1)


def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('--run',required=True)
    args=parser.parse_args()
    assert re.fullmatch(r'[A-Za-z0-9_-]{1,64}',args.run)
    out=ROOT/'artifacts/v020/analytics'/args.run
    assert not out.exists(),'Never overwrite prior evidence'
    out.mkdir(parents=True)
    config=dict(line.split('=',1) for line in (ROOT/'.env.historical').read_text().splitlines() if '=' in line)
    assert config['POSTGRES_DB']=='ai_ims_demo_v3'
    base=f"http://127.0.0.1:{config['API_PORT']}/api/v1"
    records=sql("SELECT json_agg(json_build_object('date',(m.occurred_at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date,'delta',m.quantity_delta,'cost',m.unit_cost::text,'document',t.code,'warehouse',m.warehouse_id,'sku',p.sku,'category',p.category_id)) FROM stock_movements m JOIN stock_transactions t ON t.id=m.transaction_id JOIN products p ON p.id=m.product_id")
    for row in records:row['date']=dt.date.fromisoformat(row['date'])
    warehouses=sql('SELECT json_agg(to_jsonb(w) ORDER BY code) FROM warehouses w')
    categories=sql('SELECT json_agg(to_jsonb(c) ORDER BY code) FROM categories c')
    cache={};latencies=[]
    def login(username):
        request=urllib.request.Request(base+'/auth/login',data=json.dumps({'username':username,'password':config['SEED_PASSWORD']}).encode(),headers={'Content-Type':'application/json'})
        with urllib.request.urlopen(request,timeout=15) as response:return json.load(response)['token']
    admin=login('admin');manager=login('manager')
    def call(parameters=None,token=admin,path='/reports'):
        parameters=parameters or {}
        query={'start':START.isoformat(),'end':END.isoformat(),'granularity':'month',**parameters}
        key=(tuple(sorted(query.items())),token,path)
        if key in cache:return cache[key]
        began=time.perf_counter()
        try:
            request=urllib.request.Request(base+path+'?'+urllib.parse.urlencode(query),headers={'Authorization':'Bearer '+token})
            with urllib.request.urlopen(request,timeout=20) as response:result=(response.status,json.load(response))
        except urllib.error.HTTPError as error:result=(error.code,json.load(error))
        latencies.append({'parameters':query,'path':path,'actor':'admin' if token==admin else 'manager','ms':(time.perf_counter()-began)*1000,'status':result[0]})
        cache[key]=result
        return result
    def report(parameters=None,**kwargs):
        code,value=call(parameters,**kwargs)
        assert code==200,(code,value)
        return value
    def scope(parameters):
        return [r for r in records if all(not parameters.get(k) or r[field]==parameters[k] for k,field in [('warehouse_id','warehouse'),('category_id','category'),('sku','sku')])]
    def oracle(first,last,group='month',parameters=None):
        parameters=parameters or {}
        filtered=scope(parameters)
        opening=sum(r['delta'] for r in filtered if r['date']<first)
        rows={bucket(d,group):{'inbound':0,'outbound':0,'documents':set(),'in_docs':set(),'out_docs':set(),'net':0} for d in dates(first,last)}
        for row in filtered:
            if not first<=row['date']<=last:continue
            target=rows[bucket(row['date'],group)];target['net']+=row['delta']
            if parameters.get('kind') and parameters['kind']!=('IN' if row['delta']>0 else 'OUT'):continue
            target['inbound']+=max(row['delta'],0);target['outbound']+=max(-row['delta'],0)
            target['documents'].add(row['document']);target['in_docs' if row['delta']>0 else 'out_docs'].add(row['document'])
        result=[];balance=opening
        for date,values in sorted(rows.items()):
            days=[d for d in dates(first,last) if bucket(d,group)==date]
            result.append({'bucket':str(date),'range_start':str(days[0]),'range_end':str(days[-1]),
                'inbound':values['inbound'],'outbound':values['outbound'],
                'transaction_count':len(values['documents']),'inbound_documents':len(values['in_docs']),
                'outbound_documents':len(values['out_docs']),'opening_stock':balance,'closing_stock':balance+values['net']})
            balance+=values['net']
        return result
    checks=[]
    def record(number,title,condition=None,actual=None):
        checks.append({'id':f'HA{number:02}','title':title,'status':'NOT_RUN' if condition is None else 'PASS' if condition else 'FAIL','actual':actual})
    for number,group,length in [(1,'day',1096),(2,'week',158),(3,'month',36),(4,'quarter',13),(5,'year',4)]:
        actual=report({'granularity':group})['timeline'];expected=oracle(START,END,group)
        record(number,group+' ledger reconciliation',actual==expected and len(actual)==length,{'buckets':len(actual),'expected':length,'every_bucket_compared':True})
    full=report()
    record(6,'36 month range',len(full['timeline'])==36 and full['metrics']['posted_count']==20087)
    week=report({'granularity':'week'})['timeline']
    record(7,'Partial first week',week[0]==oracle(START,dt.date(2023,12,3),'week')[0])
    record(8,'Partial last week',week[-1]==oracle(END,END,'week')[0])
    cross=report({'start':'2024-12-29','end':'2025-01-05','granularity':'week'})['timeline']
    record(9,'ISO week year crossing',cross==oracle(dt.date(2024,12,29),dt.date(2025,1,5),'week') and cross[-1]['bucket']=='2024-12-30')
    leap=report({'start':'2024-02-29','end':'2024-02-29','granularity':'day'})
    record(10,'Leap day',leap['timeline']==oracle(dt.date(2024,2,29),dt.date(2024,2,29),'day'))
    invalid=[{'start':'2026-12-01','end':'2026-11-30'},{'start':'2026-02-30'},{'granularity':'fortnight'},{'sku':' '},{'sku':'x'*65}]
    record(11,'Invalid inputs',all(call(p)[0] in [400,422] for p in invalid),{'rejected_inputs':len(invalid)})
    single=report({'start':'2026-11-30','end':'2026-11-30','granularity':'day'})
    record(12,'Start equals end',single['timeline']==oracle(END,END,'day'))
    empty=report({'start':'2000-01-01','end':'2000-01-01','granularity':'day'})
    record(13,'Empty period',empty['metrics']['posted_count']==0 and empty['metrics']['closing_stock']==0 and empty['daily']==[] and empty['historical']['daily'][0]['ma7'] is None)
    nov=report({'start':'2026-11-01','end':'2026-11-30'})
    def growth(row,first,last):
        previous=sum(-r['delta'] for r in records if r['delta']<0 and first<=r['date']<=last)
        current=nov['metrics']['outbound']
        expected=(100*Decimal(current-previous)/Decimal(previous)).quantize(MICRO,rounding=ROUND_HALF_UP)
        return row['previous_start']==str(first) and row['previous_end']==str(last) and row['previous_outbound']==previous and Decimal(row['outbound_growth_percent'])==expected
    comps={r['label']:r for r in nov['historical']['comparisons']}
    record(14,'MoM Decimal oracle',growth(comps['MoM'],dt.date(2026,10,1),dt.date(2026,10,31)))
    record(15,'YoY Decimal oracle',growth(comps['YoY'],dt.date(2025,11,1),dt.date(2025,11,30)))
    no_out=report({'start':'2026-11-01','sku':'SP500'})['historical']['comparisons']
    record(16,'Zero denominator',all(r['status']=='UNDEFINED_ZERO_DENOMINATOR' and r['outbound_growth_percent'] is None for r in no_out))
    daily=defaultdict(int)
    for row in records:daily[row['date']]+=max(-row['delta'],0)
    for number,window in [(17,7),(18,30)]:
        ok=True;defined=0
        for row in full['historical']['daily']:
            date=dt.date.fromisoformat(row['business_day']);observed=row['ma'+str(window)]
            sufficient=date>=dt.date(2023,11,30)+dt.timedelta(days=window-1)
            expected=(Decimal(sum(daily[d] for d in dates(date-dt.timedelta(days=window-1),date)))/window).quantize(MICRO,rounding=ROUND_HALF_UP)
            ok&=Decimal(observed)==expected if sufficient else observed is None
            defined+=int(sufficient)
        record(number,f'MA{window} calendar days',ok,{'defined_days':defined,'compared_days':1096})
    record(19,'90 day exact boundary: separate isolated PostgreSQL fixture required')
    record(20,'New product: separate isolated PostgreSQL fixture required')
    for number,parameters in [(21,{'sku':'SP001'}),(22,{'category_id':categories[0]['id']}),(23,{'warehouse_id':warehouses[0]['id']})]:
        actual=report(parameters)
        ok=actual['timeline']==oracle(START,END,parameters=parameters)
        if number==21:ok&=all(r['sku']=='SP001' for r in actual['product_report'])
        if number==22:
            mismatch=report({**parameters,'sku':'SP003'})
            ok&=mismatch['metrics']['posted_count']==0 and mismatch['recent_transactions']==[]
        if number==23:
            forbidden=call({'warehouse_id':warehouses[1]['id']},token=manager)[0]
            visible=report(parameters,token=manager)
            ok&=forbidden==403 and visible['timeline']==actual['timeline']
        record(number,'Scoped filter '+next(iter(parameters)),ok)
    record(24,'Current versus historical value',full['valuation_basis']=='CURRENT_INVENTORY' and full['historical']['monetary_valuation']=='UNSUPPORTED' and isinstance(full['metrics']['inventory_value'],str))
    record(25,'Snapshot balances are not additive',full['metrics']['closing_stock']==full['timeline'][-1]['closing_stock'] and all(a['closing_stock']==b['opening_stock'] for a,b in zip(full['timeline'],full['timeline'][1:])) and sum(r['closing_stock'] for r in full['timeline'])!=full['metrics']['closing_stock'])
    active={r['sku'] for r in records if START<=r['date']<=END}
    docs={r['document'] for r in records if START<=r['date']<=END}
    record(26,'Distinct document/SKU counts',full['historical']['metrics']['active_skus']==len(active) and full['metrics']['posted_count']==len(docs),{'actual_distinct_skus':len(active),'actual_distinct_documents':len(docs)})
    record(27,'Dashboard/API/SQL: browser observation still required')
    record(28,'Chart bucket rendering: browser execution still required')
    record(29,'Chart zoom/drill-down: browser execution still required')
    price=report({'sku':'SP001'})['historical']['purchase_price_trend']
    prices=defaultdict(list)
    for row in records:
        if row['sku']=='SP001' and row['delta']>0 and START<=row['date']<=END:prices[row['date'].replace(day=1)].append(row)
    ok=len(price)==len(prices)
    for row in price:
        receipts=prices[dt.date.fromisoformat(row['bucket'])]
        quantity=sum(r['delta'] for r in receipts)
        expected=(sum(Decimal(r['cost'])*r['delta'] for r in receipts)/quantity).quantize(MICRO,rounding=ROUND_HALF_UP)
        ok&=row['received_quantity']==quantity and Decimal(row['weighted_purchase_price'])==expected
        ok&=Decimal(row['minimum_price'])==min(Decimal(r['cost']) for r in receipts) and Decimal(row['maximum_price'])==max(Decimal(r['cost']) for r in receipts)
    record(30,'Receipt-weighted monthly price Decimal oracle',ok,{'months_compared':len(price)})
    # Additional compatibility/semantic edge cases, not extra invented HA IDs.
    kind=report({'kind':'IN'})
    feb=report({'start':'2025-02-01','end':'2025-02-28'})
    extras={'kind_balances_unfiltered':kind['metrics']['closing_stock']==full['metrics']['closing_stock'] and kind['metrics']['outbound']==0,
        'kind_activity_unfiltered':kind['historical']['dead_stock']==full['historical']['dead_stock'],
        'yoy_leap_end_preserved':next(r for r in feb['historical']['comparisons'] if r['label']=='YoY')['previous_end']=='2024-02-29',
        'price_independent_of_kind':report({'sku':'SP001','kind':'OUT'})['historical']['purchase_price_trend']==price,
        'unknown_sku_zero':report({'sku':'ABSENT-SKU'})['metrics']['posted_count']==0}
    results={'database':config['POSTGRES_DB'],'command':f'python tests/historical_analytics.py --run {args.run}',
        'executed_at':dt.datetime.now(dt.timezone.utc).isoformat(),'oracle_rows':len(records),
        'checks':checks,'extra_checks':extras,'api_requests':len(latencies),'latencies':latencies,
        'counts':{status:sum(r['status']==status for r in checks) for status in ['PASS','FAIL','NOT_RUN']}}
    results['status']='FAIL' if results['counts']['FAIL'] or not all(extras.values()) else 'PARTIAL' if results['counts']['NOT_RUN'] else 'PASS'
    (out/'report.json').write_text(json.dumps(results,indent=2),encoding='utf-8')
    # Only an authorized report, no auth token or credential in the evidence.
    (out/'api-full.json').write_text(json.dumps(full),encoding='utf-8')
    print(json.dumps({k:results[k] for k in ['status','counts','oracle_rows','api_requests','extra_checks']}))
    raise SystemExit(1 if results['status']=='FAIL' else 0)


if __name__=='__main__':main()
