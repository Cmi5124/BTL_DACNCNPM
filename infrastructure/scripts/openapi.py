"""Build the versioned API documentation from the explicitly reviewed DTO contract."""
import json
from pathlib import Path

ROOT=Path(__file__).resolve().parents[2]
TARGET=ROOT/'docs/architecture/openapi.json'
doc=json.loads(TARGET.read_text(encoding='utf-8'))
def obj(properties,required=()):return {'type':'object','properties':properties,'required':list(required),'additionalProperties':False}
def ref(name):return {'$ref':'#/components/schemas/'+name}
def array(schema):return {'type':'array','items':schema}
string={'type':'string'}
uid={'type':'string','format':'uuid'}
boolean={'type':'boolean'}
integer={'type':'integer','format':'int64'}
money={'type':'string','pattern':r'^\d+(\.\d{1,6})?$','description':'Exact nonnegative decimal string; VND with at most six fractional digits.'}
role={'type':'string','enum':['ADMIN','MANAGER','STAFF']}
status={'type':'string','enum':['DRAFT','PENDING','POSTED','CANCELLED']}
kind={'type':'string','enum':['IN','OUT']}
schemas={
 'Error':obj({'error':obj({'code':string,'message':string},['code','message'])},['error']),
 'Ok':obj({'ok':boolean},['ok']),
 'Identifier':obj({'id':uid},['id']),
 'Login':obj({'username':{'type':'string','minLength':3,'maxLength':64},'password':{'type':'string','minLength':1,'maxLength':128}},['username','password']),
 'Session':obj({'token':{'type':'string','minLength':64,'maxLength':64},'expires_at':{'type':'string','format':'date-time'}},['token','expires_at']),
 'Actor':obj({'id':uid,'username':string,'display_name':string,'role':role,'warehouse_ids':array(uid)},['id','username','display_name','role','warehouse_ids']),
 'UserInput':obj({'username':{'type':'string','minLength':3,'maxLength':64},'display_name':{'type':'string','minLength':1,'maxLength':160},'password':{'type':'string','minLength':12,'maxLength':128,'description':'Required on create; omitted to retain on update. Backend limit is UTF-8 bytes.'},'role':role,'warehouse_ids':{**array(uid),'maxItems':100},'active':boolean},['username','display_name','role','warehouse_ids','active']),
 'ProductInput':obj({'sku':{'type':'string','minLength':1,'maxLength':64},'name':{'type':'string','minLength':1,'maxLength':200},'category_id':uid,'purchase_price':money,'active':boolean},['sku','name','category_id','purchase_price']),
 'CategoryInput':obj({'code':{'type':'string','minLength':1,'maxLength':40},'name':{'type':'string','minLength':1,'maxLength':160},'active':boolean},['code','name']),
 'WarehouseInput':obj({'code':{'type':'string','minLength':1,'maxLength':40},'name':{'type':'string','minLength':1,'maxLength':160},'address':{'type':'string','maxLength':1000},'active':boolean},['code','name']),
 'SupplierInput':obj({'code':{'type':'string','minLength':1,'maxLength':40},'name':{'type':'string','minLength':1,'maxLength':160},'contact':{'type':'string','maxLength':500},'active':boolean},['code','name']),
 'Thresholds':obj({key:{'type':'integer','minimum':0,'maximum':1000000000} for key in ['minimum_stock','target_stock','maximum_stock']},['minimum_stock','target_stock','maximum_stock']),
 'TransactionItem':obj({'product_id':uid,'quantity':{'type':'integer','minimum':1,'maximum':1000000000},'unit_cost':money},['product_id','quantity','unit_cost']),
 'TransactionInput':obj({'occurred_at':{'type':'string','format':'date-time','description':'Optional business timestamp with explicit offset; default now on create, retained when omitted on draft update. Earliest 2000-01-01 00:00 Vietnam; at most five minutes ahead.'},'warehouse_id':uid,'supplier_id':{'anyOf':[uid,{'type':'null'}]},'kind':kind,'notes':{'type':'string','maxLength':2000},'items':{**array(ref('TransactionItem')),'minItems':1,'maxItems':100}},['warehouse_id','kind','notes','items']),
 'DocumentResult':obj({'id':uid,'status':status},['id','status']),
 'Page':{'type':'object','properties':{'items':array({'type':'object'}),'page':integer,'page_size':integer,'total':integer},'required':['items','page','page_size','total']},
 'Metrics':obj({**{key:integer for key in ['current_quantity','total_skus','inventory_positions','opening_stock','inbound','outbound','closing_stock','low_stock_count','overstock_count','pending_count','posted_count']},'inventory_value':money,'estimated_restock_cost':money,'low_stock_rate':{'type':'number'},'overstock_rate':{'type':'number'}}),
 'Position':{'type':'object','properties':{'warehouse_id':uid,'product_id':uid,'warehouse_code':string,'sku':string,'name':string,'quantity':integer,'average_cost':money,'inventory_value':money,'minimum_stock':integer,'target_stock':integer,'maximum_stock':integer,'recommended_quantity':integer,'estimated_restock_cost':money,'stock_status':{'type':'string','enum':['LOW_STOCK','OVERSTOCK','NORMAL']}}},
 'Analytics':{'type':'object','properties':{'as_of':{'type':'string','format':'date-time'},'source':string,'valuation_basis':{'const':'CURRENT_INVENTORY'},'period':obj({'start':{'type':'string','format':'date'},'end':{'type':'string','format':'date'},'timezone':string}), 'granularity':{'type':'string','enum':['day','week','month','quarter','year']},'metrics':ref('Metrics'),'historical':ref('HistoricalAnalytics'),'inventory':array(ref('Position')),**{key:array({'type':'object'}) for key in ['daily','timeline','product_report','category_values','top_outbound','warehouse_comparison','recent_transactions']}},'required':['as_of','metrics','inventory','daily','timeline','product_report','period','granularity']},
 'AiInput':obj({'query':{'type':'string','minLength':1,'maxLength':1000},'warehouse_id':{'anyOf':[uid,{'type':'null'}]},'category_id':{'anyOf':[uid,{'type':'null'}]},'start':{'anyOf':[{'type':'string','format':'date'},{'type':'null'}]},'end':{'anyOf':[{'type':'string','format':'date'},{'type':'null'}]}},['query']),
 'AiResult':{'type':'object','properties':{'answer':string,'intent':{'type':'string','enum':['INVENTORY_SUMMARY','INVENTORY_VALUE','LOW_STOCK','OVERSTOCK','RESTOCK_RECOMMENDATION','TOP_OUTBOUND_PRODUCTS','WAREHOUSE_COMPARISON','PERIOD_SUMMARY','UNSUPPORTED_QUERY']},'data':{'type':'object'},'source':string,'as_of':{'type':'string','format':'date-time'},'model_status':{'type':'string','enum':['validated','degraded','not_called']},'fallback_reason':{'type':['string','null']},'inference_ms':integer,'validation':string},'required':['answer','intent','model_status','data','source']}
}
# Additive historical response: existing response keys keep their v0.1 semantics.
schemas['HistoricalAnalytics'] = obj({
 'quantity_basis': {'const':'POSTED_LEDGER_BY_BUSINESS_TIME'},
 'monetary_valuation': {'const':'UNSUPPORTED'},
 'activity_basis': {'const':'ALL_POSTED_TYPES'},
 'comparison_basis': {'const':'CALENDAR_SHIFT_OF_SELECTED_RANGE'},
 'purchase_trend_basis': {'const':'POSTED_RECEIPTS_INDEPENDENT_OF_KIND_FILTER'},
 'purchase_trend_requires_sku': boolean,
 'coverage': {'type':'object'}, 'metrics': {'type':'object'},
 'classification_policy': {'type':'object'},
 **{key:array({'type':'object'}) for key in ['daily','comparisons','warehouse_flows','category_flows','slow_moving','dead_stock','purchase_price_trend']}
})
nullable=lambda schema:{'anyOf':[schema,{'type':'null'}]}
schemas['DraftLine']=obj({'sku':{'type':'string','minLength':1,'maxLength':64},'quantity':nullable({'type':'integer','minimum':1,'maximum':1000000000})},['sku'])
schemas['DraftContext']=obj({'kind':kind,'warehouse':nullable({'type':'string','maxLength':40}),'items':{**array(ref('DraftLine')),'maxItems':20},'unit_cost':nullable(money),'supplier':nullable({'type':'string','maxLength':40})},['kind','items'])
schemas['AgentSuggestion']=obj({'label':string,'query':{'type':'string','minLength':1,'maxLength':1000}},['label','query'])
schemas['AgentConfirmation']=obj({'transaction_id':uid,'action':{'type':'string','enum':['post','cancel']},'expected_code':{'type':'string','minLength':1,'maxLength':100}},['transaction_id','action','expected_code'])
schemas['AgentInput']=obj({
 'query':{'type':'string','minLength':1,'maxLength':1000},'draft_context':nullable(ref('DraftContext')),
 'warehouse_id':nullable(uid),'category_id':nullable(uid),'sku':nullable({'type':'string','minLength':1,'maxLength':64}),
 'start':nullable({'type':'string','format':'date'}),'end':nullable({'type':'string','format':'date'}),
 'granularity':nullable({'type':'string','enum':['day','week','month','quarter','year']}),
 'kind':nullable(kind),'status':nullable({'type':'string','enum':['LOW_STOCK','OVERSTOCK','NORMAL']}),
 'limit':nullable({'type':'integer','minimum':1,'maximum':20}),'page':nullable({'type':'integer','minimum':1,'maximum':1000}),
},['query'])
schemas['AgentSource']=obj({'tool':string,'authority':string,'source':string,'as_of':{'type':'string','format':'date-time'},'scope':{'type':'object'},'data':{'type':'object'},'partial':boolean},['tool','authority','source','as_of','scope','data','partial'])
schemas['TransactionProposalItem']=obj({'product_id':uid,'sku':string,'name':string,'quantity':{'type':'integer','minimum':1,'maximum':1000000000},'unit_cost':money,'available_quantity':{'type':'integer','minimum':0}},['product_id','sku','name','quantity','unit_cost','available_quantity'])
schemas['TransactionProposal']=obj({'kind':kind,'warehouse_id':uid,'warehouse_code':string,'warehouse_name':string,'supplier_id':nullable(uid),'supplier_name':nullable(string),'items':{**array(ref('TransactionProposalItem')),'minItems':1,'maxItems':20},'warnings':array(string),'requires_confirmation':{'const':True}},['kind','warehouse_id','warehouse_code','warehouse_name','supplier_id','supplier_name','items','warnings','requires_confirmation'])
schemas['AgentResult']={'type':'object','properties':{'status':{'type':'string','enum':['SUPPORTED','PARTIALLY_SUPPORTED','NEEDS_CLARIFICATION','INSUFFICIENT_DATA','FORBIDDEN_ACTION','UNSUPPORTED_CAPABILITY','OUT_OF_DOMAIN']},'answer':string,'data':array(ref('AgentSource')),'planner':{'type':'string','enum':['deterministic','model_intent_backend_validated']},'draft_context':nullable(ref('DraftContext')),'suggestions':array(ref('AgentSuggestion')),'transaction_action':nullable({'type':'object','description':'Authorized PENDING transaction preview with id/code/kind/warehouse/occurred_at/items/action and requires_confirmation=true; no write performed.'}),'model_status':{'type':'string','enum':['not_called','used','degraded']},'model_answer':nullable(string),'transaction_proposal':nullable(ref('TransactionProposal')),'model_interpretation':string,'fallback_reason':nullable(string),'model_assisted_planning':{'type':'string','enum':['NOT_READY','DISABLED_EXECUTION_AUTHORITY']},'trace':{'type':'object','description':'Request-local validated/executed/rejected tools, authorized scope, attempts, timings, retry and termination; never authority from content.'}},'required':['status','answer','data','planner','model_status','model_assisted_planning','trace']}
doc['paths']['/api/v1/agent/query']={'post':{'summary':'Internal assistant and transaction preparation; scoped ADMIN/MANAGER/STAFF','description':'Backend validates role/scope and executes approved read retrieval. Owner-enabled local RAG produces a separate explanation from scoped data/Knowledge; numeric facts remain authoritative backend output. No Internet or execution authority for the model. Model errors return explicit fallback. 15 tools, 4 attempts, one retry, 5s/tool, 30s overall. Stock commands can return a typed transaction_proposal and client-held draft_context for multi-turn missing-field questions and scoped suggestions without writing data. Unknown internal phrasing can use a strictly validated local intent classifier. Approval/rejection requests return a read-only transaction_action preview; only explicit human confirmation uses /agent/confirm. User explicitly confirms the existing transaction form; create/submit/approval keep existing API permissions. Legacy /ai/query keeps its previous role policy.','security':[{'bearerSession':[]}],'responses':{'200':{'description':'Classified answer and source-backed facts; unsupported/ambiguous requests can return 200 with no execution.'}}}}
doc['paths']['/api/v1/agent/confirm']={'post':{'summary':'Explicit human confirmation for a pending transaction preview','description':'ADMIN/MANAGER only, fresh session/role/warehouse scope. Strict post/cancel action and expected code; stale/non-pending preview returns409. Delegates existing atomic transaction API. Not exposed as a model tool.','security':[{'bearerSession':[]}],'responses':{'200':{'description':'Confirmed transaction result'}}}}

