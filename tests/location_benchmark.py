"""Measured candidate workloads on the retained UI clone; never touches operational data.

Creates eight explicitly labelled transfer fixtures in that clone. Sessions and audit
rows are expected; warehouse quantity, WAC and financial ledger must remain identical.
No expected answer or credential is supplied to the model or written to evidence.
"""
import concurrent.futures as futures
import datetime as dt
import json
import math
import pathlib
import statistics
import subprocess
import threading
import time
import urllib.error
import urllib.parse
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parents[1]
DATABASE = "ai_ims_location_v030_ui_20261205"
PG = "ai-ims-test-postgres-1"
BACKEND = "ai-ims-location-candidate-backend-1"
AI = "ai-ims-history-ai-1"
BASE = "http://127.0.0.1:18086"


def sql(statement):
    assert statement.startswith("SELECT"), "This oracle is read-only"
    return json.loads(subprocess.check_output(
        ["docker", "exec", PG, "psql", "-X", "-U", "ai_ims_migrator", "-d", DATABASE,
         "-v", "ON_ERROR_STOP=1", "-Atc", statement], text=True, encoding="utf-8"))


def http(path, token="", body=None):
    began = time.perf_counter()
    request = urllib.request.Request(BASE + path, data=None if body is None else json.dumps(body).encode(),
        headers={"Content-Type": "application/json", **({"Authorization": "Bearer " + token} if token else {})})
    try:
        with urllib.request.urlopen(request, timeout=35) as response:
            code, value = response.status, json.load(response)
    except urllib.error.HTTPError as error:
        code, value = error.code, json.load(error)
    return {"start": began, "end": time.perf_counter(), "http": code}, value


def summary(values, elapsed):
    times = sorted((v["end"] - v["start"]) * 1000 for v in values)
    return {"samples": len(times), "p50_ms": statistics.median(times),
        "p95_ms": times[math.ceil(len(times) * .95) - 1], "max_ms": max(times),
        "error_rate": sum(v["http"] != 200 for v in values) / len(values),
        "requests_per_second": len(times) / elapsed,
        "statuses": {str(c): sum(v["http"] == c for v in values) for c in sorted({v["http"] for v in values})}}


