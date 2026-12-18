-- Build only pairs that can improve a declared objective, before capacity checks.
-- The former all-bin cross join discarded over2.6million pairs in the measured clone.
WITH cells AS MATERIALIZED (
 SELECT c.*,z.code zone_code
 FROM location_capacity c JOIN warehouse_racks r ON r.id=c.rack_id
 JOIN warehouse_aisles a ON a.id=r.aisle_id JOIN warehouse_zones z ON z.id=a.zone_id
 WHERE c.warehouse_id=$1 AND c.effective_active
), stock AS MATERIALIZED (
 SELECT i.product_id,i.location_id,p.sku,i.quantity,
        profile.capacity_units_per_item units,profile.storage_class,profile.fragile,
        profile.demand_group,profile.preferred_zone,s.code source_code,
        s.zone_code source_zone,s.access_priority source_access
 FROM inventory_locations i JOIN products p ON p.id=i.product_id
 JOIN product_storage_profiles profile ON profile.product_id=i.product_id
 JOIN cells s ON s.id=i.location_id
 WHERE i.warehouse_id=$1 AND i.quantity>0 AND p.active AND ($2::text IS NULL OR p.sku=$2)
), pairs AS (
 SELECT s.product_id,s.location_id source_id,di.location_id destination_id
 FROM stock s JOIN inventory_locations di ON di.product_id=s.product_id
  AND di.warehouse_id=$1 AND di.quantity>0 AND di.location_id<>s.location_id
 UNION
 SELECT s.product_id,s.location_id,d.id FROM stock s JOIN cells d
  ON d.zone_code=s.preferred_zone AND d.id<>s.location_id
 WHERE s.source_zone<>s.preferred_zone
 UNION
 SELECT s.product_id,s.location_id,d.id FROM stock s JOIN cells d
  ON d.zone_code=s.preferred_zone AND d.id<>s.location_id AND d.access_priority<s.source_access
 WHERE s.demand_group='A'
)
SELECT s.product_id,s.location_id,d.id,s.sku,s.source_code,d.code,s.quantity,s.units,
       d.remaining_capacity::bigint,coalesce(di.quantity,0),
       s.source_zone=s.preferred_zone,d.zone_code=s.preferred_zone,s.source_access,d.access_priority
FROM pairs pair JOIN stock s ON s.product_id=pair.product_id AND s.location_id=pair.source_id
JOIN cells d ON d.id=pair.destination_id
LEFT JOIN inventory_locations di ON di.location_id=d.id AND di.product_id=s.product_id
WHERE d.maximum_capacity>0 AND s.storage_class=ANY(d.allowed_storage_classes)
 AND (NOT s.fragile OR d.allows_fragile) AND d.remaining_capacity>=s.quantity::numeric*s.units
ORDER BY CASE WHEN coalesce(di.quantity,0)>0 THEN 0 ELSE 1 END,
 CASE WHEN d.zone_code=s.preferred_zone THEN 0 ELSE 1 END,
 s.quantity,s.source_code,d.access_priority,d.code,s.sku LIMIT 2000
