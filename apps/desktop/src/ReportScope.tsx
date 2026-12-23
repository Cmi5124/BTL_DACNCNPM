import { useState, type FormEvent } from 'react';
import { Check, Warehouse, LayoutGrid, UserRound } from 'lucide-react';
import { type Actor, type Row, api } from './api';
import { Button } from './components/ui/button';
import { startGoogle } from './WebLogin';
import './reportScope.css';

const roles = { STAFF: 'Nhân viên', MANAGER: 'Quản lý khu vực', ADMIN: 'Quản trị viên' };

export function scopeTitle(view: string, actor: Actor, warehouses: Row[], selected: string, fallback: string) {
  if (view !== 'dashboard' && view !== 'reports') return fallback;
  if (actor.role === 'STAFF') return view === 'reports' ? 'Báo cáo nhập – xuất của tôi' : fallback;
  const current = warehouses.find(row => row.id === selected);
  const region = current?.name || (actor.role === 'ADMIN' ? 'Toàn hệ thống' : 'Khu vực phụ trách');
  return (view === 'dashboard' ? 'Tổng quan' : 'Báo cáo nhập – xuất') + ' · ' + String(region);
}

export function RegionTabs({ warehouses, selected, dashboard, onChange }: {
  warehouses: Row[]; selected: string; dashboard: boolean; onChange: (id: string) => void;
}) {
  return <div className="region-tabs" role="group" aria-label={dashboard ? 'Tổng quan theo khu vực' : 'Báo cáo theo khu vực'}>
    {[{ id: '', name: 'Toàn hệ thống' }, ...warehouses].map(row => {
      const id = String(row.id);
      const Icon = id ? Warehouse : LayoutGrid;
      return <button type="button" aria-pressed={selected === id} key={id} onClick={() => onChange(id)}>
        <Icon size={17}/>{String(row.name)}{selected === id && <Check size={15}/>}
      </button>;
    })}
  </div>;
}

export function MyProfile({ actor, warehouses, onSaved }: {
  actor: Actor; warehouses: Row[]; onSaved: (name: string) => void;
}) {
  const [name, setName] = useState(actor.display_name);
  const [status, setStatus] = useState('');
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const assigned = warehouses.filter(w => actor.warehouse_ids.includes(String(w.id)));
  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (busy || !name.trim()) return;
    setBusy(true); setError(''); setStatus('');
    try {
      const result = await api<{ display_name: string }>('/auth/me', 'PUT', { display_name: name.trim() });
      setName(result.display_name);
      onSaved(result.display_name);
      setStatus('Đã cập nhật tên hiển thị.');
    } catch (e) { setError(e instanceof Error ? e.message : 'Chưa lưu được thay đổi.'); }
    finally { setBusy(false); }
  }
  async function resetPassword() {
    setBusy(true); setStatus(''); setError('');
    try { await startGoogle(true); }
    catch (e) { setError(e instanceof Error ? e.message : 'Chưa thể xác minh qua Google.'); setBusy(false); }
  }
  return <div className="profile-grid">
    <section className="panel"><h2><UserRound size={18}/> Hồ sơ của tôi</h2>
      <p className="muted">Tên đăng nhập nội bộ · {actor.username}</p>
      <form onSubmit={submit}>
        <label>Tên hiển thị<input required maxLength={160} value={name} disabled={busy}
          onChange={event => { setName(event.target.value); setStatus(''); setError(''); }}/></label>
        {error && <p className="error" role="alert">{error}</p>}
        {status && <p role="status">{status}</p>}
        <Button disabled={busy || !name.trim() || name.trim() === actor.display_name}>Lưu tên hiển thị</Button>
      </form>
      <h3>Mật khẩu TechSupply</h3>
      <p className="muted">Chọn đúng tài khoản Google đã liên kết để xác minh trước khi đặt mật khẩu mới.</p>
      <Button type="button" variant="outline" disabled={busy} onClick={resetPassword}>Đặt lại mật khẩu qua Google</Button>
    </section>
    <section className="panel"><h2><Warehouse size={18}/> Quyền truy cập</h2>
      <h3>{roles[actor.role]}</h3>
      <p>{actor.role === 'STAFF' ? 'Bạn được lập phiếu và xem báo cáo các phiếu do mình lập.' :
        actor.role === 'MANAGER' ? 'Bạn được duyệt phiếu và xem báo cáo tổng hợp của khu vực phụ trách.' :
        'Bạn được quản lý tài khoản người dùng và xem tổng quan từng khu vực.'}</p>
      <h3>Kho được cấp quyền</h3>
      {assigned.map(w => <p key={String(w.id)}>{String(w.code)} · {String(w.name)}</p>)}
      {!assigned.length && <p className="muted">Chưa có thông tin kho.</p>}
    </section>
  </div>;
}