schemas['MyProfile']={'type': 'object', 'properties': {'display_name': {'type': 'string', 'minLength': 1, 'maxLength': 160}}, 'required': ['display_name'], 'additionalProperties': False}
doc['paths']['/api/v1/auth/me']['put']={'operationId':'put__api_v1_auth_me','summary':'Cập nhật tên hiển thị của chính tài khoản web','responses':{'200':{'description':'Tên đã lưu'}}}
doc['paths']['/api/v1/reports']['get']['description']='Trên web, nhân viên chỉ xem phiếu do mình lập tại kho được cấp. Báo cáo cá nhân không có số dư đầu kỳ hoặc cuối kỳ. Quản lý xem tổng kho phụ trách. Quản trị viên có thể chọn từng kho hoặc toàn hệ thống.'
doc['components']['schemas']=schemas
def body(operation,schema):operation['requestBody']={'required':True,'content':{'application/json':{'schema':schema}}}
def success(operation,schema):operation['responses']['200']['content']={'application/json':{'schema':schema}}
def query_parameter(operation,name,schema):
 operation['parameters']=[p for p in operation.get('parameters',[]) if not (p['name']==name and p['in']=='query')]
 operation['parameters'].append({'name':name,'in':'query','required':False,'schema':schema})
for path,methods in doc['paths'].items():
 for method,operation in methods.items():
  for code in ['400','401','403','409','413','422','429','503']:
   operation['responses'].setdefault(code,{'description':{'413':'Body exceeds 64 KiB','422':'Invalid JSON DTO','429':'Rate or AI concurrency limit'}.get(code,'Request rejected')})['content']={'application/json':{'schema':ref('Error')}}
  success(operation,{'type':'object'})
  if method=='get' and path.startswith('/api/v1/') and not path.endswith('/auth/me'):
   success(operation,ref('Page'))
   for name,schema in [('page',{'type':'integer','minimum':1,'maximum':100000}),('page_size',{'type':'integer','minimum':1,'maximum':100}),('search',{'type':'string','maxLength':200})]:query_parameter(operation,name,schema)
  if '/transactions' in path or path.endswith(('/inventory','/analytics','/reports','/audit')):
   if method=='get':
    for name,schema in [('warehouse_id',uid),('category_id',uid),('start',{'type':'string','format':'date'}),('end',{'type':'string','format':'date'}),('kind',kind)]:query_parameter(operation,name,schema)
  if method=='get' and path.endswith(('/analytics','/reports','/inventory')):
   query_parameter(operation,'sku',{'type':'string','minLength':1,'maxLength':64,'description':'Exact SKU; intersected with warehouse/category authorization.'})
  if path.endswith(('/analytics','/reports')):
   success(operation,ref('Analytics'))
   query_parameter(operation,'granularity',{'type':'string','enum':['day','week','month','quarter','year'],'default':'day'})
  if path == '/api/v1/roles':
   success(operation,obj({'items':array(obj({'id':uid,'name':role},['id','name']))},['items']))
   operation['parameters']=[p for p in operation.get('parameters',[]) if p['in']=='path']
  if path == '/api/v1/transactions/{id}' and method == 'get':
   success(operation,{'type':'object','properties':{'id':uid,'status':status,'occurred_at':{'type':'string','format':'date-time'},'items':array({'type':'object'})},'required':['id','status','occurred_at','items']})
   operation['parameters']=[p for p in operation.get('parameters',[]) if p['in']=='path']
  if path.endswith('/auth/login'):body(operation,ref('Login'));success(operation,ref('Session'))
  if path.endswith('/auth/me'):
   if method=='put':body(operation,ref('MyProfile'));success(operation,ref('MyProfile'))
   else:success(operation,ref('Actor'))
  if path.endswith('/auth/logout'):success(operation,ref('Ok'))
  if path.endswith('/ai/query'):body(operation,ref('AiInput'));success(operation,ref('AiResult'))
  if path.endswith('/agent/query'):body(operation,ref('AgentInput'));success(operation,ref('AgentResult'))
  if path.endswith('/agent/confirm'):body(operation,ref('AgentConfirmation'));success(operation,ref('DocumentResult'))
  if path.endswith('/thresholds'):body(operation,ref('Thresholds'));success(operation,ref('Ok'))
  if path=='/api/v1/transactions' and method=='post':body(operation,ref('TransactionInput'));success(operation,ref('DocumentResult'))
  if path=='/api/v1/transactions/{id}' and method=='put':body(operation,ref('TransactionInput'));success(operation,ref('Identifier'))
  if path=='/api/v1/transactions/{id}/{action}':
   operation['parameters'][1]['schema']={'type':'string','enum':['submit','cancel','post']};success(operation,ref('DocumentResult'))
  if path in ['/api/v1/users','/api/v1/users/{id}'] and method in ['post','put']:body(operation,ref('UserInput'));success(operation,ref('Identifier'))
  for resource,name in [('products','ProductInput'),('categories','CategoryInput'),('warehouses','WarehouseInput'),('suppliers','SupplierInput')]:
   if path in ['/api/v1/'+resource,'/api/v1/'+resource+'/{id}'] and method in ['post','put']:
    schema=ref(name) if method=='post' else {**schemas[name],'required':[]};body(operation,schema);success(operation,ref('Identifier'))
