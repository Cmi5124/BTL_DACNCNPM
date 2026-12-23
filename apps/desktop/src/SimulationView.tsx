import { useEffect, useMemo, useState } from 'react';
import { ArrowDownToLine, ArrowRight } from 'lucide-react';
import { api, type Analytics, type Row, type TransactionProposal } from './api';
import { Button } from './components/ui/button';
import WarehouseMap from './WarehouseMap';
import FloorPlan from './FloorPlan';
import type { Snapshot } from './lib/scenarios';
import { layout, rackId, tour } from './lib/warehouseRoute';
import { historyWindow, priorities, replenishment, spaceFor } from './lib/operations';
import './simulation.css';

type Assistance={manager:boolean;guide?: (query:string,scope:{warehouse_id:string;sku:string;start:string;end:string})=>void};
type Props=Assistance & {warehouses:Row[];products:Row[];revision:number;onPrepare:(p:TransactionProposal)=>void};
type Item=ReturnType<typeof priorities>[number];
const fmt=(x:number)=>x.toLocaleString('vi-VN');
const when=(item:Item)=>item.risk===0?'Dưới mức tối thiểu':item.risk!==undefined?'Có nguy cơ sau '+item.risk+' ngày':item.out?'Đủ trong 14 ngày':'Chưa có lượt xuất';

export default function SimulationView({warehouses,products,revision,onPrepare,whole,...assistance}:Props & {whole:boolean}) {
  const [wh,setWh]=useState('');
  const locations=warehouses.filter(w=>w.active);
  const current=locations.find(w=>w.id===wh) ?? locations[0];
  if(!current) return <p role="status">Chưa có kho khả dụng. Hãy kiểm tra quyền truy cập hoặc bấm Làm mới.</p>;
  const donor=locations.find(w=>w.id!==current.id);
  const picker=<label>Kho đang xem
    <select value={String(current.id)} onChange={e=>setWh(e.target.value)}>
      {locations.map(w=><option value={String(w.id)} key={String(w.id)}>{String(w.code)} · {String(w.name)}</option>)}
    </select></label>;
  return <div className="sim">
    {whole?<FloorPlan key={current.id+'/'+revision} warehouse={String(current.id)} picker={picker}/>:
      <Overview key={[current.id,donor?.id,revision].join('/')} current={current} donor={donor?String(donor.id):null}
        products={products} onPrepare={onPrepare} picker={picker} {...assistance}/>}
  </div>;
}

type Scope=Assistance & Pick<Props,'products'|'onPrepare'>&{current:Row;donor:string|null};
function Overview({current,donor,picker,products,onPrepare,...assistance}:Scope & {picker:React.ReactNode}) {
  const [id,select]=useState('');
  const [queue,setQueue]=useState<Item[]|null>(null);
  const [error,setError]=useState('');
  const warehouse=String(current.id);
  useEffect(()=>{
    const cancel=new AbortController();
    const query=new URLSearchParams({warehouse_id:warehouse});
    api<Pick<Analytics,'inventory'|'product_report'>>('/storage/priorities?'+query,'GET',undefined,cancel.signal)
      .then(data=>{if(!cancel.signal.aborted)setQueue(priorities(data,warehouse));})
      .catch(err=>{if(!cancel.signal.aborted)setError(err.message);});
    return ()=>cancel.abort();
  },[warehouse]);
  const item=queue?.find(x=>x.id===id)??queue?.[0];
  const alerts=queue?.filter(x=>x.risk!==undefined)??[];
  const low=alerts.filter(x=>x.risk===0).length;
  return <>
    <div className="sim-filter">
      {picker}
      {item&&<label>Mặt hàng<select value={item.id} onChange={e=>select(e.target.value)}>
        {queue?.slice().sort((a,b)=>a.sku.localeCompare(b.sku)).map(p=><option key={p.id} value={p.id}>{p.sku} · {p.name}</option>)}
      </select></label>}
    </div>
    {error?<p className="error" role="alert">{error} Bấm Làm mới để thử lại.</p>:!item?
      <p role="status">{queue?'Kho chưa có mặt hàng đang hoạt động để theo dõi.':'Đang kiểm tra tồn kho…'}</p>:
      <div className="sim-layout">
        <Details key={item.id} current={current} item={item} products={products} donor={donor} onPrepare={onPrepare} {...assistance}/>
        <section className="sim-card ops-queue">
          <div className="sim-bar"><h2>Cần theo dõi</h2><small>{alerts.length} / {queue?.length} mã hàng</small></div>
          <div className="ops-count"><span><b>{low}</b>Đang thiếu</span><span><b>{alerts.length-low}</b>Có nguy cơ trong 14 ngày</span></div>
          {!alerts.length&&<p>Chưa phát hiện mặt hàng dưới ngưỡng hoặc có nguy cơ thiếu.</p>}
          <div className="ops-list">{alerts.map(p=><button key={p.id} aria-pressed={item.id===p.id} onClick={()=>select(p.id)}>
            <span>{p.name}<small>{p.sku} · Còn {fmt(p.stock)} · Tối thiểu {fmt(p.minimum)}</small></span>
            <strong>{p.risk?'Ngày '+p.risk:'Đang thiếu'}</strong>
          </button>)}</div>
          <small>Ưu tiên mã xuống dưới mức tối thiểu sớm nhất, sau đó xét lượng thiếu dự kiến. Chọn mặt hàng để xem vị trí và gợi ý.</small>
        </section>
      </div>}
  </>;
}

