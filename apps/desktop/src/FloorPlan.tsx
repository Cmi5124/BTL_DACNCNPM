import { useEffect, useState } from 'react';
import { ArrowDownFromLine, ArrowUpFromLine, MapPin, X } from 'lucide-react';
import { loadFloor, readContents, states, type Location, type Plan } from './lib/floorPlan';
import { binColors } from './lib/drawWarehouse';
import type { Occupancy, Rack } from './lib/warehouseRoute';
import { WarehouseStage } from './WarehouseMap';
import { qty } from './lib/utils';
import './floorPlan.css';

const percent=(used:number,total:number)=>total
  ? (used/total).toLocaleString('vi-VN',{style:'percent',maximumFractionDigits:1}) : '—';
const two=(n:number)=>String(n).padStart(2,'0');

export default function FloorPlan({warehouse,picker}:{warehouse:string;picker:React.ReactNode}) {
  const [plan,setPlan]=useState<Plan>();
  const [error,setError]=useState('');
  useEffect(()=>{
    const request=new AbortController();
    loadFloor(warehouse,request.signal)
      .then(data=>{if(!request.signal.aborted)setPlan(data);})
      .catch(err=>{if(!request.signal.aborted)setError(err.message);});
    return ()=>request.abort();
  },[warehouse]);
  return <>
    <div className="floor-toolbar">
      {picker}
      {plan && <div className="floor-totals">
        <span><b>{plan.zones.length}</b> khu</span>
        <span><b>{plan.zones.reduce((n,z)=>n+z.aisles.length,0)}</b> dãy</span>
        <span><b>{qty(plan.floor.racks.length)}</b> kệ</span>
        <span><b>{qty(plan.bins.length)}</b> ô</span>
      </div>}
    </div>
    {error?<div role="alert" className="error">{error}</div>:!plan?<p role="status">Đang tải các khu và vị trí…</p>:
      !plan.bins.length?<p role="status">Kho chưa có ô lưu trữ.</p>:<MapView plan={plan}/>}
  </>;
}

function MapView({plan}:{plan:Plan}) {
  const [flat,setFlat]=useState(true);
  const [code,choose]=useState('');
  const {bins,zones,floor}=plan;
  const focus=bins.find(b=>b.code===code);
  const used=zones.reduce((n,z)=>n+z.used,0);
  const capacity=zones.reduce((n,z)=>n+z.capacity,0);
  const available=bins.reduce((n,b)=>b.active?n+b.capacity-b.used:n,0);
  const empty=bins.filter(b=>b.active && b.capacity>0 && b.used===0).length;
  return <div className="floor-layout">
    <section className="sim-card floor-visual">
      <div className="sim-bar">
        <h2>Mặt bằng kho</h2>
        <div className="sim-switch">
          <button aria-pressed={flat} onClick={()=>setFlat(true)}>2D</button>
          <button aria-pressed={!flat} onClick={()=>setFlat(false)}>3D</button>
        </div>
      </div>
      <div className="sim-key">{(Object.keys(states) as Occupancy[]).map(s=>
        <span key={s}><i style={{background:binColors[s]}}/>{states[s]} <b>{bins.filter(b=>b.occupancy===s).length}</b></span>)}
      </div>
      {flat?<div className="floor-grid" role="group" aria-label="Mặt bằng toàn kho 2D">
        {zones.map(z=><section className="floor-zone" key={z.code} aria-label={'Khu '+z.code+' · '+z.name}>
          <div className="floor-sign"><b>Khu {z.code}</b><span>{z.name}</span></div>
          <div className="floor-aisles">{z.aisles.map(aisle=>
            <div className="floor-aisle" key={aisle.number}>
              {aisle.racks.map(r=><Shelf key={r.id} rack={r} code={code} choose={choose}/>)}
            </div>)}</div>
        </section>)}
        <div className="floor-docks"><span><ArrowUpFromLine size={16}/>Cửa nhập</span><span><ArrowDownFromLine size={16}/>Cửa xuất</span></div>
      </div>:<WarehouseStage floor={floor} flat={false} focus={focus} choose={choose} highlighted={[]}/>}
      <small>{flat?'Mỗi hàng trong kệ là một tầng, tầng cao nhất ở trên. Chọn ô để xem hàng bên trong.':'Chọn ô trên kệ hoặc tìm theo mã ô để xem chi tiết.'} Lối đi và cửa kho được vẽ theo quy ước.</small>
    </section>
    <div className="sim-stack floor-info">
      <section className="sim-card floor-detail">
        <div className="sim-bar"><h2><MapPin size={16}/> Chi tiết ô</h2>
          {focus&&<button className="sim-link" aria-label="Bỏ chọn ô" onClick={()=>choose('')}><X size={16}/></button>}
        </div>
        <select aria-label="Chọn mã ô" value={code} onChange={e=>choose(e.target.value)}>
          <option value="">Chọn một ô trên sơ đồ</option>
          {bins.map(b=><option key={b.id} value={b.code}>{b.code}</option>)}
        </select>
        {focus&&<Contents key={focus.id} bin={focus}/>}
      </section>
      <section className="sim-card floor-summary">
        <div className="sim-bar"><h2>Sức chứa đã dùng</h2><strong>{percent(used,capacity)}</strong></div>
        <progress aria-label="Sức chứa đã dùng" value={used} max={capacity||1}/>
        <p>{qty(used)} / {qty(capacity)} đơn vị sức chứa</p>
        <div className="floor-free"><span>Ô trống dùng được<b>{qty(empty)}</b></span><span>Chỗ còn lại<b>{qty(available)}</b></span></div>
        <h2>Mức sử dụng theo khu</h2>
        {zones.map(z=><div key={z.code} className="floor-rate">
          <div className="sim-bar"><span>{z.code} · {z.name}</span><b>{percent(z.used,z.capacity)}</b></div>
          <progress aria-label={'Mức sử dụng khu '+z.code} max={z.capacity||1} value={z.used}/>
        </div>)}
        <small>Chỗ còn lại tính theo đơn vị sức chứa trong các ô hoạt động. Mỗi loại hàng có định mức riêng.</small>
      </section>
    </div>
  </div>;
}

