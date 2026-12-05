"""Read-only baseline comparison after restoring ORIGINAL test/perf mounts.

Hashes/counts only; no private table rows, environment or model content output.
The initial read-only old-demo benchmark added exactly eight auth sessions.
"""
import datetime as dt
import hashlib
import json
from pathlib import Path
import re
import subprocess
import urllib.request

ROOT=Path(__file__).resolve().parents[1]


def main():
    out=ROOT/'artifacts/v020/preservation-final.json'
    assert not out.exists(),'Never overwrite preservation evidence'
    baseline=json.loads((ROOT/'artifacts/v020/baseline/preservation.json').read_text(encoding='utf-8'))
    protected={}
    for relative,expected in baseline['protected_files'].items():
        path=ROOT/relative;digest=hashlib.sha256()
        with path.open('rb') as stream:
            for chunk in iter(lambda:stream.read(1024*1024),b''):digest.update(chunk)
        actual={'sha256':digest.hexdigest(),'bytes':path.stat().st_size}
        assert actual==expected,'Protected file changed: '+relative
        protected[relative]=actual
    actual_databases={};differences=[];mounts={}
    for container,cluster in baseline['old_databases'].items():
        metadata=json.loads(subprocess.check_output(['docker','inspect',container],text=True))[0]
        project=container.removesuffix('-postgres-1')
        assert metadata['Config']['Labels']['com.docker.compose.project']==project
        expected_volume=project+'_postgres_data'
        assert any(m.get('Name')==expected_volume for m in metadata['Mounts']),'Original PostgreSQL volume not restored'
        mounts[container]=expected_volume;actual_databases[container]={}
        for database,tables in cluster['databases'].items():
            assert re.fullmatch(r'[a-z0-9_]+',database)
            actual_databases[container][database]={}
            for table,expected in tables.items():
                assert re.fullmatch(r'[a-z0-9_]+',table)
                statement='SELECT json_build_object(\'rows\',count(*),\'md5_canonical_rows\',md5(coalesce(string_agg(to_jsonb(r)::text,\'|\' ORDER BY to_jsonb(r)::text),\'\'))) FROM public."'+table+'" r'
                actual=json.loads(subprocess.check_output(['docker','exec',container,'psql','-U','ai_ims_migrator','-d',database,'-At','-v','ON_ERROR_STOP=1','-c',statement],text=True,encoding='utf-8'))
                actual_databases[container][database][table]=actual
                if actual!=expected:differences.append({'container':container,'database':database,'table':table,'before':expected,'after':actual})
    for difference in differences:
        assert (difference['container'],difference['database'],difference['table'])==('ai-ims-postgres-1','ai_ims_demo_v2','sessions'),'Unexpected old database mutation'
        assert difference['after']['rows']-difference['before']['rows']==8,'Unexpected auth-session delta'
    readiness={}
    for port in [8080,18080,18081,18082,18084]:
        with urllib.request.urlopen(f'http://127.0.0.1:{port}/ready',timeout=10) as response:
            readiness[str(port)]=response.status;assert response.status==200
    result={'status':'PASS','executed_at':dt.datetime.now(dt.timezone.utc).isoformat(),'protected_files':protected,'original_mounts_restored':mounts,'actual_databases':actual_databases,'differences':differences,'exception':'Only exactly eight old-demo authentication sessions from the documented initial read-only benchmark; all old business tables must match byte-canonical hashes/counts.','readiness':readiness,'hash_serialization':"md5(coalesce(string_agg(to_jsonb(row)::text,'|' ORDER BY to_jsonb(row)::text),'')); baseline canonical JSONB-row concatenation",'raw_private_rows_saved':False}
    out.write_bytes((json.dumps(result,indent=2)+'\n').encode())
    print(json.dumps({'status':'PASS','old_clusters':len(mounts),'databases':sum(len(c) for c in actual_databases.values()),'tables':sum(len(t) for c in actual_databases.values() for t in c.values()),'expected_auth_exceptions':len(differences),'protected_files':len(protected),'ready_ports':list(readiness)}))


if __name__=='__main__':main()