positive={'type':'integer','minimum':1,'maximum':1000000000}
schemas['StorageCapacityInput']=obj({'maximum_capacity':{'type':'integer','minimum':0,'maximum':1000000000000},'active':boolean,'access_priority':{'type':'integer','minimum':1,'maximum':1000}})
schemas['StorageProfileInput']=obj({'preferred_zone':{'type':'string','enum':list('ABCDEFGH')},'storage_class':{'type':'string','enum':['SMALL','MEDIUM','LARGE']},'capacity_units_per_item':{'type':'integer','minimum':1,'maximum':1000000},'fragile':boolean,'demand_group':{'type':'string','enum':list('ABC')}},['preferred_zone','storage_class','capacity_units_per_item','fragile','demand_group'])
schemas['StorageParentInput']=obj({'active':boolean,'name':{'type':'string','minLength':1,'maxLength':160}},['active'])
schemas['StorageAllocation']=obj({'location_id':uid,'quantity':positive},['location_id','quantity'])
schemas['StorageItemAllocation']=obj({'item_id':uid,'allocations':{**array(ref('StorageAllocation')),'minItems':1}},['item_id','allocations'])
schemas['StorageAllocationInput']=obj({'items':{**array(ref('StorageItemAllocation')),'minItems':1,'maxItems':100}},['items'])
schemas['StorageTransferItem']=obj({'product_id':uid,'source_location_id':uid,'destination_location_id':uid,'quantity':positive},['product_id','source_location_id','destination_location_id','quantity'])
schemas['StorageTransferInput']=obj({'warehouse_id':uid,'notes':{'type':'string','maxLength':2000},'items':{**array(ref('StorageTransferItem')),'minItems':1,'maxItems':100}},['warehouse_id','notes','items'])
schemas['StorageCount']=obj({'product_id':uid,'counted_quantity':{'type':'integer','minimum':0,'maximum':1000000000000}},['product_id','counted_quantity'])
schemas['StorageStocktakeInput']=obj({'location_id':uid,'notes':{'type':'string','maxLength':2000},'counts':{**array(ref('StorageCount')),'minItems':1,'maxItems':500}},['location_id','notes','counts'])
layout_variants=[]
for name,fields in [
 ('zone',{'code':{'type':'string','enum':list('ABCDEFGH')},'name':{'type':'string','minLength':1,'maxLength':160},'preferred_category_id':nullable(uid)}),
 ('aisle',{'zone_id':uid,'number':{'type':'integer','minimum':1,'maximum':99}}),
 ('rack',{'aisle_id':uid,'number':{'type':'integer','minimum':1,'maximum':99}}),
 ('bin',{'rack_id':uid,'tier':{'type':'integer','minimum':1,'maximum':99},'bin':{'type':'integer','minimum':1,'maximum':99},'maximum_capacity':{'type':'integer','minimum':0,'maximum':1000000000000}}),
]:
 layout_variants.append(obj({'kind':{'const':name},'warehouse_id':uid,**fields},['kind','warehouse_id',*[key for key in fields if key!='preferred_category_id']]))
