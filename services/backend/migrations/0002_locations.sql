-- Additive physical-storage layer. No cutover, seed, warehouse balance or cost
-- is changed by installing this migration. Pre-cutover documents stay historical.
CREATE TABLE location_setup (
 warehouse_id uuid PRIMARY KEY REFERENCES warehouses(id),
 scenario_version text NOT NULL, scenario_hash text NOT NULL,
 cutover_batch uuid NOT NULL DEFAULT gen_random_uuid(),
 cutover_at timestamptz, ready boolean NOT NULL DEFAULT false,
 near_full_percent integer NOT NULL DEFAULT 80 CHECK(near_full_percent BETWEEN 1 AND 99),
 CHECK (NOT ready OR cutover_at IS NOT NULL)
);
CREATE TABLE warehouse_zones (
 id uuid PRIMARY KEY DEFAULT gen_random_uuid(), warehouse_id uuid NOT NULL REFERENCES warehouses(id),
 code text NOT NULL CHECK(code ~ '^[A-H]$'), name text NOT NULL CHECK(length(name) BETWEEN 1 AND 160),
 preferred_category_id uuid REFERENCES categories(id), active boolean NOT NULL DEFAULT true,
 UNIQUE(warehouse_id,code), UNIQUE(id,warehouse_id)
);
CREATE TABLE warehouse_aisles (
 id uuid PRIMARY KEY DEFAULT gen_random_uuid(), warehouse_id uuid NOT NULL REFERENCES warehouses(id),
 zone_id uuid NOT NULL, number smallint NOT NULL CHECK(number BETWEEN 1 AND 99), active boolean NOT NULL DEFAULT true,
 FOREIGN KEY(zone_id,warehouse_id) REFERENCES warehouse_zones(id,warehouse_id),
 UNIQUE(zone_id,number), UNIQUE(id,warehouse_id)
);
CREATE TABLE warehouse_racks (
 id uuid PRIMARY KEY DEFAULT gen_random_uuid(), warehouse_id uuid NOT NULL REFERENCES warehouses(id),
 aisle_id uuid NOT NULL, number smallint NOT NULL CHECK(number BETWEEN 1 AND 99), active boolean NOT NULL DEFAULT true,
 FOREIGN KEY(aisle_id,warehouse_id) REFERENCES warehouse_aisles(id,warehouse_id),
 UNIQUE(aisle_id,number), UNIQUE(id,warehouse_id)
);
CREATE TABLE warehouse_locations (
 id uuid PRIMARY KEY DEFAULT gen_random_uuid(), warehouse_id uuid NOT NULL REFERENCES warehouses(id), rack_id uuid NOT NULL,
 tier smallint NOT NULL CHECK(tier BETWEEN 1 AND 99), bin smallint NOT NULL CHECK(bin BETWEEN 1 AND 99),
 code text NOT NULL UNIQUE CHECK(length(code) BETWEEN 10 AND 120),
 maximum_capacity bigint NOT NULL CHECK(maximum_capacity BETWEEN 0 AND 1000000000000),
 allowed_storage_classes text[] NOT NULL DEFAULT ARRAY['SMALL','MEDIUM','LARGE'],
 allows_fragile boolean NOT NULL DEFAULT true,
 access_priority integer NOT NULL DEFAULT 50 CHECK(access_priority BETWEEN 1 AND 1000),
 active boolean NOT NULL DEFAULT true,
 FOREIGN KEY(rack_id,warehouse_id) REFERENCES warehouse_racks(id,warehouse_id),
 CHECK(cardinality(allowed_storage_classes)>0 AND array_position(allowed_storage_classes,NULL) IS NULL AND allowed_storage_classes <@ ARRAY['SMALL','MEDIUM','LARGE']::text[]),
 UNIQUE(rack_id,tier,bin), UNIQUE(id,warehouse_id)
);
CREATE TABLE product_storage_profiles (
 product_id uuid PRIMARY KEY REFERENCES products(id),
 preferred_zone text NOT NULL CHECK(preferred_zone ~ '^[A-H]$'),
 storage_class text NOT NULL CHECK(storage_class IN ('SMALL','MEDIUM','LARGE')),
 capacity_units_per_item bigint NOT NULL CHECK(capacity_units_per_item BETWEEN 1 AND 1000000),
 fragile boolean NOT NULL DEFAULT false,
 demand_group text NOT NULL CHECK(demand_group IN ('A','B','C')),
 synthetic boolean NOT NULL DEFAULT true, scenario_version text NOT NULL,
 updated_at timestamptz NOT NULL DEFAULT now()
);
CREATE TABLE inventory_locations (
 warehouse_id uuid NOT NULL REFERENCES warehouses(id), location_id uuid NOT NULL, product_id uuid NOT NULL REFERENCES product_storage_profiles(product_id),
 quantity bigint NOT NULL DEFAULT 0 CHECK(quantity>=0), version bigint NOT NULL DEFAULT 0 CHECK(version>=0), updated_at timestamptz NOT NULL DEFAULT now(),
 PRIMARY KEY(location_id,product_id), FOREIGN KEY(location_id,warehouse_id) REFERENCES warehouse_locations(id,warehouse_id)
);
CREATE INDEX location_inventory_product ON inventory_locations(warehouse_id,product_id,location_id);
ALTER TABLE stock_transaction_items ADD CONSTRAINT item_product_reference UNIQUE(id,product_id);
CREATE TABLE transaction_item_allocations (
 item_id uuid NOT NULL, warehouse_id uuid NOT NULL REFERENCES warehouses(id), product_id uuid NOT NULL REFERENCES products(id), location_id uuid NOT NULL,
 quantity bigint NOT NULL CHECK(quantity BETWEEN 1 AND 1000000000),
 PRIMARY KEY(item_id,location_id), FOREIGN KEY(item_id,product_id) REFERENCES stock_transaction_items(id,product_id),
 FOREIGN KEY(location_id,warehouse_id) REFERENCES warehouse_locations(id,warehouse_id)
);
CREATE TABLE location_transfers (
 id uuid PRIMARY KEY DEFAULT gen_random_uuid(), code text NOT NULL UNIQUE, warehouse_id uuid NOT NULL REFERENCES warehouses(id),
 status text NOT NULL DEFAULT 'DRAFT' CHECK(status IN ('DRAFT','PENDING','POSTED','CANCELLED')),
 notes text NOT NULL DEFAULT '' CHECK(length(notes)<=2000), created_by uuid NOT NULL REFERENCES users(id), posted_by uuid REFERENCES users(id),
 created_at timestamptz NOT NULL DEFAULT now(), updated_at timestamptz NOT NULL DEFAULT now(), posted_at timestamptz,
 CHECK((status='POSTED')=(posted_at IS NOT NULL)), UNIQUE(id,warehouse_id)
);
CREATE TABLE location_transfer_items (
 id uuid PRIMARY KEY DEFAULT gen_random_uuid(), transfer_id uuid NOT NULL, warehouse_id uuid NOT NULL,
 product_id uuid NOT NULL REFERENCES product_storage_profiles(product_id), source_location_id uuid NOT NULL, destination_location_id uuid NOT NULL,
 quantity bigint NOT NULL CHECK(quantity BETWEEN 1 AND 1000000000), CHECK(source_location_id<>destination_location_id),
 FOREIGN KEY(transfer_id,warehouse_id) REFERENCES location_transfers(id,warehouse_id),
 FOREIGN KEY(source_location_id,warehouse_id) REFERENCES warehouse_locations(id,warehouse_id),
 FOREIGN KEY(destination_location_id,warehouse_id) REFERENCES warehouse_locations(id,warehouse_id),
 UNIQUE(transfer_id,product_id,source_location_id,destination_location_id)
);
CREATE TABLE location_movements (
 id uuid PRIMARY KEY DEFAULT gen_random_uuid(), warehouse_id uuid NOT NULL, location_id uuid NOT NULL, product_id uuid NOT NULL REFERENCES products(id),
 quantity_delta bigint NOT NULL CHECK(quantity_delta<>0), balance_after bigint NOT NULL CHECK(balance_after>=0),
 reason text NOT NULL CHECK(reason IN ('OPENING','IN','OUT','TRANSFER_IN','TRANSFER_OUT')),
 CHECK((reason IN ('OPENING','IN','TRANSFER_IN') AND quantity_delta>0) OR (reason IN ('OUT','TRANSFER_OUT') AND quantity_delta<0)),
 transaction_item_id uuid REFERENCES stock_transaction_items(id), transfer_item_id uuid REFERENCES location_transfer_items(id), cutover_batch uuid,
 occurred_at timestamptz NOT NULL DEFAULT now(), source_business_at timestamptz, event_sequence bigserial NOT NULL UNIQUE,
 FOREIGN KEY(location_id,warehouse_id) REFERENCES warehouse_locations(id,warehouse_id),
 CHECK((reason='OPENING' AND cutover_batch IS NOT NULL AND transaction_item_id IS NULL AND transfer_item_id IS NULL) OR
       (reason IN ('IN','OUT') AND cutover_batch IS NULL AND transaction_item_id IS NOT NULL AND transfer_item_id IS NULL) OR
       (reason IN ('TRANSFER_IN','TRANSFER_OUT') AND cutover_batch IS NULL AND transaction_item_id IS NULL AND transfer_item_id IS NOT NULL))
);
CREATE UNIQUE INDEX location_stock_once ON location_movements(transaction_item_id,location_id) WHERE transaction_item_id IS NOT NULL;
CREATE UNIQUE INDEX location_transfer_once ON location_movements(transfer_item_id,reason) WHERE transfer_item_id IS NOT NULL;
CREATE UNIQUE INDEX location_opening_once ON location_movements(warehouse_id,location_id,product_id,cutover_batch) WHERE reason='OPENING';
CREATE INDEX location_movement_date ON location_movements(warehouse_id,occurred_at,location_id,product_id);
CREATE TABLE location_stocktakes (
 id uuid PRIMARY KEY DEFAULT gen_random_uuid(), code text NOT NULL UNIQUE, warehouse_id uuid NOT NULL, location_id uuid NOT NULL,
 status text NOT NULL DEFAULT 'DRAFT' CHECK(status IN ('DRAFT','PENDING','REVIEWED','CANCELLED')),
 created_by uuid NOT NULL REFERENCES users(id), reviewed_by uuid REFERENCES users(id),
 notes text NOT NULL DEFAULT '' CHECK(length(notes)<=2000), created_at timestamptz NOT NULL DEFAULT now(), reviewed_at timestamptz,
 FOREIGN KEY(location_id,warehouse_id) REFERENCES warehouse_locations(id,warehouse_id),
 CHECK((status='REVIEWED')=(reviewed_at IS NOT NULL)), UNIQUE(id,warehouse_id,location_id)
);
CREATE TABLE location_stocktake_items (
 id uuid PRIMARY KEY DEFAULT gen_random_uuid(), stocktake_id uuid NOT NULL, warehouse_id uuid NOT NULL, location_id uuid NOT NULL,
 product_id uuid NOT NULL REFERENCES product_storage_profiles(product_id),
 expected_quantity bigint NOT NULL CHECK(expected_quantity>=0), counted_quantity bigint NOT NULL CHECK(counted_quantity>=0), expected_version bigint NOT NULL CHECK(expected_version>=0),
 difference numeric(30,0) GENERATED ALWAYS AS (counted_quantity::numeric-expected_quantity::numeric) STORED,
 FOREIGN KEY(stocktake_id,warehouse_id,location_id) REFERENCES location_stocktakes(id,warehouse_id,location_id), UNIQUE(stocktake_id,product_id)
);

