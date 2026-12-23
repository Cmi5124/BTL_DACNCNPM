import type { Floor, MapBin, Occupancy, Point, Rack } from './warehouseRoute';

export type Camera={yaw:number; pitch:number; zoom:number; offsetX:number; offsetY:number};
export type Hit={rack:Rack<MapBin>; slot?:MapBin; path:Path2D};
type XYZ = [number,number,number];
export const defaultCamera:Camera={yaw:-.48,pitch:.64,zoom:1,offsetX:0,offsetY:0};
export const binColors:Record<Occupancy,string>={
  EMPTY:'#e1eae9', PARTIAL:'#429c83', NEAR_FULL:'#e5a044', FULL:'#cb5c48', INACTIVE:'#a7b0b5'
};
export const stateColor=(slot:MapBin,threshold:number|undefined)=>{
  if (slot.occupancy) return binColors[slot.occupancy];
  if (!slot.active || !slot.capacity) return binColors.INACTIVE;
  if (slot.used===0) return binColors.EMPTY;
  if (slot.used===slot.capacity) return binColors.FULL;
  return threshold!==undefined && slot.used*100>=threshold*slot.capacity?binColors.NEAR_FULL:binColors.PARTIAL;
};

function shade(color:string,multiplier:number) {
  return 'rgb('+[1,3,5].map(n=>Math.min(255,Math.round(parseInt(color.slice(n,n+2),16)*multiplier))).join(',')+')';
}