schemas['StorageLayoutInput']={'oneOf':layout_variants,'discriminator':{'propertyName':'kind'}}
schemas['StorageToolArgs']=obj({'warehouse_id':uid,'operation':{'type':'string','enum':['layout','location','find_product','available','utilization','putaway','picking','transfers','optimization']},'sku':nullable(string),'location_code':nullable(string),'quantity':nullable(positive),'limit':{'type':'integer','minimum':1,'maximum':20}},['warehouse_id','operation'])

def storage_operation(path,method,summary,query=(),input_schema=None,path_args=()):
 operation={'summary':summary,'security':[{'bearerSession':[]}],'parameters':[{'name':name,'in':'query','required':required,'schema':schema} for name,schema,required in query]+[{'name':name,'in':'path','required':True,'schema':schema} for name,schema in path_args],'responses':{'200':{'description':'Validated result from current authorized warehouse scope','content':{'application/json':{'schema':{'type':'object'}}}}}}
 for code in ['400','401','403','404','409','413','422','503']:
  operation['responses'][code]={'description':'Rejected input, scope, state, integrity or dependency; no partial business mutation','content':{'application/json':{'schema':ref('Error')}}}
 if input_schema:body(operation,ref(input_schema))
 doc['paths'].setdefault('/api/v1'+path,{})[method]=operation
