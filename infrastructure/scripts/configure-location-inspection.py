"""Read-only SQLTools access to the explicitly retained v0.3 UI clone only.

Does not modify the historical cluster, its inspector or credentials. Never prints
SQL/passwords. No default grants on future tables and no runtime/migrator credential
is placed in VS Code settings or public documentation.
"""
import json
import os
import pathlib
import re
import subprocess

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / "artifacts/location-v030-20261205T102558Z"
CONTAINER = "ai-ims-test-postgres-1"
DATABASE = "ai_ims_location_v030_ui_20261205"
READER = "ai_ims_location_inspector"
APPROVED = ["roles", "warehouses", "categories", "suppliers", "products", "inventory", "stock_transactions", "stock_transaction_items", "stock_movements", "seed_history",
    "location_setup", "warehouse_zones", "warehouse_aisles", "warehouse_racks", "warehouse_locations", "product_storage_profiles", "inventory_locations", "transaction_item_allocations",
    "location_transfers", "location_transfer_items", "location_movements", "location_stocktakes", "location_stocktake_items", "location_capacity"]


def admin(statement):
    p = subprocess.run(["docker", "exec", "-i", CONTAINER, "psql", "-X", "-U", "ai_ims_migrator", "-d", DATABASE, "-At", "-v", "ON_ERROR_STOP=1"],
        input=statement, capture_output=True, text=True, encoding="utf-8", timeout=30)
    if p.returncode:
        raise RuntimeError("Location inspection SQL failed; private SQL was not printed")
    return p.stdout.strip()


