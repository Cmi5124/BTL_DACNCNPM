"""Restore the verified backup to a NEW database; inject rollback failure, then migrate/seed/rerun."""
import datetime as dt
import hashlib
import json
import pathlib
import subprocess
import argparse
import re
import shutil
from run_location_checks import ROOT, environment

TARGET="ai_ims_location_v030_upgrade_20261205"
CONTAINER="ai-ims-test-postgres-1"
OUT=ROOT/"artifacts/location-v030-20261205T102558Z"

def sql(statement,database=None,allow_failure=False):
    if database is None:database=TARGET
    p=subprocess.run(["docker","exec","-i",CONTAINER,"psql","-U","ai_ims_migrator","-d",database,"-v","ON_ERROR_STOP=1","-At"],input=statement,text=True,encoding="utf-8",capture_output=True)
    if p.returncode and not allow_failure:raise RuntimeError(p.stderr)
    return p

def main():
    global TARGET
    parser=argparse.ArgumentParser();parser.add_argument('--database',default=TARGET);args=parser.parse_args();TARGET=args.database
    assert re.fullmatch(r'ai_ims_location_v030_upgrade_[a-z0-9_]{1,40}',TARGET)
    assert TARGET.startswith("ai_ims_location_v030_upgrade_")
    proof=json.loads((OUT/"clone-proof.json").read_text(encoding="utf-8"));backup=pathlib.Path(proof["private_backup"])
    assert hashlib.sha256(backup.read_bytes()).hexdigest()==proof["backup_sha256"]
    assert sql(f"SELECT count(*) FROM pg_database WHERE datname='{TARGET}'","ai_ims_test").stdout.strip()=="0", "Preserve existing database; choose a new namespace for another run"
    sql(f"CREATE DATABASE {TARGET} OWNER ai_ims_migrator;","ai_ims_test")
    restore=subprocess.run(["docker","exec","-i",CONTAINER,"pg_restore","-U","ai_ims_migrator","-d",TARGET,"--no-owner","--no-acl","--exit-on-error"],input=backup.read_bytes(),capture_output=True)
    (OUT/"upgrade-restore.log").write_bytes(restore.stdout+restore.stderr);assert restore.returncode==0
    sql(f"REVOKE CONNECT,TEMPORARY ON DATABASE {TARGET} FROM PUBLIC; GRANT CONNECT ON DATABASE {TARGET} TO ai_ims_runtime; GRANT USAGE ON SCHEMA public TO ai_ims_runtime; GRANT SELECT,INSERT,UPDATE,DELETE ON ALL TABLES IN SCHEMA public TO ai_ims_runtime; REVOKE UPDATE,DELETE ON stock_movements,audit_logs FROM ai_ims_runtime; REVOKE ALL ON _sqlx_migrations FROM ai_ims_runtime; REVOKE CREATE ON SCHEMA public FROM PUBLIC; REVOKE ALL ON FUNCTION post_stock(uuid,uuid) FROM PUBLIC; GRANT EXECUTE ON FUNCTION post_stock(uuid,uuid) TO ai_ims_runtime;")
    query=json.loads((ROOT/"artifacts/ai-internal-20261205/preservation-before-install.json").read_text(encoding="utf-8"))["query"]
    baseline=json.loads(sql(query).stdout);assert baseline==proof["business_before"]
    failed=sql("BEGIN;\n"+(ROOT/"services/backend/migrations/0002_locations.sql").read_text(encoding="utf-8")+"\nSELECT 1/0;\nCOMMIT;",allow_failure=True)
    (OUT/"upgrade-controlled-interruption.log").write_text(failed.stdout+failed.stderr,encoding="utf-8")
    assert failed.returncode!=0 and "division by zero" in failed.stderr
    assert sql("SELECT to_regclass('warehouse_locations') IS NULL").stdout.strip()=="t"
    assert json.loads(sql(query).stdout)==baseline
    env=environment(clone=True);env["DATABASE_URL"]=env["DATABASE_URL"].removesuffix("ai_ims_location_v030_20261205")+TARGET
    assert env["DATABASE_URL"].endswith('/'+TARGET)
    cargo=str(pathlib.Path.home()/".cargo/bin/cargo.exe")
    for name,command in [("upgrade-migrate","migrate"),("upgrade-opening","location-seed"),("upgrade-opening-rerun","location-seed")]:
        with (OUT/(name+".log")).open("w",encoding="utf-8") as log:
            result=subprocess.run([cargo,"run","--locked","--manifest-path","services/backend/Cargo.toml","--bin","ai-ims-backend","--",command],cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT,timeout=600)
        assert result.returncode==0,name
    assert "ALREADY_COMPLETE" in (OUT/"upgrade-opening-rerun.log").read_text(encoding="utf-8")
    after=json.loads(sql(query).stdout);assert after==baseline
    assert sql("SELECT count(*) FROM warehouse_locations").stdout.strip()=="5120"
    assert sql("SELECT count(*) FROM product_storage_profiles").stdout.strip()=="500"
    assert sql("SELECT count(*) FROM location_movements WHERE reason<>'OPENING'").stdout.strip()=="0"
    assert sql("SELECT count(*) FROM inventory i FULL JOIN (SELECT warehouse_id,product_id,sum(quantity) quantity FROM inventory_locations GROUP BY warehouse_id,product_id) l USING(warehouse_id,product_id) WHERE coalesce(i.quantity,0)<>coalesce(l.quantity,0)").stdout.strip()=="0"
    report={"status":"PASS","database":TARGET,"source_backup_sha256":proof["backup_sha256"],"controlled_failure":"DDL transaction deliberately failed after0002, connection closed; no partial objects or business changes remained","migration_sequence":sql("SELECT string_agg(version::text,',' ORDER BY version) FROM _sqlx_migrations WHERE success").stdout.strip(),"opening_then_rerun":"COMPLETE_THEN_ALREADY_COMPLETE","locations":5120,"products":500,"business_before":baseline,"business_after":after,"operational_database_written":False,"completed_at_utc":dt.datetime.now(dt.timezone.utc).isoformat()}
    target=OUT/"upgrade-proof.json"
    if target.exists():shutil.copy2(target,OUT/("upgrade-proof-previous-"+dt.datetime.now(dt.timezone.utc).strftime("%Y%m%dT%H%M%S%fZ")+".json"))
    target.write_text(json.dumps(report,indent=2),encoding="utf-8");print(json.dumps(report))

if __name__=="__main__":main()