CREATE VIEW location_capacity AS
 SELECT l.*,coalesce(u.used_capacity,0)::numeric used_capacity,
 (l.maximum_capacity-coalesce(u.used_capacity,0))::numeric remaining_capacity,
 CASE WHEN l.maximum_capacity>0 THEN round(100*coalesce(u.used_capacity,0)/l.maximum_capacity,6) ELSE 0 END utilization_percent,
 CASE WHEN NOT l.active THEN 'INACTIVE' WHEN coalesce(u.used_capacity,0)=0 THEN 'EMPTY' WHEN u.used_capacity=l.maximum_capacity THEN 'FULL'
      WHEN u.used_capacity*100>=coalesce(policy.near_full_percent,80)*l.maximum_capacity THEN 'NEAR_FULL' ELSE 'PARTIAL' END occupancy_state
 FROM warehouse_locations l LEFT JOIN location_setup policy ON policy.warehouse_id=l.warehouse_id LEFT JOIN (
 SELECT i.location_id,sum(i.quantity::numeric*p.capacity_units_per_item) used_capacity FROM inventory_locations i JOIN product_storage_profiles p ON p.product_id=i.product_id GROUP BY i.location_id
 ) u ON u.location_id=l.id;

CREATE FUNCTION protect_location() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE expected text; used numeric;
BEGIN
 IF TG_OP='DELETE' THEN RAISE EXCEPTION 'LOCATION_DELETE_FORBIDDEN'; END IF;
 SELECT w.code||'-'||z.code||'-'||lpad(a.number::text,2,'0')||'-R'||lpad(r.number::text,2,'0')||'-T'||lpad(NEW.tier::text,2,'0')||'-B'||lpad(NEW.bin::text,2,'0')
 INTO expected FROM warehouse_racks r JOIN warehouse_aisles a ON a.id=r.aisle_id JOIN warehouse_zones z ON z.id=a.zone_id JOIN warehouses w ON w.id=r.warehouse_id WHERE r.id=NEW.rack_id AND r.warehouse_id=NEW.warehouse_id;
 IF expected IS NULL OR NEW.code<>expected THEN RAISE EXCEPTION 'INVALID_LOCATION_CODE_OR_PARENT'; END IF;
 IF TG_OP='UPDATE' THEN
  IF OLD.code<>NEW.code OR OLD.warehouse_id<>NEW.warehouse_id OR OLD.rack_id<>NEW.rack_id OR OLD.tier<>NEW.tier OR OLD.bin<>NEW.bin THEN RAISE EXCEPTION 'IMMUTABLE_LOCATION_IDENTITY'; END IF;
  SELECT coalesce(sum(i.quantity::numeric*p.capacity_units_per_item),0) INTO used FROM inventory_locations i JOIN product_storage_profiles p ON p.product_id=i.product_id WHERE i.location_id=OLD.id;
  IF used>NEW.maximum_capacity OR (used>0 AND NOT NEW.active) THEN RAISE EXCEPTION 'OCCUPIED_LOCATION_OR_CAPACITY'; END IF;
  IF EXISTS(SELECT 1 FROM inventory_locations i JOIN product_storage_profiles p ON p.product_id=i.product_id WHERE i.location_id=OLD.id AND i.quantity>0 AND (NOT(p.storage_class=ANY(NEW.allowed_storage_classes)) OR (p.fragile AND NOT NEW.allows_fragile))) THEN RAISE EXCEPTION 'STORAGE_CONSTRAINT'; END IF;
 END IF;RETURN NEW;
