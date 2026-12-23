import { api, type PageResult, type Row } from '../api';
import { layout, type MapBin, type Occupancy } from './warehouseRoute';

export const states: Record<Occupancy,string> = {
  PARTIAL:'Đang chứa', NEAR_FULL:'Gần đầy', FULL:'Đầy', EMPTY:'Trống', INACTIVE:'Ngừng'
};
export type Location = MapBin & {id:string; warehouse:string; occupancy:Occupancy};
export type Zone = {id:string; label:string; locations:number; occupied:number; used_capacity:string; maximum_capacity:string};
const changed = 'Dữ liệu vị trí chưa đồng nhất. Bấm Làm mới để đọc lại toàn kho.';

function location(row:Row, warehouse:string):Location {
  const {id,code,zone_code:zone,aisle_number:aisle,rack_number:rack,tier,bin,effective_active:active}=row;
  const occupancy=row.occupancy_state;
  const used=Number(row.used_capacity), capacity=Number(row.maximum_capacity);
  if (row.warehouse_id!==warehouse || typeof id!=='string' || !id || typeof code!=='string' || !code ||
      typeof zone!=='string' || !zone || typeof active!=='boolean' ||
      typeof occupancy!=='string' || !Object.hasOwn(states,occupancy) ||
      ![aisle,rack,tier,bin].every(x=>typeof x==='number' && Number.isInteger(x) && x>=1 && x<=99) ||
      row.used_capacity==null || row.maximum_capacity==null || !Number.isSafeInteger(used) ||
      !Number.isSafeInteger(capacity) || used<0 || used>capacity) throw new Error(changed);
  return {id,code,zone,warehouse,occupancy:occupancy as Occupancy,active,used,capacity,
    aisle:Number(aisle),rack:Number(rack),tier:Number(tier),bin:Number(bin)};
}

// Don't publish a partial page or combine different warehouse layouts during a refresh.
export function assembleFloor(warehouse:string, rows:Row[], groups:Zone[]) {
  const bins=rows.map(row=>location(row,warehouse));
  if (new Set(bins.map(b=>b.code)).size!==bins.length || new Set(bins.map(b=>b.id)).size!==bins.length)
    throw new Error(changed);
  const floor=layout(bins);
  if (floor.zones.length!==groups.length) throw new Error(changed);
  const zones=floor.zones.map(code=>{
    const group=groups.find(g=>g.label.startsWith(code+' · '));
    const racks=floor.racks.filter(r=>r.slots[0].zone===code);
    const cells=racks.flatMap(r=>r.slots);
    const used=cells.reduce((n,b)=>n+b.used,0);
    const capacity=cells.reduce((n,b)=>n+b.capacity,0);
    if (!group || group.locations!==cells.length || group.occupied!==cells.filter(b=>b.used>0).length ||
        used!==Number(group.used_capacity) || capacity!==Number(group.maximum_capacity)) throw new Error(changed);
    const aisles=[...new Set(racks.map(r=>r.slots[0].aisle))].map(number=>({
      number, racks:racks.filter(r=>r.slots[0].aisle===number)
    }));
    return {code,name:group.label.slice((code+' · ').length),used,capacity,aisles};
  });
  return {bins,floor,zones};
}
export type Plan = ReturnType<typeof assembleFloor>;

export async function loadFloor(warehouse:string,signal:AbortSignal) {
  const query=new URLSearchParams({warehouse_id:warehouse});
  const rows:Row[]=[];
  let count:number|undefined;
  for(let page=1;count===undefined || rows.length<count;page++){
    const result=await api<PageResult>('/storage/locations?'+query+'&page_size=100&page='+page,'GET',undefined,signal);
    count??=result.total;
    if (!Number.isSafeInteger(count) || count<0 || result.page!==page || count!==result.total ||
        result.items.length!==Math.min(100,count-rows.length)) throw new Error(changed);
    rows.push(...result.items);
  }
  const groups=await api<{children:Zone[]}>('/storage/layout?'+query,'GET',undefined,signal);
  return assembleFloor(warehouse,rows,groups.children);
}

export async function readContents(bin:Location,signal:AbortSignal) {
  const detail=await api<Row>('/storage/locations/'+encodeURIComponent(bin.id),'GET',undefined,signal);
  if (detail.warehouse_id!==bin.warehouse || detail.id!==bin.id || detail.code!==bin.code ||
      detail.occupancy_state!==bin.occupancy || Number(detail.used_capacity)!==bin.used ||
      Number(detail.maximum_capacity)!==bin.capacity || !Array.isArray(detail.inventory)) throw new Error(changed);
  return detail.inventory as {sku:string;name:string;quantity:number}[];
}