function Details({item,current,donor,products,onPrepare,...assistance}:Scope & {item:Item}) {
  const [data,setData]=useState<Snapshot|null>(null);
  const [error,setError]=useState('');
  const warehouse=String(current.id);
  useEffect(()=>{
    const cancel=new AbortController();
    // Only the current bins and historical totals are needed. The zero-percent variant adds no movement.
    api<Snapshot>('/storage/simulate','POST',{warehouse_id:warehouse,product_id:item.id,donor_id:donor,
      days:1,receipt:0,receipt_day:1,delay:0,daily_out:1,demand_pct:0},cancel.signal)
      .then(result=>{
        if(cancel.signal.aborted)return;
        if(result.warehouse_id!==warehouse||result.sku!==item.sku||result.opening!==item.stock||
           result.minimum!==item.minimum||result.out_28!==item.out)
          throw new Error('Số liệu giữa hai lần đọc đã thay đổi.');
        setData(result);
      }).catch(err=>{if(!cancel.signal.aborted)setError(err.message);});
    return ()=>cancel.abort();
  },[warehouse,item,donor]);
  if(error)return <p role="alert" className="error">{error} Bấm Làm mới để cập nhật.</p>;
  if(!data)return <p role="status">Đang đọc vị trí của {item.sku}…</p>;
  const product=products.find(p=>p.active&&p.id===item.id&&p.sku===item.sku);
  function prepare(quantity:number) {
    if(!product||quantity<=0)return;
    onPrepare({kind:'IN',warehouse_id:warehouse,warehouse_code:String(current.code),warehouse_name:String(current.name),
      supplier_id:null,supplier_name:null,requires_confirmation:true,warnings:[],items:[{product_id:item.id,
        sku:item.sku,name:item.name,quantity,unit_cost:item.price,available_quantity:item.stock}]});
  }
  return <Advice {...assistance} data={data} item={item} prepare={product && !assistance.manager ? prepare : undefined}/>;
}

