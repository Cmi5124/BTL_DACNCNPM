"""Aggregate observed evidence; requirement anchors are not framework functions.

Fails closed on missing logs or unexecuted named functions. No application, model,
database or Git mutations. Public summaries contain no credentials or raw sessions.
"""
import collections
import datetime as dt
import hashlib
import json
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[1]
OUT = ROOT / "artifacts/location-v030-20261205T102558Z"
DOC = ROOT / "docs/testing"


def read(name):
    return (OUT / name).read_text(encoding="utf-8")


def native_smoke():
    if not (OUT / "native-smoke-proof.json").is_file():
        return None
    proof = json.loads(read("native-smoke-proof.json"))
    assert proof["status"] == "PASS" and proof["version"] == "0.3.0"
    assert proof["method"] == "REAL_WINDOWS_TAURI_WEBVIEW2_VIA_SKY"
    assert proof["authentication"] == "MANUAL_OWNER_LOGIN_ADMIN"
    assert proof["database"] == "ai_ims_location_v030_ui_20261205" and proof["api"] == "127.0.0.1:18086"
    assert proof["business_and_physical_unchanged"] is True
    assert proof["business_before"] == proof["business_after"]
    assert proof["physical_before"] == proof["physical_after"]
    build = json.loads(read("native-build-proof.json"))
    binary = OUT / "TechSupply-Candidate-0.3.0.exe"
    assert proof["native"] == build["native"]
    assert hashlib.sha256(binary.read_bytes()).hexdigest() == proof["native"]["sha256"]
    observations = OUT / proof["observations_file"]
    assert observations.resolve().parent == OUT.resolve()
    assert hashlib.sha256(observations.read_bytes()).hexdigest() == proof["observations_sha256"]
    cases = {item["case"] for item in json.loads(observations.read_text(encoding="utf-8"))}
    assert set(proof["observed_cases"]) == cases
    assert {"authenticated_admin", "warehouse_map_8_zones", "rack_16_bins_4_columns",
            "bin_detail_sp001_quantity_1", "back_returns_to_rack_list", "sp001_wh001_exact_10_bins",
            "warehouse_switch_wh002_exact_7_bins_no_wh001_rows", "exact_code_one_result_quantity_5",
            "unknown_bin_zero_results_no_scope_widening", "capacity_7_chart_controls_and_kpis",
            "agent_enter_scoped_sp001_10_rows_sum367"} <= cases
    return proof


