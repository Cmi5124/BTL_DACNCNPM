"""Read-only SQL snapshots for stock documents operated through native UI."""
import argparse
import datetime
import json
from pathlib import Path
import re
import subprocess

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / 'artifacts/test-results/native-installed'
fixture = json.loads((OUT / 'fixture.json').read_text(encoding='utf-8-sig'))
assert fixture['database'] == 'ai_ims_demo_v2'
product = fixture['product_id']
warehouse = fixture['warehouse_id']
assert all(char in '0123456789abcdef-' for char in product + warehouse)
query = f"""SELECT jsonb_build_object(
 'inventory',(SELECT to_jsonb(i)||jsonb_build_object('average_cost',average_cost::text) FROM inventory i WHERE product_id='{product}' AND warehouse_id='{warehouse}'),
 'documents',coalesce((SELECT jsonb_agg(to_jsonb(d) ORDER BY occurred_at,id) FROM (SELECT t.id,t.code,t.kind,t.status,t.notes,t.occurred_at,t.posted_at,u.username created_by,p.username posted_by,it.quantity,it.unit_cost::text,it.posted_unit_cost::text FROM stock_transactions t JOIN stock_transaction_items it ON it.transaction_id=t.id JOIN users u ON u.id=t.created_by LEFT JOIN users p ON p.id=t.posted_by WHERE it.product_id='{product}' AND t.warehouse_id='{warehouse}') d),'[]'),
 'movements',coalesce((SELECT jsonb_agg(to_jsonb(m)||jsonb_build_object('unit_cost',unit_cost::text) ORDER BY created_at,id) FROM stock_movements m WHERE product_id='{product}' AND warehouse_id='{warehouse}'),'[]'),
 'audit',coalesce((SELECT jsonb_agg(to_jsonb(a) ORDER BY created_at,id) FROM audit_logs a WHERE entity_id IN (SELECT transaction_id FROM stock_transaction_items WHERE product_id='{product}')),'[]'))"""
result = subprocess.run(['docker', 'exec', 'ai-ims-postgres-1', 'psql', '-U', 'ai_ims_migrator', '-d', 'ai_ims_demo_v2', '-At', '-v', 'ON_ERROR_STOP=1', '-c', query], capture_output=True, text=True, encoding='utf-8', check=True, timeout=20)
snapshot = json.loads(result.stdout)
parser = argparse.ArgumentParser()
parser.add_argument('stage')
parser.add_argument('--quantity', type=int, required=True)
args = parser.parse_args()
if not re.fullmatch(r'[a-zA-Z0-9_-]+', args.stage) or args.quantity < 0:
    parser.error('Stage must be a simple filename and expected quantity nonnegative.')
quantity = snapshot['inventory']['quantity'] if snapshot['inventory'] else 0
assert quantity == args.quantity, (quantity, args.quantity)
assert sum(row['quantity_delta'] for row in snapshot['movements']) == quantity
assert len(snapshot['movements']) == sum(row['status'] == 'POSTED' for row in snapshot['documents'])
snapshot.update(status='PASS', stage=args.stage, executed_at=datetime.datetime.now(datetime.timezone.utc).isoformat(), sql=query, expected_quantity=args.quantity)
(OUT / (args.stage + '.json')).write_text(json.dumps(snapshot, ensure_ascii=False, indent=2), encoding='utf-8')
print(json.dumps({'status': 'PASS', 'stage': args.stage, 'quantity': quantity, 'documents': [{'kind': row['kind'], 'status': row['status'], 'quantity': row['quantity'], 'created_by': row['created_by'], 'posted_by': row['posted_by']} for row in snapshot['documents']], 'movements': len(snapshot['movements'])}))
