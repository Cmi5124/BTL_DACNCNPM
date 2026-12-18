ALTER FUNCTION post_stock(uuid,uuid) SET search_path=pg_catalog,public,pg_temp;
ALTER FUNCTION post_location_transfer(uuid,uuid) SET search_path=pg_catalog,public,pg_temp;
ALTER FUNCTION review_location_stocktake(uuid,uuid) SET search_path=pg_catalog,public,pg_temp;

CREATE FUNCTION validate_location_event() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE valid boolean; setup location_setup;
BEGIN
 IF NEW.reason='OPENING' THEN
  SELECT * INTO setup FROM location_setup WHERE warehouse_id=NEW.warehouse_id;
  IF NOT FOUND OR setup.ready OR setup.cutover_batch<>NEW.cutover_batch OR setup.cutover_at<>NEW.occurred_at OR NEW.source_business_at IS NOT NULL THEN RAISE EXCEPTION 'INVALID_OPENING_EVENT'; END IF;
 ELSIF NEW.reason IN ('IN','OUT') THEN
  SELECT EXISTS(SELECT 1 FROM stock_transaction_items i JOIN stock_transactions t ON t.id=i.transaction_id JOIN transaction_item_allocations a ON a.item_id=i.id
   WHERE i.id=NEW.transaction_item_id AND i.product_id=NEW.product_id AND t.warehouse_id=NEW.warehouse_id AND t.kind=NEW.reason AND t.status='POSTED' AND a.location_id=NEW.location_id AND abs(NEW.quantity_delta::numeric)=a.quantity AND NEW.source_business_at=t.occurred_at) INTO valid;
  IF NOT valid THEN RAISE EXCEPTION 'INVALID_STOCK_LOCATION_EVENT'; END IF;
 ELSE
  SELECT EXISTS(SELECT 1 FROM location_transfer_items i JOIN location_transfers t ON t.id=i.transfer_id
   WHERE i.id=NEW.transfer_item_id AND i.product_id=NEW.product_id AND i.warehouse_id=NEW.warehouse_id AND t.status IN ('PENDING','POSTED') AND abs(NEW.quantity_delta::numeric)=i.quantity
   AND NEW.location_id=CASE WHEN NEW.reason='TRANSFER_IN' THEN i.destination_location_id ELSE i.source_location_id END AND NEW.source_business_at IS NULL) INTO valid;
  IF NOT valid THEN RAISE EXCEPTION 'INVALID_TRANSFER_LOCATION_EVENT'; END IF;
 END IF;
 RETURN NEW;
END $$;
CREATE TRIGGER location_event_guard BEFORE INSERT ON location_movements FOR EACH ROW EXECUTE FUNCTION validate_location_event();
REVOKE ALL ON FUNCTION validate_location_event() FROM PUBLIC;

CREATE FUNCTION check_physical_ledger() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE warehouse uuid; location uuid; product uuid; current_quantity numeric; event_quantity numeric; last_balance numeric;
BEGIN
 warehouse:=coalesce(NEW.warehouse_id,OLD.warehouse_id);
 IF NOT EXISTS(SELECT 1 FROM location_setup WHERE warehouse_id=warehouse AND ready) THEN RETURN NULL; END IF;
 location:=coalesce(NEW.location_id,OLD.location_id);product:=coalesce(NEW.product_id,OLD.product_id);
 SELECT coalesce(sum(quantity::numeric),0) INTO current_quantity FROM inventory_locations WHERE location_id=location AND product_id=product;
 SELECT coalesce(sum(quantity_delta::numeric),0) INTO event_quantity FROM location_movements WHERE location_id=location AND product_id=product;
 SELECT balance_after INTO last_balance FROM location_movements WHERE location_id=location AND product_id=product ORDER BY event_sequence DESC LIMIT 1;
 IF current_quantity<>event_quantity OR current_quantity<>coalesce(last_balance,0) THEN RAISE EXCEPTION 'PHYSICAL_LEDGER_RECONCILIATION'; END IF;
 RETURN NULL;
END $$;
CREATE CONSTRAINT TRIGGER physical_inventory_ledger_guard AFTER INSERT OR UPDATE OR DELETE ON inventory_locations DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION check_physical_ledger();
CREATE CONSTRAINT TRIGGER physical_event_balance_guard AFTER INSERT ON location_movements DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION check_physical_ledger();
REVOKE ALL ON FUNCTION check_physical_ledger() FROM PUBLIC;
CREATE INDEX location_ledger_balance ON location_movements(location_id,product_id,event_sequence);

CREATE OR REPLACE VIEW location_capacity AS
 SELECT l.*,coalesce(u.used_capacity,0)::numeric used_capacity,
 (l.maximum_capacity-coalesce(u.used_capacity,0))::numeric remaining_capacity,
 CASE WHEN l.maximum_capacity>0 THEN round(100*coalesce(u.used_capacity,0)/l.maximum_capacity,6) ELSE 0 END utilization_percent,
 CASE WHEN NOT(l.active AND r.active AND a.active AND z.active AND w.active) THEN 'INACTIVE' WHEN coalesce(u.used_capacity,0)=0 THEN 'EMPTY' WHEN u.used_capacity=l.maximum_capacity THEN 'FULL'
      WHEN u.used_capacity*100>=coalesce(policy.near_full_percent,80)*l.maximum_capacity THEN 'NEAR_FULL' ELSE 'PARTIAL' END occupancy_state,
 (l.active AND r.active AND a.active AND z.active AND w.active) effective_active
 FROM warehouse_locations l JOIN warehouse_racks r ON r.id=l.rack_id JOIN warehouse_aisles a ON a.id=r.aisle_id JOIN warehouse_zones z ON z.id=a.zone_id JOIN warehouses w ON w.id=l.warehouse_id
 LEFT JOIN location_setup policy ON policy.warehouse_id=l.warehouse_id LEFT JOIN (
 SELECT i.location_id,sum(i.quantity::numeric*p.capacity_units_per_item) used_capacity FROM inventory_locations i JOIN product_storage_profiles p ON p.product_id=i.product_id GROUP BY i.location_id
 ) u ON u.location_id=l.id;