function Advice({item,data,prepare,manager,guide}:Assistance & {item:Item;data:Snapshot;prepare?: (qty:number)=>void}) {
  const slots=data.bins;
  const [code,choose]=useState(()=>slots.find(b=>b.quantity)?.code ?? slots[0].code);
  const floor=useMemo(()=>layout(slots),[slots]);
  const racks=useMemo(()=>[...new Set(slots.filter(b=>b.active&&b.quantity>0).map(rackId))],[slots]);
  const route=useMemo(()=>tour(floor,racks.slice(0,8)),[floor,racks]);
  const {options,capacity}=useMemo(()=>spaceFor(slots,data.unit),[slots,data.unit]);
  const pending=data.pending_inbound;
  const checked=pending&&Number.isSafeInteger(pending.quantity)&&pending.quantity>=0&&
    Number.isSafeInteger(pending.documents)&&pending.documents>=0&&
    (pending.documents===0?pending.quantity===0&&pending.first_code===null:
      pending.quantity>0&&typeof pending.first_code==='string'&&/^IN-[a-f0-9]{32}$/i.test(pending.first_code));
  const {remaining,receive,noRoom}=replenishment(checked?item.need:0,capacity,checked?pending.quantity:0);
  const ask=(query:string)=>guide?.(query,{warehouse_id:data.warehouse_id,sku:item.sku,...historyWindow()});
  const available=data.donor?Math.max(0,data.donor.quantity-data.donor.minimum):0;
  return <div className="sim-stack">
    <section className="sim-card ops-advice">
      <div className="sim-bar"><h2>{item.sku} · {item.name}</h2><span className={'ops-badge'+(item.risk!==undefined?' warn':'')}>{when(item)}</span></div>
      <div className="ops-stats">
        <div>Tồn hiện tại<b>{fmt(item.stock)}</b></div><div>Tối thiểu<b>{fmt(item.minimum)}</b></div>
        <div>Xuất 28 ngày<b>{fmt(item.out)}</b></div><div>Còn sau 14 ngày<b>{item.out?fmt(item.remaining):'—'}</b></div>
      </div>
      <div className="ops-next">
        <div><strong>{!checked?'Cần kiểm tra phiếu chờ trước khi nhập':receive?'Đề xuất nhập '+fmt(receive)+' đơn vị':remaining?'Chưa có chỗ phù hợp để nhập thêm':pending.documents?'Kiểm tra phiếu nhập đang chờ':item.risk!==undefined?'Kiểm tra mức tồn tối đa':'Chưa cần nhập thêm theo ngưỡng kho'}</strong>
          <p>{item.out?'Ước tính theo mức xuất 28 ngày trọn vẹn gần nhất, chưa tính hàng đang về.':'Chưa có lượng xuất trong 28 ngày. Chỉ xét tồn hiện tại và ngưỡng kho.'}</p>
          {item.shortage>0&&<p>Nếu chưa nhập thêm, có thể thiếu {fmt(item.shortage)} đơn vị để đáp ứng nhu cầu.</p>}
          {noRoom>0&&<p>Thiếu chỗ cho {fmt(noRoom)} đơn vị. Kiểm tra sức chứa trước khi đặt thêm.</p>}
        </div>
        {receive>0&&prepare&&<Button onClick={()=>prepare(receive)}><ArrowDownToLine size={16}/>Chuẩn bị phiếu nhập</Button>}
      </div>
      {!!receive&&data.donor&&available>0&&<p>Có thể hỏi {data.donor.name} hỗ trợ tối đa {fmt(Math.min(available,receive))} đơn vị thay cho một phần đơn nhập, nếu kho đó giữ mức tối thiểu.</p>}
      <div className="ops-guide">
        <div><strong>Trợ lý vận hành</strong>
          {!checked?<p>Chưa lấy được số lượng chờ duyệt. Bấm Làm mới để kiểm tra lại.</p>:pending.documents>0?
            <p>{fmt(pending.documents)} phiếu đang chờ nhập {fmt(pending.quantity)} đơn vị, chưa cộng vào tồn.
              {remaining?' Nếu duyệt hết, còn cần '+fmt(remaining)+' đơn vị.':' Tạm dừng lập thêm phiếu.'}
              {manager?' Kiểm tra số lượng và phân bổ ô trước khi duyệt.':' Nhờ quản lý kiểm tra phiếu chờ.'}</p>:
            <p>{receive ? manager ? 'Kiểm tra nhu cầu bổ sung và yêu cầu nhân viên lập phiếu khi cần.' : 'Đối chiếu tồn thực tế, kiểm tra ô trống rồi lập phiếu nhập.':item.risk!==undefined?'Kiểm tra vị trí và sức chứa trước khi bổ sung hàng.':'Theo dõi lượng xuất và đối chiếu tồn thực tế khi có chênh lệch.'}</p>}
        </div>
        <div className="ops-actions">
          {checked&&manager&&pending.first_code&&<Button size="sm" variant="outline" disabled={!guide} onClick={()=>ask('Duyệt phiếu '+pending.first_code)}>Xem trước phiếu chờ</Button>}
          <Button size="sm" variant="outline" disabled={!guide} onClick={()=>ask('Kiểm tra tồn kho hiện tại của '+item.sku)}>Hỏi trợ lý về {item.sku}</Button>
        </div>
      </div>
    </section>
    <section className="sim-card sim-map">
      <WarehouseMap data={data} slots={slots} floor={floor} route={racks.length?route:undefined}
        focus={slots.find(b=>b.code===code)!} choose={choose} highlighted={racks.slice(0,8)}/>
      {racks.length>0&&<div className="ops-route">Tuyến lấy hàng{racks.length>8?' (8 kệ đầu)':''} · Cửa xuất
        {route.order.map(r=><button key={r.id} className="sim-link" onClick={()=>choose(r.slots.find(b=>b.active&&b.quantity>0)!.code)}><ArrowRight size={12}/>{r.label}</button>)}
        <ArrowRight size={12}/>Cửa xuất</div>}
      <p>Chỗ trống phù hợp cho {fmt(capacity)} đơn vị.{options.length>0&&<> Ưu tiên ô <button className="sim-link" onClick={()=>choose(options[0].code)}>{options[0].code}</button> (thêm tối đa {fmt(options[0].quantity)}).</>}</p>
    </section>
  </div>;
}
