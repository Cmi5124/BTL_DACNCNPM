"""Build a side-by-side native candidate. Never installs over the operational app."""
import hashlib
import json
import os
import pathlib
import shutil
import subprocess
import datetime as dt

ROOT = pathlib.Path(__file__).resolve().parents[1]
OUT = ROOT / "artifacts/location-v030-20261205T102558Z"


def main():
    config = json.loads((ROOT / "apps/desktop/src-tauri/tauri.conf.json").read_text(encoding="utf-8"))
    assert config["version"] == "0.3.0" and config["identifier"] == "vn.techsupply.aiims"
    config["productName"] = "TechSupply Candidate"
    config["identifier"] = "vn.techsupply.aiims.candidate030"
    config["app"]["windows"][0]["title"] = "TechSupply - Kiem thu 0.3"
    for key in ("csp", "devCsp"):
        config["app"]["security"][key] = config["app"]["security"][key].replace("connect-src 'self'", "connect-src 'self' http://127.0.0.1:18086")
    override = OUT / "native-candidate-config.json"
    override.write_text(json.dumps(config, ensure_ascii=False, indent=2), encoding="utf-8")
    env = os.environ.copy()
    env.update(VITE_API_URL="http://127.0.0.1:18086", CARGO_BUILD_JOBS="2")
    env["PATH"] = str(pathlib.Path.home() / ".cargo/bin") + os.pathsep + env["PATH"]
    log = OUT / "native-build.log"
    if log.exists():
        shutil.copy2(log, OUT / ("native-build-previous-" + dt.datetime.now(dt.timezone.utc).strftime("%Y%m%dT%H%M%S%fZ") + ".log"))
    with log.open("w", encoding="utf-8") as stream:
        result = subprocess.run([shutil.which("npm.cmd"), "run", "tauri", "--", "build", "--config", str(override), "--bundles", "nsis", "--ci"],
            cwd=ROOT / "apps/desktop", env=env, stdout=stream, stderr=subprocess.STDOUT, timeout=600)
    assert result.returncode == 0, "See native-build.log"
    source = ROOT / "apps/desktop/src-tauri/target/release/ai-ims-desktop.exe"
    native = OUT / "TechSupply-Candidate-0.3.0.exe"
    if native.exists():
        digest = hashlib.sha256(native.read_bytes()).hexdigest()[:12]
        shutil.copy2(native, OUT / ("retained-native-" + digest + ".exe"))
    shutil.copy2(source, native)
    installer = ROOT / "apps/desktop/src-tauri/target/release/bundle/nsis/TechSupply Candidate_0.3.0_x64-setup.exe"
    shutil.copy2(installer, OUT / installer.name)
    evidence = {"status": "BUILD_PASS", "version": "0.3.0", "identifier": config["identifier"], "api": "127.0.0.1:18086",
        "native": {"path": str(native), "sha256": hashlib.sha256(native.read_bytes()).hexdigest()},
        "installer": {"path": str(OUT / installer.name), "sha256": hashlib.sha256(installer.read_bytes()).hexdigest()},
        "installed_stable_overwritten": False, "authenticated_native_smoke": "NOT_VERIFIED_REQUIRES_MANUAL_LOGIN",
        "completed_at_utc": dt.datetime.now(dt.timezone.utc).isoformat()}
    (OUT / "native-build-proof.json").write_text(json.dumps(evidence, indent=2), encoding="utf-8")
    print(json.dumps({"status": evidence["status"], "executable": str(native), "authenticated_smoke": evidence["authenticated_native_smoke"]}))


if __name__ == "__main__":
    main()
