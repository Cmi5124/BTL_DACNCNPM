import type {Analytics} from '../api';
import {vietnamDateTime} from './dates';
import type {Slot} from './scenarios';

export function historyWindow(now = new Date()) {
  const previous=(days:number)=>vietnamDateTime(new Date(now.getTime()-days*86400000)).slice(0,10);
  return {start:previous(28),end:previous(1)};
}

// Round cumulative demand once per horizon so slow movers are not rounded down every day.
export function forecast(stock:number,minimum:number,target:number,maximum:number,out:number) {
  if (![stock,minimum,target,maximum,out].every(x=>Number.isSafeInteger(x)&&x>=0)
      || minimum>target || target>maximum) throw new Error('Kiểm tra lại số tồn và các ngưỡng của mặt hàng.');
  const demand=(day:number)=>Math.round(out*day/28);
  const risk=Array.from({length:15},(_,day)=>day).find(day=>stock-demand(day)<minimum);
  const shortage=Math.max(0,demand(14)-stock);
  const need=risk===undefined?0:Math.max(0,Math.min(maximum,Math.max(target,minimum+demand(14)))-stock);
  return {stock,minimum,out,need,risk,shortage,remaining:Math.max(0,stock-demand(14))};
}

export function priorities(data:Pick<Analytics,'inventory'|'product_report'>,warehouse:string) {
  const sales=new Map(data.product_report.filter(r=>r.warehouse_id===warehouse).map(r=>[r.product_id,Number(r.outbound)]));
  return data.inventory.filter(r=>r.warehouse_id===warehouse && r.active).map(r=>({
    id:String(r.product_id),sku:String(r.sku),name:String(r.name),price:String(r.purchase_price),
    ...forecast(Number(r.quantity),Number(r.minimum_stock),Number(r.target_stock),Number(r.maximum_stock),sales.get(r.product_id)??0)
  })).sort((a,b)=>(a.risk??99)-(b.risk??99)||b.shortage-a.shortage||b.need-a.need||a.sku.localeCompare(b.sku));
}

// Pending receipts are not on hand. Allow for them before proposing a second receipt.
export function replenishment(need:number,capacity:number,pending:number) {
  if (![need,capacity,pending].every(n=>Number.isSafeInteger(n)&&n>=0)) throw new Error('Số liệu nhập kho không hợp lệ.');
  const remaining=Math.max(0,need-pending);
  const receive=Math.min(remaining,Math.max(0,capacity-pending));
  return {remaining,receive,noRoom:Math.max(0,Math.max(need,pending)-capacity)};
}

export function spaceFor(bins:Slot[],unit:number) {
  if (!Number.isSafeInteger(unit)||unit<=0) throw new Error('Thiếu định mức sức chứa.');
  const options=bins.filter(b=>b.active && b.compatible)
    .map(b=>({code:b.code,quantity:Math.floor((b.capacity-b.used)/unit),existing:b.quantity>0}))
    .filter(b=>b.quantity>0)
    .sort((a,b)=>Number(b.existing)-Number(a.existing)||b.quantity-a.quantity||a.code.localeCompare(b.code));
  return {options,capacity:options.reduce((sum,b)=>sum+b.quantity,0)};
}
