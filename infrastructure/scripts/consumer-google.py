"""Bind an approved Google web client to existing TechSupply warehouse users on this machine."""
import argparse
import json
import os
from pathlib import Path
import re
import subprocess
from uuid import UUID, uuid4

ROOT = Path(__file__).resolve().parents[2]
SETTINGS = ROOT / ".secrets/consumer-auth/settings.json"
DB = "ai_ims_test_consumer_47"
PG = "ai-ims-test-postgres-1"
ORIGIN = "http://127.0.0.1:5174"


def normalize(email):
    local, sep, domain = email.strip().lower().partition("@")
    if (not sep or domain not in ("gmail.com", "eaut.edu.vn") or not re.fullmatch(r"[a-z0-9.]{1,64}", local)
            or local.startswith(".") or local.endswith(".") or ".." in local):
        raise SystemExit("Use the primary Gmail or EAUT Workspace address.")
    if domain == "gmail.com":
        local = local.replace(".", "")
    return local + "@" + domain


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--client-file", type=Path)
    parser.add_argument("--project")
    parser.add_argument("--username", required=True)
    parser.add_argument("--gmail", required=True)
    args = parser.parse_args()
    email = normalize(args.gmail)
    if not re.fullmatch(r"[A-Za-z0-9_.-]{1,64}", args.username):
        raise SystemExit("Invalid staff username.")
    owner = subprocess.check_output(["docker", "inspect", PG, "--format",
                                     '{{index .Config.Labels "com.docker.compose.project"}}'], timeout=10)
    if owner.strip() != b"ai-ims-test":
        raise SystemExit("Wrong PostgreSQL service.")
    result = subprocess.check_output(["docker", "exec", PG, "psql", "-X", "-At", "-v", "ON_ERROR_STOP=1",
        "-U", "ai_ims_migrator", "-d", DB, "-c",
        f"SELECT u.id FROM users u JOIN user_roles r ON r.user_id=u.id WHERE u.active AND u.username='{args.username}' "
        f"AND current_database()='{DB}' AND EXISTS (SELECT FROM seed_history WHERE name='consumer-47-v1') "
        f"AND NOT EXISTS (SELECT FROM web_identities w WHERE (w.gmail='{email}')<>(w.user_id=u.id))"], timeout=10)
    if not result.strip():
        raise SystemExit("No active employee or an identity is already linked differently.")
    user_id = str(UUID(result.decode().strip()))
    config = json.loads(SETTINGS.read_text(encoding="utf8")) if SETTINGS.exists() else {"accounts": []}
    if args.client_file:
        web = json.loads(args.client_file.read_text(encoding="utf-8-sig")).get("web", {})
        if (not args.project or web.get("project_id") != args.project
                or web.get("redirect_uris") != [ORIGIN + "/"] or web.get("javascript_origins") != [ORIGIN]
                or not web.get("client_id", "").endswith(".apps.googleusercontent.com")
                or not web.get("client_secret", "").strip()):
            raise SystemExit("Check the Google project, client type and exact local URLs.")
        google = {key: web[key] for key in ("client_id", "client_secret")}
        if config.get("google", google) != google:
            raise SystemExit("A different Google client already exists. No change made.")
        config["google"] = google
    if not config.get("google"):
        raise SystemExit("Initial setup requires --client-file and --project.")
    pair = {"user_id": user_id, "gmail": email}
    for existing in config["accounts"]:
        if existing == pair:
            break
        if user_id == existing["user_id"] or normalize(existing["gmail"]) == email:
            raise SystemExit("Conflicting identity. No change made.")
    else:
        config["accounts"].append(pair)
    SETTINGS.parent.mkdir(mode=0o700, parents=True, exist_ok=True)
    tmp = SETTINGS.with_name(str(uuid4()) + ".tmp")
    with os.fdopen(os.open(tmp, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600), "w", encoding="utf8") as f:
        json.dump(config, f)
    os.replace(tmp, SETTINGS)
    print("Saved local configuration. Restart only the consumer backend to apply.")


if __name__ == "__main__":
    main()
