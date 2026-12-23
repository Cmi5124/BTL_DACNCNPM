import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import { Minus, Plus, Scan, RotateCw } from 'lucide-react';
import { defaultCamera, drawWarehouse, type Camera, type Hit } from './lib/drawWarehouse';
import { rackId, segment, stop, type Floor, type MapBin, type Point, type tour } from './lib/warehouseRoute';
import type { Day, Slot, Snapshot } from './lib/scenarios';

type Props = {
  data: Snapshot; slots: Slot[]; floor: Floor; day?: Day; route?: ReturnType<typeof tour>;
  focus: Slot; choose: (code:string)=>void; highlighted: string[];
};
const zoomBy = (camera:Camera, factor:number) => ({
  ...camera, zoom: Math.min(4,Math.max(.6,camera.zoom*factor))
});

type StageProps = {
  floor:Floor<MapBin>; flat:boolean; focus?:MapBin; choose:Props['choose'];
  highlighted:string[]; route?:Props['route']; movement?:Point[][]; threshold?:number;
};
export function WarehouseStage({floor,flat,focus,choose,highlighted,route,movement,threshold}:StageProps) {
  const canvas=useRef<HTMLCanvasElement>(null);
  const hits=useRef<Hit[]>([]);
  const drag=useRef<{x:number;y:number;start:Camera;moved:boolean}|null>(null);
  const [view,setView]=useState(defaultCamera);
  const [size,setSize]=useState({w:0,h:0});
  const [hover,setHover]=useState('');
  const selected=focus?rackId(focus):'';
  useLayoutEffect(()=>{
    setHover('');
    setView(old=>({...old,offsetX:0,offsetY:0}));
  },[flat]);

  useEffect(()=>{
    const el=canvas.current!;
    const observer=new ResizeObserver(([entry])=>{
      const {width:w,height:h}=entry.contentRect;
      setSize({w,h});
    });
    observer.observe(el);
    function wheel(e:WheelEvent) {
      if(e.ctrlKey || !e.deltaY) return;
      e.preventDefault();
      const amount=Math.sign(e.deltaY)*Math.min(1,Math.abs(e.deltaY)/(e.deltaMode ? 3 : 80));
      setView(old=>zoomBy(old,Math.exp(-amount*.15)));
    }
    el.addEventListener('wheel',wheel,{passive:false});
    return ()=>{observer.disconnect();el.removeEventListener('wheel',wheel);};
  },[]);

  useLayoutEffect(()=>{
    const el=canvas.current!, ctx=el.getContext('2d');
    if(!ctx || !size.w || !size.h) return;
    const dpr=Math.min(2,window.devicePixelRatio || 1);
    const pixels=Math.round(size.w*dpr), rows=Math.round(size.h*dpr);
    if(el.width!==pixels || el.height!==rows){el.width=pixels;el.height=rows;}
    ctx.setTransform(dpr,0,0,dpr,0,0);
    hits.current=drawWarehouse(ctx,size.w,size.h,floor,flat,view,selected,highlighted,
      route ? [route.route] : movement ?? [],route?.order ?? [],threshold,focus?.code ?? '');
  },[floor,flat,view,size,movement,route,selected,highlighted,threshold,focus]);

  function pick(e:React.PointerEvent<HTMLCanvasElement>) {
    const el=e.currentTarget, rect=el.getBoundingClientRect(), ctx=el.getContext('2d');
    if (!ctx) return;
    const x=(e.clientX-rect.left)*el.width/rect.width,y=(e.clientY-rect.top)*el.height/rect.height;
    for(let i=hits.current.length-1;i>=0;i--) {
      const hit=hits.current[i];
      if(ctx.isPointInPath(hit.path,x,y)) return hit.slot ?? hit.rack.slots[0];
    }
  }
  return <div className="sim-stage">
      <canvas ref={canvas} aria-label={flat?'Sơ đồ kho 2D':'Sơ đồ kho 3D'}
        onPointerDown={e=>{
          if(e.button!==0)return;
          e.currentTarget.setPointerCapture(e.pointerId);
          drag.current={x:e.clientX,y:e.clientY,start:view,moved:false};
          setHover('');
        }}
        onPointerMove={e=>{
          const d=drag.current;
          if(!d) { const slot=pick(e); setHover(slot?.code ?? ''); return; }
          const x=e.clientX-d.x, y=e.clientY-d.y;
          if(Math.hypot(x,y)<4 && !d.moved) return;
          d.moved=true;
          setView(flat||e.shiftKey ? {...d.start,offsetX:d.start.offsetX+x,offsetY:d.start.offsetY+y}
            : {...d.start,yaw:d.start.yaw+x*.009,pitch:Math.max(.22,Math.min(1.42,d.start.pitch+y*.006))});
        }}
        onPointerUp={e=>{
          const d=drag.current; drag.current=null;
          if(d && !d.moved){const slot=pick(e);if(slot)choose(slot.code);}
        }}
        onLostPointerCapture={()=>{drag.current=null;}}
        onPointerLeave={()=>setHover('')}/>
      <div className="sim-camera">
        <button aria-label="Phóng to" onClick={()=>setView(old=>zoomBy(old,1.25))}><Plus size={16}/></button>
        <button aria-label="Thu nhỏ" onClick={()=>setView(old=>zoomBy(old,.8))}><Minus size={16}/></button>
        {!flat && <button aria-label="Xoay kho" onClick={()=>setView(old=>({...old,yaw:old.yaw+Math.PI/4}))}><RotateCw size={16}/></button>}
        <button aria-label="Đặt lại góc nhìn" onClick={()=>setView(defaultCamera)}><Scan size={16}/></button>
      </div>
      <span className="sim-hint">{hover || (flat?'Kéo để di chuyển':'Kéo để xoay · Shift + kéo để di chuyển')} · {Math.round(view.zoom*100)}%</span>
    </div>;
}

