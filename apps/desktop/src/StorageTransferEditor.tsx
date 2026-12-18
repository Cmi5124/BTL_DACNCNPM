import { useEffect, useRef, useState, type FormEvent } from 'react';
import { api, type PageResult, type Row } from './api';
import { Button } from './components/ui/button';
import { display } from './lib/utils';

type Line = { product_id: string; source_code: string; destination_code: string; quantity: string };
export type TransferBody = { warehouse_id: string; notes: string; items: { product_id: string; source_location_id: string; destination_location_id: string; quantity: number }[] };
export default function StorageTransferEditor({ warehouse, products, preset, close, preview }: { warehouse: string; products: Row[]; preset: Row; close: () => void; preview: (body: TransferBody, id?: string) => void }) {
  const initial = Array.isArray(preset.items) ? preset.items as Row[] : [preset];
  const [lines, setLines] = useState<Line[]>(initial.map(i => ({ product_id: String(i.product_id || ''), source_code: String(i.source_code || ''), destination_code: String(i.destination_code || ''), quantity: String(i.quantity || i.available || 1) })));
  const [notes, setNotes] = useState(String(preset.notes || '')), [error, setError] = useState(''), [busy, setBusy] = useState(false);
  const active = useRef(true), running = useRef(false);
  useEffect(() => { active.current = true; return () => { active.current = false; }; }, []);
  function update(index: number, field: keyof Line, value: string) { setLines(current => current.map((line, i) => i === index ? { ...line, [field]: value } : line)); }
  async function submit(event: FormEvent) {
    event.preventDefault(); if (running.current) return; running.current = true; setBusy(true); setError('');
    try {
      const cache = new Map<string, string>(); const items: TransferBody['items'] = [];
      async function resolve(code: string) {
        const cached = cache.get(code); if (cached) return cached;
        const query = new URLSearchParams({ warehouse_id: warehouse, search: code, page_size: '100' });
        const response = await api<PageResult>(`/storage/locations?${query}`);
        if (!active.current) throw new Error('Đã đóng form.');
        const found = response.items.find(item => item.code === code && item.effective_active !== false && item.active !== false);
        if (!found) throw new Error(`Không có ô hoạt động ${code} trong kho hiện tại.`);
        cache.set(code, String(found.id)); return String(found.id);
      }
      for (const line of lines) {
        const quantity = Number(line.quantity); if (!line.product_id || !Number.isSafeInteger(quantity) || quantity < 1 || quantity > 1_000_000_000) throw new Error('Chọn mã hàng và số lượng nguyên dương.');
        const source = await resolve(line.source_code.trim()); if (!active.current) return;
        const destination = await resolve(line.destination_code.trim()); if (!active.current) return;
        if (source === destination) throw new Error('Ô nguồn và ô đích phải khác nhau.');
        items.push({ product_id: line.product_id, source_location_id: source, destination_location_id: destination, quantity });
      }
      if (active.current) preview({ warehouse_id: warehouse, notes, items }, preset.id ? String(preset.id) : undefined);
    } catch (e) { if (active.current) setError(e instanceof Error ? e.message : String(e)); } finally { running.current = false; if (active.current) setBusy(false); }
  }
  return <div className="modal-backdrop"><section className="dialog storage-dialog" role="dialog" aria-modal="true" aria-label={preset.id ? 'Sửa phiếu di chuyển nháp' : 'Lập phiếu di chuyển'}><h2>{preset.id ? 'Sửa phiếu di chuyển nháp' : 'Lập phiếu di chuyển'}</h2><p className="muted small">Mã ô đầy đủ lấy từ sơ đồ hoặc danh sách ô. Chỉ di chuyển trong cùng kho. Sức chứa và tồn được kiểm tra lại khi duyệt.</p>{error && <p role="alert" className="error">{error}</p>}<form className="edit-form" onSubmit={submit}><fieldset disabled={busy}>{lines.map((line, index) => <div className="storage-transfer-line" key={index}><label>Mã hàng dòng {index + 1}<select required value={line.product_id} onChange={e => update(index, 'product_id', e.target.value)}><option value="">Chọn mã hàng</option>{products.filter(p => p.active).map(p => <option key={String(p.id)} value={String(p.id)}>{display(p.sku)} · {display(p.name)}</option>)}</select></label><label>Ô nguồn dòng {index + 1}<input required value={line.source_code} maxLength={120} onChange={e => update(index, 'source_code', e.target.value)} /></label><label>Ô đích dòng {index + 1}<input required value={line.destination_code} maxLength={120} onChange={e => update(index, 'destination_code', e.target.value)} /></label><label>Số lượng dòng {index + 1}<input type="number" min={1} max="1000000000" step={1} required value={line.quantity} onChange={e => update(index, 'quantity', e.target.value)} /></label><Button type="button" variant="ghost" disabled={lines.length === 1} onClick={() => setLines(current => current.filter((_, i) => i !== index))}>Bỏ dòng {index + 1}</Button></div>)}<Button type="button" variant="outline" disabled={lines.length >= 100} onClick={() => setLines(current => [...current, { product_id: '', source_code: '', destination_code: '', quantity: '1' }])}>Thêm dòng di chuyển</Button><label>Ghi chú<input value={notes} maxLength={2000} onChange={e => setNotes(e.target.value)} /></label></fieldset><Button disabled={busy}>Xem trước phiếu</Button><Button type="button" variant="ghost" disabled={busy} onClick={close}>Đóng phiếu di chuyển</Button></form></section></div>;
}
