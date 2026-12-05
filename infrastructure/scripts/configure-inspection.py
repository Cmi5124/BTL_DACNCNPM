"""Provision the dedicated reader in the NEW historical cluster only. No secret output."""
import json
import os
from pathlib import Path
import re
import subprocess

ROOT = Path(__file__).resolve().parents[2]
CONTAINER = 'ai-ims-history-postgres-1'
DATABASE = 'ai_ims_demo_v3'
READER = 'ai_ims_inspector'
APPROVED = ('roles', 'warehouses', 'categories', 'suppliers', 'products', 'inventory',
            'stock_transactions', 'stock_transaction_items', 'stock_movements', 'seed_history')


def configuration():
    result = dict(line.split('=', 1) for line in (ROOT / '.env.historical').read_text().splitlines()
                  if '=' in line and not line.startswith('#'))
    if result.get('POSTGRES_DB') != DATABASE or result.get('SECRETS_DIR') != './.secrets/historical':
        raise RuntimeError('Unexpected historical environment; refusing privilege changes')
    label = subprocess.check_output(['docker', 'inspect', CONTAINER, '--format',
        '{{index .Config.Labels "com.docker.compose.project"}}'], text=True).strip()
    if label != 'ai-ims-history':
        raise RuntimeError('Inspection provisioning requires the isolated historical project')
    return result


def admin(database, statement):
    if not re.fullmatch(r'[a-z0-9_]+', database):
        raise ValueError('Invalid database identifier')
    result = subprocess.run(['docker', 'exec', '-i', CONTAINER, 'psql', '-X', '-U',
        'ai_ims_migrator', '-d', database, '-At', '-v', 'ON_ERROR_STOP=1'], input=statement,
        capture_output=True, text=True, encoding='utf-8', timeout=60)
    if result.returncode:
        # SQL may contain a generated credential; never echo SQL or unfiltered stderr.
        raise RuntimeError('Historical inspection SQL failed; no SQL/credential was printed')
    return result.stdout.strip()


def grant_business(database):
    tables = ','.join('public.' + table for table in APPROVED)
    admin(database, f'''BEGIN;
REVOKE CREATE ON SCHEMA public FROM PUBLIC;
REVOKE ALL ON ALL FUNCTIONS IN SCHEMA public FROM PUBLIC;
ALTER DEFAULT PRIVILEGES FOR ROLE ai_ims_migrator IN SCHEMA public REVOKE EXECUTE ON FUNCTIONS FROM PUBLIC;
GRANT CONNECT ON DATABASE {database} TO ai_ims_runtime;
GRANT CONNECT ON DATABASE {database} TO {READER};
REVOKE ALL ON ALL TABLES IN SCHEMA public FROM {READER};
GRANT USAGE ON SCHEMA public TO {READER};
GRANT SELECT ON {tables} TO {READER};
COMMIT;''')


