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
 'Analytics':{'type':'object','properties':{'as_of':{'type':'string','format':'date-time'},'source':string,'valuation_basis':{'const':'CURRENT_INVENTORY'},'period':obj({'start':{'type':'string','format':'date'},'end':{'type':'string','format':'date'},'timezone':string}), 'granularity':{'type':'string','enum':['day','month','year']},'metrics':ref('Metrics'),'inventory':array(ref('Position')),**{key:array({'type':'object'}) for key in ['daily','timeline','product_report','category_values','top_outbound','warehouse_comparison','recent_transactions']}},'required':['as_of','metrics','inventory','daily','timeline','product_report','period','granularity']},
 'AiInput':obj({'query':{'type':'string','minLength':1,'maxLength':1000},'warehouse_id':{'anyOf':[uid,{'type':'null'}]},'category_id':{'anyOf':[uid,{'type':'null'}]},'start':{'anyOf':[{'type':'string','format':'date'},{'type':'null'}]},'end':{'anyOf':[{'type':'string','format':'date'},{'type':'null'}]}},['query']),
 'AiResult':{'type':'object','properties':{'answer':string,'intent':{'type':'string','enum':['INVENTORY_SUMMARY','INVENTORY_VALUE','LOW_STOCK','OVERSTOCK','RESTOCK_RECOMMENDATION','TOP_OUTBOUND_PRODUCTS','WAREHOUSE_COMPARISON','PERIOD_SUMMARY','UNSUPPORTED_QUERY']},'data':{'type':'object'},'source':string,'as_of':{'type':'string','format':'date-time'},'model_status':{'type':'string','enum':['validated','degraded','not_called']},'fallback_reason':{'type':['string','null']},'inference_ms':integer,'validation':string},'required':['answer','intent','model_status','data','source']}
}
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
  if path.endswith(('/analytics','/reports')):
   success(operation,ref('Analytics'))
   query_parameter(operation,'granularity',{'type':'string','enum':['day','month','year'],'default':'day'})
  if path == '/api/v1/roles':
   success(operation,obj({'items':array(obj({'id':uid,'name':role},['id','name']))},['items']))
   operation['parameters']=[p for p in operation.get('parameters',[]) if p['in']=='path']
  if path == '/api/v1/transactions/{id}' and method == 'get':
   success(operation,{'type':'object','properties':{'id':uid,'status':status,'occurred_at':{'type':'string','format':'date-time'},'items':array({'type':'object'})},'required':['id','status','occurred_at','items']})
   operation['parameters']=[p for p in operation.get('parameters',[]) if p['in']=='path']
  if path.endswith('/auth/login'):body(operation,ref('Login'));success(operation,ref('Session'))
  if path.endswith('/auth/me'):success(operation,ref('Actor'))
  if path.endswith('/auth/logout'):success(operation,ref('Ok'))
  if path.endswith('/ai/query'):body(operation,ref('AiInput'));success(operation,ref('AiResult'))
  if path.endswith('/thresholds'):body(operation,ref('Thresholds'));success(operation,ref('Ok'))
  if path=='/api/v1/transactions' and method=='post':body(operation,ref('TransactionInput'));success(operation,ref('DocumentResult'))
  if path=='/api/v1/transactions/{id}' and method=='put':body(operation,ref('TransactionInput'));success(operation,ref('Identifier'))
  if path=='/api/v1/transactions/{id}/{action}':
   operation['parameters'][1]['schema']={'type':'string','enum':['submit','cancel','post']};success(operation,ref('DocumentResult'))
  if path in ['/api/v1/users','/api/v1/users/{id}'] and method in ['post','put']:body(operation,ref('UserInput'));success(operation,ref('Identifier'))
  for resource,name in [('products','ProductInput'),('categories','CategoryInput'),('warehouses','WarehouseInput'),('suppliers','SupplierInput')]:
   if path in ['/api/v1/'+resource,'/api/v1/'+resource+'/{id}'] and method in ['post','put']:
    schema=ref(name) if method=='post' else {**schemas[name],'required':[]};body(operation,schema);success(operation,ref('Identifier'))
doc['info']['description']='Synthetic TechSupply data. See API_CONTRACT.md for role/scope rules, current versus historical metrics, partial updates and atomic posting. Body limit 64 KiB; JSON DTOs reject unknown fields.'
TARGET.write_text(json.dumps(doc,ensure_ascii=False,indent=2),encoding='utf-8')
assert len(doc['paths'])>=25
print('OpenAPI JSON written:',len(doc['paths']),'paths;',len(schemas),'schemas. JSON/internal construction checked; no external OpenAPI validator invoked.')
