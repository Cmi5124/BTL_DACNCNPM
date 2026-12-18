"""Constraint probes only, against the explicitly named restored clone; all fixtures roll back."""
import json
import pathlib
import subprocess

ROOT = pathlib.Path(__file__).resolve().parents[1]
CONTAINER = "ai-ims-test-postgres-1"
DATABASE = "ai_ims_location_v030_20261205"


def sql(text):
    result = subprocess.run(
        ["docker", "exec", "-i", CONTAINER, "psql", "-U", "ai_ims_migrator", "-d", DATABASE,
         "-v", "ON_ERROR_STOP=1", "-At"], input=text, text=True, encoding="utf-8", capture_output=True,
    )
    if result.returncode:
        raise RuntimeError(result.stderr)
    return result.stdout


def main():
    assert DATABASE.startswith("ai_ims_location_v030_")
    assert sql("SELECT current_database();").strip() == DATABASE
    assert sql("SELECT to_regclass('warehouse_locations') IS NOT NULL;").strip() == "t"
    result = sql(r"""
BEGIN;
CREATE FUNCTION pg_temp.expect_error(statement text, fragment text) RETURNS void LANGUAGE plpgsql AS $$
DECLARE caught boolean := false;
BEGIN
 BEGIN EXECUTE statement;
 EXCEPTION WHEN OTHERS THEN
  IF position(fragment IN SQLERRM)=0 THEN RAISE EXCEPTION 'Unexpected error: %',SQLERRM; END IF;
  caught := true;
 END;
 IF NOT caught THEN RAISE EXCEPTION 'Expected rejection: %',fragment; END IF;
END $$;
CREATE FUNCTION pg_temp.assert_true(value boolean,label text) RETURNS void LANGUAGE plpgsql AS $$
BEGIN IF value IS DISTINCT FROM true THEN RAISE EXCEPTION 'Assertion: %',label; END IF; END $$;
CREATE TEMP TABLE fixture AS SELECT gen_random_uuid() w,gen_random_uuid() w2,gen_random_uuid() c,
 gen_random_uuid() p,gen_random_uuid() p2,gen_random_uuid() z,gen_random_uuid() a,gen_random_uuid() r,
 gen_random_uuid() l,gen_random_uuid() l2;
INSERT INTO warehouses(id,code,name) SELECT w,'LOC-PROBE','Location schema probe' FROM fixture;
INSERT INTO warehouses(id,code,name) SELECT w2,'LOC-PROBE2','Other warehouse probe' FROM fixture;
INSERT INTO categories(id,code,name) SELECT c,'LOC-PROBE','Location probe' FROM fixture;
INSERT INTO products(id,sku,name,category_id,purchase_price) SELECT p,'LOC-PROBE','Probe',c,7 FROM fixture;
INSERT INTO products(id,sku,name,category_id,purchase_price) SELECT p2,'LOC-PROBE2','Fragile probe',c,11 FROM fixture;
INSERT INTO product_storage_profiles(product_id,preferred_zone,storage_class,capacity_units_per_item,demand_group,scenario_version)
 SELECT p,'A','SMALL',2,'A','probe' FROM fixture;
INSERT INTO product_storage_profiles(product_id,preferred_zone,storage_class,capacity_units_per_item,fragile,demand_group,scenario_version)
 SELECT p2,'A','LARGE',5,true,'B','probe' FROM fixture;
INSERT INTO warehouse_zones(id,warehouse_id,code,name) SELECT z,w,'A','Zone' FROM fixture;
INSERT INTO warehouse_aisles(id,warehouse_id,zone_id,number) SELECT a,w,z,1 FROM fixture;
INSERT INTO warehouse_racks(id,warehouse_id,aisle_id,number) SELECT r,w,a,1 FROM fixture;
INSERT INTO warehouse_locations(id,warehouse_id,rack_id,tier,bin,code,maximum_capacity,allowed_storage_classes,allows_fragile)
 SELECT l,w,r,1,1,'LOC-PROBE-A-01-R01-T01-B01',10,ARRAY['SMALL'],false FROM fixture;
INSERT INTO warehouse_locations(id,warehouse_id,rack_id,tier,bin,code,maximum_capacity)
 SELECT l2,w,r,1,2,'LOC-PROBE-A-01-R01-T01-B02',0 FROM fixture;
SELECT pg_temp.assert_true((SELECT occupancy_state='EMPTY' AND used_capacity=0 FROM location_capacity WHERE id=(SELECT l FROM fixture)),'empty');
SELECT pg_temp.expect_error('INSERT INTO warehouse_aisles(warehouse_id,zone_id,number) SELECT w2,z,2 FROM fixture','foreign key');
SELECT pg_temp.expect_error('INSERT INTO warehouse_aisles(warehouse_id,zone_id,number) SELECT w,z,1 FROM fixture','duplicate key');
SELECT pg_temp.expect_error('UPDATE warehouse_locations SET code=''bad'' WHERE id=(SELECT l FROM fixture)','INVALID_LOCATION_CODE');
SELECT pg_temp.expect_error('UPDATE warehouse_racks SET number=2 WHERE id=(SELECT r FROM fixture)','IMMUTABLE_LAYOUT');
SELECT pg_temp.expect_error('DELETE FROM warehouse_locations WHERE id=(SELECT l FROM fixture)','LOCATION_DELETE');
SELECT pg_temp.expect_error('INSERT INTO inventory_locations SELECT w,l,p,-1,0,now() FROM fixture','check constraint');
SELECT pg_temp.expect_error('INSERT INTO inventory_locations SELECT w,l2,p,1,0,now() FROM fixture','LOCATION_CAPACITY_EXCEEDED');
SELECT pg_temp.expect_error('INSERT INTO inventory_locations SELECT w,l,p2,1,0,now() FROM fixture','STORAGE_CONSTRAINT');
SELECT pg_temp.expect_error('INSERT INTO inventory_locations SELECT w2,l,p,1,0,now() FROM fixture','foreign key');
INSERT INTO location_setup(warehouse_id,scenario_version,scenario_hash,cutover_at) SELECT w,'probe','probe',now() FROM fixture;
INSERT INTO inventory_locations(warehouse_id,location_id,product_id,quantity) SELECT w,l,p,3 FROM fixture;
SELECT pg_temp.assert_true((SELECT used_capacity=6 AND remaining_capacity=4 AND utilization_percent=60 AND occupancy_state='PARTIAL' FROM location_capacity WHERE id=(SELECT l FROM fixture)),'independent 3*2/10 capacity arithmetic');
UPDATE inventory_locations SET quantity=4 WHERE location_id=(SELECT l FROM fixture);
SELECT pg_temp.assert_true((SELECT occupancy_state='NEAR_FULL' FROM location_capacity WHERE id=(SELECT l FROM fixture)),'80 percent boundary');
UPDATE inventory_locations SET quantity=5 WHERE location_id=(SELECT l FROM fixture);
SELECT pg_temp.assert_true((SELECT used_capacity=10 AND remaining_capacity=0 AND utilization_percent=100 AND occupancy_state='FULL' FROM location_capacity WHERE id=(SELECT l FROM fixture)),'exact capacity boundary');
SELECT pg_temp.assert_true((SELECT version=2 FROM inventory_locations WHERE location_id=(SELECT l FROM fixture)),'quantity revisions');
SELECT pg_temp.expect_error('UPDATE inventory_locations SET quantity=6 WHERE location_id=(SELECT l FROM fixture)','LOCATION_CAPACITY_EXCEEDED');
SELECT pg_temp.expect_error('UPDATE warehouse_locations SET maximum_capacity=9 WHERE id=(SELECT l FROM fixture)','OCCUPIED_LOCATION_OR_CAPACITY');
SELECT pg_temp.expect_error('UPDATE warehouse_locations SET active=false WHERE id=(SELECT l FROM fixture)','OCCUPIED_LOCATION_OR_CAPACITY');
SELECT pg_temp.expect_error('UPDATE warehouse_zones SET active=false WHERE id=(SELECT z FROM fixture)','OCCUPIED_LAYOUT_PARENT');
SELECT pg_temp.expect_error('UPDATE product_storage_profiles SET capacity_units_per_item=3 WHERE product_id=(SELECT p FROM fixture)','OCCUPIED_STORAGE_PROFILE');
INSERT INTO inventory(warehouse_id,product_id,quantity,average_cost) SELECT w,p,5,7 FROM fixture;
INSERT INTO location_movements(warehouse_id,location_id,product_id,quantity_delta,balance_after,reason,cutover_batch,occurred_at) SELECT w,l,p,5,5,'OPENING',s.cutover_batch,s.cutover_at FROM fixture JOIN location_setup s ON s.warehouse_id=w;
UPDATE location_setup SET ready=true WHERE warehouse_id=(SELECT w FROM fixture);
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.expect_error('UPDATE inventory_locations SET quantity=4 WHERE location_id=(SELECT l FROM fixture); SET CONSTRAINTS ALL IMMEDIATE','WAREHOUSE_LOCATION_RECONCILIATION');
SELECT pg_temp.assert_true((SELECT quantity=5 FROM inventory_locations WHERE location_id=(SELECT l FROM fixture)),'mismatched quantity rolled back');
UPDATE warehouse_locations SET active=false WHERE id=(SELECT l2 FROM fixture);
SELECT pg_temp.assert_true((SELECT occupancy_state='INACTIVE' FROM location_capacity WHERE id=(SELECT l2 FROM fixture)),'empty inactive bin');
SELECT pg_temp.expect_error('UPDATE warehouses SET code=''RENAMED'' WHERE id=(SELECT w FROM fixture)','IMMUTABLE_LOCATION_IDENTITY');
UPDATE warehouse_locations SET maximum_capacity=10 WHERE id=(SELECT l2 FROM fixture);
SELECT pg_temp.expect_error('INSERT INTO inventory_locations SELECT w,l2,p,1,0,now() FROM fixture','STORAGE_CONSTRAINT');
SELECT pg_temp.expect_error('UPDATE product_storage_profiles SET capacity_units_per_item=0 WHERE product_id=(SELECT p2 FROM fixture)','check constraint');
SELECT pg_temp.expect_error('INSERT INTO inventory_locations(warehouse_id,location_id,product_id,quantity) SELECT w,l2,p,9223372036854775808 FROM fixture','out of range');
ROLLBACK;
SELECT 'LOCATION_SCHEMA_PROBES_PASS';
""")
    assert "LOCATION_SCHEMA_PROBES_PASS" in result
    assert sql("SELECT count(*) FROM warehouses WHERE code='LOC-PROBE';").strip() == "0"
    evidence = ROOT / "artifacts/location-v030-20261205T102558Z/schema-probes.log"
    evidence.write_text(result, encoding="utf-8")
    print(json.dumps({"status": "PASS", "database": DATABASE, "mode": "SQL_CONSTRAINTS_ONLY", "fixtures": "ROLLED_BACK", "evidence": str(evidence)}))


if __name__ == "__main__":
    main()