def write_local_readme(config, password):
    relative = '.secrets/README_DATABASE.md'
    if subprocess.run(['git', 'check-ignore', '-q', '--', relative], cwd=ROOT).returncode:
        raise RuntimeError('Credential document must be ignored before writing')
    if subprocess.check_output(['git', 'ls-files', '--', relative], cwd=ROOT, text=True).strip():
        raise RuntimeError('Credential document must not be tracked')
    target = ROOT / relative
    # Create an empty file first, restrict it BEFORE writing credentials.
    if not target.exists():
        target.touch()
    sid = subprocess.check_output(['powershell', '-NoProfile', '-Command',
        '[Security.Principal.WindowsIdentity]::GetCurrent().User.Value'], text=True).strip()
    if not re.fullmatch(r'S-1-[0-9-]+', sid):
        raise RuntimeError('Cannot resolve current Windows account')
    secured = subprocess.run(['icacls', str(target), '/inheritance:r', '/grant:r',
        f'*{sid}:(F)', '/q'], capture_output=True, text=True)
    if secured.returncode:
        raise RuntimeError('Credential document ACL restriction failed')
    usernames = json.loads(admin(DATABASE,
        'SELECT json_agg(username ORDER BY username) FROM users'))
    application_override = ROOT / '.secrets/historical/demo_login_password'
    application_password = (application_override.read_text(encoding='utf-8').strip()
                            if application_override.is_file() else config['SEED_PASSWORD'])
    content = f'''# AI-IMS — local connection credentials

PRIVATE LOCAL ONLY. Never copy this file into Git, chat, screenshots or reports.
This is the historical environment, separate from the retained v0.1.0 databases.

## PostgreSQL / SQLTools

- Host: 127.0.0.1
- Port: {int(config['INSPECTION_PORT'])} (available only after start-inspection.ps1)
- Database: {DATABASE}
- Username: {READER}
- Password: `{password}`
- TLS: off, loopback-only local development connection.
- SQLTools connection: AI-IMS historical (read only); asks for password each connection.

## Demo application

- API: http://127.0.0.1:{int(config['API_PORT'])}
- Accounts: {', '.join(usernames)}
- Shared current local demo password: `{application_password}`
- admin: all warehouses; manager/staff: WH001; manager2/staff2–staff5: WH002.
- Inspector database access is unrelated to application roles.

Privileged migration/runtime passwords remain in `.secrets/historical/`; they are
intentionally not copied here. Environment connection strings: `.env.historical`.
Keep those files private. Stop inspection with `infrastructure/scripts/stop-inspection.ps1`.
'''
    target.write_text(content, encoding='utf-8')
    return relative


def main():
    config = configuration()
    password = (ROOT / '.secrets/historical/inspector_password').read_text().strip()
    if not re.fullmatch(r'[A-Za-z0-9]{9,128}', password):
        raise RuntimeError('Unexpected inspector secret format')
    exists = admin(DATABASE, f"SELECT count(*) FROM pg_roles WHERE rolname='{READER}'") == '1'
    if not exists:
        admin(DATABASE, f"CREATE ROLE {READER} LOGIN PASSWORD '{password}' NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS NOINHERIT")
    else:
        attributes = json.loads(admin(DATABASE, f"SELECT row_to_json(r) FROM (SELECT rolsuper,rolcreatedb,rolcreaterole,rolreplication,rolbypassrls FROM pg_roles WHERE rolname='{READER}') r"))
        if any(attributes.values()):
            raise RuntimeError('Existing inspector has unexpected elevated privileges; no automatic reset')
        if admin(DATABASE, f"SELECT count(*) FROM pg_auth_members WHERE member=(SELECT oid FROM pg_roles WHERE rolname='{READER}')") != '0':
            raise RuntimeError('Existing inspector has unexpected memberships')
    admin(DATABASE, f"ALTER ROLE {READER} SET default_transaction_read_only=on; ALTER ROLE {READER} SET statement_timeout='5s'; ALTER ROLE {READER} SET idle_in_transaction_session_timeout='10s';")
    databases = json.loads(admin(DATABASE, "SELECT json_agg(datname ORDER BY datname) FROM pg_database"))
    # PUBLIC CONNECT/TEMP are permissive defaults. This affects ONLY the new cluster.
    for database in databases:
        admin(DATABASE, f'REVOKE ALL ON DATABASE {database} FROM PUBLIC; REVOKE ALL ON DATABASE {database} FROM {READER};')
    grant_business(DATABASE)
    for database in databases:
        if database.startswith('ai_ims_v020_'):
            admin(DATABASE, f'GRANT CONNECT ON DATABASE {database} TO ai_ims_runtime')
            admin(database, 'REVOKE CREATE ON SCHEMA public FROM PUBLIC; REVOKE ALL ON ALL FUNCTIONS IN SCHEMA public FROM PUBLIC;')
    path = write_local_readme(config, password)
    evidence = {'database': DATABASE, 'role': READER, 'approved_tables': APPROVED,
        'credential_document': path, 'password_printed': False, 'old_clusters_modified': False,
        'inspection_port_default_published': False, 'status': 'PROVISIONED_GUI_NOT_VERIFIED'}
    destination = ROOT / 'artifacts/v020/inspection'
    destination.mkdir(parents=True, exist_ok=True)
    (destination / 'provision.json').write_text(json.dumps(evidence, indent=2), encoding='utf-8')
    print(json.dumps(evidence))


if __name__ == '__main__':
    main()
