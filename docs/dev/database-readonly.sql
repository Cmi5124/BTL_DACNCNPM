-- Executed with ai_ims_inspector. These are examples, never migration commands.
BEGIN READ ONLY;
SET LOCAL TIME ZONE 'Asia/Ho_Chi_Minh';
SET LOCAL statement_timeout = '5s';

-- Actual dataset cardinalities, not constants supplied to the UI.
SELECT (SELECT count(*) FROM products) skus,
       (SELECT count(*) FROM stock_transactions) documents,
       (SELECT count(*) FROM stock_transaction_items) items,
       (SELECT count(*) FROM stock_movements) movements;

-- Business timestamps determine the month. Opening documents are before Dec 2023.
SELECT to_char(occurred_at AT TIME ZONE 'Asia/Ho_Chi_Minh','YYYY-MM') AS business_month,
       count(*) FILTER (WHERE kind='IN') inbound_documents,
       count(*) FILTER (WHERE kind='OUT') outbound_documents
FROM stock_transactions WHERE status='POSTED'
  AND occurred_at >= '2023-12-01 00:00:00+07'
  AND occurred_at < '2026-12-01 00:00:00+07'
GROUP BY business_month ORDER BY business_month;

-- Dense daily flow, including Sundays with zero movements.
WITH calendar AS (
 SELECT generate_series('2026-11-01'::date,'2026-11-30'::date,interval '1 day')::date business_day
), daily AS (
 SELECT (occurred_at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date business_day,
        sum(greatest(quantity_delta,0)) inbound,sum(greatest(-quantity_delta,0)) outbound
 FROM stock_movements GROUP BY business_day
)
SELECT c.business_day,coalesce(d.inbound,0) inbound,coalesce(d.outbound,0) outbound
FROM calendar c LEFT JOIN daily d USING(business_day) ORDER BY business_day;

-- Zero mismatches is required. Never modify inventory to make this pass.
SELECT count(*) ledger_balance_mismatches FROM inventory i
WHERE i.quantity<>(SELECT coalesce(sum(m.quantity_delta),0) FROM stock_movements m
 WHERE m.warehouse_id=i.warehouse_id AND m.product_id=i.product_id);

-- Current value only; do not reinterpret it as historical value or revenue.
SELECT w.code,sum(i.quantity) quantity,sum(i.quantity*i.average_cost)::text current_inventory_value
FROM inventory i JOIN warehouses w ON w.id=i.warehouse_id GROUP BY w.code ORDER BY w.code;

-- Receipt-weighted price, exact Decimal calculation in PostgreSQL.
SELECT date_trunc('month',m.occurred_at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date AS business_month,
 round(sum(m.quantity_delta*m.unit_cost)/sum(m.quantity_delta),6)::text weighted_purchase_price
FROM stock_movements m JOIN products p ON p.id=m.product_id
WHERE p.sku='SP001' AND m.quantity_delta>0
GROUP BY business_month ORDER BY business_month;
COMMIT;
