import { useCallback, useEffect, useRef, useState, type FormEvent } from 'react';
import { Boxes, LayoutDashboard, Package, Tags, Warehouse, Truck, ArrowDownToLine, ArrowUpFromLine, ClipboardCheck, History, Bot, ChartNoAxesCombined, Users, ShieldCheck, LogOut, RefreshCw, Plus, Search, X, Send } from 'lucide-react';
import { api, setSession, type Actor, type Row, type Analytics, type PageResult, type AgentResponse, type TransactionProposal, type DraftContext, type TransactionAction } from './api';
import { Button } from './components/ui/button';
import { display, qty, vnd } from './lib/utils';
import { DashboardView, ReportView } from './AnalyticsViews';
import Pagination from './Pagination';
import WebLogin from './WebLogin';
import { MyProfile, RegionTabs, scopeTitle } from './ReportScope';
import AgentAnswer from './AgentAnswer';
import StorageView from './StorageView';
import { consumerWeb } from './api';
import { Cuboid, Map as MapIcon, UserRound } from 'lucide-react';
import { lazy, Suspense } from 'react';
const SimulationView = lazy(() => import('./SimulationView'));
import StorageAllocation from './StorageAllocation';
import { autoGranularity, businessInstant, bucketRange, detailGranularity, periodPreset, vietnamDateTime, type Granularity, type GranularitySelection } from './lib/dates';

const titles: Record<string, string> = { profile: 'Tài khoản cá nhân', dashboard: 'Tổng quan kho hàng', simulation: 'Điều hành kho', floorplan: 'Sơ đồ toàn kho', storage: 'Vị trí và không gian kho', products: 'Sản phẩm', categories: 'Nhóm sản phẩm', warehouses: 'Kho hàng', suppliers: 'Nhà cung cấp', inventory: 'Tồn kho hiện tại', stockin: 'Nhập kho', stockout: 'Xuất kho', pending: 'Chờ phê duyệt', transactions: 'Lịch sử giao dịch', ai: 'Trợ lý dữ liệu', reports: 'Báo cáo nhập – xuất', users: 'Người dùng', audit: 'Nhật ký kiểm toán' };
const navigation = [ ['dashboard', LayoutDashboard], ['simulation', Cuboid], ['floorplan', MapIcon], ['products', Package], ['categories', Tags], ['warehouses', Warehouse], ['suppliers', Truck], ['inventory', Boxes], ['storage', Warehouse], ['stockin', ArrowDownToLine], ['stockout', ArrowUpFromLine], ['pending', ClipboardCheck], ['transactions', History], ['ai', Bot], ['reports', ChartNoAxesCombined], ['users', Users], ['audit', ShieldCheck], ['profile', UserRound] ] as const;
type ViewName = (typeof navigation)[number][0];
const webViews: Record<Actor['role'], readonly ViewName[]> = {
  STAFF: ['simulation', 'floorplan', 'inventory', 'storage', 'stockin', 'stockout', 'transactions', 'ai', 'reports', 'profile'],
  MANAGER: ['pending', 'simulation', 'floorplan', 'inventory', 'storage', 'transactions', 'ai', 'reports', 'profile'],
  ADMIN: ['dashboard', 'products', 'categories', 'warehouses', 'suppliers', 'inventory', 'storage', 'pending', 'users', 'audit', 'profile'],
};

function webTitle(name: string, role: Actor['role']) {
  if (name === 'storage' && role === 'ADMIN') return 'Cấu hình vị trí kho';
  if (name === 'storage' && role === 'MANAGER') return 'Duyệt di chuyển và kiểm kê';
  if (name === 'inventory' && role === 'ADMIN') return 'Định mức tồn kho';
  return titles[name];
}

