"""Loopback-only candidate server on the separately verified retained UI clone."""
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
EXE=ROOT/"services/backend/target/debug/ai-ims-backend.exe"
PORT=18086

def main():
    if len(sys.argv)!=2 or sys.argv[1] not in ["start","stop"]:raise SystemExit("Use start or stop")
    if sys.argv[1]=="stop":
        proof=json.loads((OUT/"ui-server.json").read_text(encoding="utf-8"));pid=int(proof["pid"])
        command=f"$p=Get-Process -Id {pid} -ErrorAction SilentlyContinue; if($p){{$p.Path|ConvertTo-Json -Compress}}"
        value=subprocess.run(["powershell","-NoProfile","-Command",command],capture_output=True,text=True,check=True).stdout.strip()
        if value:
            assert pathlib.Path(json.loads(value)).resolve()==EXE.resolve(),"Refuse to stop another process"
            subprocess.run(["powershell","-NoProfile","-Command",f"Stop-Process -Id {pid}"],check=True)
        print("CANDIDATE_STOPPED");return
    proof=json.loads((OUT/"ui-clone-proof.json").read_text(encoding="utf-8"));assert proof["database"]==DATABASE and proof["locations"]==5120
    with socket.socket() as s:
        if s.connect_ex(("127.0.0.1",PORT))==0:raise SystemExit("Candidate port is already occupied; preserve the existing process")
    pairs=dict(line.split("=",1) for line in (ROOT/".env.test").read_text(encoding="utf-8").splitlines() if line and not line.startswith("#") and "=" in line)
    assert pairs["POSTGRES_DB"]=="ai_ims_test"
    runtime=pairs["DATABASE_URL"].replace("postgres:5432","127.0.0.1:15432")
    assert runtime.startswith("postgres://ai_ims_runtime:") or runtime.startswith("postgresql://ai_ims_runtime:")
    assert runtime.endswith("/ai_ims_test")
    env=os.environ.copy();env.update(DATABASE_URL=runtime.removesuffix("ai_ims_test")+DATABASE,APP_ENV="test",BIND_ADDRESS=f"127.0.0.1:{PORT}",AGENT_LLM_ENABLED="true",AI_URL="http://127.0.0.1:1",CARGO_BUILD_JOBS="2")
    env["PATH"]=str(pathlib.Path.home()/".cargo/bin")+os.pathsep+env["PATH"]
    with (OUT/"ui-backend-build.log").open("w",encoding="utf-8") as log:
        result=subprocess.run([str(pathlib.Path.home()/".cargo/bin/cargo.exe"),"build","--locked","--manifest-path","services/backend/Cargo.toml"],cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT)
    if result.returncode:raise SystemExit("Build failed; see ui-backend-build.log")
    with (OUT/"ui-backend.log").open("w",encoding="utf-8") as log:
        child=subprocess.Popen([str(EXE),"serve"],cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT,creationflags=subprocess.CREATE_NO_WINDOW)
    (OUT/"ui-server.json").write_text(json.dumps({"pid":child.pid,"port":PORT,"database":DATABASE,"executable":str(EXE),"model":"INTENTIONALLY_UNAVAILABLE_DEPENDENCY_CASE"},indent=2),encoding="utf-8")
    for _ in range(30):
        if child.poll() is not None:raise SystemExit("Candidate exited; see ui-backend.log")
        try:
            with urllib.request.urlopen(f"http://127.0.0.1:{PORT}/ready",timeout=1) as response:
                if response.status==200:print("ISOLATED_CANDIDATE_READY",PORT);return
        except OSError:time.sleep(1)
    raise SystemExit("Candidate readiness timeout; process retained for diagnosis")

if __name__=="__main__":main()