def main():
    assert DATABASE.startswith("ai_ims_location_v030_ui_")
    assert admin("SELECT current_database()") == DATABASE
    assert admin("SELECT count(*) FROM warehouse_locations") == "5120"
    assert subprocess.check_output(["docker", "inspect", CONTAINER, "--format", '{{index .Config.Labels "com.docker.compose.project"}}'], text=True).strip() == "ai-ims-test"
    assert subprocess.run(["git", "check-ignore", "-q", ".secrets/README_DATABASE.md"], cwd=ROOT).returncode == 0
    assert not subprocess.check_output(["git", "ls-files", "--", ".secrets/README_DATABASE.md"], cwd=ROOT, text=True).strip()
    secret = (ROOT / ".secrets/historical/inspector_password").read_text(encoding="utf-8").strip()
    assert 8 <= len(secret) <= 128
    if admin(f"SELECT count(*) FROM pg_roles WHERE rolname='{READER}'") == "0":
        admin(f"CREATE ROLE {READER} LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS NOINHERIT")
    else:
        assert admin(f"SELECT NOT(rolsuper OR rolcreatedb OR rolcreaterole OR rolreplication OR rolbypassrls OR rolinherit) FROM pg_roles WHERE rolname='{READER}'") == "t"
        assert admin(f"SELECT count(*) FROM pg_auth_members WHERE member=(SELECT oid FROM pg_roles WHERE rolname='{READER}')") == "0"
    password = secret.replace("'", "''")
    admin(f"ALTER ROLE {READER} PASSWORD '{password}'; ALTER ROLE {READER} SET default_transaction_read_only=on; ALTER ROLE {READER} SET statement_timeout='5s'; ALTER ROLE {READER} SET idle_in_transaction_session_timeout='10s';")
    tables = ",".join("public." + t for t in APPROVED)
    admin(f"BEGIN; REVOKE CONNECT,TEMPORARY ON DATABASE {DATABASE} FROM PUBLIC; GRANT CONNECT ON DATABASE {DATABASE} TO ai_ims_runtime,{READER}; GRANT USAGE ON SCHEMA public TO {READER}; REVOKE ALL ON ALL TABLES IN SCHEMA public FROM {READER}; GRANT SELECT ON {tables} TO {READER}; COMMIT;")
    assert admin(f"SELECT count(*) FROM pg_proc p JOIN pg_namespace n ON n.oid=p.pronamespace WHERE n.nspname='public' AND p.prosecdef AND has_function_privilege('{READER}',p.oid,'EXECUTE')") == "0"
    env = os.environ.copy(); env["PGPASSWORD"] = secret

    def reader(statement):
        return subprocess.run(["docker", "exec", "-i", "-e", "PGPASSWORD", CONTAINER, "psql", "-X", "-h", "127.0.0.1", "-U", READER, "-d", DATABASE, "-At", "-v", "ON_ERROR_STOP=1"],
            input=statement, capture_output=True, text=True, encoding="utf-8", timeout=20, env=env)

    probes = []
    for label, statement, expected in [
        ("SCRAM_READ", "SELECT count(*) FROM warehouse_locations;", True),
        ("CAPACITY_VIEW", "SELECT count(*) FROM location_capacity;", True),
        ("PASSWORD_TABLE_DENIED", "SELECT password_hash FROM users;", False),
        ("SESSION_TABLE_DENIED", "SELECT token_hash FROM sessions;", False),
        ("AUDIT_TABLE_DENIED", "SELECT * FROM audit_logs LIMIT 1;", False),
        ("UPDATE_DENIED", "BEGIN; SET LOCAL transaction_read_only=off; UPDATE inventory SET quantity=quantity WHERE false; ROLLBACK;", False),
        ("TRANSFER_INSERT_DENIED", "BEGIN; SET LOCAL transaction_read_only=off; INSERT INTO location_transfers(code,warehouse_id,created_by) VALUES('DENIED',NULL,NULL); ROLLBACK;", False),
        ("PRIVATE_POSTING_DENIED", "SELECT post_stock_warehouse_v1(NULL,NULL);", False),
        ("POSTING_DENIED", "SELECT post_stock(NULL,NULL);", False),
        ("TEMP_CREATE_DENIED", "BEGIN; SET LOCAL transaction_read_only=off; CREATE TEMP TABLE blocked(id int); ROLLBACK;", False),
    ]:
        result = reader(statement)
        passed = (result.returncode == 0) == expected
        if not expected:
            passed = passed and "permission denied" in result.stderr
        probes.append({"case": label, "status": "PASS" if passed else "FAIL"})
        assert passed, label
    settings = ROOT / ".vscode/settings.json"
    value = json.loads(settings.read_text(encoding="utf-8"))
    name = "TechSupply 0.3 candidate (read only)"
    value["sqltools.connections"] = [c for c in value["sqltools.connections"] if c.get("name") != name] + [{
        "name": name, "group": "TechSupply", "driver": "PostgreSQL", "server": "127.0.0.1", "port": 15432,
        "database": DATABASE, "username": READER, "askForPassword": True, "connectionTimeout": 30,
        "previewLimit": 50, "pgOptions": {"ssl": False}}]
    settings.write_text(json.dumps(value, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    private = ROOT / ".secrets/README_DATABASE.md"
    sid = subprocess.check_output(["powershell", "-NoProfile", "-Command", "[Security.Principal.WindowsIdentity]::GetCurrent().User.Value"], text=True).strip()
    assert re.fullmatch(r"S-1-[0-9-]+", sid)
    assert subprocess.run(["icacls", str(private), "/inheritance:r", "/grant:r", f"*{sid}:(F)", "/q"], capture_output=True).returncode == 0
    original = private.read_text(encoding="utf-8")
    marker = "\n## TechSupply 0.3 candidate SQLTools\n"
    if marker in original:
        original = original.split(marker)[0]
    private.write_text(original + marker + f"\n- API: http://127.0.0.1:18086\n- Database: {DATABASE}\n- Container: {CONTAINER}\n- Host/port: 127.0.0.1:15432\n- Username: {READER}\n- Password: `{secret}`\n- SQLTools: {name}\n- Existing local application accounts/password above also apply to this retained clone.\n- READ ONLY: 23 approved business tables + location_capacity view. No users/sessions/audit, writes or posting functions.\n- This clone contains labelled test fixtures; it does not replace operational ai_ims_demo_v3.\n", encoding="utf-8")
    report = {"status": "PASS", "database": DATABASE, "reader": READER, "approved_relations": APPROVED, "probes": probes,
        "historical_inspector_changed": False, "gui_connect": "NOT_VERIFIED_REQUIRES_MANUAL_AUTHENTICATION", "private_document": ".secrets/README_DATABASE.md"}
    (OUT / "inspection-proof.json").write_text(json.dumps(report, indent=2), encoding="utf-8")
    print(json.dumps({"status": "PASS", "cases": len(probes), "connection": name, "credential_output": False}))


if __name__ == "__main__":
    main()