wh=[('warehouse_id',uid,True)]
schemas['SimulationPlan']=obj({
 'warehouse_id':uid,'product_id':uid,'donor_id':nullable(uid),
 'days':{'type':'integer','minimum':1,'maximum':90},
 'daily_out':{'type':'integer','minimum':0,'maximum':1000000},
 'receipt':{'type':'integer','minimum':0,'maximum':1000000},
 'receipt_day':{'type':'integer','minimum':1,'maximum':90,'description':'Cannot exceed days'},
 'delay':{'type':'integer','minimum':0,'maximum':90},
 'demand_pct':{'type':'integer','minimum':0,'maximum':500},
},['warehouse_id','product_id','days','daily_out','receipt','receipt_day','delay','demand_pct'])
storage_operation('/storage/priorities','get','Current active inventory and outbound totals for the last 28 complete Vietnam business days in one authorized warehouse. No document or staff details.',wh)
priority_fields={'warehouse_id':uid,'product_id':uid,'sku':string,'name':string,'active':boolean,'purchase_price':money,
                 'quantity':integer,'minimum_stock':integer,'target_stock':integer,'maximum_stock':integer}
outbound_fields={'warehouse_id':uid,'product_id':uid,'outbound':integer}
success(doc['paths']['/api/v1/storage/priorities']['get'],obj({
 'inventory':array(obj(priority_fields,priority_fields)),
 'product_report':array(obj(outbound_fields,outbound_fields))},['inventory','product_report']))
