"""Read-only collision check; never prunes networks or changes Docker settings."""
import ipaddress
import json
import subprocess

command=['docker','compose','--env-file','.env.agent-test','-p','ai-ims-agent-test','-f','compose.yaml','-f','compose.agent-test.yaml']
config=json.loads(subprocess.check_output(command+['config','--format','json'],text=True))
candidates=[ipaddress.ip_network(entry['subnet']) for network in config['networks'].values() for entry in network.get('ipam',{}).get('config',[])]
assert len(candidates)==2 and all(network.is_private and network.prefixlen==24 for network in candidates)
assert not candidates[0].overlaps(candidates[1])
ids=subprocess.check_output(['docker','network','ls','-q'],text=True).split()
networks=json.loads(subprocess.check_output(['docker','network','inspect',*ids],text=True)) if ids else []
for network in networks:
    if (network.get('Labels') or {}).get('com.docker.compose.project')=='ai-ims-agent-test':continue
    for entry in (network.get('IPAM') or {}).get('Config') or []:
        if entry.get('Subnet'):
            existing=ipaddress.ip_network(entry['Subnet'])
            assert all(not candidate.overlaps(existing) for candidate in candidates),'Evaluation subnet overlaps an existing Docker network'
raw=subprocess.check_output(['powershell','-NoProfile','-Command',"Get-NetRoute -AddressFamily IPv4 | Select-Object -ExpandProperty DestinationPrefix -Unique | ConvertTo-Json"],text=True)
for prefix in json.loads(raw):
    route=ipaddress.ip_network(prefix)
    if route.prefixlen and not any(route==candidate for candidate in candidates):
        assert all(not candidate.overlaps(route) for candidate in candidates),'Evaluation subnet overlaps a host route'
print(json.dumps({'project':'ai-ims-agent-test','subnets':[str(n) for n in candidates],'docker_and_host_overlap':False,'resources_deleted':0}))