END $$;
CREATE TRIGGER location_guard BEFORE INSERT OR UPDATE OR DELETE ON warehouse_locations FOR EACH ROW EXECUTE FUNCTION protect_location();

CREATE FUNCTION validate_location_stock() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE location warehouse_locations; profile product_storage_profiles; used numeric;
BEGIN
 SELECT * INTO location FROM warehouse_locations WHERE id=NEW.location_id FOR UPDATE;
 SELECT * INTO profile FROM product_storage_profiles WHERE product_id=NEW.product_id;
 IF NEW.warehouse_id<>location.warehouse_id THEN RAISE EXCEPTION 'LOCATION_WAREHOUSE_MISMATCH'; END IF;
 IF NEW.quantity>0 AND NOT EXISTS(SELECT 1 FROM warehouse_racks r JOIN warehouse_aisles a ON a.id=r.aisle_id JOIN warehouse_zones z ON z.id=a.zone_id JOIN warehouses w ON w.id=r.warehouse_id WHERE r.id=location.rack_id AND r.active AND a.active AND z.active AND w.active) THEN RAISE EXCEPTION 'INACTIVE_LAYOUT_PARENT'; END IF;
 IF NEW.quantity>0 AND (NOT location.active OR NOT(profile.storage_class=ANY(location.allowed_storage_classes)) OR (profile.fragile AND NOT location.allows_fragile)) THEN RAISE EXCEPTION 'STORAGE_CONSTRAINT'; END IF;
 SELECT coalesce(sum(i.quantity::numeric*p.capacity_units_per_item),0) INTO used FROM inventory_locations i JOIN product_storage_profiles p ON p.product_id=i.product_id WHERE i.location_id=NEW.location_id;
 IF used>location.maximum_capacity THEN RAISE EXCEPTION 'LOCATION_CAPACITY_EXCEEDED'; END IF;
 RETURN NEW;