def main():
    full = read("postgres-current.log")
    extra = read("multi-item-final.log")
    assert "44 passed; 0 failed" in full and "1 passed; 0 failed" in extra
    passed = set(re.findall(r"test ([\w:]+) \.\.\. ok", full + "\n" + extra))
    assert len(passed) == 45
    assert "23 passed; 0 failed" in read("unit-relevant.log")
    assert re.search(r"Tests\s+32 passed", read("frontend-final.log"))
    assert "5 passed" in read("browser-final.log") and "2 passed" in read("browser-permission-final.log")
    assert "1 passed" in read("browser-tooltip-final.log")
    assert json.loads(read("tooltip-visual-review.json"))["status"] == "PASS"
    opening = json.loads(read("opening-independent-proof.json"))
    upgrade = json.loads(read("upgrade-proof.json"))
    golden = json.loads(read("golden-preservation.json"))
    assert upgrade["migration_sequence"] == "1,2,3,4,5,6,7" and golden["status"] == "PASS"
    benchmark = json.loads(read("benchmark-20261205T154135Z.json"))
    assert benchmark["status"] == "PASS"
    native = native_smoke()
    # Names below identify real assertions; they are never sent to runtime/model.
    A = "allocation_posting_preserves_wac_and_retries_once"
    B = "invalid_allocations_and_stale_capacity_roll_back_whole_post"
    C = "concurrent_posting_respects_capacity_and_quantity"
    D = "storage_reads_and_capacity_enforce_current_role_scope"
    E = "recommendations_are_deterministic_scoped_and_nonmutating"
    F = "transfer_confirmation_preserves_financial_ledger_and_pairs_events"
    G = "transfer_capacity_failure_rolls_back_source_and_pending_status"
    H = "stocktake_review_records_discrepancy_without_stock_adjustment"
    I = "stocktake_detects_changed_snapshot"
    J = "layout_codes_natural_sort_capacity_and_profile_validation"
    K = "allocation_dto_exact_sums_ownership_and_one_capacity_unit_boundary"
    L = "concurrent_transfers_and_protected_history_are_atomic"
    M = "picking_multiple_bins_insufficient_capacity_and_optimization_do_not_write"
    N = "location_agent_typed_scope_budget_unknown_resource_and_no_write_authority"
    O = "storage_current_metrics_and_history_are_scoped_and_since_cutover_only"
    P = "stocktake_snapshot_precedes_count_entry_and_cannot_be_rewritten"
    Q = "exact_receipt_hundred_issue_thirty_and_cancelled_plans"
    R = "transfer_invalid_lines_foreign_warehouse_and_insufficient_source_are_rejected"
    S = "location_posting_does_not_block_foreign_key_readers_or_concurrent_draft_creation"
    T = "multi_item_failure_rolls_back_all_layers_and_allocation_rejects_invalid_resources"
    for name in [A,B,C,D,E,F,G,H,I,J,K,L,M,N,O,P,Q,R,S,T]:
        assert "location_tests::" + name in passed, name
    mapping = {}

    def cases(prefix, count, evidence):
        for n in range(1, count + 1):
            mapping[f"{prefix}{n:02}"] = evidence

    cases("WL",10,"schema-probes.log; opening-independent-proof.json; " + J)
    mapping["WL10"] = "upgrade-proof.json: COMPLETE_THEN_ALREADY_COMPLETE"
    cases("AL",15,A + "; " + K + "; schema-probes.log")
    for n in [9,11,12]: mapping[f"AL{n:02}"] = T
    cases("IO",15,A + "; " + B + "; " + Q)
    mapping["IO11"] = T
    for n in [12,13]: mapping[f"IO{n:02}"] = C
    mapping["IO15"] = A + "; browser receipt SQL Decimal oracle"
    cases("LT",15,F + "; " + G + "; " + R)
    mapping["LT10"] = L + "; " + S + "; benchmark-final-driver.log"
    mapping["LT15"] = L
    cases("RE",10,E + "; " + M)
    mapping["RE02"] = R + ": full preferred existing bin excluded"
    cases("ST",8,H + "; " + I + "; " + P)
    mapping["ST05"] += "; stocktake_revision_detects_return_to_the_same_quantity"
    cases("RB",18,D + "; " + F + "; " + N)
    cases("UI",15,"storage_locations.spec.ts; browser-final.log; browser-permission-final.log")
    mapping["UI15"] = "native-smoke-proof.json; native-observations-20261208.json; independent SQL oracle" if native else "native-build-proof.json; manual login pending"
    cases("AI-L",16,N)
    mapping["AI-L12"] = "browser-final.log + browser-permission-final.log: literal location label and no write authority"
    mapping["AI-L13"] = "internal_ai_unavailable_keeps_facts_and_staff_cannot_mutate; unavailable local endpoint fixture, not a raw-model capability case"
    mapping["AI-L14"] = "model_intent_is_validated_scoped_and_clarifies_invalid_output; controlled invalid transport/proposal, not model success"
    cases("MG",15,"opening-independent-proof.json; upgrade-proof.json; 0001 checksum; 44-function legacy/location regression")
    mapping["MG12"] = "golden-preservation.json: all18 original table counts/canonical hashes equal prior baseline"
    mapping["MG13"] = "inspection-proof.json: separate reader/namespace; historical inspector untouched"
    mapping["MG14"] = "postgres-current.log: legacy Agent/internal-AI functions"
    mapping["MG15"] = "upgrade-proof.json: real private backup restore in a new DB, exact baseline hash before migration"
    definitions = re.findall(r"^\| ((?:WL|AL|IO|LT|RE|ST|RB|UI|MG)\d{2}|AI-L\d{2}) \| ([^|]+) \| ([^|]+) \|", (ROOT/"docs/requirements/MASTER_V030.md").read_text(encoding="utf-8"), re.M)
    assert len(definitions) == 137 and {r[0] for r in definitions} == set(mapping)
    records = []
    for case, action, expected in definitions:
        status = "BLOCKED" if case == "UI15" and native is None else "PASS"
        detail = "Shared executed assertions; individual duration not measured."
        if case == "UI11": detail = "Representative capacity bar/donut screenshots manually inspected against independent SQL (13.27691 percent/1319 empty bins); readable/unclipped. No exhaustive pixel baseline."
        if case == "UI15": detail = "Real authenticated ADMIN WebView2 read-only smoke: map/drill/Back, SKU/code/unknown-code, warehouse switch, capacity, Enter and Agent SQL table. Business/physical hashes unchanged. Qwen explanation rejected; no native mutation/installer lifecycle/model capability success inferred." if native else "Native/NSIS build and real login screen observed. Authenticated smoke awaits manual login; never inferred from browser."
        records.append({"id":case,"action":action.strip(),"expected":expected.strip(),"status":status,"evidence":mapping[case],"detail":detail})
    counts = dict(collections.Counter(r["status"] for r in records))
    checkpoint = {"generated_at_utc":dt.datetime.now(dt.timezone.utc).isoformat(),"version":"0.3.0-candidate","definitions":137,
        "disposition":counts,"framework_functions":{"rust_unit_pass":23,"historical_generator_unit_not_run_to_completion":1,"postgres_distinct_pass":45,"postgres_execution":"full44 + one targeted additional function","frontend_pass":32,"browser_distinct_pass":6,"browser_executions":"full5 + targeted2 permissions + targeted1 capacity tooltips with manual screenshot inspection"},
        "benchmark_completed_real_model_calls":10,"raw_model_193_case_reevaluation":"NOT_RUN","unrestricted_planner":"NOT_PROMOTED",
        "native_authentication":"PASS_MANUAL_OWNER_LOGIN_ADMIN" if native else "BLOCKED_MANUAL_LOGIN","native_smoke_completed_at_utc":native["completed_at_utc"] if native else None,"operational_cutover":False,"git_mutations":False,"cases":records}
    (DOC/"LOCATION_TEST_CHECKPOINT.json").write_text(json.dumps(checkpoint,ensure_ascii=False,indent=2)+"\n",encoding="utf-8")
    lines=["# Ma trận nghiệm thu vị trí0.3", "", f"137 anchor: {counts}. Đây là requirement cases chia sẻ assertions, không phải137 framework functions hoặc137 inferences. PostgreSQL45 functions được thực thi bằng full44 + targeted1; unit23, frontend32; browser6 distinct functions qua full5 + targeted2permissions + targeted1tooltip; hai canvas tooltip screenshots được review thủ công với independent SQL. Một unit generator historical debug kéo dài đã dừng, không coi là PASS.","",
        "Evidence local nằm trong `artifacts/location-v030-20261205T102558Z`; source checks tại `services/backend/tests/support/locations.rs`, `tests/location_schema.py`, `tests/location_validation.py`, `tests/location_upgrade.py` và `apps/desktop/tests/storage_locations.spec.ts`. Raw logs không được publish. [Checkpoint máy đọc](LOCATION_TEST_CHECKPOINT.json). PASS chỉ cho điều kiện/biến thể đã nêu, không phải mọi cách diễn đạt model hoặc mọi thao tác native.","",
        "| ID | Thao tác | Kết quả cần đạt | Trạng thái | Assertion / evidence |","|---|---|---|---|---|"]
    for r in records: lines.append("| "+" | ".join([r["id"],r["action"],r["expected"],r["status"],r["evidence"]])+" |")
    native_note = "UI15: authenticated ADMIN read-only native smoke PASS08/12/2026; business/physical hashes unchanged. Qwen1call/1response, MODEL_EXPLANATION_INVALID; not semantic success. No native mutation or0.3installer lifecycle inferred." if native else "UI15: cần người dùng tự đăng nhập cửa sổ native."
    lines += ["", "UI11: representative bar/donut tooltip screenshots manually reviewed versus SQL, not an exhaustive automated pixel suite; evidence tooltip-visual-review.json. " + native_note + " Case AI-L14 là controlled malformed input, không tính thành inference. Benchmark và browser dùng Qwen thật được ghi riêng. Các benchmark/model/harness thất bại trước sửa vẫn được giữ.",""]
    (DOC/"LOCATION_TEST_MATRIX.md").write_text("\n".join(lines),encoding="utf-8")

    checks=opening["independent_checks"]
    quality=["# Đối soát dữ liệu vị trí0.3","", "VERIFIED trên restored baseline clone, migration1–7. Operational vẫn schema0001 và đã phát sinh thêm dữ liệu sau backup. `CLONE_PASS_SOURCE_ADVANCED` không phải mất dữ liệu: clone giữ baseline, nguồn mới hơn được giữ nguyên. Chưa cutover và không restore đè.","", "| Chỉ số baseline clone | Thực tế |","|---|---|"]
    for key in ["locations","zones","aisles","racks","profiles","occupied","used_capacity","total_capacity","occupancy_percent","utilization_percent","valuation","negative","mismatches","over_capacity","invalid_warehouse","duplicate_codes","opening_mismatch","nonopening","bad_batch"]:
        quality.append(f"| {key} | {checks[key]} |")
    quality += ["", "Business baseline:500products/20291documents/101438movements/123802units; canonical hash6b40f1b2170d752eb07f680dcfab5fcc. Independent SQL dùng SUM(quantity×profile units), so tất cả warehouse/SKU và physical ledger, không chỉ gọi lại implementation. Sau browser/benchmark, UI clone có thêm fixture có nhãn; baseline clone không được dùng để ghi UI.","",
        "Backup private15,468,576byte SHA256a2cae9b01097605c58784974314ad95d46d6265ead362ce6a43e3ae4d656ed44 đã restore vào `ai_ims_location_v030_upgrade_final7_20261205`: hash/count/finance trước-sau khớp; migration interruption chủ động rollback DDL; migrate1–7 và opening COMPLETE→ALREADY_COMPLETE, không duplicate.0001 SHA384 giữ665b6f1858b9e1aa76b015a55a5a16faa0220c17d569b6c9143e7de52e45a537aad97a30ad909356d5b71d12a9b748ac.","",
        "Original golden ai_ims_test:18 bảng đều khớp count/canonical hash với preservation-final baseline, đọc lại05/12/2026. Không reset volume cũ. Actual operational lần đối chiếu:20293docs/101441movements/123814units/hash06cd1659e00cd106b509378c012739c9; nguồn tạo hai phiếu mới NOT_VERIFIED.","",
        "Final benchmark: negative0, capacity violation0, warehouse/location mismatch0, physical ledger mismatch0, bad transfer pair0; financial business fingerprint giữ nguyên qua8concurrent transfers. WAC/exact quantity/full-document rollback/concurrent capacity/outbound và denied role tests có trong45 PostgreSQL functions. Không biến các rejection dự kiến thành data corruption.","",
        "Local evidence: clone-proof.json, opening-independent-proof.json, upgrade-proof.json, golden-preservation.json, schema-probes.log, postgres-current.log, multi-item-final.log, benchmark-20261205T154135Z.json. [Từ điển catalog](../dev/LOCATION_DATABASE_DICTIONARY.md):13 bảng mới/105 cột/196 constraints, public tổng31 bảng+1view. [11 SQL SELECT thật](../dev/location-readonly.sql) chạy bằng inspector,10 privilege probes PASS. GUI SQLTools mới chưa xác minh.",""]
    (DOC/"LOCATION_DATA_QUALITY_REPORT.md").write_text("\n".join(quality),encoding="utf-8")
    perf=["# Hiệu năng vị trí0.3 - số đo thật","", "Final run UTC "+benchmark["completed_at_utc"]+". Eight authenticated users, mỗi người dùng warehouse được cấp,8workers,32samples/read workload,2warm-up. Dataset500SKU/2warehouses/5120locations, historical101k+items cộng fixture giữ lại. CPU/RAM/container limits và raw intervals nằm trong evidence local. AI latency đo riêng; không tính model inference vào latency read API.","",
        "| Workload | N | p50 ms | p95 ms | max ms | Lỗi | Mục tiêu p95 ms | Đạt |","|---|---:|---:|---:|---:|---:|---:|---|"]
    for r in benchmark["measurements"]:
        perf.append(f"| {r['workload']} | {r['samples']} | {r['p50_ms']:.2f} | {r['p95_ms']:.2f} | {r['max_ms']:.2f} | {r['error_rate']:.0%} | {r['target_p95_ms']} | {r['target_met']} |")
    t=benchmark["transfer"];ai=benchmark["ai"]
    perf += ["",f"Tạo→gửi→duyệt transfer:8samples/8creators/2manager approval sessions, p50 {t['p50_ms']:.2f}ms/p95 {t['p95_ms']:.2f}ms/max {t['max_ms']:.2f}ms, errors {t['error_rate']:.0%}. Đây là baHTTP operations/mẫu, không gán target read1s cho workflow ghi.","",
        f"AI final:5queries,5completed real model calls, p50 {ai['p50_ms']:.2f}ms/p95 {ai['p95_ms']:.2f}ms. Tổng hai benchmark có10completed calls. Đây là đo latency/transport, không phải semantic capability gate PASS; có lời giải thích chưa sát nguồn.","",
        "Lần đầu report p95≈1013ms vượt1s, lần tiếp theo optimization≈2980ms vượt2s và3/8approvals503 do deadlock. Giữ benchmark-20261205T152349Z.json, benchmark-second-failure.json và deadlock log; không đổi ngưỡng. Controlled regression giữ KEY SHARE tái hiện block trước sửa. Migration0007 dùng NO KEY UPDATE cho bin identity bất biến; scope query dùng connection transaction, tránh pool exhaustion. Sau sửa, full44/targeted1 và actual benchmark8users đạt.","",
        "EXPLAIN trước sửa optimization:1793.469ms, xét2,667,019pairs và bỏ2,629,015 sau join. Query mới tạo pairs theo mục tiêu trước capacity, CTE scoped/materialized:183.798ms WH001/143.372ms WH002 trong lần đo SQL. So độc lập2000candidate tuples/kho, sets bằng nhau; thêm SKU làm tie-break cuối. Thời gian EXPLAIN đơn không thay cho bảng concurrent HTTP phía trên.","",
        "Hardware: "+str(benchmark["hardware"])+". Limits: "+str(benchmark["container_limits"])+". CPU/RAM là mẫu docker stats trong workload, không cam kết peak thật. Các ứng dụng khác cùng chạy có thể ảnh hưởng; GPU không đo. Không thêm index, Redis, vector DB hoặc microservice để làm xanh số đo.","",
        "Evidence: benchmark-20261205T154135Z.json; benchmark-final-driver.log; optimization-plan-before.log; optimization-plan-after-WH001.log; optimization-plan-after-WH002.log; optimization-equivalence.json. Harness hiện giữ HARNESS_FAILED/partial measurements và code HTTP khi lỗi, không ghi chung là PASS. Independent reconciliation includes Docker/psql overhead, chỉ một mẫu, không báo p95 giả.",""]
    (DOC/"LOCATION_PERFORMANCE_REPORT.md").write_text("\n".join(perf),encoding="utf-8")
    print(json.dumps({"anchors":len(records),"disposition":counts,"postgres_distinct":len(passed),"reports_written":4}))


if __name__ == "__main__":
    main()
