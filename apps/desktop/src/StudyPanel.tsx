import { useState, type ReactNode } from 'react';
import { Button } from './components/ui/button';
import { audit, costs, expiry, packing, shift, transfer, type Plan, type Slot, type Snapshot } from './lib/scenarios';
import { rackId, type tour } from './lib/warehouseRoute';

export const studies = [
  'Bố trí lô hàng', 'Đường lấy hàng', 'Dự báo thiếu hàng', 'Hạn dùng · FIFO và FEFO',
  'Chi phí nhập hàng', 'Điều phối nhân sự', 'Quá tải giờ cao điểm', 'Gián đoạn nguồn cung',
  'Điều chuyển giữa kho', 'Phát hiện thất thoát'
];
export const fmt=(v:number)=>v.toLocaleString('vi-VN',{maximumFractionDigits:2});
export function Grid({headers,rows}:{headers:string[];rows:ReactNode[][]}) {
  return <div className="sim-table"><table>
    <thead><tr>{headers.map(h=><th key={h}>{h}</th>)}</tr></thead>
    <tbody>{rows.map((row,i)=><tr key={i}>{row.map((item,j)=>
      <td key={j}>{typeof item==='number'?fmt(item):item}</td>)}</tr>)}</tbody>
  </table></div>;
}

type Props = {
  data:Snapshot; plan:Plan; study:number; focus:Slot; choose:(code:string)=>void;
  route:ReturnType<typeof tour>; picking:string[]; setPicking:(p:string[])=>void;
  run:(p:Plan)=>void; jump:(day:number)=>void;
};
const initial = {
  length:30, width:20, height:15, weight:1250, shelfX:100, shelfY:80, shelfZ:80, maxKg:50,
  oldLife:16, newLife:2, holding:150, lost:7500, fee:50000,
  orders:40, surge:250, workers:3, rate:15, pack:60, eta:3, send:50, loss:5, perDay:12
};