storage_operation('/storage/simulate','post','Read-only SKU snapshot and daily baseline/scenario with per-bin changes. Both warehouses require current access. At least one flow must be positive.',input_schema='SimulationPlan')
hierarchy=[(name,uid,False) for name in ['zone_id','aisle_id','rack_id']]
location_filters=[('sku',{'type':'string','maxLength':64},False),('search',{'type':'string','maxLength':120},False),('state',{'type':'string','enum':['EMPTY','PARTIAL','NEAR_FULL','FULL','INACTIVE']},False),('page',{'type':'integer','minimum':1,'maximum':100000},False),('page_size',{'type':'integer','minimum':1,'maximum':100},False)]
identifier=[('id',uid)]
storage_operation('/storage/layout','get','Scoped hierarchy drill-down; never all5120bins in one response',wh+hierarchy)
storage_operation('/storage/layout','post','ADMIN creates a zone/aisle/rack/bin; immutable stable code',input_schema='StorageLayoutInput')
storage_operation('/storage/layout/{kind}/{id}','put','ADMIN changes parent name/activity; occupied deactivation rejected',input_schema='StorageParentInput',path_args=[('kind',{'type':'string','enum':['zone','aisle','rack']}),*identifier])
storage_operation('/storage/profiles/{id}','get','Product storage profile shared across warehouses; no stock quantities',path_args=identifier)
storage_operation('/storage/profiles/{id}','put','ADMIN profile update; occupied units/class/fragile immutable',input_schema='StorageProfileInput',path_args=identifier)
storage_operation('/storage/locations','get','Scoped paged bins, code/SKU search and exact capacity state',wh+hierarchy+location_filters)
storage_operation('/storage/locations/{id}','get','Authorized bin inventory and latest50physical movements since cutover',path_args=identifier)
storage_operation('/storage/locations/{id}','put','ADMIN layout activity/access; ADMIN or scoped MANAGER capacity',input_schema='StorageCapacityInput',path_args=identifier)
storage_operation('/storage/recommendations','get','Deterministic putaway/picking snapshot; no reservation or mutation',wh+[('sku',string,True),('quantity',positive,True),('kind',kind,True)])
storage_operation('/storage/utilization','get','Current storage metrics; occupancy is distinct from utilization',wh)
storage_operation('/storage/optimization','get','At most20conservative disjoint-bin suggestions; no mutation',wh+[('sku',string,False)])
storage_operation('/storage/movements','get','Physical event time since cutover; no reconstructed historical occupancy',wh+[('start',{'type':'string','format':'date'},True),('end',{'type':'string','format':'date'},True),('granularity',{'type':'string','enum':['day','week','month','quarter','year']},False)])
storage_operation('/transactions/{id}/allocations','get','Read per-item physical allocation and readiness',path_args=identifier)
storage_operation('/transactions/{id}/allocations','put','Own STAFF or scoped MANAGER/ADMIN saves exact quantities on DRAFT/PENDING; max500bins',input_schema='StorageAllocationInput',path_args=identifier)
for path,schema in [('transfers','StorageTransferInput'),('stocktakes','StorageStocktakeInput')]:
 storage_operation('/storage/'+path,'get','Authorized warehouse documents with current actor ownership metadata',wh+[('page',{'type':'integer','minimum':1,'maximum':100000},False),('status',{'type':'string','enum':['DRAFT','PENDING','CANCELLED','POSTED' if path=='transfers' else 'REVIEWED']},False)])
 storage_operation('/storage/'+path,'post','Create own draft; quantities unchanged',input_schema=schema)
 storage_operation('/storage/'+path+'/{id}/{action}','post','Explicit lifecycle action with fresh role/scope/ownership; approval is manager-only',path_args=[*identifier,('action',{'type':'string','enum':['submit','cancel','post' if path=='transfers' else 'review']})])