END $$;
CREATE TRIGGER location_stock_guard AFTER INSERT OR UPDATE ON inventory_locations FOR EACH ROW EXECUTE FUNCTION validate_location_stock();
CREATE FUNCTION location_stock_version() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
 IF TG_OP='UPDATE' AND (NEW.location_id<>OLD.location_id OR NEW.product_id<>OLD.product_id OR NEW.warehouse_id<>OLD.warehouse_id) THEN RAISE EXCEPTION 'IMMUTABLE_LOCATION_STOCK_IDENTITY'; END IF;
 IF TG_OP='INSERT' THEN NEW.version:=0; ELSIF NEW.quantity<>OLD.quantity THEN NEW.version:=OLD.version+1; ELSE NEW.version:=OLD.version; END IF;
 NEW.updated_at:=now();RETURN NEW;
END $$;
CREATE TRIGGER location_stock_revision BEFORE INSERT OR UPDATE ON inventory_locations FOR EACH ROW EXECUTE FUNCTION location_stock_version();
CREATE FUNCTION protect_storage_profile() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
 IF (OLD.capacity_units_per_item<>NEW.capacity_units_per_item OR OLD.storage_class<>NEW.storage_class OR OLD.fragile<>NEW.fragile)
 AND EXISTS(SELECT 1 FROM inventory_locations WHERE product_id=OLD.product_id AND quantity>0) THEN RAISE EXCEPTION 'OCCUPIED_STORAGE_PROFILE'; END IF;
 RETURN NEW;