export default function StudyPanel({study,data,plan,focus,choose,route,picking,setPicking,run,jump}:Props) {
  const [a,setA]=useState(()=>({...initial,eta:Math.min(initial.eta,plan.days)}));
  const [target,setTarget]=useState('');
  const {scenario:s,baseline:b}=data;
  const field=(key:keyof typeof initial,label:string,min=1,max=10000)=>
    <label>{label}<input type="number" required step="1" min={min} max={max}
      defaultValue={a[key]} key={key}
      onBlur={e=>{e.target.value=String(a[key]);}}
      onChange={e=>{if(e.currentTarget.validity.valid)setA({...a,[key]:e.target.valueAsNumber});}}/></label>;
  const row=(name:string,value:ReactNode)=><div className="sim-pair"><span>{name}</span><strong>{value}</strong></div>;
  const dayAtRisk=s.timeline.find(day=>day.closing<data.minimum)?.day;
  const daysOfStock=s.timeline.find(day=>!day.closing)?.day;
  if(study===1) {
    const result=packing(data.bins,data.unit,plan.receipt,[a.length,a.width,a.height,a.weight],[a.shelfX,a.shelfY,a.shelfZ,a.maxKg]);
    return <>
      <p>Xếp thử {fmt(plan.receipt)} kiện vào các ô trống phù hợp ở ngày 0. Mỗi kiện ứng với một đơn vị hàng. Có thể xoay theo sáu hướng.</p>
      <div className="sim-fields">{field('length','Dài kiện (cm)')}{field('width','Rộng kiện (cm)')}
        {field('height','Cao kiện (cm)')}{field('weight','Khối lượng (g)',1,1000000)}
        {field('shelfX','Rộng ô (cm)')}{field('shelfY','Sâu ô (cm)')}{field('shelfZ','Cao ô (cm)')}{field('maxKg','Tải mỗi ô (kg)')}</div>
      {row('Hướng xếp (cm)',result.orientation.join(' × '))}
      {row('Giới hạn theo kích thước / tải',fmt(result.volume)+' / '+fmt(result.weight))}
      {row('Số ô dùng / phù hợp',result.placements.length+' / '+result.available)}
      {row('Kiện chưa có chỗ',fmt(result.left))}
      <Grid headers={['Ô đề xuất','Kiện']} rows={result.placements.map(p=>[
        <button className="sim-link" onClick={()=>{jump(0);choose(p.code);}}>{p.code}</button>,p.qty])}/>
    </>;
  }
  if(study===2) {
    const id=rackId(focus), added=picking.includes(id);
    return <>
      <p>Chọn ô trên bản đồ rồi thêm kệ vào tuyến. So sánh thứ tự bạn chọn với đường ngắn nhất từ cửa xuất và quay lại, đi theo lối giữa các kệ.</p>
      <div className="sim-actions">
        <Button size="sm" disabled={!added && picking.length>=8} onClick={()=>setPicking(added?picking.filter(k=>k!==id):[...picking,id])}>
          {added?'Bỏ kệ ':'Thêm kệ '}{id}</Button>
        <Button size="sm" variant="outline" onClick={()=>setPicking([])}>Xóa tuyến</Button>
      </div>
      {row('Số kệ trên tuyến',picking.length+' / 8')}
      <p>{picking.join(' → ') || 'Chưa chọn kệ.'}</p>
      {row('Theo thứ tự đã chọn',fmt(route.original)+' m')}
      {row('Tuyến ngắn nhất',fmt(route.distance)+' m')}
      {row('Rút ngắn',fmt(route.original-route.distance)+' m')}
      {!!picking.length && <div className="sim-result">Xuất → {route.order.map(r=>r.label).join(' → ')} → Xuất</div>}
      <p>Khoảng cách theo mặt bằng giả định. Mỗi điểm dừng là mặt trước của kệ.</p>
    </>;
  }
  if(study===3) return <>
    <div className={'sim-result'+(s.shortage?' warning':'')}>
      <b>{s.first_shortage?'Thiếu hàng từ ngày '+s.first_shortage:'Đủ đáp ứng trong kỳ'}</b>
      <p>{fmt(s.shortage)} đơn vị nhu cầu chưa được đáp ứng trong {plan.days} ngày.</p>
      {s.first_shortage && <button className="sim-link" onClick={()=>jump(s.first_shortage!)}>Xem ngày thiếu đầu tiên →</button>}
    </div>
    {row('Tồn tối thiểu',fmt(data.minimum))}
    {row('Dưới mức tối thiểu',data.opening<data.minimum?'Ngay đầu kỳ':dayAtRisk?'Ngày '+dayAtRisk:'Không có')}
    {row('Hết hàng cuối ngày',daysOfStock?'Ngày '+daysOfStock:'Không có')}
    {row('Xuất trung bình 28 ngày qua',fmt(data.out_28/28)+' / ngày')}
    <p>Dự báo theo nhu cầu giả định. Nhập trước, xuất sau trong ngày. Phần thiếu không chuyển sang ngày hôm sau.</p>
  </>;
  if(study===4) {
    const fifo=expiry(data.opening,s.timeline,a.oldLife,a.newLife,false);
    const fefo=expiry(data.opening,s.timeline,a.oldLife,a.newLife,true);
    return <>
      <p>FIFO xuất lô cũ trước. FEFO ưu tiên lô hết hạn sớm. Giả định toàn bộ tồn đầu kỳ là một lô và lô mới dùng được từ ngày nhận.</p>
      <div className="sim-fields">{field('oldLife','Lô cũ còn (ngày)')}{field('newLife','Hạn lô mới (ngày)')}</div>
      <Grid headers={['Cách xuất','Hết hạn','Đã xuất','Thiếu','Còn']} rows={[fifo,fefo].map((v,i)=>[i?'FEFO':'FIFO',v.expired,v.sold,v.missing,v.left])}/>
      <div className="sim-result">FEFO giúp giảm {fmt(fifo.expired-fefo.expired)} đơn vị hết hạn trong kỳ.</div>
      <p>Hạn dùng là giả định. Hàng được dùng hết ngày cuối của hạn.</p>
    </>;
  }
  if(study===5) {
    const choices=costs(data,plan,a.holding,a.lost,a.fee);
    return <>
      <p>So các lượng đặt cùng ngày giao. Tổng chi phí gồm lưu kho cuối mỗi ngày, thiếu hàng và phí đặt một lần. Chưa tính giá mua.</p>
      <div className="sim-fields">{field('holding','Lưu / đơn vị / ngày (đ)',0,1000000)}
        {field('lost','Thiếu / đơn vị (đ)',0,10000000)}{field('fee','Phí đặt (đ)',0,100000000)}</div>
      <div className="sim-result">Thấp nhất trong các phương án thử khi đặt <b>{fmt(choices[0].qty)}</b> đơn vị.</div>
      <Grid headers={['Đặt','Nhận','Thiếu','Chi phí (đ)']} rows={choices.map(v=>[v.qty,v.accepted,v.missing,v.total])}/>
    </>;
  }
  if(study===6 || study===7) {
    const forecast=(n:number)=>shift(a.orders,a.surge,n,a.rate,a.pack);
    const f=forecast(a.workers);
    const peak=f.hours.reduce((x,y)=>x.waiting+x.packingQueue>=y.waiting+y.packingQueue?x:y);
    return <>
      <p>Ca 8–16 giờ cho toàn kho. Tăng lượng đơn lúc 10–12 giờ để thử tải dịp Tết hoặc Flash Sale.</p>
      <div className="sim-fields">{field('orders','Đơn / giờ thường')}{field('surge','Cao điểm (%)',100,1000)}
        {field('workers','Người lấy hàng',1,200)}{field('rate','Đơn / người / giờ')}{field('pack','Đóng gói / giờ')}</div>
      {study===6 ? <>
        <Grid headers={['Người','Hoàn tất','Tồn ca','Lượt lấy dư']} rows={Array.from({length:5},(_,i)=>{
          const n=Math.max(1,a.workers-2)+i, r=forecast(n);
          return [n,r.packed,r.remaining,r.idle];
        })}/>
        <p>Lượt lấy dư là tổng công suất lấy hàng chưa sử dụng. Tăng người lấy không làm tăng năng suất đóng gói.</p>
      </> : <>
        <div className="sim-result">{f.max?'Chờ nhiều nhất sau khung '+peak.hour+'–'+(peak.hour+1)+' giờ, '+fmt(f.max)+' đơn. Nghẽn ở '+(peak.waiting===peak.packingQueue?'cả hai khâu':peak.waiting>peak.packingQueue?'khâu lấy hàng':'khâu đóng gói')+'.':'Không có đơn chờ cuối mỗi giờ.'}</div>
        <Grid headers={['Giờ','Đơn đến','Chờ lấy','Chờ gói','Xong']} rows={f.hours.map(h=>[h.hour+'h',h.incoming,h.waiting,h.packingQueue,h.done])}/>
      </>}
      {row('Hoàn tất / tổng đơn',fmt(f.packed)+' / '+fmt(f.total))}
    </>;
  }
  if(study===8) {
    const stop={...plan,delay:90};
    return <>
      <p>Đổi số ngày trễ trong kế hoạch hoặc giả định nhà cung cấp ngừng giao suốt kỳ.</p>
      <div className="sim-actions">
        <Button size="sm" variant="outline" onClick={()=>run({...plan,delay:0})}>Giao đúng hẹn</Button>
        <Button size="sm" onClick={()=>run(stop)}>Dừng giao trong kỳ</Button>
      </div>
      {row('Ngày nhận dự kiến',!plan.receipt?'Không đặt hàng':s.pending?'Ngoài kỳ':'Ngày '+(plan.receipt_day+plan.delay))}
      {row('Đang chờ giao',fmt(s.pending))}
      {row('Đáp ứng trọn vẹn',(s.first_shortage ? s.first_shortage-1 : plan.days)+' ngày đầu')}
      {row('Thiếu so với kế hoạch gốc',fmt(s.shortage-b.shortage))}
      <p>Kế hoạch gốc giao đúng hạn ở mức nhu cầu 100%. Đặt nhu cầu thử ở 100% nếu chỉ muốn so tác động của việc giao trễ.</p>
    </>;
  }
  if(study===9) {
    const moved=transfer(data,a.eta,a.send);
    if(!moved || !data.donor) return <p>Cần quyền xem hai kho đang hoạt động để thử điều chuyển. Hãy chọn kho nhận ở đầu trang.</p>;
    return <>
      <p>Từ {data.donor.name} đến kho đang xem. Giữ lại ít nhất {fmt(data.donor.minimum)} đơn vị ở kho gửi. Chưa tính các đơn xuất khác tại nguồn.</p>
      <div className="sim-fields">{field('eta','Ngày đến',1,plan.days)}{field('send','Lượng muốn chuyển',0,1000000)}</div>
      {row('Có thể lấy từ nguồn',fmt(moved.spare))}
      {row('Chuyển được',fmt(moved.received))}
      {row('Tồn nguồn sau chuyển',fmt(moved.sourceAfter))}
      {row('Thiếu trước → sau',fmt(s.shortage)+' → '+fmt(moved.shortage))}
      {row('Tồn cuối kho nhận',fmt(moved.closing))}
      {row('Lô nhập sau không còn chỗ',fmt(moved.diverted))}
      <p>Ưu tiên lô nhà cung cấp đến cùng ngày. Hàng không xếp được sẽ ở lại kho gửi.</p>
    </>;
  }
  const options=data.bins.filter(x=>x.active && x.quantity);
  const spot=options.find(x=>x.code===target) ?? options[0];
  if(!spot) return <p>Không có tồn đầu kỳ của mã này trong ô đang hoạt động để thử sai lệch.</p>;
  const check=audit(data.bins,spot.code,a.loss,a.perDay)!;
  return <>
    <p>Giả định một ô bị mất hàng ở ngày 0. So kiểm kê theo thứ tự mã ô với ưu tiên ô chứa nhiều {data.sku} trước.</p>
    <label>Ô có sai lệch<select value={spot.code} onChange={e=>{setTarget(e.target.value);jump(0);choose(e.target.value);}}>
      {options.map(x=><option key={x.code}>{x.code}</option>)}</select></label>
    <div className="sim-fields">{field('loss','Lượng mất giả định')}{field('perDay','Số ô đếm / ngày')}</div>
    {row('Trên sổ → đếm được',fmt(check.expected)+' → '+fmt(check.counted))}
    {row('Chênh lệch giới hạn theo tồn',fmt(check.delta))}
    <Grid headers={['Cách kiểm kê','Phát hiện']} rows={[[ 'Tuần tự','Ngày '+check.cycle],['Ưu tiên theo lượng','Ngày '+check.priority]]}/>
  </>;
}
