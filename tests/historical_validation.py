"""Independent direct-SQL/Decimal oracle. Never imports the Rust generator.

Reads only the explicitly isolated historical namespace and old preservation
snapshots. Test definitions requiring another execution remain NOT_RUN until
their evidence is supplied; partial validation never marks the dataset READY.
"""
from __future__ import annotations
import argparse
from collections import Counter, defaultdict
import datetime as dt
from decimal import Decimal, ROUND_HALF_UP, getcontext
import hashlib
import json
from pathlib import Path
import re
import statistics
import subprocess
import time
import urllib.error
import urllib.parse
import urllib.request

ROOT = Path(__file__).resolve().parents[1]
getcontext().prec = 60
MICRO = Decimal('0.000001')
START, END = dt.date(2023, 12, 1), dt.date(2026, 11, 30)
MONTHLY_IN = [182,165,108,150,143,150,158,153,173,180,165,218,203,190,124,173,164,173,181,176,198,207,190,250,233,215,140,195,185,195,205,199,224,234,215,283]
MONTHLY_OUT = [365,330,216,300,285,300,315,306,345,360,330,435,405,380,248,345,328,345,362,352,397,414,380,500,466,429,281,390,371,390,410,398,449,468,429,566]


def config_file(name):
    return dict(line.split('=', 1) for line in (ROOT / name).read_text().splitlines() if '=' in line and not line.startswith('#'))


