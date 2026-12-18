import { useEffect, useMemo, useState } from 'react';
import { Pause, Play, SkipBack } from 'lucide-react';
import { api, type Row } from './api';
import Chart from './Chart';
import { Button } from './components/ui/button';
import WarehouseMap from './WarehouseMap';
import StudyPanel,{ fmt, Grid, studies } from './StudyPanel';
import { replay, type Plan, type Snapshot } from './lib/scenarios';
import { layout, rackId, tour } from './lib/warehouseRoute';
import './simulation.css';

const defaults:Plan={days:14,daily_out:10,receipt:60,receipt_day:4,delay:3,demand_pct:150};
const fields:[keyof Plan,string,number,number][]=[
  ['days','Số ngày',1,90],['daily_out','Nhu cầu / ngày',0,1000000],['receipt','Lượng nhập',0,1000000],
  ['receipt_day','Ngày nhập',1,90],['delay','Giao trễ (ngày)',0,90],['demand_pct','Nhu cầu thử (%)',0,500],
];

export default function SimulationView({warehouses,products,revision}:{warehouses:Row[];products:Row[];revision:number}) {
  const [wh,setWh]=useState(''),[sku,setSku]=useState(''),[study,setStudy]=useState(3);
  const locations=warehouses.filter(w=>w.active);
  const goods=products.filter(p=>p.active);
  const warehouse=String((locations.find(w=>w.id===wh) ?? locations[0])?.id ?? '');
  const product=String((goods.find(p=>p.id===sku) ?? goods[0])?.id ?? '');
  const donor=locations.find(w=>w.id!==warehouse);
  if(!warehouse || !product) return <p role="status">Cần một kho và một mặt hàng đang hoạt động. Hãy kiểm tra danh sách hoặc bấm Làm mới.</p>;
  return <div className="sim">
    <div className="sim-filter">
      <label>Kho đang xem<select value={warehouse} onChange={e=>setWh(e.target.value)}>
        {locations.map(w=><option value={String(w.id)} key={String(w.id)}>{String(w.code)} · {String(w.name)}</option>)}
      </select></label>
      <label>Mặt hàng<select value={product} onChange={e=>setSku(e.target.value)}>
        {goods.map(p=><option key={String(p.id)} value={String(p.id)}>{String(p.sku)} · {String(p.name)}</option>)}
      </select></label>
      <label>Bài toán<select value={study} onChange={e=>setStudy(Number(e.target.value))}>
        {studies.map((title,i)=><option key={title} value={i+1}>{String(i+1).padStart(2,'0')} · {title}</option>)}
      </select></label>
    </div>
    <Experiment key={[warehouse,product,donor?.id,revision].join('/')} warehouse={warehouse} product={product}
      donor={donor?String(donor.id):null} study={study}/>
  </div>;
}

function Experiment({warehouse,product,donor,study}:{warehouse:string;product:string;donor:string|null;study:number}) {
  const [plan,run]=useState(defaults);
  const [data,setData]=useState<Snapshot|null>(null);
  const [error,setError]=useState('');
  const [dirty,setDirty]=useState(false);
  useEffect(()=>{
    const cancel=new AbortController();
    setData(null);setError('');setDirty(false);
    api<Snapshot>('/storage/simulate','POST',{warehouse_id:warehouse,product_id:product,donor_id:donor,...plan},cancel.signal)
      .then(result=>{if(!cancel.signal.aborted)setData(result);})
      .catch(err=>{if(!cancel.signal.aborted)setError(err.message);});
    return ()=>cancel.abort();
  },[plan,warehouse,product,donor]);
  const form=<form key={JSON.stringify(plan)} className="sim-card sim-plan" onChange={()=>setDirty(true)}
    onSubmit={e=>{
      e.preventDefault();
      const values=new FormData(e.currentTarget);
      const next={...plan};
      for(const [key] of fields) next[key]=Number(values.get(key));
      run(next);
    }}>
    <h2>Kế hoạch nhập xuất</h2>
    <div className="sim-fields">
      {fields.map(([key,label,min,max])=><label key={key}>{label}
        <input type="number" required name={key} min={min} max={max} defaultValue={plan[key]}/>
      </label>)}
    </div>
    <Button type="submit" disabled={!data && !error}>Chạy mô phỏng</Button>
    {dirty && <small>Thay đổi chưa áp dụng. Bấm chạy để tính lại.</small>}
    {data && <button type="button" className="sim-link" onClick={()=>run({...plan,daily_out:Math.round(data.out_28/28)})}>
      Dùng mức xuất 28 ngày qua · {fmt(Math.round(data.out_28/28))}/ngày
    </button>}
  </form>;
  if(!data) return <div className="sim-layout"><div className="sim-card">
    {error?<p className="error" role="alert">{error}</p>:<p role="status">Đang đọc tồn kho và tính hai phương án…</p>}
    </div>{form}</div>;
  return <Results plan={plan} data={data} study={study} run={run} form={form}/>;
}