END $$;
CREATE TRIGGER storage_profile_guard BEFORE UPDATE ON product_storage_profiles FOR EACH ROW EXECUTE FUNCTION protect_storage_profile();
CREATE TRIGGER location_ledger_immutable BEFORE UPDATE OR DELETE ON location_movements FOR EACH ROW EXECUTE FUNCTION immutable_history();
CREATE TRIGGER transfer_document_guard BEFORE UPDATE ON location_transfers FOR EACH ROW EXECUTE FUNCTION protect_document();

CREATE FUNCTION check_location_balance() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE warehouse uuid; product uuid; mismatch boolean;
BEGIN
 warehouse:=coalesce(NEW.warehouse_id,OLD.warehouse_id);
 IF TG_TABLE_NAME<>'location_setup' THEN product:=coalesce(NEW.product_id,OLD.product_id); END IF;
 IF EXISTS(SELECT 1 FROM location_setup WHERE warehouse_id=warehouse AND ready) THEN
  SELECT EXISTS(SELECT 1 FROM inventory i FULL JOIN (SELECT warehouse_id,product_id,sum(quantity::numeric) quantity FROM inventory_locations WHERE warehouse_id=warehouse AND (product IS NULL OR product_id=product) GROUP BY warehouse_id,product_id) l USING(warehouse_id,product_id)
   WHERE coalesce(i.warehouse_id,l.warehouse_id)=warehouse AND (product IS NULL OR coalesce(i.product_id,l.product_id)=product) AND coalesce(i.quantity,0)<>coalesce(l.quantity,0)) INTO mismatch;
  IF mismatch THEN RAISE EXCEPTION 'WAREHOUSE_LOCATION_RECONCILIATION'; END IF;
 END IF;RETURN NULL;
