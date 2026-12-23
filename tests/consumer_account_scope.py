"""Integration check on a disposable topic 47 clone. Supply a locally built API image."""
from concurrent.futures import ThreadPoolExecutor
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import sys
from threading import Barrier
from urllib.error import HTTPError
from uuid import UUID

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location("qa", ROOT / "infrastructure/scripts/consumer-qa.py")
qa = importlib.util.module_from_spec(spec)
spec.loader.exec_module(qa)


def check(pg, name):
    qa.owned(pg)
    qa.owned(name)
    staff, manager, admin = [qa.login(name, user) for user in ("staff", "manager", "admin")]
    wh1, wh2 = qa.plans(name, admin)
    warehouse, product = UUID(wh1["warehouse_id"]), UUID(wh1["product_id"])

    def get(url, who=staff):
        return qa.api(name, url, token=who)

    def denied(code, url, who, data=None, method=None):
        try:
            qa.api(name, url, data, who, method or ("PUT" if data is not None else "GET"))
        except HTTPError as err:
            qa.require(err.code == code, f"{url}: {err.code} instead of {code}")
        else:
            raise AssertionError(url)

    profile = get("auth/me")
    other = get("auth/me", manager)
    denied(401, "auth/me", None, {"display_name": "Anonymous"})
    for bad in ("  ", "x"*161, "a\nb"):
        denied(400, "auth/me", staff, {"display_name": bad})
    for key in ("id", "warehouse_ids", "role", "password"):
        denied(422, "auth/me", staff, {"display_name": "A", key: "ADMIN"})
    denied(403, "users", staff)
    qa.api(name, "auth/me", {"display_name": "x"*160}, staff, "PUT")
    qa.api(name, "auth/me", {"display_name": "  Nhân viên Hà Nội  "}, staff, "PUT")
    qa.require(get("auth/me") == dict(profile, display_name="Nhân viên Hà Nội"), "profile")
    qa.require(other == get("auth/me", manager), "cross-account write")
    print("PASS personal profile, boundary, protected fields, authentication, isolation", flush=True)

    q = "?start=2026-11-01&end=2026-12-31"
    for user in (staff, manager):
        denied(403, "reports"+q+"&warehouse_id="+wh2["warehouse_id"], user)
    denied(400, "reports?start=2026-12-31&end=2026-11-30", staff)
    denied(401, "reports"+q, None)
    initial = get("reports"+q)
    qa.require(initial["metrics"]["posted_count"] == 0, "expected a clean staff fixture")
    qa.require(initial["product_report"] == [] and initial["inventory"] == [], "empty report")
    queue = "storage/priorities?warehouse_id="
    denied(401, queue+str(warehouse), None)
    denied(400, "storage/priorities", staff)
    denied(400, queue+"invalid", staff)
    denied(400, queue+str(warehouse)+"&start=2026-11-01", staff)
    for user in (staff, manager):
        denied(403, queue+wh2["warehouse_id"], user)
    other_manager = qa.login(name, "manager2")
    for user in (staff, manager):
        for endpoint in ("analytics"+q, "users", "audit"):
            denied(403, endpoint, user)
    for endpoint in ("reports"+q, "transactions", queue+str(warehouse),
                     "storage/transfers?warehouse_id="+str(warehouse)):
        denied(403, endpoint, admin)
    denied(403, "storage/simulate", admin, wh1, "POST")
    denied(403, "agent/query", admin, dict(query="Tồn kho"), "POST")
    for user, question in ((manager, "nhập hàng"), (staff, "duyệt phiếu")):
        result = qa.api(name, "agent/query", dict(query=question), user)
        qa.require(result["status"] == "FORBIDDEN_ACTION", "agent duty "+question)
    operations = get(queue+str(warehouse))
    qa.require(operations == get(queue+str(warehouse), manager),
               "warehouse operations depend on the document author")
    qa.require(set(operations) == {"inventory", "product_report"}, "unexpected report details")
    expected = json.loads(qa.sql(pg, f"""
        SELECT json_object_agg(i.product_id, coalesce(s.qty,0)) FROM inventory i
        JOIN products p ON p.id=i.product_id AND p.active
        LEFT JOIN (
            SELECT product_id, sum(-quantity_delta) AS qty FROM stock_movements
            WHERE warehouse_id='{warehouse}' AND quantity_delta<0
              AND (occurred_at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date BETWEEN
                  (now() AT TIME ZONE 'Asia/Ho_Chi_Minh')::date-28 AND
                  (now() AT TIME ZONE 'Asia/Ho_Chi_Minh')::date-1
            GROUP BY product_id
        ) s ON s.product_id=i.product_id WHERE i.warehouse_id='{warehouse}'"""))
    totals = {row["product_id"]: row["outbound"] for row in operations["product_report"]}
    qa.require(all(set(row) == {"warehouse_id", "product_id", "outbound"} and
                   row["warehouse_id"] == str(warehouse) for row in operations["product_report"]),
               "unexpected movement details")
    qa.require(all(row["warehouse_id"] == str(warehouse) for row in operations["inventory"]),
               "foreign stock")
    qa.require({row["product_id"]: totals.get(row["product_id"], 0)
                for row in operations["inventory"]} == expected, "28-day totals differ from ledger")
    sample = next(row for row in operations["inventory"] if row["sku"] == "SP021")
    snapshot = qa.api(name, "storage/simulate", dict(wh1, product_id=sample["product_id"]), staff)
    qa.require(snapshot["out_28"] == expected[sample["product_id"]], "inconsistent SKU detail")
    print("PASS warehouse queue", len(expected), "SKUs, SP021", snapshot["out_28"],
          "staff documents 0, rejected anonymous, invalid and WH002", flush=True)
    doc = get("transactions"+q, manager)["items"][0]
    denied(404, "transactions/"+doc["id"], staff)
    denied(404, "transactions/"+doc["id"]+"/allocations", staff)
    location = qa.sql(pg, f"SELECT location_id FROM inventory_locations WHERE warehouse_id='{warehouse}' "
                      f"AND product_id='{product}' AND quantity>=5 LIMIT 1")
    qa.require(bool(location), "missing source location")
    def prepare(kind, qty, local_manager=manager):
        body = dict(kind=kind, warehouse_id=str(warehouse), notes="QA",
                    occurred_at="2026-12-18T10:00:00+07:00",
                    items=[dict(product_id=str(product), quantity=qty, unit_cost="15000")])
        for user in (admin, manager):
            denied(403, "transactions", user, body, "POST")
        path = "transactions/"+qa.api(name, "transactions", body, staff)["id"]
        denied(404, path, admin)
        denied(404, path+"/allocations", admin)
        for user in (admin, manager):
            denied(403, path+"/submit", user, {}, "POST")
        denied(409, path+"/cancel", local_manager, {}, "POST")
        for action in ("post", "cancel"):
            denied(409, path+"/"+action, admin, {}, "POST")
        line = get(path+"/allocations", staff)["items"][0]["id"]
        allocation = {"items":[dict(item_id=line,allocations=[dict(location_id=location,quantity=qty)])]}
        denied(403, path+"/allocations", admin, allocation, "PUT")
        qa.api(name, path+"/allocations", allocation, staff, "PUT")
        qa.api(name, path+"/submit", {}, staff)
        pending = get(path, admin)
        qa.require(pending["status"] == "PENDING" and pending["kind"] == kind, "review detail")
        qa.require(get(path+"/allocations", admin)["items"][0]["id"] == line, "review allocation")
        return path, pending

    def balance():
        return list(map(int, qa.sql(pg, f"""
            SELECT quantity,(SELECT quantity FROM inventory_locations WHERE location_id='{location}'
             AND product_id='{product}') FROM inventory WHERE warehouse_id='{warehouse}'
             AND product_id='{product}'""").split("|")))

    def verify(path, reviewer, delta):
        doc_id = UUID(path.split("/")[-1])
        status = "POSTED" if delta else "CANCELLED"
        doc = get(path, staff)
        qa.require(doc["status"] == status and doc["posted_by"] == reviewer, "review outcome")
        for sql in [f"SELECT count(*),coalesce(sum(quantity_delta),0) FROM stock_movements WHERE transaction_id='{doc_id}'",
                    f"SELECT count(*),coalesce(sum(quantity_delta),0) FROM location_movements WHERE transaction_item_id IN "
                    f"(SELECT id FROM stock_transaction_items WHERE transaction_id='{doc_id}')"]:
            qa.require(qa.sql(pg,sql) == f"{int(bool(delta))}|{delta}", "review ledger")
        denied(404, path, admin)
        denied(404, path+"/allocations", admin)

    admin_id = get("auth/me", admin)["id"]
    denied(403, "transactions?status=POSTED", admin)
    denied(403, "transactions?status=DRAFT", admin)
    for kind, qty in (("OUT", 3), ("IN", 2)):
        path, pending = prepare(kind, qty)
        rows = get("transactions?status=PENDING", admin)["items"]
        qa.require(all(row["status"]=="PENDING" for row in rows) and
                   any(row["id"]==pending["id"] for row in rows), "admin pending queue")
        for user in (admin, staff, other_manager):
            for action in ("post", "cancel"):
                if user != admin:
                    denied(403, path+"/"+action, user, {}, "POST")
                confirmation = dict(transaction_id=pending["id"], action=action, expected_code=pending["code"])
                denied(403, "agent/confirm", user, confirmation, "POST")
        qa.require(get(path)["status"] == "PENDING", "denied review changed status")
        qa.require(get("reports"+q)["metrics"]["posted_count"] == (0 if kind=="OUT" else 1), "pending")
        by_manager = kind == "OUT"
        who = manager if by_manager else admin
        qa.api(name, path+"/post", {}, who)
        qa.api(name, path+"/post", {}, who)
        denied(409, path+"/cancel", admin, {}, "POST")
        verify(path, other["id"] if by_manager else admin_id, -qty if by_manager else qty)
    print("PASS duty separation: create, submit, approve, reject, assigned warehouse and agent", flush=True)
    denied(400, "reports"+q+"&created_by="+other["id"], staff)
    report = get("reports"+q)
    metrics = report["metrics"]
    qa.require(report["document_scope"] == "SELF" and metrics["posted_count"]==2, "count")
    qa.require("opening_stock" not in metrics and "closing_stock" not in metrics, "balance")
    for key, expected in (("inbound",2),("outbound",3)):
        qa.require(metrics[key]==expected, "metric "+key)
        for rows in (report["product_report"], report["timeline"], report["daily"],
                     report["historical"]["category_flows"], report["historical"]["warehouse_flows"]):
            qa.require(sum(row[key] for row in rows)==expected, key)
    qa.require(len(report["recent_transactions"])==2, "recent docs")
    qa.require(get("transactions"+q)["total"]==2, "document history")
    answer=qa.api(name, "agent/query", dict(query="Tổng hợp nhập xuất trong kỳ", start="2026-11-01",
                  end="2026-12-31", warehouse_id=str(warehouse)), staff)
    period=next(s["data"] for s in answer["data"] if s["tool"]=="get_period_summary")
    qa.require(period["document_scope"]=="SELF" and period["balance_basis"]=="OWN_POSTED_DOCUMENTS",
               "agent period scope label")
    summary=period["metrics"]
    qa.require(summary["inbound"] == 2 and summary["outbound"] == 3 and "opening_stock" not in summary,
               "agent personal scope")
    qa.require("do bạn lập" in answer["answer"] and not answer.get("model_answer"), "personal report text")
    for who, scope, label in [(manager, "REGION", "khu vực phụ trách"),
                              (manager, "WAREHOUSE", "kho đang chọn")]:
        query=dict(query="Tổng hợp nhập xuất trong kỳ", start="2026-11-01", end="2026-12-31")
        if scope=="WAREHOUSE":
            query["warehouse_id"]=str(warehouse)
        result=qa.api(name, "agent/query", query, who)
        total=next(s["data"] for s in result["data"] if s["tool"]=="get_period_summary")
        qa.require(total["document_scope"]==scope and total["metrics"]["posted_count"]>2, "agent "+scope)
        qa.require(label in result["answer"] and not result.get("model_answer"), "scope label "+scope)
    print("PASS agent period summary SELF REGION WAREHOUSE", flush=True)
    qa.require(get("reports"+q+"&kind=IN")["metrics"]["outbound"]==0, "kind filter")
    regional = [get("analytics"+q+"&warehouse_id="+plan["warehouse_id"], admin)["metrics"]
                for plan in (wh1,wh2)]
    qa.require(get("reports"+q,manager)["metrics"] == regional[0], "manager")
    all_metrics=get("analytics"+q,admin)["metrics"]
    for key in ("inbound","outbound","posted_count","opening_stock","closing_stock"):
        qa.require(all_metrics[key]==sum(row[key] for row in regional), key)
    qa.require(regional[0]["posted_count"]>2 and regional[1]["posted_count"]>0, "scope fixture")
    print("PASS staff IN=2 OUT=3, personal ledger, manager WH001, admin both regions, denied WH002", flush=True)
    before = balance()
    path, _ = prepare("OUT", 1)
    qa.api(name, path+"/cancel", {}, admin)
    for action in ("post", "cancel"):
        denied(409, path+"/"+action, admin, {}, "POST")
    verify(path, None, 0)
    qa.require(balance() == before, "cancel changed inventory")
    print("PASS admin cancellation, no movement, conflicts 409, duplicate approvals counted once", before, flush=True)
    if "--browser" in sys.argv:
        cases = []
        for kind, qty, delta in (("IN",5,5),("OUT",1,0),("OUT",1,-1),("IN",4,0)):
            path, doc = prepare(kind, qty)
            cases.append(dict(path=path, code=doc["code"], delta=delta))
        password=(ROOT/".secrets/historical/demo_login_password").read_text().strip()
        users={user:dict(gmail="qa"+user+"@gmail.com",password=password) for user in ("admin","manager","staff")}
        env=dict(os.environ, CONSUMER_QA_USERS=json.dumps(users), SCOPE_QA_URL=qa.SERVER[name],
                 SCOPE_REVIEWS=json.dumps(cases), SCOPE_OUT=str(qa.OUT))
        subprocess.run(["node","node_modules/@playwright/test/cli.js","test","--config=playwright.consumer.config.ts",
                        "account_scope.spec.ts","--reporter=list","--output",str(qa.OUT/"pw")],
                       cwd=ROOT/"apps/desktop", env=env, check=True, timeout=150)
        for case in cases:
            verify(case["path"], admin_id if case["delta"] else None, case["delta"])
        after = balance()
        qa.require(after == [n + sum(c["delta"] for c in cases) for n in before], "browser balance")
        print("PASS browser admin IN +5, OUT rejected, OUT -1, IN rejected, stock and bin ledgers", before, after, flush=True)

    for resource, action in (("transfers", "post"), ("stocktakes", "review")):
        for decision in (action, "cancel"):
            denied(403, f"storage/{resource}/{doc['id']}/{decision}", admin, {}, "POST")
    employee = next(u for u in get("users", admin)["items"] if u["id"] == profile["id"])
    change = {field: employee[field] for field in ("username", "display_name", "role", "active")}
    change["warehouse_ids"] = [wh2["warehouse_id"]]
    qa.api(name, "users/"+profile["id"], change, admin, "PUT")
    denied(401, "auth/me", staff)
    staff = qa.login(name, "staff")
    denied(403, "transactions", staff, dict(kind="OUT", warehouse_id=str(warehouse), notes="QA",
           items=[dict(product_id=str(product), quantity=1, unit_cost="15000")]), "POST")
    warehouse = UUID(wh2["warehouse_id"])
    location = qa.sql(pg, f"SELECT location_id FROM inventory_locations WHERE warehouse_id='{warehouse}' "
                      f"AND product_id='{product}' AND quantity>=1 LIMIT 1")
    qa.require(bool(location), "missing WH002 source")
    before = balance()
    for action, delta in (("post", -1), ("cancel", 0)):
        path, pending = prepare("OUT", 1, other_manager)
        denied(403, path+"/"+action, manager, {}, "POST")
        rows = get(f"transactions?status=PENDING&warehouse_id={warehouse}", admin)["items"]
        qa.require(any(row["id"] == pending["id"] for row in rows), "missing WH002 review")
        qa.api(name, path+"/"+action, {}, admin)
        verify(path, admin_id if delta else None, delta)
    qa.require(balance() == [n-1 for n in before], "WH002 balance")
    print("PASS reassignment WH001 to WH002, revoked 401, old warehouse 403, ADMIN WH002 both decisions",
          before, balance(), flush=True)

    before = balance()
    path, _ = prepare("OUT", 1, other_manager)
    barrier = Barrier(2, timeout=10)

    def decide(action, token):
        barrier.wait()
        try:
            qa.api(name, path+"/"+action, {}, token)
        except HTTPError as err:
            qa.require(err.code == 409, "unexpected concurrent decision error")
            return False
        return True

    with ThreadPoolExecutor(max_workers=2) as pool:
        approval = pool.submit(decide, "post", admin)
        rejection = pool.submit(decide, "cancel", other_manager)
        posted, cancelled = approval.result(), rejection.result()
    qa.require(posted != cancelled, "expected one decision and one conflict")
    delta = -1 if posted else 0
    verify(path, admin_id if posted else None, delta)
    qa.require(balance() == [n+delta for n in before], "concurrent decision balance")
    print("PASS concurrent ADMIN post and MANAGER cancel, one 409, final",
          "POSTED" if posted else "CANCELLED", before, balance(), flush=True)


if __name__ == "__main__":
    qa.OUT.mkdir(parents=True,exist_ok=False)
    print("QA",qa.OUT,flush=True)
    qa.require(qa.info(qa.SOURCE,'index .Config.Labels "com.docker.compose.project"')=="ai-ims-test","Wrong source")
    qa.PG_IMAGE=qa.info(qa.SOURCE,'.Image')
    qa.API_IMAGE=qa.docker("image","inspect",os.environ.get("SCOPE_IMAGE","ai-ims-backend:consumer-47"),"--format","{{.Id}}")
    try:
        clone=qa.db_clone("scope",qa.dump(qa.SOURCE))
        check(clone,qa.api_for(clone))
    finally:
        for target in reversed(list(qa.CONTAINERS)):
            qa.stop(target)