function Results({plan,data,study,run,form}:{plan:Plan;data:Snapshot;study:number;run:(p:Plan)=>void;form:React.ReactNode}) {
  const [cursor,setCursor]=useState(0),[play,setPlay]=useState(false);
  const {baseline,scenario}=data;
  const day=scenario.timeline[cursor-1];
  const slots=useMemo(()=>replay(data.bins,data.unit,scenario.timeline,cursor),[data,cursor,scenario]);
  const floor=useMemo(()=>layout(slots),[slots]);
  const [code,choose]=useState(()=>slots.find(b=>b.quantity)?.code ?? slots[0].code);
  const focus=slots.find(b=>b.code===code)!;
  const [picking,setPicking]=useState(()=>[0,11,4,15,1].flatMap(i=>floor.racks[i]?[floor.racks[i].id]:[]));
  const route=useMemo(()=>tour(floor,picking),[floor,picking]);
  const highlighted=study===2?picking:(day?.changes.map(c=>rackId(slots[c.index])) ?? []);
  const jump=(n:number)=>{setPlay(false);setCursor(n);};
  useEffect(()=>{
    if(!play) return;
    if(cursor>=plan.days){setPlay(false);return;}
    const next=window.setTimeout(()=>setCursor(cursor+1),950);
    return ()=>window.clearTimeout(next);
  },[play,cursor,plan.days]);
  const chart=useMemo(()=>({
    animation:false,grid:{top:40,bottom:32,left:55,right:18},
    tooltip:{trigger:'axis',renderMode:'richText',confine:true},
    legend:{top:0,right:0,icon:'roundRect',itemWidth:13,itemHeight:8},
    xAxis:{type:'category',data:['Đầu kỳ',...scenario.timeline.map(d=>'Ngày '+d.day)]},
    yAxis:{type:'value',min:0,minInterval:1},
    series:[
      {name:'Kế hoạch gốc',type:'line',color:'#899ab3',lineStyle:{type:'dashed'},data:[data.opening,...baseline.timeline.map(d=>d.closing)]},
      {name:'Kịch bản thử',type:'line',color:'#147963',areaStyle:{opacity:.08},data:[data.opening,...scenario.timeline.map(d=>d.closing)]},
      {name:'Chưa đáp ứng',type:'bar',color:'#d38449',barMaxWidth:20,data:[0,...scenario.timeline.map(d=>d.shortage)]}
    ]
  }),[data,baseline,scenario]);
  return <>
    <div className="sim-layout">
      <div className="sim-stack">
        <section className="sim-card sim-map">
          <WarehouseMap data={data} slots={slots} floor={floor} day={day} route={study===2?route:undefined}
            focus={focus} choose={choose} highlighted={highlighted}/>
          <div className="sim-time">
            <Button size="sm" variant="outline" aria-label="Về đầu kỳ" onClick={()=>jump(0)}><SkipBack size={15}/></Button>
            <Button size="sm" onClick={()=>{if(cursor>=plan.days)setCursor(0);setPlay(!play);}}>
              {play?<Pause size={14}/>:<Play size={14}/>}{play?'Dừng':'Phát'}</Button>
            <input type="range" aria-label="Ngày mô phỏng" min={0} max={plan.days} value={cursor} onChange={e=>jump(Number(e.target.value))}/>
            <strong>Ngày {cursor}/{plan.days}</strong>
          </div>
          <div className="sim-stats">
            {[['Đầu ngày',day?.opening??data.opening],['Nhập',day?.inbound??0],['Xuất',day?.outbound??0],
              ['Cuối ngày',day?.closing??data.opening],['Thiếu',day?.shortage??0]].map(([label,value])=>
              <div key={label}><small>{label}</small><b>{fmt(Number(value))}</b></div>)}
          </div>
          {day && <div className="sim-changes">
            {day.changes.map(({index,delta},i)=><button className="sim-link" key={i} onClick={()=>choose(slots[index].code)}>
              {slots[index].code} {delta>0?'+':''}{fmt(delta)}</button>)}
            {!day.changes.length && 'Không có dịch chuyển trong ngày.'}
            {!!day.rejected && <b>Không đủ chỗ cho {fmt(day.rejected)} đơn vị.</b>}
          </div>}
        </section>
        <section className="sim-card sim-chart">
          <h2>Tồn cuối ngày · {data.sku}</h2>
          <Chart label="So sánh tồn kho và nhu cầu chưa đáp ứng" option={chart} height={222} onClick={jump}/>
          <Grid headers={['Phương án','Nhập','Xuất','Tồn cuối','Thiếu','Quá sức chứa','Chờ giao']}
            rows={[baseline,scenario].map((x,i)=>[i?'Thử':'Gốc',x.inbound,x.outbound,x.closing,x.shortage,x.rejected,x.pending])}/>
          <p>Phương án gốc giao đúng hẹn với 100% nhu cầu. Sơ đồ phát lại phương án thử. Chọn một điểm trên biểu đồ để xem ngày đó.</p>
          <small>Dữ liệu kho lúc {new Date(data.as_of).toLocaleString('vi-VN')} · {fmt(data.opening)} đơn vị đầu kỳ.</small>
        </section>
      </div>
      <div className="sim-stack">
        {(study===3 || study===8) && form}
        <section className="sim-card sim-study" aria-label="Phân tích kịch bản">
          <small>BÀI TOÁN {String(study).padStart(2,'0')} / 10</small>
          <h2>{studies[study-1]}</h2>
          <StudyPanel data={data} plan={plan} study={study} focus={focus} choose={choose}
            route={route} picking={picking} setPicking={setPicking} run={run} jump={jump}/>
          <small>Các tham số thử chỉ áp dụng cho phân tích này. Kết quả không ghi vào sổ kho.</small>
        </section>
        {study!==3 && study!==8 && form}
      </div>
    </div>
  </>;
}