END $$;
CREATE CONSTRAINT TRIGGER location_balance_guard AFTER INSERT OR UPDATE OR DELETE ON inventory_locations DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION check_location_balance();
CREATE CONSTRAINT TRIGGER warehouse_location_balance_guard AFTER INSERT OR UPDATE OR DELETE ON inventory DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION check_location_balance();
CREATE CONSTRAINT TRIGGER location_cutover_balance_guard AFTER INSERT OR UPDATE ON location_setup DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION check_location_balance();

GRANT SELECT,INSERT,UPDATE ON location_setup,warehouse_zones,warehouse_aisles,warehouse_racks,warehouse_locations,product_storage_profiles,inventory_locations,location_transfers,location_stocktakes TO ai_ims_runtime;
GRANT SELECT,INSERT,UPDATE,DELETE ON transaction_item_allocations,location_transfer_items,location_stocktake_items TO ai_ims_runtime;
GRANT SELECT,INSERT ON location_movements TO ai_ims_runtime;
GRANT SELECT ON location_capacity TO ai_ims_runtime;
REVOKE ALL ON FUNCTION protect_location(),validate_location_stock(),location_stock_version(),protect_storage_profile(),check_location_balance() FROM PUBLIC;

CREATE FUNCTION protect_layout_parent() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE occupied boolean;
BEGIN
 IF TG_OP='DELETE' THEN RAISE EXCEPTION 'LAYOUT_DELETE_FORBIDDEN'; END IF;
 IF NEW.warehouse_id<>OLD.warehouse_id THEN RAISE EXCEPTION 'IMMUTABLE_LAYOUT_IDENTITY'; END IF;
 IF TG_TABLE_NAME='warehouse_zones' THEN
  IF NEW.code<>OLD.code THEN RAISE EXCEPTION 'IMMUTABLE_LAYOUT_IDENTITY'; END IF;
 ELSIF TG_TABLE_NAME='warehouse_aisles' THEN
  IF NEW.zone_id<>OLD.zone_id OR NEW.number<>OLD.number THEN RAISE EXCEPTION 'IMMUTABLE_LAYOUT_IDENTITY'; END IF;
 ELSIF TG_TABLE_NAME='warehouse_racks' THEN
  IF NEW.aisle_id<>OLD.aisle_id OR NEW.number<>OLD.number THEN RAISE EXCEPTION 'IMMUTABLE_LAYOUT_IDENTITY'; END IF;
 END IF;
 IF OLD.active AND NOT NEW.active THEN
  SELECT EXISTS(SELECT 1 FROM inventory_locations i JOIN warehouse_locations l ON l.id=i.location_id JOIN warehouse_racks r ON r.id=l.rack_id JOIN warehouse_aisles a ON a.id=r.aisle_id WHERE i.quantity>0 AND
   ((TG_TABLE_NAME='warehouse_zones' AND a.zone_id=OLD.id) OR (TG_TABLE_NAME='warehouse_aisles' AND a.id=OLD.id) OR (TG_TABLE_NAME='warehouse_racks' AND r.id=OLD.id))) INTO occupied;
  IF occupied THEN RAISE EXCEPTION 'OCCUPIED_LAYOUT_PARENT'; END IF;
 END IF;RETURN NEW;
