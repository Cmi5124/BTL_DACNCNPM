-- Run with the dedicated candidate inspector in ai_ims_location_v030_ui_20261205.
-- Historical SQLTools on port15435 has schema0001 and does not contain these tables.

-- 1. Warehouse layout overview.
SELECT w.code,w.name,count(DISTINCT z.id) zones,count(DISTINCT a.id) aisles,
       count(DISTINCT r.id) racks,count(DISTINCT l.id) bins
FROM warehouses w LEFT JOIN warehouse_zones z ON z.warehouse_id=w.id
LEFT JOIN warehouse_aisles a ON a.zone_id=z.id
LEFT JOIN warehouse_racks r ON r.aisle_id=a.id
LEFT JOIN warehouse_locations l ON l.rack_id=r.id
GROUP BY w.id ORDER BY w.code;

-- 2. Location count by zone.
SELECT w.code warehouse,z.code zone,count(l.id) bins
FROM warehouse_zones z JOIN warehouses w ON w.id=z.warehouse_id
JOIN warehouse_aisles a ON a.zone_id=z.id JOIN warehouse_racks r ON r.aisle_id=a.id
JOIN warehouse_locations l ON l.rack_id=r.id
GROUP BY w.code,z.code ORDER BY w.code,z.code;

-- 3. Exact SKU allocation, separate rows for each physical bin.
SELECT p.sku,l.code,i.quantity,s.capacity_units_per_item,
       i.quantity::numeric*s.capacity_units_per_item used_capacity
FROM inventory_locations i JOIN products p ON p.id=i.product_id
JOIN warehouse_locations l ON l.id=i.location_id
JOIN product_storage_profiles s ON s.product_id=i.product_id
WHERE p.sku='SP001' AND i.quantity>0 ORDER BY l.code;

-- 4. Empty, usable bins. Capacity0 is intentionally excluded.
SELECT code,remaining_capacity FROM location_capacity
WHERE effective_active AND used_capacity=0 AND maximum_capacity>0 ORDER BY code LIMIT 20;

-- 5. Near-full bins (80% inclusive, 100% exclusive under current scenario).
SELECT code,used_capacity,maximum_capacity,utilization_percent FROM location_capacity
WHERE occupancy_state='NEAR_FULL' ORDER BY utilization_percent DESC,code LIMIT 20;

-- 6. Capacity utilization. This differs from the percentage of bins with stock.
SELECT w.code,sum(c.used_capacity) used_capacity,sum(c.maximum_capacity::numeric) maximum_capacity,
       round(100*sum(c.used_capacity)/nullif(sum(c.maximum_capacity::numeric),0),6) utilization_percent
FROM location_capacity c JOIN warehouses w ON w.id=c.warehouse_id GROUP BY w.code ORDER BY w.code;

-- 7. Fragmented SKU list: a SKU occupies more than one bin in the same warehouse.
SELECT w.code,p.sku,count(*) occupied_bins,sum(i.quantity::numeric) quantity
FROM inventory_locations i JOIN warehouses w ON w.id=i.warehouse_id JOIN products p ON p.id=i.product_id
WHERE i.quantity>0 GROUP BY w.code,p.sku HAVING count(*)>1
ORDER BY occupied_bins DESC,w.code,p.sku LIMIT 20;

-- 8. Category placement differs from the preferred category of its zone.
SELECT w.code warehouse,z.code zone,p.sku,c.name category,i.quantity
FROM inventory_locations i JOIN products p ON p.id=i.product_id JOIN categories c ON c.id=p.category_id
JOIN warehouse_locations l ON l.id=i.location_id JOIN warehouse_racks r ON r.id=l.rack_id
JOIN warehouse_aisles a ON a.id=r.aisle_id JOIN warehouse_zones z ON z.id=a.zone_id
JOIN warehouses w ON w.id=i.warehouse_id
WHERE i.quantity>0 AND p.category_id IS DISTINCT FROM z.preferred_category_id
ORDER BY w.code,z.code,p.sku LIMIT 20;

-- 9. Recent transfers; financial inventory is not changed by an internal transfer.
SELECT t.code,t.status,w.code warehouse,p.sku,s.code source,d.code destination,i.quantity,t.created_at
FROM location_transfers t JOIN location_transfer_items i ON i.transfer_id=t.id
JOIN warehouses w ON w.id=t.warehouse_id JOIN products p ON p.id=i.product_id
JOIN warehouse_locations s ON s.id=i.source_location_id JOIN warehouse_locations d ON d.id=i.destination_location_id
ORDER BY t.created_at DESC,t.id,i.id LIMIT 20;

-- 10. Every warehouse/SKU must match. A correct result has zero rows.
SELECT coalesce(wi.warehouse_id,li.warehouse_id) warehouse_id,coalesce(wi.product_id,li.product_id) product_id,
       coalesce(wi.quantity,0) warehouse_quantity,coalesce(li.quantity,0) location_quantity
FROM inventory wi FULL JOIN (SELECT warehouse_id,product_id,sum(quantity::numeric) quantity
  FROM inventory_locations GROUP BY warehouse_id,product_id) li USING(warehouse_id,product_id)
WHERE coalesce(wi.quantity,0)<>coalesce(li.quantity,0);

-- 11. Hard-capacity violations must have zero rows.
SELECT code,used_capacity,maximum_capacity FROM location_capacity WHERE used_capacity>maximum_capacity;
