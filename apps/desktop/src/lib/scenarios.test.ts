import { describe,expect,it } from 'vitest';
import { audit,costs,expiry,packing,replay,shift,transfer,type Slot,type Day,type Snapshot,type Plan } from './scenarios';
import { layout,tour,segment,stop,type Point } from './warehouseRoute';

function bin(code:string,quantity=0):Slot {
  return {code,quantity,capacity:20,used:quantity*2,tier:1,bin:1,zone:'A',zone_name:'A',aisle:1,rack:1,
    priority:1,active:true,compatible:true,others:[]};
}
const plan:Plan={days:2,daily_out:3,receipt:6,receipt_day:1,delay:0,demand_pct:100};
function day(i:number,opening:number,inbound:number,demand:number):Day {
  const outbound=Math.min(demand,opening+inbound);
  return {day:i,opening,inbound,demand,outbound,changes:[{index:0,delta:inbound-outbound}],
    closing:opening+inbound-outbound,rejected:0,shortage:demand-outbound};
}
function sample():Snapshot {
  const s={inbound:6,outbound:6,shortage:0,rejected:0,pending:0,first_shortage:null,closing:2,
    timeline:[day(1,2,6,3),day(2,5,0,3)]};
  return {sku:'A',name:'A',as_of:'',unit:2,opening:2,minimum:1,threshold:80,out_28:0,
    warehouse_id:'WH001',donor:{id:'WH002',name:'B',quantity:20,minimum:8},bins:[bin('A',2)],baseline:s,scenario:s};
}

describe('consumer 47',()=>{
  it('UT01 rotates identical cartons and limits by load and compatible empty space',()=>{
    const slots=[bin('B'),bin('A'),bin('C',1),{...bin('D'),compatible:false},{...bin('E'),active:false}];
    const r=packing(slots,2,7,[4,6,2,1000],[12,4,4,3]);
    expect(r).toMatchObject({volume:4,weight:3,available:2,left:1,placements:[{code:'A',qty:3},{code:'B',qty:3}]});
    expect(packing(slots,2,7,[20,6,2,1000],[12,4,4,3]).left).toBe(7);
  });
  it('UT02 finds the exact minimum over all 24 permutations without crossing racks',()=>{
    const floor=layout(Array.from({length:16},(_,i)=>({...bin(String(i)),zone:'ABCD'[Math.floor(i/4)],rack:1+i%4})));
    const ids=[0,15,2,12].map(i=>floor.racks[i].id);
    const picked=tour(floor,ids);
    const distance=(a:Point,b:Point)=>a.z===b.z?Math.abs(a.x-b.x):Math.abs(a.z-b.z)+
      Math.min(...floor.cross.map(x=>Math.abs(a.x-x)+Math.abs(b.x-x)));
    const paths:number[]=[];
    function all(at:Point,left:string[],sum:number) {
      if(!left.length) paths.push(sum+distance(at,floor.gate));
      for(const id of left) {
        const next=stop(floor.racks.find(r=>r.id===id)!);
        all(next,left.filter(x=>x!==id),sum+distance(at,next));
      }
    }
    all(floor.gate,ids,0);
    expect(paths).toHaveLength(24);
    expect(picked.distance).toBeCloseTo(Math.min(...paths));
    expect(picked.distance).toBeLessThan(picked.original);
    expect(picked.route[0]).toEqual(floor.gate);
    expect(picked.route.at(-1)).toEqual(floor.gate);
    for(const [i,p] of picked.route.entries()) {
      if(!i)continue;
      const q=picked.route[i-1];
      if(q.z!==p.z) {expect(q.x).toEqual(p.x);expect(floor.cross).toContain(p.x);}
      else expect(floor.racks.every(r=>Math.abs(p.z-r.z)>1.13)).toBe(true);
    }
    expect(segment(floor.gate,floor.gate,floor)).toHaveLength(2);
    expect(tour(floor,[]).distance).toBe(0);
    expect(tour(floor,[ids[0],ids[0]]).order).toHaveLength(1);
    expect(()=>tour(floor,floor.racks.slice(0,9).map(r=>r.id))).toThrow(RangeError);
  });
  it('UT03 replays from opening, without writing to the original snapshot',()=>{
    const s=sample();
    const stocks=[0,1,2,0].map(i=>replay(s.bins,s.unit,s.scenario.timeline,i)[0]);
    expect(stocks.map(b=>b.quantity)).toEqual([2,5,2,2]);
    expect(stocks.map(b=>b.used)).toEqual([4,10,4,4]);
    expect(s.bins[0].quantity).toBe(2);
  });
  it('UT04 uses remaining shelf life, including the final usable day',()=>{
    const days=[day(1,8,4,4),day(2,8,0,4)];
    expect(expiry(8,days,3,1,false)).toEqual({expired:4,sold:8,missing:0,left:0});
    expect(expiry(8,days,3,1,true)).toEqual({expired:0,sold:8,missing:0,left:4});
  });
  it('UT05 compares carrying, unmet demand and fixed fees with receipt limits',()=>{
    const choices=costs(sample(),plan,1,10,2);
    expect(choices.map(x=>x.qty)).toEqual([4,6,9,3,0]);
    expect(choices[0].total).toBe(5);
    expect(choices.find(x=>x.qty===9)?.accepted).toBe(8);
    expect(choices.at(-1)?.total).toBe(40);
  });
  it('UT06 one additional picker clears the queue when packing can keep up',()=>{
    expect(shift(100,100,1,60,150).remaining).toBe(240);
    expect(shift(100,100,2,60,150).remaining).toBe(0);
  });
  it('UT07 peak orders queue at packing and all orders are accounted for',()=>{
    const s=shift(100,300,4,100,100);
    expect([s.total,s.packed,s.remaining,s.max]).toEqual([1120,765,355,400]);
    expect(s.hours[3]).toMatchObject({waiting:0,packingQueue:400});
    expect(s.hours.every(h=>h.waiting>=0 && h.packingQueue>=0)).toBe(true);
  });
  it('UT08 a receipt outside the horizon brings no units',()=>{
    const s=sample();
    const delayed=costs(s,{...plan,delay:2},1,10,2);
    expect(delayed.every(v=>v.accepted===0 && v.missing===4)).toBe(true);
    expect(delayed[0].qty).toBe(0);
  });
  it('UT09 reserves same-day supplier space and preserves both warehouse balances',()=>{
    const s=sample();
    expect(transfer(s,1,30)).toMatchObject({spare:12,received:2,sent:2,sourceAfter:18,closing:4,diverted:0});
    expect(transfer(s,2,30)?.received).toBe(5);
    expect(transfer({...s,donor:null},1,10)).toBeNull();
    expect(transfer({...s,donor:{...s.donor!,minimum:20}},1,10)?.sent).toBe(0);
  });
  it('UT10 bounds loss and compares two inspection schedules',()=>{
    const bins=[bin('A'),bin('B',1),bin('C',4)];
    expect(audit(bins,'C',7,2)).toEqual({expected:4,counted:0,delta:4,cycle:2,priority:1});
    expect(audit(bins,'A',1,2)).toBeNull();
    expect(bins[2].quantity).toBe(4);
  });
});
