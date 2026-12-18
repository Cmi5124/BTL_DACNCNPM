"""Reproducible checks for the retained isolated v0.3 clone. No reset or reseed of old data."""
import argparse
import json
import os
import pathlib
import subprocess
import datetime as dt
import shutil

ROOT=pathlib.Path(__file__).resolve().parents[1]
CLONE="ai_ims_location_v030_20261205"
EVIDENCE=ROOT/"artifacts/location-v030-20261205T102558Z"

def environment(clone=False):
    pairs=dict(line.split("=",1) for line in (ROOT/".env.test").read_text(encoding="utf-8").splitlines() if line and not line.startswith("#") and "=" in line)
    assert pairs["POSTGRES_DB"] == "ai_ims_test"
    url=pairs["MIGRATION_DATABASE_URL"].replace("postgres:5432","127.0.0.1:15432")
    assert url.endswith("/ai_ims_test") and "127.0.0.1:15432/" in url
    if clone: url=url.removesuffix("ai_ims_test")+CLONE
    env=os.environ.copy()
    env.update(DATABASE_URL=url,APP_ENV="test",SEED_PASSWORD=pairs["SEED_PASSWORD"],CARGO_BUILD_JOBS="2",PYTHONUTF8="1",AGENT_LLM_ENABLED="false")
    env["PATH"]=str(pathlib.Path.home()/".cargo/bin")+os.pathsep+env["PATH"]
    return env

def main():
    p=argparse.ArgumentParser();p.add_argument("mode",choices=["migrate","seed","test","clippy"]);args=p.parse_args()
    proof=subprocess.run(["docker","exec","ai-ims-test-postgres-1","psql","-U","ai_ims_migrator","-d",CLONE,"-Atc","SELECT current_database()"],capture_output=True,text=True,check=True)
    assert proof.stdout.strip()==CLONE
    cargo=str(pathlib.Path.home()/".cargo/bin/cargo.exe")
    jobs={
      "migrate":[("migrate-current",["run","--bin","ai-ims-backend","--","migrate"])],
      "seed":[("opening-rerun",["run","--bin","ai-ims-backend","--","location-seed"])],
      "test":[("unit-relevant",["test","--lib","--","--skip","seed::historical::tests::historical_plan_is_reproducible_exact_chronological_and_never_oversells"]),("postgres-current",["test","--test","postgres","--","--test-threads=1"])],
      "clippy":[("clippy-final",["clippy","--all-targets","--","-D","warnings"])]
    }[args.mode]
    for name,command in jobs:
        out=EVIDENCE/(name+".log")
        if out.exists():
            shutil.copy2(out,out.with_name(out.stem+"-previous-"+dt.datetime.now(dt.timezone.utc).strftime("%Y%m%dT%H%M%S%fZ")+out.suffix))
        with out.open("w",encoding="utf-8") as f:
            try:
                result=subprocess.run([cargo,command[0],"--locked","--manifest-path","services/backend/Cargo.toml",*command[1:]],cwd=ROOT,env=environment(args.mode in ["migrate","seed"]),stdout=f,stderr=subprocess.STDOUT,timeout=600)
            except subprocess.TimeoutExpired:
                print(json.dumps({"check":name,"status":"TIMEOUT","log":str(out)}));raise SystemExit(1)
        print(json.dumps({"check":name,"exit_code":result.returncode,"log":str(out)}),flush=True)
        print("\n".join(out.read_text(encoding="utf-8").splitlines()[-8:]),flush=True)
        if result.returncode: raise SystemExit(result.returncode)

if __name__=="__main__":main()
