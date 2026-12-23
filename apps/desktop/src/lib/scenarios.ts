export type Slot = {
  code: string; zone: string; zone_name: string; aisle: number; rack: number; tier: number; bin: number;
  active: boolean; compatible: boolean; capacity: number; used: number; quantity: number; priority: number;
  others: {sku: string; name: string; quantity: number}[];
};
export type Plan = {
  days: number; daily_out: number; receipt: number; receipt_day: number; delay: number; demand_pct: number;
};
export type Day = {
  day: number; opening: number; inbound: number; rejected: number; demand: number; outbound: number;
  shortage: number; closing: number; changes: { index: number; delta: number }[];
};
export type Outcome = {
  inbound: number; outbound: number; shortage: number; rejected: number; pending: number;
  first_shortage: number | null; closing: number; timeline: Day[];
};
export type Snapshot = {
  warehouse_id: string; as_of: string; sku: string; name: string; opening: number; unit: number;
  minimum: number; threshold: number; bins: Slot[]; baseline: Outcome; scenario: Outcome; out_28: number;
  pending_inbound?: {documents:number;quantity:number;first_code:string|null};
  donor: { id: string; name: string; quantity: number; minimum: number } | null;
};

export function replay(input: Slot[], unit: number, days: Day[], cursor: number) {
  const slots = input.map(b => ({...b}));
  for (const day of days.slice(0, cursor)) for (const { index, delta } of day.changes) {
    slots[index].quantity += delta;
    slots[index].used += delta * unit;
  }
  return slots;
}

// A block of identically oriented cartons in an otherwise empty bin. Try all six rotations.
export function packing(slots: Slot[], unit: number, count: number, item: number[], shelf: number[]) {
  const [x,y,z,grams] = item, [width,depth,height,kg] = shelf;
  const orientations = [[x,y,z],[x,z,y],[y,x,z],[y,z,x],[z,x,y],[z,y,x]];
  const fits = orientations.map(([a,b,c]) => Math.floor(width/a)*Math.floor(depth/b)*Math.floor(height/c));
  const volume = Math.max(...fits), weight = Math.floor(kg*1000/grams);
  const candidates = slots.filter(b => b.active && b.compatible && b.used === 0)
    .map(b => ({code:b.code, max:Math.min(volume,weight,Math.floor(b.capacity/unit))}))
    .sort((a,b) => b.max-a.max || a.code.localeCompare(b.code));
  const placements: {code:string; qty:number}[] = [];
  let left = count;
  for (const b of candidates) {
    const qty = Math.min(left,b.max);
    if (qty > 0) placements.push({code:b.code,qty});
    left -= qty;
    if (!left) break;
  }
  return {volume, weight, orientation:orientations[fits.indexOf(volume)], left, placements, available:candidates.length};
}

// Each lot is usable through its last valid day. Expiration is applied before picking.
export function expiry(opening:number, days:Day[], oldLife:number, newLife:number, fefo:boolean) {
  const lots = [{remaining:opening, last:oldLife}];
  let expired=0, sold=0, missing=0;
  for (const d of days) {
    if (d.inbound) lots.push({remaining:d.inbound, last:d.day+newLife-1});
    if (fefo) lots.sort((a,b)=>a.last-b.last);
    let need=d.demand;
    for (const lot of lots) {
      if (lot.last<d.day) { expired+=lot.remaining; lot.remaining=0; }
      const take=Math.min(need,lot.remaining);
      need-=take; sold+=take; lot.remaining-=take;
    }
    missing+=need;
  }
  return {expired,sold,missing,left:opening+days.reduce((s,d)=>s+d.inbound,0)-sold-expired};
}

export function roomAtStart(data:Snapshot, day:number) {
  const slots=replay(data.bins,data.unit,data.scenario.timeline,day-1);
  return slots.reduce((sum,b)=>sum+(b.active && b.compatible ? Math.floor((b.capacity-b.used)/data.unit) : 0),0);
}

// Compare alternative single receipts using the same demand sequence and space at arrival.
export function costs(data:Snapshot, plan:Plan, holding:number, lost:number, fee:number) {
  const date=plan.receipt_day+plan.delay;
  const space=date<=plan.days?roomAtStart(data,date):0;
  const demand=data.scenario.timeline.reduce((n,d)=>n+d.demand,0);
  const choices=[0,Math.ceil(plan.receipt/2),plan.receipt,Math.ceil(plan.receipt*1.5),Math.max(0,demand-data.opening)];
  return [...new Set(choices)].map(qty=>{
    const accepted=Math.min(space,qty);
    let stock=data.opening, missing=0, carry=0;
    for (const d of data.scenario.timeline) {
      if (d.day===date) stock+=accepted;
      missing+=Math.max(0,d.demand-stock);
      stock=Math.max(stock-d.demand,0);
      carry+=stock*holding;
    }
    return {qty,accepted,missing,stock,carry,total:carry+lost*missing+(qty?fee:0)};
  }).sort((a,b)=>a.total-b.total || a.qty-b.qty);
}

// A shift has two serial queues. New arrivals and carry-over compete for the same workers.
export function shift(orders:number, surge:number, workers:number, picks:number, packingRate:number) {
  let waiting=0, packingQueue=0, max=0, total=0, packed=0, idle=0;
  const hours = [65,100,surge,surge,80,105,110,60].map((pct,i)=>{
    const incoming = Math.round(orders*pct/100);
    total+=incoming; waiting+=incoming;
    const picked=Math.min(waiting,workers*picks);
    idle+=workers*picks-picked;
    waiting-=picked; packingQueue+=picked;
    const done=Math.min(packingQueue,packingRate);
    packingQueue-=done; packed+=done;
    max=Math.max(max,waiting+packingQueue);
    return {hour:i+8,incoming,picked,done,waiting,packingQueue};
  });
  return {hours,max,total,packed,idle,remaining:total-packed};
}

export function transfer(data:Snapshot, eta:number, requested:number) {
  if (!data.donor) return null;
  const spare=Math.max(0,data.donor.quantity-data.donor.minimum);
  const offered=Math.min(requested,spare);
  let stock=data.opening, shortage=0, received=0, diverted=0;
  for (const day of data.scenario.timeline) {
    // Reserve space for the scheduled supplier receipt on the same day.
    const free=day.day===eta || day.inbound ? Math.max(0,roomAtStart(data,day.day) - (stock-day.opening)) : 0;
    const supplier=Math.min(free,day.inbound);
    diverted+=day.inbound-supplier;
    if(day.day===eta) received=Math.min(offered,free-supplier);
    stock+=supplier+(day.day===eta?received:0);
    shortage+=Math.max(0,day.demand-stock);
    stock=Math.max(0,stock-day.demand);
  }
  return {spare,sent:received,received,shortage,closing:stock,diverted,sourceAfter:data.donor.quantity-received};
}

export function audit(slots:Slot[], code:string, loss:number, perDay:number) {
  const active=slots.filter(s=>s.active);
  const target=active.find(s=>s.code===code);
  if (!target || !target.quantity) return null;
  const priority=[...active].sort((a,b)=>b.quantity-a.quantity||a.code.localeCompare(b.code));
  const discovery=(queue:Slot[])=>Math.floor(queue.indexOf(target)/perDay)+1;
  const delta=Math.min(target.quantity,loss);
  return {expected:target.quantity,counted:target.quantity-delta,delta,cycle:discovery(active),priority:discovery(priority)};
}
