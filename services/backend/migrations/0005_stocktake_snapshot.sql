ALTER TABLE location_stocktakes ADD COLUMN snapshot_versions jsonb NOT NULL DEFAULT '{}' CHECK(jsonb_typeof(snapshot_versions)='object');
ALTER TABLE location_stocktake_items ADD COLUMN count_recorded boolean NOT NULL DEFAULT true;
CREATE FUNCTION protect_stocktake_snapshot() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
 IF TG_TABLE_NAME='location_stocktakes' THEN
  IF NEW.id<>OLD.id OR NEW.warehouse_id<>OLD.warehouse_id OR NEW.location_id<>OLD.location_id OR NEW.created_by<>OLD.created_by OR NEW.created_at<>OLD.created_at OR NEW.code<>OLD.code OR NEW.snapshot_versions<>OLD.snapshot_versions THEN RAISE EXCEPTION 'IMMUTABLE_STOCKTAKE_SNAPSHOT'; END IF;
  IF OLD.status='DRAFT' AND NEW.status='PENDING' AND (NOT EXISTS(SELECT 1 FROM location_stocktake_items WHERE stocktake_id=OLD.id) OR EXISTS(SELECT 1 FROM location_stocktake_items WHERE stocktake_id=OLD.id AND NOT count_recorded)) THEN RAISE EXCEPTION 'STOCKTAKE_COUNT_REQUIRED'; END IF;
 ELSE
  IF NEW.id<>OLD.id OR NEW.stocktake_id<>OLD.stocktake_id OR NEW.warehouse_id<>OLD.warehouse_id OR NEW.location_id<>OLD.location_id OR NEW.product_id<>OLD.product_id OR NEW.expected_quantity<>OLD.expected_quantity OR NEW.expected_version<>OLD.expected_version THEN RAISE EXCEPTION 'IMMUTABLE_STOCKTAKE_SNAPSHOT'; END IF;
 END IF;
 RETURN NEW;
END $$;
CREATE TRIGGER stocktake_snapshot_identity BEFORE UPDATE ON location_stocktakes FOR EACH ROW EXECUTE FUNCTION protect_stocktake_snapshot();
CREATE TRIGGER stocktake_item_snapshot_identity BEFORE UPDATE ON location_stocktake_items FOR EACH ROW EXECUTE FUNCTION protect_stocktake_snapshot();
REVOKE ALL ON FUNCTION protect_stocktake_snapshot() FROM PUBLIC;