// Orthographic camera. Each solid has real world coordinates, three visible faces
// and its own screen-space hit polygons. This also works without GPU acceleration.
export function drawWarehouse(ctx:CanvasRenderingContext2D, width:number, height:number, floor:Floor<MapBin>, flat:boolean,
  camera:Camera, selected:string, active:string[], routes:Point[][], stops:Rack[], threshold:number|undefined, focus:string) {
  const hits:Hit[]=[];
  const yaw=flat?0:camera.yaw, pitch=flat?Math.PI/2:camera.pitch;
  const c=Math.cos(yaw),s=Math.sin(yaw),up=Math.sin(pitch),tilt=Math.cos(pitch);
  const w=floor.width,h=floor.depth;
  const fit=Math.min((width-42)/(w*Math.abs(c)+h*Math.abs(s)),(height-36)/((h*Math.abs(c)+w*Math.abs(s))*up+3.5*tilt));
  const scale=Math.max(1,fit*camera.zoom);
  const project=([x,y,z]:XYZ)=>{
    x-=w/2; z-=h/2;
    return [width/2+camera.offsetX+(x*c-z*s)*scale,height/2+camera.offsetY+((x*s+z*c)*up-(y-1.35)*tilt)*scale];
  };
  const depth=(x:number,z:number)=>x*s+z*c;
  function path(points:XYZ[],fill:string,stroke='',size=1,closed=true) {
    const shape=new Path2D();
    for(const [i,p] of points.entries()) {
      const [x,y]=project(p);
      if (!i) shape.moveTo(x,y); else shape.lineTo(x,y);
    }
    if(closed) shape.closePath();
    if(fill) {ctx.fillStyle=fill;ctx.fill(shape);}
    if(stroke){ctx.lineWidth=size;ctx.strokeStyle=stroke;ctx.stroke(shape);}
    return shape;
  }
  function rect(x:number,y:number,z:number,a:number,b:number,fill:string,stroke='',size=1) {
    return path([[x,y,z],[x+a,y,z],[x+a,y,z+b],[x,y,z+b]],fill,stroke,size);
  }
  function label(x:number,y:number,z:number,txt:string,bg:string,fg:string,font=11) {
    const [u,v]=project([x,y,z]);
    ctx.font='600 '+font+'px "Segoe UI", sans-serif';
    const half=ctx.measureText(txt).width/2+7;
    ctx.beginPath();ctx.roundRect(u-half,v-10,half*2,20,5);ctx.fillStyle=bg;ctx.fill();
    ctx.textAlign='center';ctx.textBaseline='middle';ctx.fillStyle=fg;ctx.fillText(txt,u,v+.5);
  }
  function solid(x:number,y:number,z:number,a:number,b:number,d:number,color:string,info?:Omit<Hit,'path'>) {
    const front=c>=0?z+d:z,side=s>=0?x+a:x;
    const surfaces=[
      path([[x,y,front],[x+a,y,front],[x+a,y+b,front],[x,y+b,front]],shade(color,c>=0 ? .92 : .78)),
      path([[side,y,z],[side,y,z+d],[side,y+b,z+d],[side,y+b,z]],shade(color,s>=0 ? .82 : .7)),
      rect(x,y+b,z,a,d,shade(color,1.15))
    ];
    if(info) for(const p of surfaces) hits.push({...info,path:p});
  }
  ctx.clearRect(0,0,width,height);
  ctx.lineJoin='round';
  ctx.shadowColor='#1a3a3426';ctx.shadowOffsetY=6;ctx.shadowBlur=14;
  rect(0,0,0,w,h,'#f9fbfb','#b6c8c7');ctx.shadowColor='transparent';
  for(let x=1;x<w;x++)path([[x,0,0],[x,0,h]],'','#e6edec',.7,false);
  for(let z=1;z<h;z++)path([[0,0,z],[w,0,z]],'','#e6edec',.7,false);
  ctx.setLineDash([5,5]);
  for(const x of floor.cross)path([[x,0,.4],[x,0,h-1.5]],'','#aebebb',1,false);
  for(let i=0;i<floor.zones.length;i++) {
    const z=3.5+i*4.6;path([[.7,0,z],[w-.7,0,z]],'','#c3d0cf',1,false);
  }
  ctx.setLineDash([]);
  rect(.25,0,h-2.55,w*.46,2.25,'#d5eee3','#aed7c6');
  rect(w*.54,0,h-2.55,w*.46-.25,2.25,'#f9e8cf','#e8c697');
  for(const r of floor.racks) {
    const highlighted=selected===r.id || active.includes(r.id);
    rect(r.x-1.74,0,r.z-.88,3.48,1.76,highlighted?'#c9dcfd':'#dce6e5',highlighted?'#2964cf':'#c7d4d3',highlighted?2:.8);
  }
  for (const route of routes) {
    if (route.length<2) continue;
    const points:XYZ[]=route.map(p=>[p.x,.04,p.z]);
    path(points,'','#ffffff',6,false);path(points,'','#366fe0',3.2,false);
  }
  const sorted=[...floor.racks].sort((a,b)=>depth(a.x,a.z)-depth(b.x,b.z));
  for(const r of sorted) {
    const frame=selected===r.id || active.includes(r.id)?'#275cc7':'#365462';
    const levels=Math.max(...r.slots.map(b=>b.tier)),cols=Math.max(...r.slots.map(b=>b.bin));
    const slotWidth=3.12/cols,step=2.72/levels;
    if (flat) {
      const bg=rect(r.x-1.65,.05,r.z-1.13,3.3,2.26,frame,frame,1.3);
      hits.push({rack:r,path:bg});
      for(const b of r.slots) {
        const x=r.x-1.56+(b.bin-1)*slotWidth,z=r.z-1.05+(levels-b.tier)*2.1/levels;
        const p=rect(x,.1,z,slotWidth-.045,2.1/levels-.05,stateColor(b,threshold),
          b.code===focus?'#122fff':b.quantity?'#3065db':'#f3f8fa',b.quantity || b.code===focus?2:.4);
        hits.push({rack:r,slot:b,path:p});
      }
    } else {
      const x0=r.x-1.62,z0=r.z-.68;
      const post=(x:number,z:number)=>solid(x,0,z,.105,2.98,.105,frame,{rack:r});
      for(const x of [x0,x0+3.15])post(x,c>0?z0:z0+1.27);
      for(let t=1;t<=levels;t++) {
        const y=(t-1)*step+.15;
        solid(x0,y,z0,3.25,.10,1.38,'#65818b',{rack:r});
        solid(x0,y+.04,c>=0?z0+1.38:z0-.035,3.25,.065,.035,'#d49a56',{rack:r});
        const row=r.slots.filter(b=>b.tier===t).sort((a,b)=>(a.bin-b.bin)*s);
        for(const b of row) {
          const x=x0+.09+(b.bin-1)*slotWidth;
          const info={rack:r,slot:b};
          const color=b.code===focus?'#386fed':b.quantity?'#6393e6':stateColor(b,threshold);
          const load=b.capacity>0?Math.min(1,b.used/b.capacity):0;
          if(!load){solid(x,y+.11,z0+.10,slotWidth*.90,.045,1.12,color,info);continue;}
          const boxHeight=(step-.16)*(.49+.49*load),boxWidth=slotWidth*.89;
          solid(x,y+.11,z0+.11,boxWidth,boxHeight,1.12,color,info);
          if(scale>8){
            const face=c>=0?z0+1.235:z0+.105,top=y+.11+boxHeight;
            rect(x+boxWidth*.43,top+.001,z0+.11,boxWidth*.13,1.12,'#ffffff63');
            path([[x+boxWidth*.12,top-.10,face],[x+boxWidth*.45,top-.10,face],
              [x+boxWidth*.45,top-.24,face],[x+boxWidth*.12,top-.24,face]],'#f8faf1d9');
          }
        }
      }
      for(const x of [x0,x0+3.15])post(x,c>0?z0+1.27:z0);
    }
  }
  for(const r of floor.racks) {
    const picked=stops.findIndex(o=>o.id===r.id);
    const hot=active.includes(r.id)||r.id===selected;
    if(scale>=12 || hot || picked>=0) label(r.x,flat?0:3.44,r.z-(flat?1.62:0),picked>=0?(picked+1)+' · '+r.label:r.label,
      hot||picked>=0?'#255abc':'#ffffffed',hot||picked>=0?'white':'#26433d',10);
  }
  label(w*.23,0,h-1.38,'NHẬP','#197660','white',10);
  label(w*.77,0,h-1.38,'XUẤT','#ad6520','white',10);
  return hits;
}
