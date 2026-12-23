import { useEffect, useRef, useState } from 'react';
import { api, consumerWeb, type Actor, type PageResult } from './api';
import { Button } from './components/ui/button';
import { qty } from './lib/utils';

type Allocation = { location_id: string; code: string; quantity: number };
type Item = { id: string; sku: string; name: string; quantity: number; allocations: Allocation[] };
type Document = { id: string; warehouse_id: string; kind: 'IN' | 'OUT'; status: string; created_by: string; ready: boolean; items: Item[] };
export default function StorageAllocation({ id, actor, close }: { id: string; actor: Actor; close: () => void }) {
  const [doc, setDoc] = useState<Document | null>(null), [items, setItems] = useState<Item[]>([]), [error, setError] = useState(''), [busy, setBusy] = useState(false), [confirm, setConfirm] = useState(false);
  const active = useRef(true), inFlight = useRef(false);
  useEffect(() => { active.current = true; const cancellation = new AbortController(); api<Document>(`/transactions/${id}/allocations`, 'GET', undefined, cancellation.signal).then(d => { if (active.current) { setDoc(d); setItems(d.items); } }).catch(e => { if (active.current) setError(e.message); }); return () => { active.current = false; cancellation.abort(); }; }, [id, actor.id]);
  const editable = (!consumerWeb || actor.role === 'STAFF') && doc?.ready && ['DRAFT', 'PENDING'].includes(doc.status) && (actor.role !== 'STAFF' || doc.created_by === actor.id);
  async function propose(item: Item) {
    if (!doc || inFlight.current) return; inFlight.current = true; setBusy(true); setError('');
    try {
      const q = new URLSearchParams({ warehouse_id: doc.warehouse_id, kind: doc.kind, sku: item.sku, quantity: String(item.quantity) });
      const result = await api<{ can_fulfill: boolean; shortfall: number; allocations: Allocation[] }>(`/storage/recommendations?${q}`);
      if (!active.current) return;
      if (!result.can_fulfill) throw new Error(`Chưa đủ tồn hoặc sức chứa; còn thiếu ${qty(result.shortfall)}. Chưa thay đổi phân bổ.`);
      setItems(current => current.map(i => i.id === item.id ? { ...i, allocations: result.allocations } : i));
    } catch (e) { if (active.current) setError(e instanceof Error ? e.message : String(e)); } finally { inFlight.current = false; if (active.current) setBusy(false); }
  }
  async function save() {
    if (!doc || !editable || inFlight.current) return; inFlight.current = true; setBusy(true); setError('');
    try {
      const resolved: { item_id: string; allocations: { location_id: string; quantity: number }[] }[] = [];
      for (const item of items) {
        const allocations = [];
        for (const a of item.allocations) {
          if (!Number.isSafeInteger(a.quantity) || a.quantity <= 0 || !a.code.trim()) throw new Error('Điền đúng mã ô và số lượng nguyên dương.');
          const q = new URLSearchParams({ warehouse_id: doc.warehouse_id, search: a.code.trim(), page_size: '100' });
          const response = await api<PageResult>(`/storage/locations?${q}`); if (!active.current) return;
          const location = response.items.find(row => row.code === a.code.trim());
          if (!location || location.active === false) throw new Error(`Không tìm được ô hoạt động ${a.code} trong kho của phiếu.`);
          allocations.push({ location_id: String(location.id), quantity: a.quantity });
        }
        resolved.push({ item_id: item.id, allocations });
      }
      if (!active.current) return;
      await api(`/transactions/${id}/allocations`, 'PUT', { items: resolved });
      if (active.current) close();
    } catch (e) { if (active.current) setError(e instanceof Error ? e.message : String(e)); } finally { inFlight.current = false; if (active.current) { setBusy(false); setConfirm(false); } }
  }
  return <div className="modal-backdrop"><section className="dialog storage-dialog" role="dialog" aria-modal="true" aria-label="Phân bổ vị trí cho phiếu"><div className="section-actions"><h2>Phân bổ vị trí cho phiếu</h2><Button variant="ghost" disabled={busy} onClick={close}>Đóng</Button></div>{error && <p className="error" role="alert">{error}</p>}{doc && <><p className="muted">Phân bổ là kế hoạch, chưa giữ chỗ. Tồn và sức chứa được kiểm tra lại khi duyệt phiếu.</p>{!doc.ready && <p>Kho chưa hoàn tất thiết lập vị trí. Phiếu và dữ liệu hiện tại được giữ nguyên.</p>}{items.map(item => <fieldset key={item.id} disabled={!editable || busy}><legend>{item.sku} · {item.name} · Cần {qty(item.quantity)}</legend><div className="storage-allocations">{item.allocations.map((a, index) => <div key={index}><label>Mã ô<input value={a.code} onChange={e => setItems(current => current.map(i => i.id === item.id ? { ...i, allocations: i.allocations.map((v, n) => n === index ? { ...v, code: e.target.value, location_id: '' } : v) } : i))} /></label><label>Số lượng<input type="number" min="1" max="1000000000" step="1" value={a.quantity || ''} onChange={e => setItems(current => current.map(i => i.id === item.id ? { ...i, allocations: i.allocations.map((v, n) => n === index ? { ...v, quantity: Number(e.target.value) } : v) } : i))} /></label><Button variant="ghost" onClick={() => setItems(current => current.map(i => i.id === item.id ? { ...i, allocations: i.allocations.filter((_, n) => n !== index) } : i))}>Bỏ ô</Button></div>)}</div>{editable && <div className="storage-toolbar"><Button size="sm" variant="outline" onClick={() => void propose(item)}>Điền đề xuất cho {item.sku}</Button><Button size="sm" variant="ghost" onClick={() => setItems(current => current.map(i => i.id === item.id ? { ...i, allocations: [...i.allocations, { location_id: '', code: '', quantity: 1 }] } : i))}>Thêm ô</Button><span>Đã phân bổ {qty(item.allocations.reduce((sum, a) => sum + a.quantity, 0))} / {qty(item.quantity)}</span></div>}</fieldset>)}{editable && (confirm ? <div className="storage-confirm"><p>Xác nhận lưu phân bổ cho toàn bộ các dòng? Thao tác này chưa duyệt phiếu.</p><Button disabled={busy} onClick={() => void save()}>Xác nhận lưu phân bổ</Button><Button variant="ghost" disabled={busy} onClick={() => setConfirm(false)}>Quay lại</Button></div> : <Button disabled={busy} onClick={() => setConfirm(true)}>Kiểm tra và lưu phân bổ</Button>)}</>}</section></div>;
}