const labels: Record<string, string> = { sku: 'Mã sản phẩm (SKU)', name: 'Tên', code: 'Mã', category_id: 'Nhóm sản phẩm', purchase_price: 'Đơn giá tham khảo', address: 'Địa chỉ', contact: 'Liên hệ', active: 'Trạng thái', username: 'Tên đăng nhập', display_name: 'Họ tên', role: 'Vai trò', warehouse_name: 'Kho', warehouse_code: 'Mã kho', quantity: 'Số lượng', average_cost: 'Giá vốn', inventory_value: 'Giá trị', minimum_stock: 'Tối thiểu', target_stock: 'Mục tiêu', maximum_stock: 'Tối đa', unit_cost: 'Đơn giá nhập', posted_unit_cost: 'Giá vốn ghi sổ', estimated_restock_cost: 'Chi phí bổ sung', stock_status: 'Cảnh báo', recommended_quantity: 'Đề xuất nhập', kind: 'Loại', status: 'Trạng thái', occurred_at: 'Ngày nghiệp vụ', action: 'Thao tác', actor_name: 'Người thực hiện', entity_type: 'Đối tượng', created_at: 'Thời điểm' };
const transactionStatus: Record<string, string> = { DRAFT: 'Nháp', PENDING: 'Chờ duyệt', POSTED: 'Đã duyệt', CANCELLED: 'Đã từ chối' };
function Cell({ name, value }: { name: string; value: unknown }) { if (['purchase_price', 'average_cost', 'inventory_value', 'estimated_restock_cost'].includes(name)) return <>{vnd(value)}</>; if (['status', 'stock_status', 'role', 'kind'].includes(name)) return <span className={`badge badge-${String(value).toLowerCase()}`}>{name === 'status' ? transactionStatus[String(value)] || display(value) : display(value)}</span>; if (name.endsWith('_at')) return <>{value ? new Date(String(value)).toLocaleString('vi-VN', { timeZone: 'Asia/Ho_Chi_Minh' }) : '—'}</>; return <>{display(value)}</>; }
function Table({ rows, columns, actions }: { rows: Row[]; columns: string[]; actions?: (row: Row) => React.ReactNode }) { return <div className="table-scroll"><table><thead><tr>{columns.map(c => <th key={c}>{labels[c] || c}</th>)}{actions && <th>Thao tác</th>}</tr></thead><tbody>{rows.map((row, index) => <tr key={String(row.id || `${row.warehouse_id}-${row.product_id}-${index}`)}>{columns.map(c => <td key={c}><Cell name={c} value={row[c]} /></td>)}{actions && <td><div className="row-actions">{actions(row)}</div></td>}</tr>)}</tbody></table>{rows.length === 0 && <div className="empty">Không có dữ liệu phù hợp.</div>}</div>; }
function Dialog({ title, close, children, error }: { title: string; close: () => void; children: React.ReactNode; error?: string }) { return <div className="overlay" onClick={close}><section className="dialog" role="dialog" aria-modal="true" aria-label={title} onClick={e => e.stopPropagation()}><header><h2>{title}</h2><Button variant="ghost" onClick={close} aria-label="Đóng"><X size={18} /></Button></header>{error && <p role="alert" className="error">{error}</p>}{children}</section></div>; }
type ReportSnapshot = { start: string; end: string; granularity: GranularitySelection; preset: string; warehouse: string; category: string; sku: string; kind: string; stockStatus: string };
export default function App() {
  const firstView = consumerWeb ? 'simulation' : 'dashboard';
  const [actor, setActor] = useState<Actor | null>(null), [view, setView] = useState<string>(firstView), [error, setError] = useState(''), [success, setSuccess] = useState(''), [busy, setBusy] = useState(false);
  const [warehouses, setWarehouses] = useState<Row[]>([]), [categories, setCategories] = useState<Row[]>([]), [products, setProducts] = useState<Row[]>([]), [suppliers, setSuppliers] = useState<Row[]>([]);
  const [warehouse, setWarehouse] = useState(''), [category, setCategory] = useState(''), [start, setStart] = useState(() => consumerWeb ? periodPreset('30days').start : '2026-11-01'), [end, setEnd] = useState(() => consumerWeb ? periodPreset('30days').end : '2026-11-30'), [kind, setKind] = useState(''), [stockStatus, setStockStatus] = useState('');
  const [search, setSearch] = useState(''), [page, setPage] = useState(1), [pageSize, setPageSize] = useState(25), [total, setTotal] = useState(0), [rows, setRows] = useState<Row[]>([]), [analytics, setAnalytics] = useState<Analytics | null>(null), [revision, setRevision] = useState(0);
  const [editing, setEditing] = useState<Row | null | undefined>(undefined), [detail, setDetail] = useState<Row | null>(null), [newDocument, setNewDocument] = useState(false), [threshold, setThreshold] = useState<Row | null>(null);
  const [documentPreset, setDocumentPreset] = useState<TransactionProposal | null>(null);
  const [proposalRequest, setProposalRequest] = useState(''), [createdRequests, setCreatedRequests] = useState<string[]>([]);
  const createdDocument = useRef<string | null>(null), createdBusinessDay = useRef(''), submittingDocument = useRef(false);
  const [createdDocumentId, setCreatedDocumentId] = useState('');
  const [draftContext, setDraftContext] = useState<DraftContext | null>(null);
  const [reviewAction, setReviewAction] = useState<TransactionAction | null>(null), [reviewRequest, setReviewRequest] = useState('');
  const reviewing = useRef(false);
  const documentKind = documentPreset?.kind ?? (view === 'stockout' ? 'OUT' : 'IN');
  const [lines, setLines] = useState<{ product_id: string; quantity: string; unit_cost: string }[]>([{ product_id: '', quantity: '1', unit_cost: '0' }]);
  const [allocationId, setAllocationId] = useState('');
  const [question, setQuestion] = useState(''), [messages, setMessages] = useState<{ question: string; result: AgentResponse }[]>([]);
  const previousRead = useRef<{ requestId: string; filters: string } | null>(null);
  function newConversation() {
    if (asking) return;
    previousRead.current = null;
    setMessages([]);
    setDraftContext(null);
    setQuestion('');
    setError('');
  }
  const [granularity, setGranularity] = useState<GranularitySelection>('auto'), [preset, setPreset] = useState(consumerWeb ? '30days' : 'custom');
  const [sku, setSku] = useState('');
  const [drillHistory, setDrillHistory] = useState<ReportSnapshot[]>([]), [dataScope, setDataScope] = useState('');
  const lastAnalyticsPath = useRef('');
  const [asking, setAsking] = useState(false);
  const assistantGeneration = useRef(0), assistantRequest = useRef<AbortController | null>(null);
  useEffect(() => { if (view === 'ai' || view === 'storage' || view === 'simulation' || view === 'floorplan' || view === 'profile') setBusy(false); }, [view]);
  useEffect(() => () => { assistantRequest.current?.abort(); }, []);
  const effectiveGranularity: Granularity = granularity === 'auto' ? autoGranularity(start, end) ?? 'day' : granularity;
  const reportIdentity = JSON.stringify([view, start, end, warehouse, category, sku, kind, view === 'reports' ? '' : stockStatus, effectiveGranularity]);
  const shownAnalytics = dataScope === reportIdentity && ['dashboard', 'reports'].includes(view) ? analytics : null;
  const manager = consumerWeb ? actor?.role === 'MANAGER' : actor?.role !== 'STAFF';
  const canReviewStock = manager || (consumerWeb && actor?.role === 'ADMIN');
  const canPrepare = !consumerWeb || actor?.role === 'STAFF';
  const canConfigure = consumerWeb ? actor?.role === 'ADMIN' : manager;
  const reset = useCallback(() => { assistantGeneration.current += 1; assistantRequest.current?.abort(); assistantRequest.current = null; setAsking(false); setDocumentPreset(null); setProposalRequest(''); setCreatedRequests([]); createdDocument.current = null; setCreatedDocumentId(''); setSession(''); setActor(null); setRows([]); setAnalytics(null); previousRead.current = null; setMessages([]); setQuestion(''); setDraftContext(null); setReviewAction(null); setReviewRequest(''); setDetail(null); setAllocationId(''); setEditing(undefined); setNewDocument(false); setThreshold(null); setWarehouses([]); setCategories([]); setProducts([]); setSuppliers([]); setWarehouse(''); setCategory(''); setSku(''); setDrillHistory([]); setDataScope(''); lastAnalyticsPath.current = ''; setGranularity('auto'); setView(firstView); }, []);
  useEffect(() => { window.addEventListener('session-expired', reset); return () => window.removeEventListener('session-expired', reset); }, [reset]);
  const filters = useCallback(() => { const q = new URLSearchParams({ start, end }); if (warehouse) q.set('warehouse_id', warehouse); if (category) q.set('category_id', category); if (kind) q.set('kind', kind); if (stockStatus) q.set('status', stockStatus); if (sku) q.set('sku', sku); return q; }, [start, end, warehouse, category, kind, stockStatus, sku]);
  useEffect(() => { if (!actor) return; let active = true; async function all(resource: string) { const items: Row[] = []; for (let page = 1; page <= 100; page++) { const result = await api<{ items: Row[] }>(`/${resource}?page_size=100&page=${page}`); items.push(...result.items); if (result.items.length < 100) return items; } throw new Error('Danh sách vượt giới hạn 10.000 bản ghi'); } Promise.all(['warehouses', 'categories', 'products', 'suppliers'].map(all)).then(([w, c, p, s]) => { if (active) { setWarehouses(w); setCategories(c); setProducts(p); setSuppliers(s); } }).catch(e => { if (active) setError(e.message); }); return () => { active = false; }; }, [actor, revision]);
  useEffect(() => { if (!actor || view === 'ai' || view === 'storage' || view === 'simulation' || view === 'floorplan' || view === 'profile') return; let active = true; const cancellation = new AbortController(); setBusy(true); setError(''); setRows([]);
    const q = filters(); q.set('page', String(page)); q.set('page_size', String(pageSize)); if (['dashboard', 'reports'].includes(view)) q.set('granularity', effectiveGranularity); if (search) q.set('search', search);
    const transactionsView = ['stockin', 'stockout', 'pending', 'transactions'].includes(view);
    if (transactionsView) { q.delete('sku'); q.delete('category_id'); q.delete('status'); if (view === 'pending') q.set('status', 'PENDING'); if (view === 'stockin') q.set('kind', 'IN'); if (view === 'stockout') q.set('kind', 'OUT'); }
    let path = `/${transactionsView ? 'transactions' : view}?${q}`;
    if (view === 'reports') q.delete('status');
    if (['dashboard', 'reports'].includes(view)) path = `/${view === 'dashboard' ? 'analytics' : 'reports'}?${q}`;
    if (['products', 'categories', 'warehouses', 'suppliers', 'users', 'audit'].includes(view)) { const simple = new URLSearchParams({ page: String(page), page_size: String(pageSize), search }); if (view === 'products' && category) simple.set('category_id', category); if (view === 'audit' && warehouse) simple.set('warehouse_id', warehouse); path = `/${view}?${simple}`; }
    if (lastAnalyticsPath.current !== path) setAnalytics(null); lastAnalyticsPath.current = path;
    api<Analytics | PageResult>(path, 'GET', undefined, cancellation.signal).then(data => { if (!active) return; if ('metrics' in data) { setAnalytics(data); setDataScope(reportIdentity); } else { setTotal(data.total); const last = Math.max(1, Math.ceil(data.total / pageSize)); if (page > last) setPage(last); else setRows(data.items); } }).catch(e => { if (active) { setError(e.message); setAnalytics(null); } }).finally(() => { if (active) setBusy(false); }); return () => { active = false; cancellation.abort(); };
  }, [actor, view, page, pageSize, search, filters, granularity, effectiveGranularity, reportIdentity, revision]);
  async function perform(task: () => Promise<unknown>, message: string, refresh = true) { setError(''); setSuccess(''); setBusy(true); try { await task(); setSuccess(message); if (refresh) setRevision(r => r + 1); return true; } catch (e) { setError(e instanceof Error ? e.message : String(e)); return false; } finally { setBusy(false); } }
  async function login(event: FormEvent<HTMLFormElement>) { event.preventDefault(); const f = new FormData(event.currentTarget); await perform(async () => { const result = await api<{ token: string }>('/auth/login', 'POST', Object.fromEntries(f)); setSession(result.token); setActor(await api<Actor>('/auth/me')); }, 'Đăng nhập thành công'); }
  async function logout() { await perform(async () => { await api('/auth/logout', 'POST'); reset(); }, 'Đã đăng xuất'); }
  function navigate(name: ViewName) { if (consumerWeb && (!actor || !webViews[actor.role].includes(name))) return; if (consumerWeb && name !== view) setDrillHistory([]); setView(name); setPage(1); setSearch(''); setError(''); setSuccess(''); }
  function restoreReport(snapshot: ReportSnapshot) {
    setStart(snapshot.start); setEnd(snapshot.end); setGranularity(snapshot.granularity); setPreset(snapshot.preset);
    setWarehouse(snapshot.warehouse); setCategory(snapshot.category); setSku(snapshot.sku); setKind(snapshot.kind); setStockStatus(snapshot.stockStatus); setPage(1);
  }
  function backReport(resetAll = false) {
    const snapshot = resetAll ? drillHistory[0] : drillHistory.at(-1);
    if (!snapshot) return;
    restoreReport(snapshot); setDrillHistory(previous => resetAll ? [] : previous.slice(0, -1));
  }
  function drillDown(bucket: Row, target?: Granularity) {
    try {
      const range = bucketRange(String(bucket.bucket), effectiveGranularity, start, end);
      if (!range || effectiveGranularity === 'day') return;
      setDrillHistory(previous => [...previous.slice(-9), { start, end, granularity, preset, warehouse, category, sku, kind, stockStatus }]);
      setStart(range.start); setEnd(range.end); setGranularity(target ?? detailGranularity(effectiveGranularity)); setPreset('custom'); setPage(1);
    } catch (error) { setError(error instanceof Error ? error.message : String(error)); }
  }
  async function saveMaster(event: FormEvent<HTMLFormElement>) { event.preventDefault(); const form = new FormData(event.currentTarget); const body: Row = Object.fromEntries(form); body.active = form.get('active') === 'true'; if (view === 'users') { body.warehouse_ids = form.getAll('warehouse_ids'); if (!body.password) delete body.password; } const ok = await perform(() => api(`/${view}${editing?.id ? `/${editing.id}` : ''}`, editing?.id ? 'PUT' : 'POST', body), 'Đã lưu dữ liệu'); if (ok) setEditing(undefined); }
  function closeDocument() { if (submittingDocument.current) return; setNewDocument(false); setDocumentPreset(null); setProposalRequest(''); createdDocument.current = null; setCreatedDocumentId(''); }
  function prepareDocument(proposal: TransactionProposal, request: string) {
    if (!canPrepare || createdRequests.includes(request)) return;
    setError(''); setSuccess(''); setDocumentPreset(proposal); setProposalRequest(request); createdDocument.current = null; setCreatedDocumentId('');
    setLines(proposal.items.map(item => ({ product_id: item.product_id, quantity: String(item.quantity), unit_cost: item.unit_cost })));
    setNewDocument(true);
  }
  async function saveDocument(event: FormEvent<HTMLFormElement>) {
    event.preventDefault(); if (!canPrepare || submittingDocument.current) return;
    const form = new FormData(event.currentTarget); let occurredAt: string;
    try { occurredAt = createdDocument.current ? new Date().toISOString() : businessInstant(String(form.get('occurred_at') || '')); } catch (e) { setError(e instanceof Error ? e.message : String(e)); return; }
    const body = { occurred_at: occurredAt, warehouse_id: form.get('warehouse_id'), supplier_id: documentKind === 'OUT' ? null : form.get('supplier_id') || null, kind: documentKind, notes: form.get('notes') || '', items: lines.map(l => ({ ...l, quantity: Number(l.quantity) })) };
    const generation = assistantGeneration.current;
    submittingDocument.current = true; setBusy(true); setError(''); setSuccess('');
    try {
      if (!createdDocument.current) {
        const doc = await api<{ id: string }>('/transactions', 'POST', body);
        if (generation !== assistantGeneration.current) return;
        createdDocument.current = doc.id; createdBusinessDay.current = String(form.get('occurred_at')).slice(0, 10); setCreatedDocumentId(doc.id);
        if (proposalRequest) setCreatedRequests(previous => [...previous, proposalRequest]); setDraftContext(null);
      }
      await api(`/transactions/${createdDocument.current}/submit`, 'POST');
      if (generation !== assistantGeneration.current) return;
      setSuccess(consumerWeb ? 'Đã gửi phiếu chờ duyệt. Mở Phân bổ vị trí để kiểm tra các ô trước khi quản lý duyệt.' : 'Đã tạo và gửi phiếu chờ phê duyệt; tồn kho chưa thay đổi'); setRevision(previous => previous + 1);
      const businessDay = createdBusinessDay.current; submittingDocument.current = false; closeDocument();
      if (end < businessDay) setEnd(businessDay); if (start > businessDay) setStart(businessDay); setPreset('custom');
    } catch (error) {
      if (generation === assistantGeneration.current) setError(error instanceof Error ? error.message : String(error));
    } finally { submittingDocument.current = false; if (generation === assistantGeneration.current) setBusy(false); }
  }
  async function ask(event: FormEvent) { event.preventDefault(); await sendQuestion(question); }
  function guide(query:string,scope:{warehouse_id:string;sku:string;start:string;end:string}) {
    if(asking)return;
    setWarehouse(scope.warehouse_id);setSku(scope.sku);setCategory('');setKind('');setStockStatus('');
    setStart(scope.start);setEnd(scope.end);setPreset('custom');setGranularity('day');setDraftContext(null);
    navigate('ai');
    void sendQuestion(query,true,scope);
  }
  async function sendQuestion(submitted: string, newDraft = false, scope?:{warehouse_id:string;sku:string;start:string;end:string}) {
    if (asking || !submitted.trim()) return;
    const generation = assistantGeneration.current, controller = new AbortController();
    assistantRequest.current?.abort(); assistantRequest.current = controller; setAsking(true); setError('');
    try {
      const filters = { warehouse_id: warehouse || null, category_id: category || null, sku: sku || null, start, end, granularity: effectiveGranularity, ...(scope ? {...scope, category_id: null, granularity: 'day'} : {}) };
      const identity = JSON.stringify(filters);
      const previous = !newDraft && previousRead.current?.filters === identity ? previousRead.current.requestId : undefined;
      const result = await api<AgentResponse>('/agent/query', 'POST', {
        query: submitted, ...filters, draft_context: newDraft ? null : draftContext, previous_request_id: previous,
      }, controller.signal);
      if (generation === assistantGeneration.current && !controller.signal.aborted) {
        previousRead.current = result.trace.context_available === true && typeof result.trace.request_id === 'string'
          ? { requestId: result.trace.request_id, filters: identity } : null;
        setMessages(messages => [...messages, { question: submitted, result }]);
        setDraftContext(result.draft_context ?? null);
        setQuestion('');
      }
    } catch (error) { if (generation === assistantGeneration.current && !controller.signal.aborted) setError(error instanceof Error ? error.message : String(error)); }
    finally { if (generation === assistantGeneration.current) setAsking(false); if (assistantRequest.current === controller) assistantRequest.current = null; }
  }
  function reviewStock(row: Row, action: TransactionAction['action']) {
    if (!consumerWeb) {
      return perform(() => api(`/transactions/${row.id}/${action}`, 'POST'),
        action === 'post' ? 'Đã duyệt phiếu và cập nhật tồn kho' : 'Đã từ chối phiếu');
    }
    if (!canReviewStock || row.status !== 'PENDING') return;
    const generation = assistantGeneration.current;
    return perform(async () => {
      const doc = await api<Pick<TransactionAction, 'id' | 'code' | 'warehouse_id' | 'kind' | 'occurred_at' | 'items'> & {status: string}>(`/transactions/${row.id}`);
      if (generation !== assistantGeneration.current) return;
      if (doc.status !== 'PENDING') throw new Error('Phiếu đã được xử lý. Hãy làm mới danh sách.');
      const warehouseCode = warehouses.find(w => w.id === doc.warehouse_id)?.code;
      setReviewRequest('');
      setReviewAction({ ...doc, status: 'PENDING', action, requires_confirmation: true,
        warehouse_code: String(warehouseCode ?? ''), warehouse_name: String(row.warehouse_name) });
    }, '', false);
  }
  async function confirmReview() {
    if (!canReviewStock || !reviewAction || reviewing.current || (reviewRequest && !manager)) return;
    const preview = reviewAction, request = reviewRequest, generation = assistantGeneration.current;
    reviewing.current = true; setBusy(true); setError(''); setSuccess('');
    try {
      const fresh = await api<Row>('/transactions/' + preview.id);
      if (generation !== assistantGeneration.current) return;
      if (fresh.status !== 'PENDING' || fresh.code !== preview.code || fresh.warehouse_id !== preview.warehouse_id || fresh.kind !== preview.kind) throw new Error('Phiếu đã thay đổi; hãy tra cứu lại trước khi xác nhận.');
      if (request) {
        await api('/agent/confirm', 'POST', { transaction_id: preview.id, action: preview.action, expected_code: preview.code });
      } else {
        await api(`/transactions/${preview.id}/${preview.action}`, 'POST');
      }
      if (generation !== assistantGeneration.current) return;
      if (request) setCreatedRequests(previous => [...previous, request]);
      setReviewAction(null); setReviewRequest(''); setRevision(previous => previous + 1);
      setSuccess(preview.action === 'post' ? 'Đã duyệt phiếu và cập nhật tồn kho' : 'Đã từ chối phiếu; tồn kho không thay đổi');
    } catch (error) { if (generation === assistantGeneration.current) setError(error instanceof Error ? error.message : String(error)); }
    finally { reviewing.current = false; if (generation === assistantGeneration.current) setBusy(false); }
  }
  if (!actor && consumerWeb) return <WebLogin onLogin={user=>{setError('');setSuccess('');setView(webViews[user.role][0]);setPage(1);setSearch('');setActor(user);}}/>;
  if (!actor) return <main className="login-page"><section className="login-story"><div className="brand"><Boxes size={30} /><b>TechSupply</b></div><h1>TechSupply</h1><p>Quản lý nhập, xuất và tồn kho.</p><div className="story-foot">TechSupply / 0.3.0</div></section><section className="login-form"><div><h2>Đăng nhập hệ thống</h2><form onSubmit={login}><label>Tên đăng nhập<input name="username" autoComplete="username" required maxLength={64} /></label><label>Mật khẩu<input name="password" type="password" autoComplete="current-password" required maxLength={128} /></label>{error && <p role="alert" className="error">{error}</p>}<Button disabled={busy} type="submit">{busy ? 'Đang xác thực…' : 'Đăng nhập'}</Button></form></div></section></main>;
  const nativeGroup = (name: string) => ({
    dashboard: 'Theo dõi', products: 'Danh mục và đối tác', inventory: 'Vận hành kho', ai: 'Hỗ trợ và báo cáo',
    users: 'Quản trị', ...(actor.role !== 'ADMIN' ? { audit: 'Quản trị' } : {}),
  } as Record<string, string>)[name];
  const webGroup = (name: string) => ({
    dashboard: 'Theo dõi', simulation: 'Theo dõi', products: 'Danh mục và đối tác',
    inventory: canConfigure ? 'Cấu hình kho' : 'Vận hành kho', pending: 'Xét duyệt', ai: 'Hỗ trợ và báo cáo', users: 'Quản trị', profile: 'Cá nhân',
  } as Record<string, string>)[name];
  const pageTitle = consumerWeb ? webTitle(view, actor.role) : titles[view];
  const masterView = ['products', 'categories', 'warehouses', 'suppliers', 'users'].includes(view);
  const fields = view === 'products' ? ['sku', 'name', 'category_id', 'purchase_price'] : view === 'users' ? ['username', 'display_name', 'password', 'role'] : ['code', 'name', ...(view === 'warehouses' ? ['address'] : view === 'suppliers' ? ['contact'] : [])];
  const columns = view === 'products' ? ['sku', 'name', 'purchase_price', 'active'] : view === 'users' ? ['username', 'display_name', 'role', 'active'] : masterView ? ['code', 'name', 'active'] : view === 'inventory' ? ['sku', 'name', 'warehouse_code', 'quantity', 'average_cost', 'minimum_stock', 'target_stock', 'maximum_stock', 'stock_status', 'recommended_quantity'] : view === 'audit' ? ['created_at', 'actor_name', 'action', 'entity_type'] : ['code', 'warehouse_name', 'kind', 'status', 'occurred_at'];
  return <div className={consumerWeb ? "app-shell consumer-shell" : "app-shell"}><aside><div className="brand"><Boxes size={26} /><b>TechSupply</b></div><div className="workspace-note">{consumerWeb ? 'Kho hàng tiêu dùng' : 'Không gian vận hành'}</div><nav aria-label="Điều hướng chính">{navigation.filter(([name]) => consumerWeb ? webViews[actor.role].includes(name) : (name !== 'profile' && name !== 'simulation' && name !== 'floorplan') && (actor.role === 'ADMIN' || name !== 'users') && (manager || !['audit', 'pending'].includes(name))).map(([name, Icon]) => <div key={name}>{(consumerWeb ? webGroup(name) : nativeGroup(name)) && <small className="nav-group">{consumerWeb ? webGroup(name) : nativeGroup(name)}</small>}<button onClick={() => navigate(name)} className={view === name ? 'nav-active' : ''}><Icon size={18} />{consumerWeb ? webTitle(name, actor.role) : titles[name]}</button></div>)}</nav><div className="account"><div style={{minWidth:0,overflowWrap:'anywhere'}}><b>{actor.display_name}</b><small>{actor.role}</small></div><button onClick={logout} aria-label="Đăng xuất"><LogOut size={18} /></button></div></aside>
    <main className="main"><header className="topbar"><span>{consumerWeb ? ({STAFF:'Nhân viên kho', MANAGER:'Quản lý khu vực', ADMIN:'Quản trị viên'})[actor.role] : 'Quản trị kho'} / <b>{pageTitle}</b></span></header><div className="content"><div className="page-title"><div><h1>{consumerWeb ? scopeTitle(view, actor, warehouses, warehouse, pageTitle) : titles[view]}</h1><p className="muted">{view==='profile' ? 'Xem quyền truy cập và cập nhật thông tin của bạn.' : consumerWeb && actor.role==='STAFF' && view==='reports' ? 'Chỉ tính phiếu đã duyệt do bạn lập tại kho được giao.' : consumerWeb && actor.role==='STAFF' && view==='dashboard' ? 'Tồn kho và cảnh báo theo kho. Các số liệu nhập, xuất và phiếu chờ chỉ tính phiếu do bạn lập.' : view === 'floorplan' ? 'Xem tất cả khu, dãy và kệ trong một kho. Chọn ô để kiểm tra hàng và sức chứa.' : view === 'simulation' ? manager ? 'Theo dõi tình hình khu vực và kiểm tra các phiếu chờ duyệt.' : 'Theo dõi nguy cơ thiếu hàng, chuẩn bị nhập và tìm vị trí lấy hàng.' : view === 'dashboard' ? 'Theo dõi tồn kho, cảnh báo và hoạt động nhập xuất.' : view === 'reports' ? 'Đối soát lượng đầu kỳ, nhập, xuất và cuối kỳ theo thời gian.' : view === 'categories' ? 'Phân loại sản phẩm theo nhóm hàng. Chọn nhóm khi tạo sản phẩm để lọc và tổng hợp báo cáo.' : view === 'products' ? 'Mỗi sản phẩm có một mã riêng (SKU), ví dụ SP001. Mã sản phẩm khác với số lượng hàng đang tồn.' : 'Tra cứu và quản lý thông tin kho hàng.'}</p></div><Button variant="outline" disabled={busy} onClick={() => setRevision(r => r + 1)}><RefreshCw size={16} />Làm mới</Button></div>
    {consumerWeb && view === 'profile' && <MyProfile actor={actor} warehouses={warehouses} onSaved={display_name=>setActor(previous=>previous?.id===actor.id?{...previous,display_name}:previous)}/>}
    {consumerWeb && actor.role==='ADMIN' && ['dashboard','reports'].includes(view) && <RegionTabs warehouses={warehouses} selected={warehouse} dashboard={view==='dashboard'} onChange={value=>{setWarehouse(value);setPage(1);setDrillHistory([]);}}/>}
    {view !== 'profile' && view !== 'categories' && view !== 'storage' && view !== 'simulation' && view !== 'floorplan' && <div className="filters">{!(consumerWeb && actor.role==='ADMIN' && ['dashboard','reports'].includes(view)) && <label>Kho<select aria-label="Lọc theo kho" value={warehouse} onChange={e => { setWarehouse(e.target.value); setPage(1); }}><option value="">Tất cả kho được cấp quyền</option>{warehouses.map(w => <option key={String(w.id)} value={String(w.id)}>{display(w.code)} · {display(w.name)}</option>)}</select></label>}{!['warehouses', 'categories', 'suppliers', 'users', 'audit', 'stockin', 'stockout', 'pending', 'transactions'].includes(view) && <label>Nhóm sản phẩm<select aria-label="Lọc theo danh mục" value={category} onChange={e => { setCategory(e.target.value); setPage(1); }}><option value="">Tất cả nhóm sản phẩm</option>{categories.map(c => <option key={String(c.id)} value={String(c.id)}>{display(c.name)}</option>)}</select></label>}{['dashboard', 'reports', 'ai', 'stockin', 'stockout', 'pending', 'transactions'].includes(view) && <><label>Khoảng thời gian<select aria-label="Khoảng thời gian" value={preset} onChange={e => { setPreset(e.target.value); setPage(1); if (e.target.value !== 'custom') { const range = periodPreset(e.target.value); setStart(range.start); setEnd(range.end); } }}><option value="custom">Tùy chọn</option>{!consumerWeb && <option value="historical">Kỳ lịch sử 12/2023–11/2026</option>}<option value="week">7 ngày gần nhất</option><option value="30days">30 ngày gần nhất</option><option value="month">Tháng này</option><option value="year">Năm nay</option></select></label><label>Từ ngày<input type="date" min="2000-01-01" value={start} onChange={e => { setStart(e.target.value); setPreset('custom'); setPage(1); }} /></label><label>Đến ngày<input type="date" min={start || '2000-01-01'} value={end} onChange={e => { setEnd(e.target.value); setPreset('custom'); setPage(1); }} /></label></>}{['dashboard', 'reports'].includes(view) && <label>Nhóm theo<select aria-label="Nhóm theo" value={granularity} onChange={e => setGranularity(e.target.value as GranularitySelection)}><option value="auto">Auto</option><option value="day">Ngày</option><option value="week">Tuần ISO</option><option value="month">Tháng</option><option value="quarter">Quý</option><option value="year">Năm</option></select></label>}{['dashboard', 'reports', 'inventory', 'ai'].includes(view) && <label>Mã sản phẩm (SKU)<select aria-label="Lọc theo SKU" value={sku} onChange={event => { setSku(event.target.value); setPage(1); }}><option value="">Tất cả mã sản phẩm</option>{products.map(product => <option key={String(product.id)} value={String(product.sku)}>{String(product.sku)} · {String(product.name)}</option>)}</select></label>}{['dashboard', 'reports', 'transactions'].includes(view) && <label>Loại phiếu<select value={kind} onChange={e => { setKind(e.target.value); setPage(1); }}><option value="">Tất cả</option><option value="IN">Nhập</option><option value="OUT">Xuất</option></select></label>}{['dashboard', 'inventory'].includes(view) && <label>Tồn kho<select value={stockStatus} onChange={e => { setStockStatus(e.target.value); setPage(1); }}><option value="">Tất cả</option><option value="LOW_STOCK">Thiếu hàng</option><option value="OVERSTOCK">Dư thừa</option><option value="NORMAL">Bình thường</option></select></label>}</div>}
    {error && editing === undefined && !newDocument && !threshold && !detail && <div role="alert" className="error">{error}<Button variant="ghost" onClick={() => setRevision(r => r + 1)}>Thử lại</Button></div>}{success && <div role="status" className="success">{success}</div>}{busy && <p className="loading" role="status">Đang xử lý dữ liệu…</p>}
    {['dashboard', 'reports'].includes(view) && drillHistory.length > 0 && <div className="report-navigation"><Button variant="outline" size="sm" onClick={() => backReport()}>Quay lại kỳ trước</Button><Button variant="ghost" size="sm" onClick={() => backReport(true)}>Về khoảng ban đầu</Button><span>Đang xem chi tiết · Bộ lọc, KPI và bảng cùng kỳ báo cáo</span></div>}
    {shownAnalytics && (view === 'reports' ? <ReportView data={shownAnalytics} group={effectiveGranularity} auto={granularity === 'auto'} queryKey={reportIdentity + granularity} drillDown={drillDown}/> : <DashboardView data={shownAnalytics} group={effectiveGranularity} auto={granularity === 'auto'} queryKey={reportIdentity + granularity} drillDown={drillDown}/>)}
    {!['dashboard', 'reports', 'ai', 'storage', 'simulation', 'floorplan', 'profile'].includes(view) && <section className="panel"><div className="section-actions"><label className="search"><Search size={16} /><input aria-label="Tìm kiếm" placeholder={view === 'categories' ? 'Tìm mã hoặc tên nhóm' : ['products', 'inventory'].includes(view) ? 'Tìm mã sản phẩm (SKU) hoặc tên' : masterView ? 'Tìm mã hoặc tên' : view === 'audit' ? 'Tìm thao tác hoặc người thực hiện' : 'Tìm mã phiếu hoặc ghi chú'} value={search} onChange={e => { setSearch(e.target.value); setPage(1); }} /></label>{masterView && canConfigure && (view !== 'warehouses' || actor.role === 'ADMIN') && <Button onClick={() => setEditing(null)}><Plus size={16} />Tạo mới</Button>}{canPrepare && ['stockin', 'stockout'].includes(view) && <Button onClick={() => { setDocumentPreset(null); setProposalRequest(''); createdDocument.current = null; setCreatedDocumentId(''); setLines([{ product_id: '', quantity: '1', unit_cost: '0' }]); setNewDocument(true); }}><Plus size={16} />Lập phiếu</Button>}</div><Table rows={rows} columns={columns} actions={masterView && canConfigure ? row => <><Button size="sm" variant="outline" onClick={() => setEditing(row)}>Sửa</Button>{view !== 'users' && <Button size="sm" variant="ghost" disabled={busy || row.active === false} onClick={() => perform(() => api(`/${view}/${row.id}`, 'DELETE'), 'Đã ngừng hoạt động; lịch sử được giữ nguyên')}>Ngừng</Button>}</> : view === 'inventory' && canConfigure ? row => <Button size="sm" variant="outline" onClick={() => setThreshold(row)}>Định mức</Button> : ['stockin', 'stockout', 'pending', 'transactions'].includes(view) ? row => <><Button size="sm" variant="outline" onClick={() => perform(async () => setDetail(await api<Row>(`/transactions/${row.id}`)), '')}>Chi tiết</Button><Button size="sm" variant="outline" onClick={() => setAllocationId(String(row.id))}>{consumerWeb && canReviewStock ? 'Xem phân bổ' : 'Phân bổ vị trí'}</Button>{canPrepare && row.status === 'DRAFT' && <Button size="sm" disabled={busy} onClick={() => perform(() => api(`/transactions/${row.id}/submit`, 'POST'), 'Đã gửi phê duyệt')}>Gửi</Button>}{row.status === 'PENDING' && canReviewStock && <Button size="sm" disabled={busy} onClick={() => reviewStock(row, 'post')}>Duyệt</Button>}{(consumerWeb ? canReviewStock && row.status === 'PENDING' : ['DRAFT', 'PENDING'].includes(String(row.status))) && <Button size="sm" variant="ghost" disabled={busy} onClick={() => reviewStock(row, 'cancel')}>Từ chối</Button>}</> : undefined} /><Pagination page={page} pageSize={pageSize} total={total} busy={busy} onPage={setPage} onPageSize={size => { setPageSize(size); setPage(1); }}/></section>}
    {view === 'ai' && <section className="panel assistant-panel"><div className="assistant-intro"><Bot size={30} /><h2>Hỏi từ dữ liệu kho của bạn</h2><p>{consumerWeb && actor.role==='STAFF' && 'Báo cáo nhập, xuất chỉ tính phiếu do bạn lập. '}{consumerWeb ? manager ? 'Tra cứu báo cáo khu vực, xem trước và xác nhận duyệt hoặc từ chối phiếu.' : 'Tra cứu hàng và chuẩn bị phiếu nhập, xuất. Kiểm tra thông tin trước khi gửi quản lý duyệt.' : 'Tra cứu theo bảng, lập phiếu nhập/xuất qua từng bước và xử lý phiếu theo quyền của bạn. Mọi thao tác ghi dữ liệu đều cần xem trước và xác nhận.'}</p>{messages.length > 0 && <Button type="button" variant="outline" size="sm" disabled={asking} onClick={newConversation}>Hội thoại mới</Button>}</div>{messages.map((m, i) => <AgentAnswer key={i} question={m.question} result={m.result} prepared={createdRequests.includes(String(m.result.trace.request_id))} onPrepare={proposal => prepareDocument(proposal, String(m.result.trace.request_id))} onReview={preview => { if (!manager) return; setError(''); setReviewAction(preview); setReviewRequest(String(m.result.trace.request_id)); }} onSuggest={i === messages.length - 1 && !asking ? query => void sendQuestion(query) : undefined} />)}{canPrepare && <div className="agent-workflow"><Button type="button" size="sm" variant="outline" disabled={asking} onClick={() => { setDraftContext(null); void sendQuestion('xuất hàng', true); }}>Xuất hàng</Button><Button type="button" size="sm" variant="outline" disabled={asking} onClick={() => { setDraftContext(null); void sendQuestion('nhập hàng', true); }}>Nhập hàng</Button>{draftContext && <><span>Đang lập phiếu {draftContext.kind === 'IN' ? 'nhập' : 'xuất'} · {draftContext.warehouse || 'chưa chọn kho'}</span><Button type="button" size="sm" variant="ghost" disabled={asking} onClick={() => { setDraftContext(null); setQuestion(''); }}>Bỏ lượt lập phiếu</Button></>}</div>}<form onSubmit={ask} className="ask-form"><label className="sr-only" htmlFor="ai-query">Câu hỏi về kho</label><textarea id="ai-query" value={question} onChange={e => setQuestion(e.target.value)} onKeyDown={event => { if (event.key === 'Enter' && !event.shiftKey && !event.nativeEvent.isComposing && event.nativeEvent.keyCode !== 229) { event.preventDefault(); if (!asking && question.trim()) event.currentTarget.form?.requestSubmit(); } }} required maxLength={1000} placeholder="Ví dụ: Sản phẩm nào đang thiếu hàng?" /><Button type="submit" disabled={asking || !question.trim()}><Send size={17} />Gửi câu hỏi</Button></form><p className="muted small">Enter để gửi · Shift+Enter để xuống dòng. {consumerWeb && manager ? 'Hãy kiểm tra mã phiếu và kho trước khi xác nhận.' : 'Phiếu chỉ được tạo khi bạn xác nhận. Tồn kho thay đổi sau khi người có quyền duyệt.'}</p></section>}
    {(view === 'simulation' || view === 'floorplan') && consumerWeb && <Suspense fallback={<p role="status">Đang mở sơ đồ kho…</p>}><SimulationView key={actor.id} whole={view === 'floorplan'} guide={asking?undefined:guide} manager={manager} warehouses={warehouses} products={products} revision={revision} onPrepare={proposal=>prepareDocument(proposal,'')} /></Suspense>}
    {view === 'storage' && <StorageView key={actor.id} actor={actor} warehouses={warehouses} products={products} />}
    <footer>TechSupply v0.3.0</footer></div></main>
    {editing !== undefined && <Dialog error={error} title={`${editing ? 'Sửa' : 'Tạo'} ${titles[view].toLowerCase()}`} close={() => setEditing(undefined)}><form onSubmit={saveMaster} className="edit-form">{fields.map(field => <label key={field}>{labels[field] || (field === 'password' ? 'Mật khẩu (12–128 ký tự)' : field)}{field === 'category_id' ? <select aria-label={labels[field] || field} name={field} required defaultValue={String(editing?.[field] || '')}><option value="">Chọn danh mục</option>{categories.map(c => <option key={String(c.id)} value={String(c.id)}>{display(c.name)}</option>)}</select> : field === 'role' ? <select name="role" defaultValue={String(editing?.role || 'STAFF')}>{['STAFF', 'MANAGER', 'ADMIN'].map(r => <option key={r}>{r}</option>)}</select> : <input name={field} type={field === 'password' ? 'password' : 'text'} required={field !== 'password' || !editing} defaultValue={field === 'password' ? '' : String(editing?.[field] ?? (field === 'purchase_price' ? '0' : ''))} maxLength={field === 'password' ? 128 : 200} />}</label>)}{view === 'users' && <fieldset><legend>Phạm vi kho</legend>{warehouses.map(w => <label className="checkbox" key={String(w.id)}><input type="checkbox" name="warehouse_ids" value={String(w.id)} defaultChecked={Array.isArray(editing?.warehouse_ids) && editing.warehouse_ids.includes(w.id)} />{display(w.name)}</label>)}</fieldset>}<label>Trạng thái<select name="active" defaultValue={String(editing?.active ?? true)}><option value="true">Hoạt động</option><option value="false">Ngừng hoạt động</option></select></label><Button type="submit" disabled={busy}>Lưu dữ liệu</Button></form></Dialog>}
    {newDocument && <Dialog error={error} title={documentKind === 'OUT' ? 'Lập phiếu xuất kho' : 'Lập phiếu nhập kho'} close={closeDocument}><form onSubmit={saveDocument} className="edit-form" autoComplete="off"><fieldset disabled={busy || !!createdDocumentId} style={{ border: 0, padding: 0, minWidth: 0, display: 'grid', gap: 16 }}><label>{documentKind === 'OUT' ? 'Ngày giờ xuất kho' : 'Ngày giờ nhập kho'}<input aria-label="Ngày giờ nghiệp vụ" type="datetime-local" name="occurred_at" defaultValue={vietnamDateTime()} min="2000-01-01T00:00" max={vietnamDateTime(new Date(Date.now() + 300000))} required/><small className="muted">Giờ Việt Nam (UTC+7) · Dùng để tổng hợp báo cáo</small></label><label>Kho thực hiện<select name="warehouse_id" required defaultValue={documentPreset?.warehouse_id ?? warehouse}><option value="">Chọn kho</option>{warehouses.filter(w => w.active).map(w => <option key={String(w.id)} value={String(w.id)}>{display(w.code)} · {display(w.name)}</option>)}</select></label>{documentKind !== 'OUT' && <label>Nhà cung cấp<select name="supplier_id" defaultValue={documentPreset?.supplier_id ?? ''}><option value="">Không chỉ định</option>{suppliers.filter(s => s.active).map(s => <option key={String(s.id)} value={String(s.id)}>{display(s.name)}</option>)}</select></label>}<label>Ghi chú<input name="notes" autoComplete="off" maxLength={2000} placeholder="Ghi chú cho phiếu này (không bắt buộc)" /></label>{lines.map((line, i) => <div className="document-line" key={i}><label>Sản phẩm<select aria-label={`Sản phẩm dòng ${i + 1}`} required value={line.product_id} onChange={e => { const p = products.find(p => p.id === e.target.value); setLines(ls => ls.map((l, n) => n === i ? { ...l, product_id: e.target.value, unit_cost: String(p?.purchase_price || '0') } : l)); }}><option value="">Chọn mã sản phẩm và tên</option>{products.filter(p => p.active).map(p => <option key={String(p.id)} value={String(p.id)}>{display(p.sku)} · {display(p.name)}</option>)}</select></label><label>Số lượng<input aria-label={`Số lượng dòng ${i + 1}`} type="number" min="1" max="1000000000" step="1" required value={line.quantity} onChange={e => setLines(ls => ls.map((l, n) => n === i ? { ...l, quantity: e.target.value } : l))} /></label>{documentKind !== 'OUT' && <label>Đơn giá<input aria-label={`Đơn giá dòng ${i + 1}`} required value={line.unit_cost} onChange={e => setLines(ls => ls.map((l, n) => n === i ? { ...l, unit_cost: e.target.value } : l))} /></label>}<Button type="button" variant="ghost" aria-label={`Xóa dòng ${i + 1}`} disabled={lines.length === 1} onClick={() => setLines(ls => ls.filter((_, n) => i !== n))}><X size={15} /></Button></div>)}<Button type="button" variant="outline" disabled={lines.length >= 100} onClick={() => setLines(ls => [...ls, { product_id: '', quantity: '1', unit_cost: '0' }])}>Thêm dòng</Button></fieldset>{createdDocumentId && <p className="muted small">Phiếu nháp {createdDocumentId} đã được lưu. Gửi lại sẽ dùng phiếu này.</p>}<Button type="submit" disabled={busy}>{createdDocumentId ? 'Gửi lại phiếu chờ phê duyệt' : 'Tạo và gửi phê duyệt'}</Button><p className="muted small">Tồn kho chỉ thay đổi khi ADMIN hoặc MANAGER duyệt phiếu. Giá vốn xuất do backend xác định.</p></form></Dialog>}
    {reviewAction && <Dialog error={error} title={reviewAction.action === 'post' ? 'Xác nhận duyệt phiếu' : 'Xác nhận từ chối phiếu'} close={() => { if (!reviewing.current) setReviewAction(null); }}><p><b>{reviewAction.code}</b> · {reviewAction.warehouse_code} · {reviewAction.warehouse_name}</p><p>{new Date(reviewAction.occurred_at).toLocaleString('vi-VN', { timeZone: 'Asia/Ho_Chi_Minh' })} · {reviewAction.kind === 'IN' ? 'Nhập kho' : 'Xuất kho'} · Chờ duyệt</p><Table rows={reviewAction.items} columns={['sku', 'name', 'quantity']} /><p>{reviewAction.action === 'post' ? 'Xác nhận sẽ duyệt phiếu và cập nhật tồn kho theo các dòng trên.' : 'Xác nhận sẽ từ chối phiếu; tồn kho không thay đổi.'}</p><Button type="button" disabled={busy} onClick={() => void confirmReview()}>{reviewAction.action === 'post' ? 'Xác nhận duyệt' : 'Xác nhận từ chối'}</Button></Dialog>}
    {detail && <Dialog error={error} title={`Chi tiết ${display(detail.code)}`} close={() => setDetail(null)}><div className="document-meta"><span><b>Ngày nghiệp vụ</b>{new Date(String(detail.occurred_at)).toLocaleString('vi-VN', { timeZone: 'Asia/Ho_Chi_Minh' })}</span><span><b>Ngày lập phiếu</b>{new Date(String(detail.created_at)).toLocaleString('vi-VN', { timeZone: 'Asia/Ho_Chi_Minh' })}</span><span><b>Ngày duyệt</b>{detail.posted_at ? new Date(String(detail.posted_at)).toLocaleString('vi-VN', { timeZone: 'Asia/Ho_Chi_Minh' }) : 'Chưa duyệt'}</span></div><p>{transactionStatus[String(detail.status)] || display(detail.status)} · {display(detail.notes)}</p><Table rows={Array.isArray(detail.items) ? detail.items as Row[] : []} columns={['sku', 'name', 'quantity', 'unit_cost', 'posted_unit_cost']} /></Dialog>}
    {allocationId && <StorageAllocation key={`${actor.id}-${allocationId}`} id={allocationId} actor={actor} close={() => setAllocationId('')} />}
    {threshold && <Dialog error={error} title={`Định mức ${display(threshold.sku)}`} close={() => setThreshold(null)}><form className="edit-form" onSubmit={async e => { e.preventDefault(); const f = new FormData(e.currentTarget); const body = Object.fromEntries([...f].map(([k, v]) => [k, Number(v)])); if (await perform(() => api(`/inventory/${threshold.warehouse_id}/${threshold.product_id}/thresholds`, 'PUT', body), 'Đã cập nhật định mức')) setThreshold(null); }}>{['minimum_stock', 'target_stock', 'maximum_stock'].map(k => <label key={k}>{labels[k]}<input type="number" name={k} min="0" max="1000000000" step="1" defaultValue={Number(threshold[k])} required /></label>)}<Button disabled={busy} type="submit">Lưu định mức</Button></form></Dialog>}
  </div>;
}
