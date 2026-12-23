import type {Slot} from './scenarios';

export type Point = {x:number; z:number};
export type Occupancy = 'EMPTY'|'PARTIAL'|'NEAR_FULL'|'FULL'|'INACTIVE';
export type MapBin = Pick<Slot,'code'|'zone'|'aisle'|'rack'|'tier'|'bin'|'active'|'capacity'|'used'> &
  ({quantity:number; occupancy?:never} | {quantity?:never; occupancy:Occupancy});
export type Rack<T extends MapBin=Slot> = Point & {id:string; label:string; slots:T[]; row:number};
export const rackId = (s:MapBin) => s.zone+'-'+s.aisle+'-'+s.rack;

// One row per zone. Cross aisles at both edges and after each pair of racks.
export function layout<T extends MapBin>(slots:T[]) {
  const groups = new Map<string,Rack<T>>();
  const zones = [...new Set(slots.map(b=>b.zone))].sort();
  const counts=zones.map(()=>0);
  for(const b of slots) {
    const row=zones.indexOf(b.zone), id=rackId(b);
    if(!groups.has(id)) {
      const col=counts[row]++;
      groups.set(id,{id, label:b.zone+b.aisle+'·'+b.rack, slots:[],row,
        x:3.2+col*3.7+Math.floor(col/2)*2,z:1.6+row*4.6});
    }
    groups.get(id)!.slots.push(b);
  }
  const columns=Math.max(1,...counts), width=6.4+(columns-1)*3.7+Math.floor((columns-1)/2)*2;
  const depth=3.8+zones.length*4.6;
  const cross=[0.7,width-0.7];
  for(let i=2;i<columns;i+=2) cross.push(3.2+(i-.5)*3.7+Math.floor(i/2)*2-1);
  return {racks:[...groups.values()],width,depth,zones,cross,gate:{x:width-0.7,z:depth-1.4},inbound:{x:0.7,z:depth-1.4}};
}
export type Floor<T extends MapBin=Slot>=ReturnType<typeof layout<T>>;
export function segment(a:Point,b:Point,floor:Floor) {
  if (a.z===b.z) return [a,b];
  const extra=(x:number)=>Math.abs(a.x-x)+Math.abs(b.x-x);
  const x=floor.cross.reduce((best,next)=>extra(best)<=extra(next)?best:next);
  return [a,{x,z:a.z},{x,z:b.z},b];
}
export const stop=(rack:Rack)=>({x:rack.x,z:rack.z+1.9});
const length=(line:Point[])=>line.slice(1).reduce((d,p,i)=>d+Math.abs(p.x-line[i].x)+Math.abs(p.z-line[i].z),0);

// Exact shortest closed picking tour for up to eight distinct racks (Held–Karp).
export function tour(floor:Floor, selected:string[]) {
  const racks=[...new Set(selected)].map(id=>floor.racks.find(r=>r.id===id)).filter((r):r is Rack=>!!r);
  if(racks.length>8) throw new RangeError('Chọn tối đa 8 kệ.');
  const n=racks.length, points=[...racks.map(stop),floor.gate];
  const distance=points.map(a=>points.map(b=>length(segment(a,b,floor))));
  const memo=new Map<number,{total:number; order:number[]}>();
  function solve(at:number, mask:number):{total:number;order:number[]} {
    if(!mask) return {total:distance[at][n],order:[]};
    const key=mask*10+at, saved=memo.get(key);
    if(saved) return saved;
    let best={total:Infinity,order:[] as number[]};
    for(let next=0;next<n;next++) if(mask & (1<<next)) {
      const tail=solve(next,mask^(1<<next)), total=distance[at][next]+tail.total;
      if(total<best.total) best={total,order:[next,...tail.order]};
    }
    memo.set(key,best);
    return best;
  }
  function line(order:number[]) {
    const stops=[n,...order,n];
    return stops.slice(1).flatMap((j,i)=>segment(points[stops[i]],points[j],floor));
  }
  const best=solve(n,(1<<n)-1);
  return {route:line(best.order),order:best.order.map(i=>racks[i]),distance:best.total,original:length(line(racks.map((_,i)=>i)))};
}
