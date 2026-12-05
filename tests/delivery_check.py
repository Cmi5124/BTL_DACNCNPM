"""Read-only delivery checks; never prints generated credentials."""
import hashlib
import json
import os
from pathlib import Path
import struct
import subprocess
import urllib.request

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / 'artifacts/test-results'
secrets_to_find = set()
for filename in ['.env', '.env.test']:
    values = dict(line.split('=', 1) for line in (ROOT / filename).read_text().splitlines() if '=' in line)
    secrets_to_find.add(values['SEED_PASSWORD'])
    for name in ['DATABASE_URL', 'MIGRATION_DATABASE_URL']:
        secrets_to_find.add(values[name].split('://', 1)[1].split('@', 1)[0].split(':', 1)[1])
ignore = {'.git', '.secrets', 'models', 'node_modules', 'target', '.tools', 'artifacts', '__pycache__'}
extensions = {'.rs', '.toml', '.json', '.md', '.sql', '.yaml', '.yml', '.ps1', '.sh', '.tsx', '.ts', '.js', '.mjs', '.html', '.css', '.txt', '.lock', '.example', '.py'}
scanned = []
for directory, subdirectories, files in os.walk(ROOT):
    subdirectories[:] = [name for name in subdirectories if name not in ignore]
    for name in files:
        path = Path(directory) / name
        if name.startswith('.env') and name != '.env.example':
            continue
        if path.suffix.lower() not in extensions:
            continue
        text = path.read_text(encoding='utf-8', errors='ignore')
        assert not any(value in text for value in secrets_to_find), 'Credential match in ' + str(path.relative_to(ROOT))
        scanned.append(str(path.relative_to(ROOT)))
artifacts = {}
for relative in ['apps/desktop/src-tauri/target/release/ai-ims-desktop.exe', 'apps/desktop/src-tauri/target/release/bundle/nsis/AI-IMS_0.1.0_x64-setup.exe']:
    raw = (ROOT / relative).read_bytes()
    assert raw[:2] == b'MZ'
    offset = struct.unpack_from('<I', raw, 0x3c)[0]
    assert raw[offset:offset + 4] == b'PE\0\0'
    artifacts[relative] = {'bytes': len(raw), 'sha256': hashlib.sha256(raw).hexdigest(), 'pe_machine': hex(struct.unpack_from('<H', raw, offset + 4)[0])}
services = json.loads(subprocess.check_output(['docker', 'inspect', 'ai-ims-postgres-1', 'ai-ims-ai-1', 'ai-ims-backend-1'], text=True, encoding='utf-8'))
for service in services:
    assert service['State']['Health']['Status'] == 'healthy', service['Name']
    ports = service['NetworkSettings']['Ports'] or {}
    if service['Name'] in ['/ai-ims-postgres-1', '/ai-ims-ai-1']:
        assert all(value is None for value in ports.values()), service['Name']
    else:
        assert all(port['HostIp'] == '127.0.0.1' for values in ports.values() if values for port in values)
with urllib.request.urlopen('http://127.0.0.1:8080/ready', timeout=10) as response:
    assert response.status == 200
contract = json.loads((ROOT / 'docs/architecture/openapi.json').read_text(encoding='utf-8'))
with urllib.request.urlopen('http://127.0.0.1:8080/openapi.json', timeout=10) as response:
    assert json.load(response) == contract
for path, methods in contract['paths'].items():
    for method, operation in methods.items():
        parameters = [(row['in'], row['name']) for row in operation.get('parameters', [])]
        assert len(set(parameters)) == len(parameters), (path, method)
backend_logs = subprocess.check_output(['docker', 'compose', '--env-file', '.env', 'logs', '--no-color', 'backend'], cwd=ROOT, text=True, encoding='utf-8')
assert not any(value in backend_logs for value in secrets_to_find)
result = {'status': 'PASS', 'configured_secret_matches': 0, 'scanned_files': len(scanned), 'scanned_paths': scanned,
          'artifacts': artifacts, 'services': [{'name': row['Name'], 'health': row['State']['Health']['Status'], 'ports': row['NetworkSettings']['Ports']} for row in services],
          'api_ready': True, 'served_openapi_matches_current_source': True, 'duplicate_openapi_parameters': 0,
          'limits': ['Configured-secret literal scan, not exhaustive secret detection', 'PE header/build checked; installer not installed', 'No external full OpenAPI conformance validator']}
(OUT / 'delivery-check.json').write_text(json.dumps(result, ensure_ascii=False, indent=2), encoding='utf-8')
print(json.dumps({'status': 'PASS', 'scanned_files': len(scanned), 'configured_secret_matches': 0, 'services_healthy': len(services), 'artifacts_checked': len(artifacts)}))