def main():
    assert DATABASE.startswith("ai_ims_location_v030_ui_")
    assert sql("SELECT to_json(current_database())") == DATABASE
    assert http("/health")[1]["version"] == "0.3.0"
    out = ROOT / "artifacts/location-v030-20261205T102558Z" / ("benchmark-" + dt.datetime.now(dt.timezone.utc).strftime("%Y%m%dT%H%M%SZ") + ".json")
    assert not out.exists()
    fingerprint = json.loads((ROOT / "artifacts/ai-internal-20261205/preservation-before-install.json").read_text(encoding="utf-8"))["query"]
    before = sql(fingerprint)
    users = sql("SELECT json_agg(t) FROM (SELECT u.username,r.name role,(SELECT w.id FROM user_warehouses uw JOIN warehouses w ON w.id=uw.warehouse_id WHERE uw.user_id=u.id ORDER BY w.code LIMIT 1) warehouse_id FROM users u JOIN user_roles ur ON ur.user_id=u.id JOIN roles r ON r.id=ur.role_id WHERE u.active ORDER BY username) t")
    assert len(users) == 8 and all(u["warehouse_id"] for u in users)
    password = (ROOT / ".secrets/historical/demo_login_password").read_text(encoding="utf-8").strip()
    for user in users:
        observation, value = http("/api/v1/auth/login", body={"username": user["username"], "password": password})
        assert observation["http"] == 200, "Local login failed; do not print credentials"
        user["token"] = value["token"]
    admin = next(u for u in users if u["role"] == "ADMIN")
    locations = sql("SELECT json_agg(t) FROM (SELECT DISTINCT ON(l.warehouse_id) l.warehouse_id,l.id,l.rack_id,a.id aisle_id,a.zone_id FROM warehouse_locations l JOIN warehouse_racks r ON r.id=l.rack_id JOIN warehouse_aisles a ON a.id=r.aisle_id ORDER BY l.warehouse_id,l.code) t")
    by_wh = {l["warehouse_id"]: l for l in locations}
    readings = []
    resource_samples = []
    stop = threading.Event()

    def resources():
        while not stop.is_set():
            try:
                result = subprocess.run(["docker", "stats", "--no-stream", "--format", "{{json .}}", PG, BACKEND, AI], capture_output=True, text=True, timeout=15)
                if result.returncode == 0:
                    resource_samples.append({"utc": dt.datetime.now(dt.timezone.utc).isoformat(), "containers": [json.loads(line) for line in result.stdout.splitlines() if line]})
            except (OSError, subprocess.TimeoutExpired, ValueError):
                resource_samples.append({"error": "RESOURCE_SAMPLE_UNAVAILABLE"})
            stop.wait(1)

    sampler = threading.Thread(target=resources, daemon=True)
    sampler.start()

    def measure(name, make_path, target_ms, count=32):
        for _ in range(2):
            assert http(make_path(admin), admin["token"])[0]["http"] == 200, name
        began = time.perf_counter()
        with futures.ThreadPoolExecutor(max_workers=8) as pool:
            values = list(pool.map(lambda i: http(make_path(users[i % 8]), users[i % 8]["token"])[0], range(count)))
        result = {"workload": name, "warmup": 2, "concurrency": 8, "distinct_authenticated_users": 8,
            "scope": "each user's assigned warehouse", "target_p95_ms": target_ms, **summary(values, time.perf_counter() - began)}
        result["target_met"] = result["p95_ms"] < target_ms and result["error_rate"] == 0
        readings.append(result)
        print(json.dumps(result), flush=True)

    def path(suffix, user):
        return "/api/v1/storage/" + suffix + ("&" if "?" in suffix else "?") + "warehouse_id=" + user["warehouse_id"]

    try:
        for name, endpoint, target in [
            ("warehouse_overview", "layout", 2000),
            ("zone_drilldown", "layout?zone_id={zone_id}", 2000),
            ("rack_lookup", "layout?rack_id={rack_id}", 2000),
            ("sku_locations", "locations?sku=SP001&page_size=50", 1000),
            ("putaway", "recommendations?sku=SP001&quantity=5&kind=IN", 1000),
            ("picking", "recommendations?sku=SP001&quantity=5&kind=OUT", 1000),
            ("transfer_list", "transfers?page=1", 1000),
            ("storage_dashboard", "utilization", 2000),
            ("optimization", "optimization", 2000),
        ]:
            measure(name, lambda u, e=endpoint: path(e.format(**by_wh[u["warehouse_id"]]), u), target)
        measure("location_details", lambda u: "/api/v1/storage/locations/" + by_wh[u["warehouse_id"]]["id"], 1000)
        measure("warehouse_financial_report", lambda u: "/api/v1/reports?start=2023-12-01&end=2026-11-30&granularity=month&warehouse_id=" + u["warehouse_id"], 1000)

        # Eight concurrent users prepare scoped transfers; managers approve each warehouse.
        transfer_fixture = sql("SELECT json_agg(t) FROM (SELECT w.id warehouse_id,p.id product_id,(SELECT l.id FROM inventory_locations i JOIN warehouse_locations l ON l.id=i.location_id WHERE i.warehouse_id=w.id AND i.product_id=p.id AND i.quantity>=16 ORDER BY l.code LIMIT 1) source,(SELECT id FROM location_capacity WHERE warehouse_id=w.id AND effective_active AND used_capacity=0 AND remaining_capacity>=64 ORDER BY code LIMIT 1) destination FROM warehouses w CROSS JOIN products p WHERE p.sku='SP001') t")
        transfer_by_wh = {t["warehouse_id"]: t for t in transfer_fixture}
        assert all(t["source"] and t["destination"] for t in transfer_fixture)
        stamp = dt.datetime.now(dt.timezone.utc).isoformat()

        def transfer(user):
            f = transfer_by_wh[user["warehouse_id"]]
            began = time.perf_counter()
            obs, created = http("/api/v1/storage/transfers", user["token"], {"warehouse_id": user["warehouse_id"], "notes": "LOCATION-BENCHMARK-" + stamp,
                "items": [{"product_id": f["product_id"], "source_location_id": f["source"], "destination_location_id": f["destination"], "quantity": 1}]})
            if obs["http"] != 200:
                return {**obs, "phase": "create", "error_code": created.get("error", {}).get("code")}
            document = created["id"]
            submitted, error = http("/api/v1/storage/transfers/" + document + "/submit", user["token"], {})
            if submitted["http"] != 200:
                return {"start": began, "end": time.perf_counter(), "http": submitted["http"], "phase": "submit", "document_id": document, "error_code": error.get("error", {}).get("code")}
            manager = next(u for u in users if u["role"] == "MANAGER" and u["warehouse_id"] == user["warehouse_id"])
            posted, error = http("/api/v1/storage/transfers/" + document + "/post", manager["token"], {})
            return {"start": began, "end": time.perf_counter(), "http": posted["http"], "document_id": document, "phase": "approve", "error_code": error.get("error", {}).get("code")}

        began = time.perf_counter()
        with futures.ThreadPoolExecutor(max_workers=8) as pool:
            transfer_values = list(pool.map(transfer, users))
        transfer_result = {"workload": "create_submit_approve_transfer", "warmup": 0, "concurrency": 8, "distinct_creators": 8,
            "approval_sessions": 2, "note": "Three HTTP operations per sample; isolated retained fixtures", **summary(transfer_values, time.perf_counter() - began)}

        # Direct SQL oracle, independent of the HTTP implementation.
        reconciliation_started = time.perf_counter()
        integrity = sql("SELECT json_build_object('negative',(SELECT count(*) FROM inventory_locations WHERE quantity<0),'over_capacity',(SELECT count(*) FROM location_capacity WHERE used_capacity>maximum_capacity),'mismatch',(SELECT count(*) FROM inventory i FULL JOIN(SELECT warehouse_id,product_id,sum(quantity::numeric) quantity FROM inventory_locations GROUP BY warehouse_id,product_id) l USING(warehouse_id,product_id) WHERE coalesce(i.quantity,0)<>coalesce(l.quantity,0)),'physical_mismatch',(SELECT count(*) FROM inventory_locations i FULL JOIN(SELECT warehouse_id,location_id,product_id,sum(quantity_delta::numeric) quantity FROM location_movements GROUP BY warehouse_id,location_id,product_id) l USING(warehouse_id,location_id,product_id) WHERE coalesce(i.quantity,0)<>coalesce(l.quantity,0)),'bad_transfer_pair',(SELECT count(*) FROM location_transfer_items i JOIN location_transfers t ON t.id=i.transfer_id WHERE t.status='POSTED' AND ((SELECT count(*) FROM location_movements m WHERE m.transfer_item_id=i.id)<>2 OR (SELECT sum(quantity_delta) FROM location_movements m WHERE m.transfer_item_id=i.id)<>0)))")
        reconciliation_ms = (time.perf_counter() - reconciliation_started) * 1000
        assert all(v == 0 for v in integrity.values()), integrity
        assert before == sql(fingerprint), "Warehouse financial data changed during read/transfer benchmark"

        ai_values = []
        ai_answers = []
        for question in ["SP001 ở đâu WH001", "Bin trống WH001", "Sức chứa WH001", "Putaway SP001 5 WH001", "Sức chứa là gì?"]:
            observation, answer = http("/api/v1/agent/query", admin["token"], {"query": question, "limit": 5})
            ai_values.append(observation)
            ai_answers.append({"query": question, "http": observation["http"], "status": answer.get("status"), "model_status": answer.get("model_status"),
                "fallback_reason": answer.get("fallback_reason"), "model_answer": answer.get("model_answer"),
                "answer": answer.get("answer"), "trace": answer.get("trace"), "data": answer.get("data")})
        dataset = sql("SELECT json_build_object('products',(SELECT count(*) FROM products),'warehouses',(SELECT count(*) FROM warehouses),'locations',(SELECT count(*) FROM warehouse_locations),'documents',(SELECT count(*) FROM stock_transactions),'transaction_items',(SELECT count(*) FROM stock_transaction_items),'financial_movements',(SELECT count(*) FROM stock_movements),'database_bytes',pg_database_size(current_database()))")
        inspect = json.loads(subprocess.check_output(["docker", "inspect", BACKEND, AI, PG], text=True, encoding="utf-8"))
        limits = {c["Name"]: {k: c["HostConfig"].get(k) for k in ["Memory", "NanoCpus", "PidsLimit"]} for c in inspect}
        ai_container = next(c for c in inspect if c["Name"] == "/" + AI)
        assert not ai_container["HostConfig"]["PortBindings"]
        hardware = json.loads(subprocess.check_output(["pwsh", "-NoProfile", "-Command", "$p=Get-CimInstance Win32_Processor; $s=Get-CimInstance Win32_ComputerSystem; [pscustomobject]@{cpu=$p.Name;physicalCores=$p.NumberOfCores;logicalProcessors=$p.NumberOfLogicalProcessors;ramBytes=$s.TotalPhysicalMemory}|ConvertTo-Json -Compress"], text=True))
        result = {"status": "PASS" if all(r["target_met"] for r in readings) and transfer_result["error_rate"] == 0 and all(v["http"] == 200 for v in ai_values) else "TARGET_NOT_MET",
            "completed_at_utc": dt.datetime.now(dt.timezone.utc).isoformat(), "database": DATABASE, "dataset": dataset, "hardware": hardware,
            "measurements": readings, "transfer": transfer_result, "transfer_fixtures": transfer_values,
            "independent_reconciliation": {"actual": integrity, "samples": 1, "latency_ms": reconciliation_ms, "includes_docker_psql_overhead": True},
            "warehouse_business_unchanged": before == sql(fingerprint), "business_fingerprint": before,
            "ai": {**summary(ai_values, ai_values[-1]["end"] - ai_values[0]["start"]), "actual_model_calls": sum(a.get("trace", {}).get("llm_calls", 0) for a in ai_answers), "answers": ai_answers,
                "quality_gate": "NOT_EVALUATED_AS_A_MODEL_CAPABILITY_PROMOTION"},
            "container_limits": limits, "resource_samples": resource_samples, "resource_note": "Sampled container CPU/RAM; not guaranteed peak. AI separate from read latency. Concurrent user apps/native compilation may affect timings.",
            "operational_database_written": False}
        out.write_text(json.dumps(result, ensure_ascii=False, indent=2), encoding="utf-8")
        print(json.dumps({"status": result["status"], "evidence": str(out), "integrity": integrity, "actual_model_calls": result["ai"]["actual_model_calls"]}), flush=True)
        if result["status"] != "PASS":
            raise SystemExit(1)
    except Exception as error:
        out.write_text(json.dumps({"status": "HARNESS_FAILED", "exception_type": type(error).__name__, "database": DATABASE,
            "completed_read_workloads": readings, "resource_samples": resource_samples, "operational_database_written": False}, indent=2), encoding="utf-8")
        raise
    finally:
        stop.set()
        sampler.join(timeout=16)


if __name__ == "__main__":
    main()
