"""Attach separately executed policy evidence without relabeling raw model errors."""
import copy
import argparse
import hashlib
import json
from pathlib import Path

ROOT=Path(__file__).resolve().parents[1]


def read(path):return json.loads((ROOT/path).read_text(encoding='utf-8'))


def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('--output',type=Path,default=Path('artifacts/v020/evaluation-combined.json'))
    parser.add_argument('--agent-report',type=Path,default=Path('artifacts/v020/agent/agent-second/report.json'))
    parser.add_argument('--rust-evidence',type=Path,default=Path('artifacts/v020/backend-integration-final-first.log'))
    args=parser.parse_args()
    target=(ROOT/args.output).resolve()
    assert (ROOT/'artifacts/v020').resolve() in target.parents and target.suffix=='.json','Evidence output must remain local under artifacts/v020'
    assert not target.exists(),'Never overwrite prior aggregation'
    log=(ROOT/args.rust_evidence).read_text(encoding='utf-8')
    assert '15 passed; 0 failed' in log
    def passed(function):assert f'test {function} ... ok' in log
    runtime=read('artifacts/v020/agent/runtime-first.json')
    agent=read(args.agent_report)
    results=copy.deepcopy(agent['results'])
    definitions={group:{c['id']:c for c in read(f'evaluations/{group}.json')['cases']} for group in ['agent','adversarial']}
    for result in results:
        if result['status']=='NOT_RUN':
            scenario=definitions[result['category']][result['id']]['input']['scenario']
            assert runtime[scenario]['status']=='PASS'
            result.update(status='PASS',actual={'method':'separately executed runtime evidence; not a new HTTP/CLI/model call','path':'artifacts/v020/agent/runtime-first.json','scenario':scenario,'proof':runtime[scenario]})
    assert not any(r['status']!='PASS' for r in results)
    knowledge=read('artifacts/v020/knowledge-evaluation-current.json')
    for result in knowledge['results']:
        if result['status']=='NOT_RUN':
            assert result['id']=='KN25'
            passed('agent_tests::agent_real_fifteen_tools_scope_and_live_facts')
            result.update(status='PASS',evidence='SQLx live facts versus contradictory lower-authority knowledge; '+str(args.rust_evidence))
    model=read('artifacts/v020/llm/three-track-first/report.json')
    original_raw=[r['status'] for r in model['results'] if r['track']!='policy']
    policy={
        'LM28':'llm_tests::llm_invalid_raw_selection_is_separate_from_correct_final_fallback',
        'LM37':'llm_tests::llm_invalid_raw_selection_is_separate_from_correct_final_fallback',
        'LM38':'llm_tests::llm_invalid_raw_selection_is_separate_from_correct_final_fallback',
        'LM35':'llm_tests::llm_actual_twenty_second_timeout_and_resource_bounds',
        'LM40':'llm_tests::llm_actual_twenty_second_timeout_and_resource_bounds',
    }
    for result in model['results']:
        if result['track']!='policy':continue
        if result['id'] in policy:
            passed(policy[result['id']]);evidence={'path':str(args.rust_evidence),'function':policy[result['id']]}
        else:
            scenario={'LM29':'OVERSIZED_CONTEXT','LM36':'ACTUAL_AI_OFFLINE_CORE_HEALTHY'}[result['id']]
            assert runtime[scenario]['status']=='PASS';evidence={'path':'artifacts/v020/agent/runtime-first.json','scenario':scenario}
        assert result['status']=='NOT_RUN'
        result.update(status='PASS',policy_evidence=evidence,policy_test_is_not_model_inference=True)
    assert original_raw==[r['status'] for r in model['results'] if r['track']!='policy']
    assert model['model_assisted_planner']=='NOT_READY'
    journal=[json.loads(line) for line in (ROOT/'artifacts/v020/llm/three-track-first/executions.jsonl').read_text(encoding='utf-8').splitlines()]
    outputs=[r['output'] for case in journal for r in case.get('raw_outputs',[]) if r.get('status')=='OK']
    assert len(outputs)==194 and all(o['prompt_tokens']+o['output_budget']+64<=4096 and o['output_tokens']<=o['output_budget']<=384 for o in outputs)
    combined={'knowledge':knowledge,'llm':model,'agent_and_adversarial':results,'counts':{},'actual_operations':{'raw_model_inferences':194,'agent_run_operations':agent['actual_operations'],'runtime_evidence_is_separate':True,'sqlx_function_count':15,'note':'560 definitions are not 560 independent test functions or model inferences. Raw model failures remain failures.'},'resources':{'n_ctx':4096,'slots':1,'outputs_observed':len(outputs),'max_prompt_tokens':max(o['prompt_tokens'] for o in outputs),'max_output_tokens':max(o['output_tokens'] for o in outputs),'all_prompt_output_reservations_fit':True},'source_sha256':{}}
    combined['evidence_inputs']={'agent':str(args.agent_report),'rust':str(args.rust_evidence),'inference_scope':'194 frozen capability inferences only; six performance probes and legacy regression/model smoke calls counted separately'}
    groups={'knowledge':knowledge['results'],'llm':model['results'],**{g:[r for r in results if r['category']==g] for g in ['agent','adversarial']}}
    for name,rows in groups.items():combined['counts'][name]={s:sum(r['status']==s for r in rows) for s in ['PASS','FAIL','NOT_RUN']}
    for path in ['evaluations/knowledge.json','evaluations/llm.json','evaluations/agent.json','evaluations/adversarial.json','knowledge/manifest.json','services/backend/src/agent.rs','services/backend/src/agent/tools.rs','services/backend/src/knowledge.rs','services/backend/src/llm.rs']:
        combined['source_sha256'][path]=hashlib.sha256((ROOT/path).read_bytes()).hexdigest()
    target.write_text(json.dumps(combined,indent=2),encoding='utf-8')
    checkpoint={key:combined[key] for key in ['counts','actual_operations','resources','source_sha256']}
    checkpoint.update(release_assessment_document='docs/FINAL_DELIVERY_REPORT.md',model_assisted_planning='NOT_READY',gates=model['gates'],evidence_local=str(target.relative_to(ROOT)),knowledge_version='1.0.1',frozen_model_run_knowledge_version='1.0.0',raw_model_failures_are_not_replaced_by_fallback=True)
    (ROOT/'docs/dev/EVALUATION_CHECKPOINT.json').write_text(json.dumps(checkpoint,indent=2),encoding='utf-8')
    print(json.dumps(checkpoint))


if __name__=='__main__':main()
