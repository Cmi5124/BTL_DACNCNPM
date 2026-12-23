import {describe,expect,it} from 'vitest';
import {forecast,historyWindow,priorities,replenishment,spaceFor} from './operations';
import type {Slot} from './scenarios';

describe('warehouse advice',()=>{
  it('reserves room for pending documents without double ordering',()=>{
    expect(replenishment(50,100,20)).toEqual({remaining:30,receive:30,noRoom:0});
    expect(replenishment(50,35,20)).toEqual({remaining:30,receive:15,noRoom:15});
    expect(replenishment(50,50,50).receive).toBe(0);
    expect(replenishment(50,50,60)).toEqual({remaining:0,receive:0,noRoom:10});
    expect(()=>replenishment(50,50,-1)).toThrow();
  });
  it('uses complete business days across the year boundary',()=>{
    expect(historyWindow(new Date('2026-12-31T17:00:00Z'))).toEqual({start:'2026-12-04',end:'2026-12-31'});
  });
  it('does not treat equality as a low position or invent demand',()=>{
    expect(forecast(58,58,105,130,0)).toMatchObject({need:0,risk:undefined});
    expect(forecast(55,58,105,130,0)).toMatchObject({need:50,risk:0});
  });
  it('rounds cumulatively and detects an unmet demand even at zero minimum',()=>{
    expect(forecast(0,0,1,5,1)).toMatchObject({risk:14,shortage:1,need:1});
    expect(forecast(91,58,105,130,79)).toMatchObject({risk:12,remaining:51,need:14});
    expect(forecast(55,58,105,130,86)).toMatchObject({risk:0,remaining:12,need:50});
  });
  it('caps the suggestion and rejects invalid thresholds',()=>{
    expect(forecast(8,4,10,12,500).need).toBe(4);
    expect(()=>forecast(8,4,10,9,0)).toThrow();
    expect(()=>forecast(8,4,10,15,-1)).toThrow();
  });
  it('keeps active items and movements for one warehouse, low stock first',()=>{
    const row={warehouse_id:'W',product_id:'B',active:true,minimum_stock:4,target_stock:6,maximum_stock:8,quantity:5};
    expect(priorities({inventory:[row,{...row,product_id:'A',quantity:3},{...row,active:false},{...row,warehouse_id:'Z'}],
      product_report:[{...row,warehouse_id:'Z',outbound:100}]},'W').map(r=>[r.id,r.out])).toEqual([['A',0],['B',0]]);
  });
  it('rounds space down separately per compatible active bin',()=>{
    const b={active:true,compatible:true,quantity:0,capacity:9,used:4,code:'A'} as Slot;
    expect(spaceFor([b,{...b,code:'B'},{...b,active:false},{...b,compatible:false}],3).capacity).toBe(2);
    expect(()=>spaceFor([],0)).toThrow();
  });
});