def sql(container, database, statement):
    result = subprocess.run(['docker', 'exec', container, 'psql', '-U', 'ai_ims_migrator', '-d', database, '-At', '-v', 'ON_ERROR_STOP=1', '-c', statement], capture_output=True, text=True, encoding='utf-8', check=True, timeout=120)
    return json.loads(result.stdout)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--database', choices=['ai_ims_demo_v3', 'ai_ims_v020_historical_repro'], default='ai_ims_demo_v3')
    parser.add_argument('--run', required=True)
    parser.add_argument('--reproduction-manifest', type=Path)
    parser.add_argument('--idempotence-evidence', type=Path)
    parser.add_argument('--failure-evidence', type=Path)
    args = parser.parse_args()
    if not re.fullmatch(r'[A-Za-z0-9_-]{1,64}', args.run):
        parser.error('Run must be a simple local filename.')
    out = ROOT / 'artifacts/dataset-validation' / args.run
    if out.exists():
        parser.error('Evidence directory exists; use a new run label.')
    configuration = config_file('.env.historical')
    assert configuration['APP_ENV'] == 'demo' and configuration['POSTGRES_DB'] == 'ai_ims_demo_v3'
    container = 'ai-ims-history-postgres-1'
    owner = subprocess.check_output(['docker', 'inspect', container, '--format', '{{index .Config.Labels "com.docker.compose.project"}}'], text=True).strip()
    assert owner == 'ai-ims-history'
    out.mkdir(parents=True)
    began = time.perf_counter()
    scenario = json.loads((ROOT / 'datasets/historical-v3.json').read_text(encoding='utf-8'))
    checks = []

    def read(statement):
        assert statement.lstrip().upper().startswith(('SELECT', 'WITH'))
        return sql(container, args.database, statement)

    def record(number, title, expected, actual, passed=None, status=None):
        checks.append({'test_id': f'DQ{number:02}', 'requirement_id': f'DQ{number:02}', 'category': 'historical_dataset', 'preconditions': f'Isolated {args.database}, completed historical seed', 'input': title, 'execution_steps': 'Read direct PostgreSQL data and independently recompute in this verifier.', 'expected': expected, 'actual': actual, 'command': f'python tests/historical_validation.py --database {args.database} --run {args.run}', 'evidence_path': str((out / 'report.json').relative_to(ROOT)), 'duration_ms': None, 'status': status or ('PASS' if passed else 'FAIL'), 'related_bug_id': None if passed or status else f'BUG-DQ{number:02}'})

    counts = read("SELECT json_build_object('products',(SELECT count(*) FROM products),'categories',(SELECT count(*) FROM categories),'suppliers',(SELECT count(*) FROM suppliers),'warehouses',(SELECT count(*) FROM warehouses),'users',(SELECT count(*) FROM users),'roles',(SELECT count(*) FROM roles),'documents',(SELECT count(*) FROM stock_transactions),'items',(SELECT count(*) FROM stock_transaction_items),'movements',(SELECT count(*) FROM stock_movements),'opening',(SELECT count(*) FROM stock_transactions WHERE code LIKE 'HIST-V3-OPEN%'),'inbound',(SELECT count(*) FROM stock_transactions WHERE kind='IN' AND code NOT LIKE 'HIST-V3-OPEN%'),'outbound',(SELECT count(*) FROM stock_transactions WHERE kind='OUT'),'not_posted',(SELECT count(*) FROM stock_transactions WHERE status<>'POSTED'),'duplicate_codes',(SELECT count(*)-count(DISTINCT code) FROM stock_transactions),'missing_movements',(SELECT count(*) FROM stock_transaction_items i LEFT JOIN stock_movements m ON m.item_id=i.id WHERE m.id IS NULL),'missing_post_audit',(SELECT count(*) FROM stock_transactions t WHERE (SELECT count(*) FROM audit_logs a WHERE a.entity_id=t.id AND a.action='POST')<>1),'invalid_quantities',(SELECT count(*) FROM stock_transaction_items WHERE quantity<=0 OR unit_cost<0),'unvalidated_foreign_keys',(SELECT count(*) FROM pg_constraint c JOIN pg_namespace n ON n.oid=c.connamespace WHERE n.nspname='public' AND c.contype='f' AND NOT c.convalidated),'bad_line_counts',(SELECT count(*) FROM stock_transactions t WHERE (SELECT count(DISTINCT product_id) FROM stock_transaction_items i WHERE i.transaction_id=t.id)<>5),'database_bytes',pg_database_size(current_database()))")
    rows = read("SELECT json_agg(json_build_object('code',t.code,'kind',t.kind,'warehouse',w.code,'sku',p.sku,'category',c.name,'supplier',s.code,'quantity',i.quantity,'unit_cost',i.unit_cost::text,'captured_cost',i.posted_unit_cost::text,'balance_after',m.balance_after,'delta',m.quantity_delta,'occurred_at',t.occurred_at) ORDER BY t.occurred_at,t.code,p.sku) FROM stock_transactions t JOIN warehouses w ON w.id=t.warehouse_id JOIN stock_transaction_items i ON i.transaction_id=t.id JOIN products p ON p.id=i.product_id JOIN categories c ON c.id=p.category_id LEFT JOIN suppliers s ON s.id=t.supplier_id JOIN stock_movements m ON m.item_id=i.id")
    current = read("SELECT json_agg(json_build_object('warehouse',w.code,'sku',p.sku,'quantity',i.quantity,'average_cost',i.average_cost::text,'minimum',i.minimum_stock,'target',i.target_stock,'maximum',i.maximum_stock) ORDER BY w.code,p.sku) FROM inventory i JOIN warehouses w ON w.id=i.warehouse_id JOIN products p ON p.id=i.product_id")
    (out / 'observed-ledger.json').write_text(json.dumps(rows, ensure_ascii=False), encoding='utf-8')
    assert rows and current, 'Historical seed has no posted data'
    documents = {}
    balances = defaultdict(int)
    averages = defaultdict(Decimal)
    first_seen, last_out = {}, {}
    outbound90 = Counter()
    daily_documents, monthly_documents, weekly_documents = Counter(), Counter(), Counter()
    daily_flows = defaultdict(lambda: [0, 0])
    warehouse_documents = Counter()
    demand_quantity = Counter()
    category_month_quantity, category_month_lines = Counter(), Counter()
    prices = defaultdict(set)
    month_prices = defaultdict(list)
    monthly_quantity = defaultdict(lambda: [0, 0])
    cost_errors = captured_errors = balance_errors = negative_prefix = 0
    invalid_dates = sunday = 0
    opening_balance = 0
    canonical = []
    for row in rows:
        instant = dt.datetime.fromisoformat(row['occurred_at'])
        day = instant.astimezone(dt.timezone(dt.timedelta(hours=7))).date()
        month = day.strftime('%Y-%m')
        key = row['warehouse'], row['sku']
        amount = int(row['quantity'])
        incoming = row['kind'] == 'IN'
        bought, captured = Decimal(row['unit_cost']), Decimal(row['captured_cost'])
        before, average = balances[key], averages[key]
        if incoming:
            averages[key] = ((before * average + amount * bought) / Decimal(before + amount)).quantize(MICRO, rounding=ROUND_HALF_UP)
            cost_errors += captured != bought
            prices[row['sku']].add(bought)
            month_prices[month, row['category']].append(bought)
        else:
            captured_errors += captured != average
            last_out[key] = day
            if END - dt.timedelta(days=89) <= day <= END:
                outbound90[key] += amount
        balances[key] += amount if incoming else -amount
        first_seen.setdefault(key, day)
        negative_prefix += balances[key] < 0
        balance_errors += balances[key] != row['balance_after'] or row['delta'] != (amount if incoming else -amount)
        canonical.append({k: row[k] for k in ['code','kind','warehouse','sku','category','supplier','quantity','unit_cost','captured_cost','balance_after','delta','occurred_at']})
        if day < START:
            opening_balance += row['delta']
        if row['code'] not in documents:
            documents[row['code']] = {k: row[k] for k in ['code','kind','warehouse','occurred_at','supplier']}
            documents[row['code']]['day'] = day.isoformat()
            if not row['code'].startswith('HIST-V3-OPEN'):
                invalid_dates += not START <= day <= END
                sunday += day.weekday() == 6
                daily_documents[day.isoformat(), row['kind']] += 1
                monthly_documents[month, row['kind']] += 1
                iso = day.isocalendar()
                weekly_documents[f'{iso.year}-W{iso.week:02}', row['kind']] += 1
                warehouse_documents[row['warehouse']] += 1
        if START <= day <= END:
            daily_flows[day.isoformat()][0 if incoming else 1] += amount
            monthly_quantity[month][0 if incoming else 1] += amount
            if not incoming:
                sku_number = int(row['sku'][2:])
                group = 'A' if sku_number <= 100 else 'B' if sku_number <= 250 else 'C'
                demand_quantity[group] += amount
                category_month_quantity[month, row['category']] += amount
                category_month_lines[month, row['category']] += 1
    final_quantity_errors = final_cost_errors = 0
    states = Counter()
    slow = []
    for row in current:
        key = row['warehouse'], row['sku']
        final_quantity_errors += balances[key] != row['quantity']
        final_cost_errors += averages[key] != Decimal(row['average_cost'])
        enough = first_seen[key] <= END - dt.timedelta(days=90)
        dead = row['quantity'] > 0 and enough and last_out.get(key, dt.date.min) < END - dt.timedelta(days=89)
        state = 'OUT_OF_STOCK' if row['quantity'] == 0 else 'DEAD_STOCK' if dead else 'LOW_STOCK' if row['quantity'] < row['minimum'] else 'OVERSTOCK' if row['quantity'] > row['maximum'] else 'NORMAL'
        states[state] += 1
        if row['quantity'] > 0 and enough and 0 < outbound90[key] <= 5:
            slow.append({'warehouse': key[0], 'sku': key[1], 'outbound_90d': outbound90[key]})
    days = [START + dt.timedelta(days=n) for n in range((END - START).days + 1)]
    months = sorted({d.strftime('%Y-%m') for d in days})
    weeks = sorted({f'{d.isocalendar().year}-W{d.isocalendar().week:02}' for d in days})
    quarters = {f'{d.year}-Q{(d.month-1)//3+1}' for d in days}
    years = {d.year for d in days}
    record(1, 'Calendar coverage', 1096, len(days), len(days) == 1096)
    record(2, 'Monthly coverage', 36, len(months), len(months) == 36 and len(monthly_documents) == 72)
    record(3, 'ISO-week coverage including partial boundaries', 158, len(weeks), len(weeks) == 158)
    record(4, 'Leap day with real posted business records', '2024-02-29 present', daily_documents['2024-02-29','IN'] + daily_documents['2024-02-29','OUT'], daily_documents['2024-02-29','IN'] + daily_documents['2024-02-29','OUT'] > 0)
    for n, label, key, expected in [(5,'Opening documents','opening',200),(6,'Inbound business documents','inbound',6697),(7,'Outbound business documents','outbound',13390),(8,'Total documents','documents',20287),(9,'Total items','items',101435)]:
        record(n, label, expected, counts[key], counts[key] == expected)
    record(10, 'Five distinct products per document', 0, counts['bad_line_counts'], counts['bad_line_counts'] == 0)
    master_expected = {'products':500,'categories':8,'suppliers':20,'warehouses':2,'users':8,'roles':3}
    record(11, 'Master counts', master_expected, {k:counts[k] for k in master_expected}, all(counts[k] == v for k,v in master_expected.items()))
    record(12, 'Duplicate business codes', 0, counts['duplicate_codes'], counts['duplicate_codes'] == 0)
    record(13, 'Validated foreign-key constraints', 0, counts['unvalidated_foreign_keys'], counts['unvalidated_foreign_keys'] == 0)
    record(14, 'Nonpositive quantities/negative prices', 0, counts['invalid_quantities'], counts['invalid_quantities'] == 0)
    record(15, 'Every independent posting prefix nonnegative', 0, negative_prefix, negative_prefix == 0)
    record(16, 'Ledger balance_after and current quantities', {'balance_errors':0,'position_errors':0}, {'balance_errors':balance_errors,'position_errors':final_quantity_errors}, balance_errors == final_quantity_errors == 0)
    record(17, 'One movement per posted item', {'missing':0,'movements':101435}, {'missing':counts['missing_movements'],'movements':counts['movements']}, counts['missing_movements'] == 0 and counts['movements'] == 101435)
    record(18, 'One POST audit per document', 0, counts['missing_post_audit'], counts['missing_post_audit'] == 0)
    record(19, 'No Sunday business transactions', 0, sunday, sunday == 0)
    record(20, 'No business transactions outside specified period', 0, invalid_dates, invalid_dates == 0 and counts['not_posted'] == 0)
    monthly_observed = [{'month':month,'inbound_documents':monthly_documents[month,'IN'],'outbound_documents':monthly_documents[month,'OUT'],'inbound_quantity':monthly_quantity[month][0],'outbound_quantity':monthly_quantity[month][1]} for month in months]
    monthly_match = all(monthly_documents[month,'IN'] == MONTHLY_IN[n] and monthly_documents[month,'OUT'] == MONTHLY_OUT[n] for n,month in enumerate(months))
    sql_daily = read("SELECT json_agg(json_build_object('day',business_day,'kind',kind,'documents',documents) ORDER BY business_day,kind) FROM (SELECT (occurred_at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date AS business_day,kind,count(*) documents FROM stock_transactions WHERE code NOT LIKE 'HIST-V3-OPEN%' GROUP BY business_day,kind) x")
    record(21, 'Independent daily counts reconcile to exact monthly targets', '36 exact IN/OUT targets and direct SQL daily counts', {'monthly_match':monthly_match,'sql_matches_python':all(daily_documents[r['day'],r['kind']] == r['documents'] for r in sql_daily)}, monthly_match and all(daily_documents[r['day'],r['kind']] == r['documents'] for r in sql_daily))
    weekly_recount = Counter()
    for (day,kind),count in daily_documents.items():
        iso = dt.date.fromisoformat(day).isocalendar()
        weekly_recount[f'{iso.year}-W{iso.week:02}',kind] += count
    record(22, 'ISO weekly totals equal deduplicated daily documents', 'exact', {'weekly_buckets':len(weeks),'documents':sum(weekly_documents.values())}, weekly_recount == weekly_documents and sum(weekly_documents.values()) == 20087)
    quarter_counts, year_counts = Counter(), Counter()
    for row in monthly_observed:
        year, month = map(int,row['month'].split('-'))
        quarter_counts[year,(month-1)//3+1] += row['inbound_documents'] + row['outbound_documents']
        year_counts[year] += row['inbound_documents'] + row['outbound_documents']
    record(23, 'Quarter coverage and totals', {'buckets':13,'documents':20087}, {'buckets':len(quarter_counts),'documents':sum(quarter_counts.values())}, len(quarter_counts) == len(quarters) == 13 and sum(quarter_counts.values()) == 20087)
    record(24, 'Calendar year coverage and totals', {'buckets':4,'documents':20087}, {'buckets':len(year_counts),'documents':sum(year_counts.values())}, len(year_counts) == len(years) == 4 and sum(year_counts.values()) == 20087)
    sql_timeline = read("WITH days AS (SELECT generate_series('2023-12-01'::date,'2026-11-30'::date,'1 day')::date AS business_day), flow AS (SELECT (occurred_at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date AS business_day,sum(greatest(quantity_delta,0)) inbound,sum(greatest(-quantity_delta,0)) outbound FROM stock_movements WHERE occurred_at >= '2023-12-01T00:00:00+07:00' AND occurred_at < '2026-12-01T00:00:00+07:00' GROUP BY business_day), opening AS (SELECT coalesce(sum(quantity_delta),0) quantity FROM stock_movements WHERE occurred_at < '2023-12-01T00:00:00+07:00'), filled AS (SELECT d.business_day,coalesce(f.inbound,0) inbound,coalesce(f.outbound,0) outbound FROM days d LEFT JOIN flow f USING(business_day)), timeline AS (SELECT business_day,inbound,outbound,(SELECT quantity FROM opening)+sum(inbound-outbound) OVER(ORDER BY business_day)-inbound+outbound opening_stock,(SELECT quantity FROM opening)+sum(inbound-outbound) OVER(ORDER BY business_day) closing_stock FROM filled) SELECT json_agg(json_build_object('day',business_day,'inbound',inbound,'outbound',outbound,'opening_stock',opening_stock,'closing_stock',closing_stock) ORDER BY business_day) FROM timeline")
    daily_counts = []
    balance = opening_balance
    continuity = True
    zero_days = 0
    for day,row in zip(days,sql_timeline):
        inbound,outbound = daily_flows[day.isoformat()]
        after = balance + inbound - outbound
        continuity &= row['day'] == day.isoformat() and row['opening_stock'] == balance and row['closing_stock'] == after and row['inbound'] == inbound and row['outbound'] == outbound
        zero_days += inbound == outbound == 0
        daily_counts.append({'day':day.isoformat(),'inbound_documents':daily_documents[day.isoformat(),'IN'],'outbound_documents':daily_documents[day.isoformat(),'OUT'],'inbound_quantity':inbound,'outbound_quantity':outbound,'opening_stock':balance,'closing_stock':after})
        balance = after
    record(25, 'Direct SQL daily balances vs independent cumulative ledger', '1096 continuous buckets', {'buckets':len(sql_timeline),'closing_stock':balance,'matches':continuity}, continuity and len(sql_timeline) == 1096 and balance == sum(balances.values()))
    record(26, 'Zero-flow days retain actual closing stock', 'zero flows without zeroing balance', {'zero_days':zero_days,'sundays':sum(d.weekday() == 6 for d in days)}, continuity and zero_days >= sum(d.weekday() == 6 for d in days) and all(r['opening_stock'] == r['closing_stock'] for r in sql_timeline if r['inbound'] == r['outbound'] == 0))
    warehouse_share = {w:100*count/20087 for w,count in warehouse_documents.items()}
    warehouse_target = scenario['warehouse_share_percent']
    tolerance = scenario['warehouse_share_tolerance_percentage_points']
    record(27, 'Declared warehouse document-share tolerance', {'targets':warehouse_target,'percentage_point_tolerance':tolerance}, warehouse_share, all(abs(warehouse_share[f'WH{n+1:03}']-target) <= tolerance for n,target in enumerate(warehouse_target)))
    total_out = sum(demand_quantity.values())
    demand_share = {g:100*demand_quantity[g]/total_out for g in ['A','B','C']}
    demand_ok = all(abs(demand_share[g]-target) <= tol for g,target,tol in zip(['A','B','C'],scenario['demand_quantity_share_percent'],scenario['demand_share_tolerance_percentage_points']))
    record(28, 'Nonuniform demand segmentation by outbound QUANTITY', {'targets':scenario['demand_quantity_share_percent'],'tolerances':scenario['demand_share_tolerance_percentage_points']}, demand_share, demand_ok)
    category_variation = {}
    for category,peaks in zip(scenario['category_names'],scenario['category_peak_months']):
        peak,ordinary = [],[]
        for month in months:
            denominator = sum(category_month_lines[month,c] for c in scenario['category_names'])
            share = category_month_lines[month,category] / denominator if denominator else 0
            (peak if int(month[-2:]) in peaks else ordinary).append(share)
        ratio = statistics.mean(peak)/statistics.mean(ordinary) if statistics.mean(ordinary) else None
        category_variation[category] = {'peak_to_nonpeak_line_share_ratio':ratio,'distinct_monthly_outbound_quantities':len({category_month_quantity[m,category] for m in months})}
    record(29, 'Category peak selection effect and monthly variation', 'all 8 peak/nonpeak share ratios > 1 and >=12 distinct monthly quantities', category_variation, all(v['peak_to_nonpeak_line_share_ratio'] and v['peak_to_nonpeak_line_share_ratio'] > 1 and v['distinct_monthly_outbound_quantities'] >= 12 for v in category_variation.values()))
    varied_prices = sum(len(v) >= 2 for v in prices.values())
    record(30, 'Real purchase-price variation', '>=475 SKU with >=2 actual prices', {'skus_with_multiple_prices':varied_prices,'total_receipt_skus':len(prices)}, varied_prices >= 475)
    record(31, 'Independent Decimal half-up moving weighted average', {'receipt_cost_errors':0,'final_average_errors':0}, {'receipt_cost_errors':cost_errors,'final_average_errors':final_cost_errors,'positions':len(current),'ledger_rows':len(rows)}, cost_errors == final_cost_errors == 0)
    record(32, 'Outbound captured cost equals independent posting-time average', 0, {'errors':captured_errors,'outbound_lines':sum(r['kind'] == 'OUT' for r in rows)}, captured_errors == 0)
    events = []
    for event in scenario['scenario_events']:
        month = event['month']
        year,number = map(int,month.split('-'))
        previous = (dt.date(year,number,1)-dt.timedelta(days=1)).strftime('%Y-%m')
        affected = event['affected_categories'] or scenario['category_names']
        actual_prices = [v for c in affected for v in month_prices[month,c]]
        previous_prices = [v for c in affected for v in month_prices[previous,c]]
        events.append({**event,'measured':{'outbound_quantity':monthly_quantity[month][1],'previous_month_outbound_quantity':monthly_quantity[previous][1],'affected_category_outbound_lines':sum(category_month_lines[month,c] for c in affected),'previous_affected_category_outbound_lines':sum(category_month_lines[previous,c] for c in affected),'mean_received_unit_cost_unweighted_by_sku':str(sum(actual_prices,Decimal(0))/len(actual_prices)) if actual_prices else None,'previous_mean_received_unit_cost_unweighted_by_sku':str(sum(previous_prices,Decimal(0))/len(previous_prices)) if previous_prices else None},'interpretation':'Observed descriptive comparison. Product mix differs; no causal or like-for-like price claim.'})
    record(33, 'All synthetic events have independent observed measurements', 12, {'events':len(events),'event_ids':[e['event_id'] for e in events]}, len(events) == 12 and all(e['measured']['outbound_quantity'] > 0 for e in events))
    business = {'ledger':canonical,'inventory':current,'masters':read("SELECT json_build_object('products',(SELECT json_agg(json_build_object('sku',p.sku,'name',p.name,'category',c.code,'purchase_price',p.purchase_price::text) ORDER BY p.sku) FROM products p JOIN categories c ON c.id=p.category_id),'suppliers',(SELECT json_agg(json_build_object('code',code,'name',name) ORDER BY code) FROM suppliers),'warehouses',(SELECT json_agg(json_build_object('code',code,'name',name) ORDER BY code) FROM warehouses))")}
    digest = hashlib.sha256(json.dumps(business,sort_keys=True,ensure_ascii=False,separators=(',',':')).encode()).hexdigest()
    if args.reproduction_manifest:
        other = json.loads(args.reproduction_manifest.read_text(encoding='utf-8'))
        record(34, 'Separate real database reproduction content hash', other['deterministic_content_hash'], digest, other['database'] != args.database and other['deterministic_content_hash'] == digest)
    else:
        record(34, 'Separate real database reproduction content hash', 'matching independently seeded other database', None, status='NOT_RUN')
    for n,title,path in [(35,'Seed rerun is idempotent',args.idempotence_evidence),(37,'Injected seed failure rolls back and has no READY marker',args.failure_evidence)]:
        if path:
            evidence = json.loads(path.read_text(encoding='utf-8'))
            if n == 35:
                verified = evidence.get('exit_code') == 0 and bool(evidence.get('before_hash')) and evidence.get('before_hash') == evidence.get('after_hash') and evidence.get('business_hash_verified_before') == digest and evidence.get('database') == args.database
            else:
                verified = evidence.get('exit_code', 0) != 0 and evidence.get('after_counts') == {'users':0,'documents':0,'items':0,'movements':0,'seed_markers':0}
            record(n,title,'actual exit code and verified before/after state',evidence,verified)
        else:
            record(n,title,'actual execution evidence',None,status='NOT_RUN')
    invalid_log = ROOT / 'artifacts/v020/historical-plan-tests.log'
    invalid_seen = invalid_log.exists() and 'scenario_rejects_invalid_seed_dates_and_targets ... ok' in invalid_log.read_text(encoding='utf-8',errors='replace')
    record(36, 'Invalid fixed seed, date, group counts and monthly targets', 'rejected by actual Rust validator tests', {'targeted_test_log':str(invalid_log.relative_to(ROOT)),'passed':invalid_seen}, invalid_seen)
    original = json.loads((ROOT / 'artifacts/v020/baseline/preservation.json').read_text(encoding='utf-8'))
    changed = []
    for old_container,meta in original['old_databases'].items():
        for database,tables in meta.get('databases',{}).items():
            for table,expected in tables.items():
                if table == 'sessions':
                    continue
                assert re.fullmatch(r'[A-Za-z_][A-Za-z0-9_]*',table)
                actual = sql(old_container,database,'SELECT json_build_object(\'rows\',count(*),\'md5_canonical_rows\',md5(coalesce(string_agg(to_jsonb(t)::text,\'|\' ORDER BY to_jsonb(t)::text),\'\'))) FROM public."'+table+'" t')
                if actual != expected:
                    changed.append({'container':old_container,'database':database,'table':table})
    record(38, 'Existing golden/test/performance data preserved', 'no changed old tables except explicitly excluded auth sessions', {'changed_tables':[c for c in changed if c['container'] != 'ai-ims-postgres-1']}, not any(c['container'] != 'ai-ims-postgres-1' for c in changed))
    protected_unchanged = all(hashlib.sha256((ROOT / path).read_bytes()).hexdigest() == meta['sha256'] for path,meta in original['protected_files'].items())
    record(39, 'Existing demo databases/configuration/model preserved', 'no changed business/AI tables; old protected file hashes identical', {'changed_tables':[c for c in changed if c['container'] == 'ai-ims-postgres-1'],'protected_files_unchanged':protected_unchanged,'session_exclusion':'Baseline performance created eight legitimate authentication sessions only.'}, protected_unchanged and not any(c['container'] == 'ai-ims-postgres-1' for c in changed))
    if args.database == 'ai_ims_demo_v3':
        base = 'http://127.0.0.1:' + configuration['API_PORT'] + '/api/v1'
        assert int(configuration['API_PORT']) in [18082,8080]
        request = urllib.request.Request(base+'/auth/login',data=json.dumps({'username':'manager','password':configuration['SEED_PASSWORD']}).encode(),headers={'Content-Type':'application/json'})
        with urllib.request.urlopen(request,timeout=15) as response:
            token = json.load(response)['token']
        warehouse = read("SELECT to_json(id) FROM warehouses WHERE code='WH002'")
        try:
            urllib.request.urlopen(urllib.request.Request(base+'/reports?warehouse_id='+warehouse,headers={'Authorization':'Bearer '+token}),timeout=15)
            status = 200
        except urllib.error.HTTPError as error:
            status = error.code
        record(40, 'Historical manager cross-warehouse API access', 403, status, status == 403)
    else:
        record(40, 'Historical manager cross-warehouse API access', 'verified against primary historical API', 'not a serving database', status='NOT_RUN')
    checks.sort(key=lambda r:r['test_id'])
    assert len(checks) == 40 and len({r['test_id'] for r in checks}) == 40
    statuses = Counter(r['status'] for r in checks)
    validation = 'FAIL' if statuses['FAIL'] else 'PARTIAL' if statuses['NOT_RUN'] else 'PASS'
    flow_values = [sum(daily_flows[d.isoformat()]) for d in days]
    mean = statistics.mean(flow_values)
    variation = {'daily_flow_min':min(flow_values),'daily_flow_max':max(flow_values),'daily_flow_mean':mean,'daily_flow_median':statistics.median(flow_values),'daily_flow_stdev':statistics.pstdev(flow_values),'daily_flow_cv':statistics.pstdev(flow_values)/mean if mean else None,'distinct_daily_flows':len(set(flow_values)),'zero_day_rate':zero_days/1096,'warehouse_document_share_percent':warehouse_share,'demand_outbound_quantity_share_percent':demand_share,'category_seasonality':category_variation,'stock_states_exclusive':dict(states),'slow_moving_positions':len(slow),'multiple_purchase_prices_skus':varied_prices}
    seed_evidence = ROOT / ('artifacts/v020/historical-seed-first.json' if args.database == 'ai_ims_demo_v3' else 'artifacts/v020/historical-seed-repro.json')
    seed_run = json.loads(seed_evidence.read_text()) if seed_evidence.exists() else {}
    manifest = {'dataset_id':scenario['dataset_id'],'dataset_version':scenario['dataset_version'],'scenario_version':scenario['scenario_version'],'generator_version':scenario['generator_version'],'random_seed':scenario['random_seed'],'period_start':START.isoformat(),'period_end':END.isoformat(),'timezone':'Asia/Ho_Chi_Minh','database':args.database,'generation_started_at':seed_run.get('started_at'),'generation_completed_at':seed_run.get('completed_at'),'source_code_revision':original['revision']+' + uncommitted v0.2.0 working changes','source_hashes':{p:hashlib.sha256((ROOT/p).read_bytes()).hexdigest() for p in ['services/backend/src/seed.rs','services/backend/src/seed/historical.rs','services/backend/migrations/0001_core.sql','datasets/historical-v3.json']},'warehouse_count':counts['warehouses'],'product_count':counts['products'],'supplier_count':counts['suppliers'],'opening_document_count':counts['opening'],'inbound_document_count':counts['inbound'],'outbound_document_count':counts['outbound'],'transaction_item_count':counts['items'],'movement_count':counts['movements'],'actual_counts':counts,'monthly_counts':monthly_observed,'weekly_counts':[{'iso_week':w,'inbound_documents':weekly_documents[w,'IN'],'outbound_documents':weekly_documents[w,'OUT']} for w in weeks],'daily_counts':daily_counts,'target_distributions':{k:scenario[k] for k in ['warehouse_share_percent','warehouse_share_tolerance_percentage_points','demand_quantity_share_percent','demand_share_tolerance_percentage_points','stock_state_reference_percent','stock_reference_policy']},'actual_distributions':variation,'scenario_events':events,'validation_status':validation,'deterministic_content_hash':digest,'canonical_serialization':'UTF-8 JSON sort_keys=True, ensure_ascii=False, separators=(comma,colon); ledger sorted occurred_at/code/sku; inventory/masters sorted warehouse+sku/code. SHA256. Exact decimal strings retained.','excluded_nondeterministic_fields':['password_hash','sessions','role UUIDs','item/movement/audit UUIDs','creation/posting/update timestamps','migration execution time'],'known_limitations':['Historical monetary valuation unsupported.','Stock-state percentages are descriptive references, not exact quotas.','Supplier lead-time assumptions are not operational facts.','Event measurements do not establish causality.']}
    (out/'manifest.json').write_text(json.dumps(manifest,ensure_ascii=False,indent=2),encoding='utf-8')
    report = {'status':validation,'executed_at':dt.datetime.now(dt.timezone.utc).isoformat(),'duration_seconds':time.perf_counter()-began,'database':args.database,'case_status_counts':dict(statuses),'test_definitions':40,'automated_verifier_functions':1,'ledger_rows_independently_replayed':len(rows),'final_positions_independently_compared':len(current),'checks':checks,'variation':variation,'deterministic_content_hash':digest,'oracle':'Python Decimal precision 60, ROUND_HALF_UP to 6 places; no production generator or analytics implementation imported.'}
    (out/'report.json').write_text(json.dumps(report,ensure_ascii=False,indent=2),encoding='utf-8')
    print(json.dumps({'status':validation,'case_status_counts':dict(statuses),'actual_counts':counts,'variation':variation,'failed_cases':[r['test_id'] for r in checks if r['status']=='FAIL'],'pending_cases':[r['test_id'] for r in checks if r['status']=='NOT_RUN'],'manifest':str((out/'manifest.json').relative_to(ROOT))},ensure_ascii=False,indent=2))
    raise SystemExit(1 if statuses['FAIL'] else 2 if statuses['NOT_RUN'] else 0)


if __name__ == '__main__':
    main()