function Shelf({rack,code,choose}:{rack:Rack<Location>;code:string;choose:(code:string)=>void}) {
  const {aisle,rack:number}=rack.slots[0];
  const levels=Math.max(...rack.slots.map(b=>b.tier));
  const cols=Math.max(...rack.slots.map(b=>b.bin));
  return <div className="floor-rack" style={{minWidth:cols*17+8}}>
    <span>D{two(aisle)} · R{two(number)}</span>
    <div style={{gridTemplateColumns:'repeat('+cols+', 1fr)',gridTemplateRows:'repeat('+levels+', 1fr)'}}>
      {rack.slots.map(b=>{
        const label=b.code+' · '+states[b.occupancy]+' · '+qty(b.used)+' / '+qty(b.capacity);
        return <button key={b.id} style={{gridRow:levels-b.tier+1,gridColumn:b.bin,background:binColors[b.occupancy]}}
          aria-label={label} title={label} aria-pressed={b.code===code} onClick={()=>choose(b.code)}/>;
      })}
    </div>
  </div>;
}

function Contents({bin}:{bin:Location}) {
  const [items,setItems]=useState<Awaited<ReturnType<typeof readContents>>>();
  const [error,setError]=useState('');
  useEffect(()=>{
    const request=new AbortController();
    readContents(bin,request.signal)
      .then(data=>{if(!request.signal.aborted)setItems(data);})
      .catch(err=>{if(!request.signal.aborted)setError(err.message);});
    return ()=>request.abort();
  },[bin]);
  return <div aria-live="polite" className="floor-contents">
    <b>Khu {bin.zone} · Dãy {bin.aisle} · Kệ {bin.rack} · Tầng {bin.tier} · Ô {bin.bin}</b>
    <p>{states[bin.occupancy]} · {qty(bin.used)} / {qty(bin.capacity)} đơn vị sức chứa</p>
    {error?<div className="error" role="alert">{error}</div>:!items?<p>Đang đọc hàng trong ô…</p>:
      !items.length?<p>Chưa có hàng trong ô.</p>:items.map(item=>
        <div className="floor-item" key={item.sku}><span>{item.name}<small>{item.sku}</small></span><b>× {qty(item.quantity)}</b></div>)}
  </div>;
}