export default function WarehouseMap({data,slots,floor,day,route,focus,choose,highlighted}:Props) {
  const [flat,setFlat]=useState(false);
  const selected=rackId(focus);
  const rack=floor.racks.find(r=>r.id===selected)!;
  const movement=day?.changes.map(({index,delta})=>{
    const r=floor.racks.find(item=>item.id===rackId(slots[index]))!;
    return delta>0?segment(floor.inbound,stop(r),floor):segment(stop(r),floor.gate,floor);
  });
  const contents=[...(focus.quantity?[{sku:data.sku,name:data.name,quantity:focus.quantity}]:[]),...focus.others];
  return <>
    <div className="sim-bar">
      <h2>Sơ đồ kho <small>{floor.racks.length} kệ · {slots.length} ô</small></h2>
      <div className="sim-switch">
        <button aria-pressed={flat} onClick={()=>setFlat(true)}>2D</button>
        <button aria-pressed={!flat} onClick={()=>setFlat(false)}>3D</button>
      </div>
    </div>
    <WarehouseStage floor={floor} flat={flat} focus={focus} choose={choose} highlighted={highlighted}
      route={route} movement={movement} threshold={data.threshold}/>
    <div className="sim-key">{[['#6393e6',data.sku],['#429c83','Có hàng'],['#e5a044','Từ '+data.threshold+'%'],['#cb5c48','Đầy'],['#e1eae9','Trống'],['#a7b0b5','Ngừng']].map(([color,label])=>
      <span key={label}><i style={{background:color}}/>{label}</span>)}</div>
    <div className="sim-bin">
      <label>Kệ · {focus.zone_name}
        <select aria-label="Kệ đang xem" value={selected} onChange={e=>choose(floor.racks.find(r=>r.id===e.target.value)!.slots[0].code)}>
          {floor.racks.map(r=><option key={r.id} value={r.id}>{r.label} · {r.slots[0].zone_name}</option>)}
        </select>
      </label>
      <label>Ô · đã dùng {focus.used}/{focus.capacity}
        <select aria-label="Ô đang xem" value={focus.code} onChange={e=>choose(e.target.value)}>
          {rack.slots.map(b=><option key={b.code} value={b.code}>Tầng {b.tier} · ô {b.bin} · {b.used}/{b.capacity}</option>)}
        </select>
      </label>
      <div><b>{focus.code}</b>{contents.length?contents.map(item=><p key={item.sku}>{item.name} × {item.quantity}</p>):<p>Ô trống</p>}</div>
    </div>
  </>;
}
