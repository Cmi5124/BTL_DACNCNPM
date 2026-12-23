WITH allowed AS (
 SELECT w.* FROM warehouses w WHERE ($1 OR EXISTS(SELECT 1 FROM user_warehouses uw WHERE uw.user_id=$2 AND uw.warehouse_id=w.id)) AND ($3::uuid IS NULL OR w.id=$3)
), positions AS (
 SELECT i.*,p.sku,p.name,p.category_id,p.active,p.purchase_price,c.name category_name,w.code warehouse_code,w.name warehouse_name,
 CASE WHEN quantity<minimum_stock THEN 'LOW_STOCK' WHEN quantity>maximum_stock THEN 'OVERSTOCK' ELSE 'NORMAL' END stock_status,
 CASE WHEN quantity<minimum_stock THEN greatest(0,target_stock-quantity) ELSE 0 END recommended_quantity
 FROM inventory i JOIN products p ON p.id=i.product_id JOIN categories c ON c.id=p.category_id JOIN allowed w ON w.id=i.warehouse_id
 WHERE ($4::uuid IS NULL OR p.category_id=$4) AND ($10::text IS NULL OR p.sku=$10)
), current_rows AS (SELECT * FROM positions WHERE ($8::text IS NULL OR stock_status=$8)), ledger AS (
 SELECT m.*,t.kind,p.sku,p.name,p.category_id FROM stock_movements m JOIN allowed w ON w.id=m.warehouse_id JOIN products p ON p.id=m.product_id JOIN stock_transactions t ON t.id=m.transaction_id AND (NOT $11::boolean OR t.created_by=$2) WHERE ($4::uuid IS NULL OR p.category_id=$4) AND ($10::text IS NULL OR p.sku=$10)
), period AS (
 SELECT * FROM ledger WHERE occurred_at >= $5::date::timestamp AT TIME ZONE 'Asia/Ho_Chi_Minh' AND occurred_at < ($6::date+1)::timestamp AT TIME ZONE 'Asia/Ho_Chi_Minh' AND ($7::text IS NULL OR kind=$7)
), daily AS (
 SELECT (occurred_at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date AS "day",sum(greatest(0,quantity_delta)) inbound,sum(greatest(0,-quantity_delta)) outbound FROM period GROUP BY "day" ORDER BY "day"
), buckets AS (
 SELECT generate_series(date_trunc($9,$5::date::timestamp),date_trunc($9,$6::date::timestamp),CASE $9 WHEN 'day' THEN interval '1 day' WHEN 'week' THEN interval '1 week' WHEN 'month' THEN interval '1 month' WHEN 'quarter' THEN interval '3 months' ELSE interval '1 year' END)::date bucket
), grouped AS (
 SELECT date_trunc($9,occurred_at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date bucket,
 sum(greatest(0,quantity_delta)) inbound,sum(greatest(0,-quantity_delta)) outbound,
 count(DISTINCT transaction_id) transaction_count,count(DISTINCT transaction_id) FILTER(WHERE kind='IN') inbound_documents,count(DISTINCT transaction_id) FILTER(WHERE kind='OUT') outbound_documents FROM period GROUP BY bucket
), unfiltered_grouped AS (
 SELECT date_trunc($9,occurred_at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date bucket,sum(quantity_delta) net_delta FROM ledger WHERE occurred_at >= $5::date::timestamp AT TIME ZONE 'Asia/Ho_Chi_Minh' AND occurred_at < ($6::date+1)::timestamp AT TIME ZONE 'Asia/Ho_Chi_Minh' GROUP BY bucket
), timeline AS (
 SELECT b.bucket,greatest(b.bucket,$5::date) range_start,least((b.bucket+CASE $9 WHEN 'day' THEN interval '1 day' WHEN 'week' THEN interval '1 week' WHEN 'month' THEN interval '1 month' WHEN 'quarter' THEN interval '3 months' ELSE interval '1 year' END-interval '1 day')::date,$6::date) range_end,
 coalesce(g.inbound,0) inbound,coalesce(g.outbound,0) outbound,coalesce(g.transaction_count,0) transaction_count,coalesce(g.inbound_documents,0) inbound_documents,coalesce(g.outbound_documents,0) outbound_documents,
 (SELECT coalesce(sum(quantity_delta),0) FROM ledger WHERE occurred_at < $5::date::timestamp AT TIME ZONE 'Asia/Ho_Chi_Minh')+coalesce(sum(coalesce(u.net_delta,0)) OVER(ORDER BY b.bucket ROWS BETWEEN UNBOUNDED PRECEDING AND 1 PRECEDING),0) opening_stock,
 (SELECT coalesce(sum(quantity_delta),0) FROM ledger WHERE occurred_at < $5::date::timestamp AT TIME ZONE 'Asia/Ho_Chi_Minh')+sum(coalesce(u.net_delta,0)) OVER(ORDER BY b.bucket) closing_stock
 FROM buckets b LEFT JOIN grouped g USING(bucket) LEFT JOIN unfiltered_grouped u USING(bucket) ORDER BY b.bucket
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
 SELECT t.* FROM stock_transactions t JOIN allowed w ON w.id=t.warehouse_id WHERE (NOT $11::boolean OR t.created_by=$2) AND (($4::uuid IS NULL AND $10::text IS NULL) OR EXISTS(SELECT 1 FROM stock_transaction_items it JOIN products p ON p.id=it.product_id WHERE it.transaction_id=t.id AND ($4::uuid IS NULL OR p.category_id=$4) AND ($10::text IS NULL OR p.sku=$10))) AND ($7::text IS NULL OR t.kind=$7)
), history_bounds AS (
 SELECT min((m.occurred_at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date) first_date,max((m.occurred_at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date) last_date FROM stock_movements m JOIN allowed w ON w.id=m.warehouse_id
 WHERE NOT $11::boolean OR EXISTS (SELECT 1 FROM stock_transactions t WHERE t.id=m.transaction_id AND t.created_by=$2)
), extended_calendar AS (
 SELECT generate_series($5::date-29,$6::date,interval '1 day')::date business_day
), extended_flow AS (
 SELECT (occurred_at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date business_day,sum(greatest(quantity_delta,0)) inbound,sum(greatest(-quantity_delta,0)) outbound
 FROM ledger WHERE occurred_at >= ($5::date-29)::timestamp AT TIME ZONE 'Asia/Ho_Chi_Minh' AND occurred_at < ($6::date+1)::timestamp AT TIME ZONE 'Asia/Ho_Chi_Minh' AND ($7::text IS NULL OR kind=$7) GROUP BY business_day
), filled_daily AS (
 SELECT c.business_day,coalesce(f.inbound,0) inbound,coalesce(f.outbound,0) outbound FROM extended_calendar c LEFT JOIN extended_flow f USING(business_day)
), rolling AS (
 SELECT business_day,inbound,outbound,round(avg(outbound) OVER(ORDER BY business_day ROWS BETWEEN 6 PRECEDING AND CURRENT ROW),6)::text ma7,round(avg(outbound) OVER(ORDER BY business_day ROWS BETWEEN 29 PRECEDING AND CURRENT ROW),6)::text ma30 FROM filled_daily
), rolling_display AS (
 SELECT r.business_day,r.inbound,r.outbound,
 CASE WHEN r.business_day>=h.first_date+6 AND r.business_day<=h.last_date THEN r.ma7 ELSE NULL END ma7,
 CASE WHEN r.business_day>=h.first_date+29 AND r.business_day<=h.last_date THEN r.ma30 ELSE NULL END ma30,
 CASE WHEN r.business_day>=h.first_date+6 AND r.business_day<=h.last_date THEN 'DEFINED' ELSE 'INSUFFICIENT_DATA' END ma7_status,
 CASE WHEN r.business_day>=h.first_date+29 AND r.business_day<=h.last_date THEN 'DEFINED' ELSE 'INSUFFICIENT_DATA' END ma30_status
 FROM rolling r CROSS JOIN history_bounds h WHERE r.business_day >= $5::date ORDER BY r.business_day
), historical_positions AS (
 SELECT warehouse_id,product_id,sku,name,min((occurred_at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date) first_seen,
 max((occurred_at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date) FILTER(WHERE quantity_delta<0) last_outbound,
 sum(quantity_delta) quantity,coalesce(sum(-quantity_delta) FILTER(WHERE quantity_delta<0 AND occurred_at>=($6::date-89)::timestamp AT TIME ZONE 'Asia/Ho_Chi_Minh'),0) outbound_90d
 FROM ledger WHERE occurred_at<($6::date+1)::timestamp AT TIME ZONE 'Asia/Ho_Chi_Minh' GROUP BY warehouse_id,product_id,sku,name
), activity AS (
 SELECT p.*,w.code warehouse_code,(p.first_seen<=$6::date-90 AND $6::date<=h.last_date) observation_sufficient,
 (p.quantity>0 AND p.first_seen<=$6::date-90 AND (p.last_outbound IS NULL OR p.last_outbound<=$6::date-90) AND $6::date<=h.last_date) dead_stock,
 (p.quantity>0 AND p.first_seen<=$6::date-90 AND p.outbound_90d BETWEEN 1 AND 5 AND $6::date<=h.last_date) slow_moving
 FROM historical_positions p JOIN allowed w ON w.id=p.warehouse_id CROSS JOIN history_bounds h WHERE NOT $11::boolean
), category_flow AS (
 SELECT c.id,c.name,sum(greatest(p.quantity_delta,0)) inbound,sum(greatest(-p.quantity_delta,0)) outbound,count(DISTINCT p.transaction_id) document_count,count(DISTINCT p.product_id) active_skus FROM period p JOIN categories c ON c.id=p.category_id GROUP BY c.id,c.name ORDER BY c.name
), warehouse_flow AS (
 SELECT w.id,w.code,w.name,coalesce(sum(greatest(p.quantity_delta,0)),0) inbound,coalesce(sum(greatest(-p.quantity_delta,0)),0) outbound,count(DISTINCT p.transaction_id) document_count,count(DISTINCT p.product_id) active_skus FROM allowed w LEFT JOIN period p ON p.warehouse_id=w.id GROUP BY w.id,w.code,w.name ORDER BY w.code
), purchase_trend AS (
 SELECT date_trunc('month',l.occurred_at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date bucket,l.sku,sum(l.quantity_delta) received_quantity,round(sum(l.quantity_delta*l.unit_cost)/nullif(sum(l.quantity_delta),0),6)::text weighted_purchase_price,min(l.unit_cost)::text minimum_price,max(l.unit_cost)::text maximum_price,count(DISTINCT l.transaction_id) receipt_count
 FROM ledger l WHERE $10::text IS NOT NULL AND l.quantity_delta>0 AND l.occurred_at >= $5::date::timestamp AT TIME ZONE 'Asia/Ho_Chi_Minh' AND l.occurred_at<($6::date+1)::timestamp AT TIME ZONE 'Asia/Ho_Chi_Minh' GROUP BY bucket,l.sku ORDER BY bucket,l.sku
), comparison_ranges AS (
 SELECT 'MoM' label,($5::date-interval '1 month')::date previous_start,
 CASE WHEN $6::date=(date_trunc('month',$6::date::timestamp)+interval '1 month'-interval '1 day')::date THEN (date_trunc('month',$6::date::timestamp)-interval '1 day')::date ELSE ($6::date-interval '1 month')::date END previous_end
 UNION ALL SELECT 'YoY',($5::date-interval '1 year')::date,
 CASE WHEN $6::date=(date_trunc('month',$6::date::timestamp)+interval '1 month'-interval '1 day')::date THEN (date_trunc('month',$6::date::timestamp-interval '1 year')+interval '1 month'-interval '1 day')::date ELSE ($6::date-interval '1 year')::date END
), comparison_values AS (
 SELECT r.*,h.first_date,h.last_date,(SELECT coalesce(sum(greatest(-quantity_delta,0)),0) FROM period) current_outbound,
 (SELECT coalesce(sum(greatest(-l.quantity_delta,0)),0) FROM ledger l WHERE l.occurred_at>=r.previous_start::timestamp AT TIME ZONE 'Asia/Ho_Chi_Minh' AND l.occurred_at<(r.previous_end+1)::timestamp AT TIME ZONE 'Asia/Ho_Chi_Minh' AND ($7::text IS NULL OR l.kind=$7)) previous_outbound
 FROM comparison_ranges r CROSS JOIN history_bounds h
), period_comparisons AS (
 SELECT label,previous_start,previous_end,current_outbound,previous_outbound,
 CASE WHEN previous_start<first_date OR $5::date<first_date OR $6::date>last_date OR first_date IS NULL THEN 'INSUFFICIENT_DATA' WHEN previous_outbound=0 THEN 'UNDEFINED_ZERO_DENOMINATOR' ELSE 'DEFINED' END status,
 CASE WHEN previous_start>=first_date AND $5::date>=first_date AND $6::date<=last_date AND previous_outbound<>0 THEN round(100*(current_outbound-previous_outbound)/previous_outbound,6)::text ELSE NULL END outbound_growth_percent FROM comparison_values ORDER BY label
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
 'recent_transactions',coalesce((SELECT jsonb_agg(to_jsonb(t)) FROM (SELECT id,code,warehouse_id,kind,status,occurred_at FROM scoped_documents WHERE occurred_at >= $5::date::timestamp AT TIME ZONE 'Asia/Ho_Chi_Minh' AND occurred_at < ($6::date+1)::timestamp AT TIME ZONE 'Asia/Ho_Chi_Minh' ORDER BY occurred_at DESC,id LIMIT 10) t),'[]'),
 'historical',jsonb_build_object(
 'quantity_basis','POSTED_LEDGER_BY_BUSINESS_TIME','monetary_valuation','UNSUPPORTED','activity_basis','ALL_POSTED_TYPES','comparison_basis','CALENDAR_SHIFT_OF_SELECTED_RANGE','purchase_trend_basis','POSTED_RECEIPTS_INDEPENDENT_OF_KIND_FILTER',
 'coverage',(SELECT jsonb_build_object('first_movement',first_date,'last_movement',last_date,'basis',CASE WHEN $11::boolean THEN 'OWN_DOCUMENTS' ELSE 'AUTHORIZED_WAREHOUSE_MOVEMENTS_INDEPENDENT_OF_SKU_CATEGORY_FILTER' END) FROM history_bounds),
 'metrics',jsonb_build_object('inbound_documents',(SELECT count(DISTINCT transaction_id) FROM period WHERE kind='IN'),'outbound_documents',(SELECT count(DISTINCT transaction_id) FROM period WHERE kind='OUT'),'active_skus',(SELECT count(DISTINCT product_id) FROM period),'net_movement',(SELECT coalesce(sum(quantity_delta),0) FROM period),'days_without_movement',(SELECT count(*) FROM rolling_display WHERE inbound=0 AND outbound=0),'dead_stock_count',(SELECT count(*) FROM activity WHERE dead_stock),'slow_moving_count',(SELECT count(*) FROM activity WHERE slow_moving)),
 'daily',coalesce((SELECT jsonb_agg(to_jsonb(r) ORDER BY business_day) FROM rolling_display r),'[]'),
 'comparisons',coalesce((SELECT jsonb_agg(to_jsonb(c) ORDER BY label) FROM period_comparisons c),'[]'),
 'warehouse_flows',coalesce((SELECT jsonb_agg(to_jsonb(w) ORDER BY code) FROM warehouse_flow w),'[]'),
 'category_flows',coalesce((SELECT jsonb_agg(to_jsonb(c) ORDER BY name) FROM category_flow c),'[]'),
 'slow_moving',coalesce((SELECT jsonb_agg(to_jsonb(a) ORDER BY sku,warehouse_code) FROM activity a WHERE slow_moving),'[]'),
 'dead_stock',coalesce((SELECT jsonb_agg(to_jsonb(a) ORDER BY sku,warehouse_code) FROM activity a WHERE dead_stock),'[]'),
 'purchase_price_trend',coalesce((SELECT jsonb_agg(to_jsonb(p) ORDER BY bucket) FROM purchase_trend p),'[]'),
 'purchase_trend_requires_sku',($10::text IS NULL),
 'classification_policy',jsonb_build_object('minimum_observation_days',90,'dead_stock_days_without_outbound',90,'slow_moving_window_days',90,'slow_moving_outbound_minimum',1,'slow_moving_outbound_maximum',5,'as_of',$6::date))
)
