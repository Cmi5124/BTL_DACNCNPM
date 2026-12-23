"""Start the topic 47 demo without touching the historical or location databases."""
from pathlib import Path
import argparse
import os
import shutil
import subprocess
import time
from urllib.request import urlopen
from urllib.parse import urlsplit

ROOT = Path(__file__).resolve().parents[2]
DB = "ai_ims_test_consumer_47"
PG = "ai-ims-test-postgres-1"
IMAGE = "ai-ims-backend:consumer-47"
NETWORK = "ai-ims-test_test_access"
PROJECT = "ai-ims-consumer-47"
COMPOSE = ["compose", "-p", PROJECT, "-f", "compose.locations.yaml", "-f", "compose.consumer.yaml"]


def docker(*args, env=None, data=None, silent=False):
    result = subprocess.run(["docker", *args], cwd=ROOT, env=env, input=data,
                            stdout=subprocess.PIPE if silent else None, check=True, timeout=600)
    return result.stdout.decode("utf-8").strip() if silent else None


def service(name, project):
    owner = docker("inspect", name, "--format", '{{index .Config.Labels "com.docker.compose.project"}}', silent=True)
    if owner != project:
        raise SystemExit("Unexpected Compose project for " + name)
    if docker("inspect", name, "--format", "{{.State.Running}}", silent=True) != "true":
        docker("start", name)


def sql(db, statement):
    return docker("exec", PG, "psql", "-X", "-v", "ON_ERROR_STOP=1", "-U", "ai_ims_migrator",
                  "-d", db, "-Atc", statement, silent=True)


def db_env(pairs, migration=False):
    url = pairs["MIGRATION_DATABASE_URL" if migration else "DATABASE_URL"]
    parsed = urlsplit(url)
    role = "ai_ims_migrator" if migration else "ai_ims_runtime"
    if (parsed.username != role or parsed.hostname != "postgres" or parsed.port != 5432
            or not url.endswith("@postgres:5432/ai_ims_test") or pairs["POSTGRES_DB"] != "ai_ims_test"):
        raise SystemExit("Unexpected test connection. Refusing to use any other database.")
    runtime = url.split("@postgres:5432/")[0] + "@" + PG + ":5432/" + DB
    return dict(os.environ, DATABASE_URL=runtime, LOCATION_DATABASE_URL=runtime,
                APP_ENV="test", LOCATION_API_PORT="18087", LOCATION_DB_NETWORK=NETWORK,
                LOCATION_AI_NETWORK="ai-ims-history_private")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--build", action="store_true", help="Build the consumer backend image first")
    parser.add_argument("--api-only", action="store_true")
    parser.add_argument("--db-only", action="store_true")
    options = parser.parse_args()
    pairs = dict(line.split("=", 1) for line in (ROOT / ".env.test").read_text(encoding="utf-8").splitlines()
                 if "=" in line and not line.startswith("#"))
    env = db_env(pairs)
    service(PG, "ai-ims-test")
    for _ in range(30):
        if subprocess.run(["docker", "exec", PG, "pg_isready", "-U", "ai_ims_migrator", "-d", "ai_ims_test"],
                          stdout=subprocess.DEVNULL, timeout=5).returncode == 0:
            break
        time.sleep(1)
    if options.build:
        docker(*COMPOSE, "build", "backend", env=env)
    docker("image", "inspect", IMAGE, "--format", "{{.Id}}", silent=True)
    if not sql("ai_ims_test", f"SELECT datname FROM pg_database WHERE datname='{DB}'"):
        docker("exec", PG, "createdb", "-U", "ai_ims_migrator", "-T", "template0", DB)
    if sql(DB, "SELECT current_database()") != DB:
        raise SystemExit("Wrong database")
    run = ["run", "--rm", "-i", "--network", NETWORK, "-e", "DATABASE_URL", "-e", "APP_ENV", IMAGE]
    docker(*run, "migrate", env=db_env(pairs, True))
    if sql(DB, "SELECT count(*) FROM seed_history WHERE name='consumer-47-v1'") == "0":
        secret = (ROOT / ".secrets/historical/demo_login_password").read_bytes().strip()
        docker(*run, "seed", "consumer", env=env, data=secret)
    if sql(DB, "SELECT count(*) FROM seed_history WHERE name='consumer-47-v1'") != "1":
        raise SystemExit("Demo initialization did not complete")
    sql(DB, (ROOT / "infrastructure/scripts/consumer-identities.sql").read_text(encoding="utf-8"))
    if options.db_only:
        return
    if docker("network", "inspect", "ai-ims-history_private", "--format", "{{.Internal}}", silent=True) != "true":
        raise SystemExit("Expected an internal AI network")
    service("ai-ims-history-ai-1", "ai-ims-history")
    (ROOT / ".secrets/consumer-auth").mkdir(parents=True, exist_ok=True)
    docker(*COMPOSE, "up", "-d", "--no-deps", "--no-build", "backend", env=env)
    for _ in range(40):
        try:
            with urlopen("http://127.0.0.1:18087/ready", timeout=2) as response:
                if response.status == 200:
                    break
        except OSError:
            time.sleep(1)
    else:
        raise SystemExit("Consumer API did not become ready")
    if not options.api_only:
        subprocess.run([shutil.which("npm.cmd") or "npm", "run", "web"], cwd=ROOT / "apps/desktop", check=True)


if __name__ == "__main__":
    main()
