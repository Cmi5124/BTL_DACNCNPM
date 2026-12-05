"""Current historical delivery checks. No credentials, tokens or raw rows emitted."""
import hashlib
import argparse
import json
from pathlib import Path
import re
import struct
import subprocess
import urllib.parse
import urllib.request

ROOT=Path(__file__).resolve().parents[1]


def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('--output',type=Path,default=Path('artifacts/v020/delivery-final.json'))
    args=parser.parse_args()
    target=(ROOT/args.output).resolve()
    assert (ROOT/'artifacts/v020').resolve() in target.parents and target.suffix=='.json'
    assert not target.exists(),'Never overwrite delivery evidence'
    secrets=set()
    for file in ROOT.glob('.env*'):
        if file.name=='.env.example' or not file.is_file():continue
        for line in file.read_text(encoding='utf-8').splitlines():
            if '=' not in line or line.startswith('#'):continue
            key,value=line.split('=',1)
            if 'PASSWORD' in key and len(value)>=12:secrets.add(value.encode())
            if key.endswith('DATABASE_URL'):
                if len(value)>=12:secrets.add(value.encode())
                password=urllib.parse.urlsplit(value).password
                if password:secrets.add(urllib.parse.unquote(password).encode())
    for file in (ROOT/'.secrets').rglob('*password'):
        if file.is_file():secrets.add(file.read_bytes().strip())
    assert secrets and all(len(secret)>=12 for secret in secrets)
    paths=set(p.decode('utf-8') for p in subprocess.check_output(['git','ls-files','--cached','--others','--exclude-standard','-z']).split(b'\0') if p)
    hashes={}
    for relative in sorted(paths):
        assert not relative.startswith(('.secrets/','artifacts/'))
        assert not relative.startswith('.env') or relative=='.env.example'
        assert not relative.startswith('models/') or relative=='models/.gitkeep'
        path=ROOT/relative
        if not path.is_file():continue
        raw=path.read_bytes()
        assert not any(secret in raw for secret in secrets),'Configured credential in public file: '+relative
        hashes[relative]=hashlib.sha256(raw).hexdigest()
    for relative in ['.env','.env.test','.env.historical','.env.agent-test','.secrets/README_DATABASE.md','models/Qwen3.5-0.8B-Q4_0.gguf','artifacts/v020/evaluation-final.json']:
        assert subprocess.run(['git','check-ignore','-q','--',relative],capture_output=True).returncode==0
        assert not subprocess.check_output(['git','ls-files','--',relative]).strip()
    contract=json.loads((ROOT/'docs/architecture/openapi.json').read_text(encoding='utf-8'))
    assert contract['info']['version']=='0.2.0' and contract['info']['title']=='TechSupply'
    with urllib.request.urlopen('http://127.0.0.1:18082/openapi.json',timeout=10) as response:assert json.load(response)==contract
    with urllib.request.urlopen('http://127.0.0.1:18082/health',timeout=10) as response:assert json.load(response)['version']=='0.2.0'
    def references(value):
        if isinstance(value,dict):
            if '$ref' in value:
                current=contract
                for part in value['$ref'].removeprefix('#/').split('/'):current=current[part]
            for child in value.values():references(child)
        elif isinstance(value,list):
            for child in value:references(child)
    references(contract)
    for path,methods in contract['paths'].items():
        for operation in methods.values():
            parameters=[(r['in'],r['name']) for r in operation.get('parameters',[])]
            assert len(parameters)==len(set(parameters)),path
            for requirement in operation.get('security',[]):
                assert all(name in contract['components']['securitySchemes'] for name in requirement)
    namespaces={'ai-ims-history':['postgres','backend','ai'],'ai-ims-agent-test':['postgres','backend']}
    services=[]
    for project,names in namespaces.items():
        for service in names:
            container=project+'-'+service+'-1'
            row=json.loads(subprocess.check_output(['docker','inspect',container],text=True))[0]
            assert row['Config']['Labels']['com.docker.compose.project']==project
            assert row['State']['Health']['Status']=='healthy',container
            ports=row['NetworkSettings']['Ports'] or {}
            if service=='ai':assert all(value is None for value in ports.values())
            else:assert all(port['HostIp']=='127.0.0.1' for values in ports.values() if values for port in values)
            services.append({'container':container,'health':'healthy','ports':ports})
            if service=='backend':
                logs=subprocess.check_output(['docker','logs',container],stderr=subprocess.STDOUT)
                assert not any(secret in logs for secret in secrets),'Configured credential in backend logs'
    default=json.loads(subprocess.check_output(['docker','compose','--env-file','.env.historical','-p','ai-ims-history','-f','compose.yaml','-f','compose.historical.yaml','config','--format','json'],text=True,encoding='utf-8'))
    assert not default['services']['postgres'].get('ports')
    binaries={}
    for relative in ['apps/desktop/src-tauri/target/release/ai-ims-desktop.exe','apps/desktop/src-tauri/target/release/bundle/nsis/TechSupply_0.2.0_x64-setup.exe']:
        raw=(ROOT/relative).read_bytes();offset=struct.unpack_from('<I',raw,0x3c)[0]
        assert raw[:2]==b'MZ' and raw[offset:offset+4]==b'PE\0\0'
        binaries[relative]={'bytes':len(raw),'sha256':hashlib.sha256(raw).hexdigest(),'pe_machine':hex(struct.unpack_from('<H',raw,offset+4)[0])}
    assert binaries['apps/desktop/src-tauri/target/release/ai-ims-desktop.exe']['pe_machine']=='0x8664'
    installed=Path('C:/Users/ADMIN/AppData/Local/TechSupply/ai-ims-desktop.exe').read_bytes()
    assert installed.count(b'__TAURI_BUNDLE_TYPE_VAR_NSS')==1
    assert installed.replace(b'__TAURI_BUNDLE_TYPE_VAR_NSS',b'__TAURI_BUNDLE_TYPE_VAR_UNK')==(ROOT/'apps/desktop/src-tauri/target/release/ai-ims-desktop.exe').read_bytes()
    assets=[]
    for name in ['native-build-first.log','frontend-final-build.log']:
        assets.append(re.findall(r'dist/assets/(\S+\.(?:js|css))',(ROOT/'artifacts/v020'/name).read_text(encoding='utf-8')))
    assert assets[0] and assets[0]==assets[1],'Native bundled and final frontend asset hashes differ'
    proof=json.loads((ROOT/'artifacts/v020/native/VIS22.json').read_text(encoding='utf-8'));assert proof['status']=='PASS'
    preservation=json.loads((ROOT/'artifacts/v020/preservation-final.json').read_text(encoding='utf-8'));assert preservation['status']=='PASS'
    result={'status':'PASS','public_files_scanned':len(hashes),'configured_secret_matches':0,'tracked_private_paths':0,'public_source_sha256':hashes,'served_contract_matches_current_source':True,'openapi_paths':len(contract['paths']),'openapi_internal_refs_and_security_names':'PASS','external_openapi_validator':'NOT_RUN','default_postgres_host_ports':False,'services':services,'binaries':binaries,'installed_normalized_payload_matches':True,'native_VIS22':'PASS','original_data_preservation':'PASS','limits':['Literal configured-secret scan, not exhaustive secret detection','PE/provenance and actual native evidence, not signing/SmartScreen/uninstall/upgrade validation','Container OS CVE and long-duration soak not run']}
    result['native_and_final_frontend_assets']=assets[0]
    target.write_bytes((json.dumps(result,indent=2)+'\n').encode())
    print(json.dumps({k:result[k] for k in ['status','public_files_scanned','configured_secret_matches','tracked_private_paths','openapi_paths','served_contract_matches_current_source','installed_normalized_payload_matches']}))


if __name__=='__main__':main()
