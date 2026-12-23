export type Row = Record<string, unknown>;
export type Actor = { id: string; username: string; display_name: string; role: 'ADMIN' | 'MANAGER' | 'STAFF'; warehouse_ids: string[] };
export type PageResult = { items: Row[]; total: number; page: number; page_size: number };
export type AgentSource = { tool: string; authority: string; source: string; as_of: string; scope: Row; data: Row; partial: boolean };
export type TransactionProposal = { kind: 'IN' | 'OUT'; warehouse_id: string; warehouse_code: string; warehouse_name: string; supplier_id: string | null; supplier_name: string | null; requires_confirmation: boolean; warnings: string[]; items: { product_id: string; sku: string; name: string; quantity: number; unit_cost: string; available_quantity: number }[] };
export type DraftContext = { kind: 'IN' | 'OUT'; warehouse: string | null; items: { sku: string; quantity: number | null }[]; unit_cost: string | null; supplier: string | null };
export type TransactionAction = { id: string; code: string; kind: 'IN' | 'OUT'; status: 'PENDING'; warehouse_id: string; warehouse_code: string; warehouse_name: string; occurred_at: string; action: 'post' | 'cancel'; requires_confirmation: true; items: { product_id: string; sku: string; name: string; quantity: number; unit_cost: string }[] };
export type AgentResponse = { status: string; answer: string; model_answer?: string | null; model_interpretation?: string; fallback_reason?: string | null; transaction_proposal?: TransactionProposal | null; draft_context?: DraftContext | null; suggestions?: { label: string; query: string }[]; transaction_action?: TransactionAction | null; data: AgentSource[]; planner: string; model_status: string; model_assisted_planning: string; trace: Row };
export type HistoricalAnalytics = { metrics: Row; daily: Row[]; comparisons: Row[]; warehouse_flows: Row[]; category_flows: Row[]; slow_moving: Row[]; dead_stock: Row[]; purchase_price_trend: Row[]; purchase_trend_requires_sku: boolean; classification_policy: Row; coverage: Row };
export type Analytics = { document_scope?: 'SELF'; as_of: string; metrics: Row; inventory: Row[]; daily: Row[]; timeline: Row[]; product_report: Row[]; granularity: import('./lib/dates').Granularity; category_values: Row[]; top_outbound: Row[]; warehouse_comparison: Row[]; recent_transactions: Row[]; period: { start: string; end: string }; historical?: HistoricalAnalytics };
export const consumerWeb = import.meta.env.MODE === 'consumer';
export const API = consumerWeb ? '' : import.meta.env.VITE_API_URL || 'http://127.0.0.1:18082';
let session = '';
export function setSession(token: string) { session = token; }
export async function api<T>(path: string, method = 'GET', body?: unknown, signal?: AbortSignal): Promise<T> {
  const controller = new AbortController(); const timer = setTimeout(() => controller.abort(), 40000);
  const cancel = () => controller.abort();
  if (signal?.aborted) controller.abort();
  signal?.addEventListener('abort', cancel, { once: true });
  try {
    const response = await fetch(`${API}/api/v1${path}`, { method, headers: { 'Content-Type': 'application/json', ...(session ? { Authorization: `Bearer ${session}` } : {}) }, body: body === undefined ? undefined : JSON.stringify(body), signal: controller.signal });
    const data = await response.json().catch(() => null);
    if (!response.ok) { if (response.status === 401 && session) window.dispatchEvent(new Event('session-expired')); throw new Error(data?.error?.message || `Yêu cầu thất bại (${response.status})`); }
    return data as T;
  } catch (e) { if (e instanceof DOMException && e.name === 'AbortError') throw new Error('Yêu cầu quá thời gian chờ'); throw e; } finally { clearTimeout(timer); signal?.removeEventListener('abort', cancel); }
}
