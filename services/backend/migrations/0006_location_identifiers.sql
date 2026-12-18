-- Keep bookmark/history identifiers stable. Existing warehouses without layout
-- retain their original master-data update behavior.
CREATE FUNCTION protect_storage_identifier() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
 IF TG_TABLE_NAME='warehouses' THEN
  IF (NEW.id<>OLD.id OR NEW.code<>OLD.code) AND EXISTS(SELECT 1 FROM warehouse_locations WHERE warehouse_id=OLD.id) THEN RAISE EXCEPTION 'IMMUTABLE_LOCATION_IDENTITY'; END IF;
 ELSIF NEW.id<>OLD.id THEN RAISE EXCEPTION 'IMMUTABLE_LOCATION_IDENTITY';
 END IF;
 RETURN NEW;
END $$;
CREATE TRIGGER warehouse_physical_identifier BEFORE UPDATE ON warehouses FOR EACH ROW EXECUTE FUNCTION protect_storage_identifier();
CREATE TRIGGER zone_physical_identifier BEFORE UPDATE ON warehouse_zones FOR EACH ROW EXECUTE FUNCTION protect_storage_identifier();
CREATE TRIGGER aisle_physical_identifier BEFORE UPDATE ON warehouse_aisles FOR EACH ROW EXECUTE FUNCTION protect_storage_identifier();
CREATE TRIGGER rack_physical_identifier BEFORE UPDATE ON warehouse_racks FOR EACH ROW EXECUTE FUNCTION protect_storage_identifier();
CREATE TRIGGER bin_physical_identifier BEFORE UPDATE ON warehouse_locations FOR EACH ROW EXECUTE FUNCTION protect_storage_identifier();
REVOKE ALL ON FUNCTION protect_storage_identifier() FROM PUBLIC;
