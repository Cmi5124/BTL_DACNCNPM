WITH allowed AS (
 SELECT w.* FROM warehouses w WHERE ($1 OR EXISTS(SELECT 1 FROM user_warehouses uw WHERE uw.user_id=$2 AND uw.warehouse_id=w.id)) AND ($3::uuid IS NULL OR w.id=$3)
), positions AS (
 SELECT i.*,p.sku,p.name,p.category_id,p.active,p.purchase_price,c.name category_name,w.code warehouse_code,w.name warehouse_name,
 CASE WHEN quantity<minimum_stock THEN 'LOW_STOCK' WHEN quantity>maximum_stock THEN 'OVERSTOCK' ELSE 'NORMAL' END stock_status,
 CASE WHEN quantity<minimum_stock THEN greatest(0,target_stock-quantity) ELSE 0 END recommended_quantity
 FROM inventory i JOIN products p ON p.id=i.product_id JOIN categories c ON c.id=p.category_id JOIN allowed w ON w.id=i.warehouse_id
 WHERE ($4::uuid IS NULL OR p.category_id=$4)
), current_rows AS (SELECT * FROM positions WHERE ($8::text IS NULL OR stock_status=$8)), ledger AS (
 SELECT m.*,t.kind,p.sku,p.name FROM stock_movements m JOIN allowed w ON w.id=m.warehouse_id JOIN products p ON p.id=m.product_id JOIN stock_transactions t ON t.id=m.transaction_id WHERE ($4::uuid IS NULL OR p.category_id=$4)
), period AS (
 SELECT * FROM ledger WHERE occurred_at >= $5::date::timestamp AT TIME ZONE 'Asia/Ho_Chi_Minh' AND occurred_at < ($6::date+1)::timestamp AT TIME ZONE 'Asia/Ho_Chi_Minh' AND ($7::text IS NULL OR kind=$7)
), daily AS (
 SELECT (occurred_at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date AS "day",sum(greatest(0,quantity_delta)) inbound,sum(greatest(0,-quantity_delta)) outbound FROM period GROUP BY "day" ORDER BY "day"
), buckets AS (
 SELECT generate_series(date_trunc($9,$5::date::timestamp),date_trunc($9,$6::date::timestamp),CASE $9 WHEN 'day' THEN interval '1 day' WHEN 'month' THEN interval '1 month' ELSE interval '1 year' END)::date bucket
), grouped AS (
 SELECT date_trunc($9,occurred_at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date bucket,
 sum(greatest(0,quantity_delta)) inbound,sum(greatest(0,-quantity_delta)) outbound,
 count(DISTINCT transaction_id) transaction_count FROM period GROUP BY bucket
), timeline AS (
 SELECT b.bucket,coalesce(g.inbound,0) inbound,coalesce(g.outbound,0) outbound,coalesce(g.transaction_count,0) transaction_count
 FROM buckets b LEFT JOIN grouped g USING(bucket) ORDER BY b.bucket
), product_report AS (
 SELECT m.warehouse_id,m.product_id,w.code warehouse_code,w.name warehouse_name,m.sku,m.name,
 coalesce(sum(quantity_delta) FILTER(WHERE occurred_at < $5::date::timestamp AT TIME ZONE 'Asia/Ho_Chi_Minh'),0) opening_stock,
 coalesce(sum(greatest(0,quantity_delta)) FILTER(WHERE occurred_at >= $5::date::timestamp AT TIME ZONE 'Asia/Ho_Chi_Minh' AND ($7::text IS NULL OR kind=$7)),0) inbound,
 coalesce(sum(greatest(0,-quantity_delta)) FILTER(WHERE occurred_at >= $5::date::timestamp AT TIME ZONE 'Asia/Ho_Chi_Minh' AND ($7::text IS NULL OR kind=$7)),0) outbound,
 sum(quantity_delta) closing_stock
 FROM ledger m JOIN allowed w ON w.id=m.warehouse_id
 WHERE occurred_at < ($6::date+1)::timestamp AT TIME ZONE 'Asia/Ho_Chi_Minh'
 GROUP BY m.warehouse_id,m.product_id,w.code,w.name,m.sku,m.name
), category_values AS (
 SELECT category_name name,sum(quantity*average_cost)::text value FROM current_rows GROUP BY category_name ORDER BY category_name
), top_out AS (
 SELECT product_id,sku,name,sum(-quantity_delta) quantity FROM period WHERE quantity_delta<0 GROUP BY product_id,sku,name ORDER BY quantity DESC,sku LIMIT 10
), comparison AS (
 SELECT w.id,w.code,w.name,coalesce(sum(p.quantity),0) quantity,coalesce(sum(p.quantity*p.average_cost),0)::text value FROM allowed w LEFT JOIN positions p ON p.warehouse_id=w.id GROUP BY w.id,w.code,w.name ORDER BY w.code
), scoped_documents AS (
 SELECT t.* FROM stock_transactions t JOIN allowed w ON w.id=t.warehouse_id WHERE ($4::uuid IS NULL OR EXISTS(SELECT 1 FROM stock_transaction_items it JOIN products p ON p.id=it.product_id WHERE it.transaction_id=t.id AND p.category_id=$4)) AND ($7::text IS NULL OR t.kind=$7)
)
SELECT jsonb_build_object(
 'as_of',now(),'source','PostgreSQL analytics service','valuation_basis','CURRENT_INVENTORY','purchase_price_basis','CURRENT_WEIGHTED_AVERAGE_ASSUMPTION',
 'period',jsonb_build_object('start',$5::date,'end',$6::date,'timezone','Asia/Ho_Chi_Minh'),
 'granularity',$9::text,
 'metrics',jsonb_build_object(
 'current_quantity',(SELECT coalesce(sum(quantity),0) FROM current_rows),
 'inventory_value',(SELECT coalesce(sum(quantity*average_cost),0)::text FROM current_rows),
 'total_skus',(SELECT count(DISTINCT product_id) FROM current_rows),'inventory_positions',(SELECT count(*) FROM current_rows),
 'opening_stock',(SELECT coalesce(sum(quantity_delta),0) FROM ledger WHERE occurred_at < $5::date::timestamp AT TIME ZONE 'Asia/Ho_Chi_Minh'),
 'inbound',(SELECT coalesce(sum(greatest(0,quantity_delta)),0) FROM period),'outbound',(SELECT coalesce(sum(greatest(0,-quantity_delta)),0) FROM period),
 'closing_stock',(SELECT coalesce(sum(quantity_delta),0) FROM ledger WHERE occurred_at < ($6::date+1)::timestamp AT TIME ZONE 'Asia/Ho_Chi_Minh'),
 'low_stock_count',(SELECT count(*) FROM current_rows WHERE stock_status='LOW_STOCK'),'overstock_count',(SELECT count(*) FROM current_rows WHERE stock_status='OVERSTOCK'),
 'low_stock_rate',(SELECT coalesce(round(100.0*count(*) FILTER(WHERE stock_status='LOW_STOCK')/nullif(count(*),0),2),0) FROM current_rows),
 'overstock_rate',(SELECT coalesce(round(100.0*count(*) FILTER(WHERE stock_status='OVERSTOCK')/nullif(count(*),0),2),0) FROM current_rows),
 'estimated_restock_cost',(SELECT coalesce(sum(recommended_quantity*average_cost),0)::text FROM current_rows),
 'pending_count',(SELECT count(*) FROM scoped_documents WHERE status='PENDING'),
 'posted_count',(SELECT count(DISTINCT transaction_id) FROM period)),
 'inventory',coalesce((SELECT jsonb_agg(to_jsonb(i)||jsonb_build_object('average_cost',average_cost::text,'purchase_price',purchase_price::text,'inventory_value',(quantity*average_cost)::text,'estimated_restock_cost',(recommended_quantity*average_cost)::text) ORDER BY sku,warehouse_code) FROM current_rows i),'[]'),
 'daily',coalesce((SELECT jsonb_agg(to_jsonb(d)) FROM daily d),'[]'),
 'timeline',coalesce((SELECT jsonb_agg(to_jsonb(t) ORDER BY bucket) FROM timeline t),'[]'),
 'product_report',coalesce((SELECT jsonb_agg(to_jsonb(p) ORDER BY sku,warehouse_code) FROM product_report p),'[]'),
 'category_values',coalesce((SELECT jsonb_agg(to_jsonb(c)) FROM category_values c),'[]'),
 'top_outbound',coalesce((SELECT jsonb_agg(to_jsonb(t)) FROM top_out t),'[]'),
 'warehouse_comparison',coalesce((SELECT jsonb_agg(to_jsonb(w)) FROM comparison w),'[]'),
 'recent_transactions',coalesce((SELECT jsonb_agg(to_jsonb(t)) FROM (SELECT id,code,warehouse_id,kind,status,occurred_at FROM scoped_documents WHERE occurred_at >= $5::date::timestamp AT TIME ZONE 'Asia/Ho_Chi_Minh' AND occurred_at < ($6::date+1)::timestamp AT TIME ZONE 'Asia/Ho_Chi_Minh' ORDER BY occurred_at DESC,id LIMIT 10) t),'[]')
)
