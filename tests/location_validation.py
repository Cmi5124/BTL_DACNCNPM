"""Independent read-only reconciliation of the restored v0.3 database."""
import json
import pathlib
import subprocess

ROOT=pathlib.Path(__file__).resolve().parents[1]
DATABASE="ai_ims_location_v030_20261205"
CONTAINER="ai-ims-test-postgres-1"

def sql(statement, container=CONTAINER, database=DATABASE):
    p=subprocess.run(["docker","exec","-i",container,"psql","-U","ai_ims_migrator","-d",database,"-v","ON_ERROR_STOP=1","-At"],input=statement,text=True,encoding="utf-8",capture_output=True)
    if p.returncode: raise RuntimeError(p.stderr)
    return p.stdout.strip()

def main():
    assert DATABASE.startswith("ai_ims_location_v030_")
    assert sql("SELECT current_database()") == DATABASE
    evidence=ROOT/"artifacts/location-v030-20261205T102558Z"
    proof=json.loads((evidence/"clone-proof.json").read_text())
    query=json.loads((ROOT/"artifacts/ai-internal-20261205/preservation-before-install.json").read_text())["query"]
    business=json.loads(sql(query))
    assert business == proof["business_before"], "Historical business rows changed"
    checks=json.loads(sql("""
SELECT json_build_object(
 'locations',(SELECT count(*) FROM warehouse_locations),
 'zones',(SELECT count(*) FROM warehouse_zones),
 'aisles',(SELECT count(*) FROM warehouse_aisles),
 'racks',(SELECT count(*) FROM warehouse_racks),
 'profiles',(SELECT count(*) FROM product_storage_profiles),
 'negative',(SELECT count(*) FROM inventory_locations WHERE quantity<0),
 'mismatches',(SELECT count(*) FROM inventory i FULL JOIN (SELECT warehouse_id,product_id,sum(quantity::numeric) quantity FROM inventory_locations GROUP BY warehouse_id,product_id) l USING(warehouse_id,product_id) WHERE coalesce(i.quantity,0)<>coalesce(l.quantity,0)),
 'over_capacity',(SELECT count(*) FROM warehouse_locations l JOIN (SELECT i.location_id,sum(i.quantity::numeric*p.capacity_units_per_item) used FROM inventory_locations i JOIN product_storage_profiles p ON p.product_id=i.product_id GROUP BY i.location_id) s ON s.location_id=l.id WHERE s.used>l.maximum_capacity),
 'invalid_warehouse',(SELECT count(*) FROM inventory_locations i JOIN warehouse_locations l ON l.id=i.location_id WHERE i.warehouse_id<>l.warehouse_id),
 'duplicate_codes',(SELECT count(*) FROM (SELECT code FROM warehouse_locations GROUP BY code HAVING count(*)>1) d),
 'opening_mismatch',(SELECT count(*) FROM inventory_locations i FULL JOIN (SELECT warehouse_id,location_id,product_id,sum(quantity_delta::numeric) quantity FROM location_movements GROUP BY warehouse_id,location_id,product_id) m USING(warehouse_id,location_id,product_id) WHERE coalesce(i.quantity,0)<>coalesce(m.quantity,0)),
 'nonopening',(SELECT count(*) FROM location_movements WHERE reason<>'OPENING'),
 'bad_batch',(SELECT count(*) FROM location_movements m JOIN location_setup s ON s.warehouse_id=m.warehouse_id WHERE m.reason='OPENING' AND (m.cutover_batch<>s.cutover_batch OR m.occurred_at<>s.cutover_at OR m.source_business_at IS NOT NULL)),
 'occupied',(SELECT count(*) FROM warehouse_locations l WHERE EXISTS(SELECT 1 FROM inventory_locations i WHERE i.location_id=l.id AND quantity>0)),
 'used_capacity',(SELECT coalesce(sum(i.quantity::numeric*p.capacity_units_per_item),0)::text FROM inventory_locations i JOIN product_storage_profiles p ON p.product_id=i.product_id),
 'total_capacity',(SELECT sum(maximum_capacity::numeric)::text FROM warehouse_locations),
 'valuation',(SELECT sum(quantity*average_cost)::text FROM inventory),
 'migrations',(SELECT json_agg(json_build_object('version',version,'success',success,'checksum',encode(checksum,'hex')) ORDER BY version) FROM _sqlx_migrations)
);
"""))
    assert [checks[k] for k in ["locations","zones","aisles","racks","profiles"]] == [5120,16,64,320,500]
    for key in ["negative","mismatches","over_capacity","invalid_warehouse","duplicate_codes","opening_mismatch","nonopening","bad_batch"]:
        assert checks[key] == 0, (key,checks[key])
    assert checks["valuation"] == "178363014310.355307"
    assert checks["migrations"][0]["checksum"] == "665b6f1858b9e1aa76b015a55a5a16faa0220c17d569b6c9143e7de52e45a537aad97a30ad909356d5b71d12a9b748ac"
    checks["occupancy_percent"]=round(100*checks["occupied"]/checks["locations"],6)
    from decimal import Decimal
    checks["utilization_percent"]=str(Decimal(checks["used_capacity"])*100/Decimal(checks["total_capacity"]))
    operational=json.loads(sql(query,"ai-ims-history-postgres-1","ai_ims_demo_v3"))
    source_unchanged=operational == proof["business_before"]
    assert sql("SELECT count(*) FROM _sqlx_migrations","ai-ims-history-postgres-1","ai_ims_demo_v3") == "1"
    result={"status":"PASS" if source_unchanged else "CLONE_PASS_SOURCE_ADVANCED", "database":DATABASE,"business":business,"independent_checks":checks,"operational_unchanged":source_unchanged,"operational_current":operational,"mode":"READ_ONLY_SQL_ORACLE", "cutover_allowed":False,"note":"A fresh backup/clone is required before operational cutover if the source has advanced. No operational data is changed by this harness."}
    (evidence/"opening-independent-proof.json").write_text(json.dumps(result,indent=2),encoding="utf-8")
    print(json.dumps(result))

if __name__=="__main__": main()
