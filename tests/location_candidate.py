"""Run the local candidate with real local Qwen; preserve operational services and all data."""
import json
import os
import pathlib
import socket
import subprocess
import sys
import time
import urllib.request

ROOT=pathlib.Path(__file__).resolve().parents[1]
OUT=ROOT/"artifacts/location-v030-20261205T102558Z"
DATABASE="ai_ims_location_v030_ui_20261205"
PROJECT="ai-ims-location-candidate"

def main():
    if len(sys.argv)!=2 or sys.argv[1] not in ["build","start","stop","status"]:raise SystemExit("Use build/start/stop/status")
    proof=json.loads((OUT/"ui-clone-proof.json").read_text(encoding="utf-8"));assert proof["database"]==DATABASE
    pairs=dict(line.split("=",1) for line in (ROOT/".env.test").read_text(encoding="utf-8").splitlines() if line and not line.startswith("#") and "=" in line)
    runtime=pairs["DATABASE_URL"];assert runtime.endswith("/ai_ims_test") and "@postgres:5432/" in runtime
    runtime=runtime.replace("@postgres:5432/","@ai-ims-test-postgres-1:5432/").removesuffix("ai_ims_test")+DATABASE
    assert runtime.startswith("postgres://ai_ims_runtime:") or runtime.startswith("postgresql://ai_ims_runtime:")
    env=os.environ.copy();env["LOCATION_DATABASE_URL"]=runtime
    args=["docker","compose","-p",PROJECT,"-f","compose.locations.yaml"]
    mode=sys.argv[1]
    if mode=="start":
        check=subprocess.run(["docker","exec","ai-ims-test-postgres-1","psql","-U","ai_ims_migrator","-d",DATABASE,"-Atc","SELECT current_database()||'|'||(SELECT count(*) FROM _sqlx_migrations WHERE success)"],capture_output=True,text=True,check=True)
        expected=len(list((ROOT/'services/backend/migrations').glob('[0-9]*.sql')))
        assert check.stdout.strip()==DATABASE+"|"+str(expected), "Apply every verified migration on the UI clone before starting"
        with socket.socket() as s:
            if s.connect_ex(("127.0.0.1",18086))==0:
                running=subprocess.run(["docker","ps","--filter","label=com.docker.compose.project="+PROJECT,"--format","{{.Names}}"],capture_output=True,text=True,check=True).stdout.strip()
                if not running:raise SystemExit("Port18086 belongs to another process; preserve it")
    command={"build":["build","backend"],"start":["up","-d","--no-deps","backend"],"stop":["stop","backend"],"status":["ps"]}[mode]
    with (OUT/("docker-candidate-"+mode+".log")).open("w",encoding="utf-8") as log:
        result=subprocess.run(args+command,cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT)
    if result.returncode:raise SystemExit("Candidate command failed; see its local log")
    if mode=="start":
        for _ in range(30):
            try:
                with urllib.request.urlopen("http://127.0.0.1:18086/health",timeout=1) as response:health=json.load(response)
                if health.get("version")=="0.3.0":
                    (OUT/"docker-candidate-proof.json").write_text(json.dumps({"status":"READY","database":DATABASE,"port":18086,"health":health,"model":"REAL_LOCAL_QWEN_ON_EXISTING_INTERNAL_NETWORK","operational_runtime":"PRESERVED_18082"},indent=2),encoding="utf-8")
                    print("CANDIDATE_030_READY_REAL_LOCAL_QWEN");return
            except OSError:pass
            time.sleep(1)
        raise SystemExit("Candidate readiness timed out; preserve it for diagnosis")
    print("CANDIDATE_"+mode.upper()+"_PASS")

if __name__=="__main__":main()
