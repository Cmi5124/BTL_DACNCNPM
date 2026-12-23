"""Run the consumer dialogue specs on a disposable database and API."""
import argparse
import importlib.util
import json
import os
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]
DESKTOP = ROOT / "apps/desktop"
AI = "ai-ims-history-ai-1"
NETWORK = "ai-ims-history_private"
spec = importlib.util.spec_from_file_location("qa", ROOT / "infrastructure/scripts/consumer-qa.py")
qa = importlib.util.module_from_spec(spec)
spec.loader.exec_module(qa)


def check_ai():
    qa.require(qa.info(AI, 'index .Config.Labels "com.docker.compose.project"') == "ai-ims-history",
               "Unexpected inference service")
    qa.require(qa.docker("network", "inspect", NETWORK, "--format", "{{.Internal}}") == "true",
               "An internal inference network is required")
    aliases = json.loads(qa.info(AI, 'json (index .NetworkSettings.Networks "ai-ims-history_private").Aliases'))
    qa.require("ai" in aliases, "Missing inference network alias")
    props = json.loads(qa.docker("exec", AI, "curl", "-fsS", "--max-time", "5",
                                 "http://127.0.0.1:8081/props"))
    manifest = json.loads((ROOT / "infrastructure/ai/model.json").read_text(encoding="utf8"))
    qa.require(Path(props["model_path"]).name == manifest["filename"], "Unexpected GGUF")
    qa.log("local model", filename=manifest["filename"], slots=props["total_slots"])


def browser(api, mode):
    qa.owned(api)
    password = (ROOT / ".secrets/historical/demo_login_password").read_text().strip()
    users = {role: dict(gmail="qa"+role+"@gmail.com", password=password) for role in ("staff", "manager")}
    env = dict(os.environ, CONSUMER_QA_USERS=json.dumps(users), CONSUMER_QA_QWEN=mode,
               SCOPE_QA_URL=qa.SERVER[api])
    for key in ("PLAYWRIGHT_JSON_OUTPUT_FILE", "PLAYWRIGHT_JSON_OUTPUT_DIR", "PLAYWRIGHT_JSON_OUTPUT_NAME"):
        env.pop(key, None)
    cmd = ["node", "node_modules/@playwright/test/cli.js", "test", "--config=playwright.consumer.config.ts",
           "conversation.spec.ts", "inventoryCount.spec.ts", "sku.spec.ts",
           "--reporter=json", "--output", str(qa.OUT / "browser")]
    result = subprocess.run(cmd, env=env, cwd=DESKTOP, stdout=subprocess.PIPE, timeout=420)
    report = json.loads(result.stdout)
    stats = report["stats"]
    for suite in report["suites"]:
        for case in suite["specs"]:
            qa.log("case", file=case["file"], line=case["line"], status=[t["status"] for t in case["tests"]])
    qa.log("Playwright", mode=mode, **stats)
    qa.require(result.returncode == 0 and stats["expected"] == 4 and
               stats["skipped"] == stats["flaky"] == stats["unexpected"] == 0,
               "Expected four passing dialogue tests with no skips or retries")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("mode", choices=("local", "offline"))
    mode = parser.parse_args().mode
    qa.OUT.mkdir(parents=True, exist_ok=False)
    qa.require(qa.info(qa.SOURCE, 'index .Config.Labels "com.docker.compose.project"') == "ai-ims-test",
               "Wrong source database")
    qa.PG_IMAGE = qa.info(qa.SOURCE, ".Image")
    qa.API_IMAGE = qa.docker("image", "inspect", os.environ.get("SCOPE_IMAGE", "ai-ims-backend:consumer-47"),
                             "--format", "{{.Id}}")
    qa.log("start", mode=mode, namespace=qa.BASE, api=qa.API_IMAGE[:19])
    if mode == "local":
        check_ai()
    try:
        pg = qa.db_clone("dialogue", qa.dump(qa.SOURCE))
        api = qa.api_for(pg, dialogue=mode)
        if mode == "local":
            qa.owned(api)
            qa.docker("network", "connect", NETWORK, qa.CONTAINERS[api])
        browser(api, mode)
    finally:
        for target in reversed(list(qa.CONTAINERS)):
            qa.stop(target)


if __name__ == "__main__":
    main()