END $$;
CREATE TRIGGER zone_identity_guard BEFORE UPDATE OR DELETE ON warehouse_zones FOR EACH ROW EXECUTE FUNCTION protect_layout_parent();
CREATE TRIGGER aisle_identity_guard BEFORE UPDATE OR DELETE ON warehouse_aisles FOR EACH ROW EXECUTE FUNCTION protect_layout_parent();
CREATE TRIGGER rack_identity_guard BEFORE UPDATE OR DELETE ON warehouse_racks FOR EACH ROW EXECUTE FUNCTION protect_layout_parent();
REVOKE ALL ON FUNCTION protect_layout_parent() FROM PUBLIC;
GRANT USAGE,SELECT ON SEQUENCE location_movements_event_sequence_seq TO ai_ims_runtime;

CREATE FUNCTION protect_location_document_items() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE state text; identifier uuid; warehouse uuid;
BEGIN
 IF TG_TABLE_NAME='transaction_item_allocations' THEN
  identifier:=coalesce(NEW.item_id,OLD.item_id);
  SELECT t.status,t.warehouse_id INTO state,warehouse FROM stock_transaction_items i JOIN stock_transactions t ON t.id=i.transaction_id WHERE i.id=identifier;
  IF state IN ('POSTED','CANCELLED') THEN RAISE EXCEPTION 'IMMUTABLE_ALLOCATION'; END IF;
  IF TG_OP<>'DELETE' AND NEW.warehouse_id<>warehouse THEN RAISE EXCEPTION 'ALLOCATION_WAREHOUSE_MISMATCH'; END IF;
 ELSIF TG_TABLE_NAME='location_transfer_items' THEN
  identifier:=coalesce(NEW.transfer_id,OLD.transfer_id);SELECT status INTO state FROM location_transfers WHERE id=identifier;
  IF state<>'DRAFT' THEN RAISE EXCEPTION 'IMMUTABLE_TRANSFER_ITEMS'; END IF;
 ELSE
  identifier:=coalesce(NEW.stocktake_id,OLD.stocktake_id);SELECT status INTO state FROM location_stocktakes WHERE id=identifier;
  IF state<>'DRAFT' THEN RAISE EXCEPTION 'IMMUTABLE_STOCKTAKE_ITEMS'; END IF;
 END IF;
 IF TG_OP='DELETE' THEN RETURN OLD; END IF;RETURN NEW;
END $$;
CREATE TRIGGER allocation_document_guard BEFORE INSERT OR UPDATE OR DELETE ON transaction_item_allocations FOR EACH ROW EXECUTE FUNCTION protect_location_document_items();
CREATE TRIGGER transfer_items_guard BEFORE INSERT OR UPDATE OR DELETE ON location_transfer_items FOR EACH ROW EXECUTE FUNCTION protect_location_document_items();
CREATE TRIGGER stocktake_items_guard BEFORE INSERT OR UPDATE OR DELETE ON location_stocktake_items FOR EACH ROW EXECUTE FUNCTION protect_location_document_items();
CREATE FUNCTION protect_location_stocktake() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
 IF OLD.status IN ('REVIEWED','CANCELLED') THEN RAISE EXCEPTION 'IMMUTABLE_STOCKTAKE'; END IF;
 IF TG_OP='DELETE' THEN RAISE EXCEPTION 'STOCKTAKE_DELETE_FORBIDDEN'; END IF;
 IF NEW.status<>OLD.status AND NOT ((OLD.status='DRAFT' AND NEW.status IN ('PENDING','CANCELLED')) OR (OLD.status='PENDING' AND NEW.status IN ('REVIEWED','CANCELLED'))) THEN RAISE EXCEPTION 'INVALID_STOCKTAKE_TRANSITION'; END IF;
 RETURN NEW;
END $$;
CREATE TRIGGER stocktake_document_guard BEFORE UPDATE OR DELETE ON location_stocktakes FOR EACH ROW EXECUTE FUNCTION protect_location_stocktake();
REVOKE ALL ON FUNCTION protect_location_document_items(),protect_location_stocktake() FROM PUBLIC;