storage_operation('/storage/transfers/{id}','put','Edit own DRAFT transfer only',input_schema='StorageTransferInput',path_args=identifier)
doc['paths']['/api/v1/agent/query']['post']['description']=doc['paths']['/api/v1/agent/query']['post']['description'].replace('15 tools','16 tools')+' Storage read tool has closed operations, a shared20-row budget and no mutation route. Approved-reference Graph RAG uses Unicode chunks, one-hop traversal and deterministic BM25 rerank; not a learned reranker.'
schemas['StorageSnapshotInput']=obj({'location_id':uid,'notes':{'type':'string','maxLength':2000}},['location_id','notes'])
schemas['StorageCountsInput']=obj({'counts':{**array(ref('StorageCount')),'minItems':1,'maxItems':500}},['counts'])
storage_operation('/storage/stocktakes/snapshot','post','Create own DRAFT snapshot before counting; no inventory change',input_schema='StorageSnapshotInput')
storage_operation('/storage/stocktakes/{id}/counts','put','Own DRAFT counts; expected quantity/version remain frozen since start',input_schema='StorageCountsInput',path_args=identifier)
storage_operation('/storage/warehouse-utilization','get','Current capacity comparison across only the authenticated assigned warehouses')
doc['info']['title']='TechSupply'
doc['info']['version']='0.3.0'
doc['info']['description']='Synthetic TechSupply data. See API_CONTRACT.md for role/scope rules, current versus historical metrics, partial updates and atomic posting. Body limit 64 KiB; JSON DTOs reject unknown fields.'
TARGET.write_text(json.dumps(doc,ensure_ascii=False,indent=2),encoding='utf-8')
assert len(doc['paths'])>=25
print('OpenAPI JSON written:',len(doc['paths']),'paths;',len(schemas),'schemas. JSON/internal construction checked; no external OpenAPI validator invoked.')
