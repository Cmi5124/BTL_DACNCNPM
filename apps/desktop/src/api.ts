export type Row = Record<string, unknown>;
export type Actor = { id: string; username: string; display_name: string; role: 'ADMIN' | 'MANAGER' | 'STAFF'; warehouse_ids: string[] };
export type PageResult = { items: Row[]; total: number; page: number; page_size: number };
export type Analytics = { as_of: string; metrics: Row; inventory: Row[]; daily: Row[]; timeline: Row[]; product_report: Row[]; granularity: 'day' | 'month' | 'year'; category_values: Row[]; top_outbound: Row[]; warehouse_comparison: Row[]; recent_transactions: Row[]; period: { start: string; end: string } };
export const API = import.meta.env.VITE_API_URL || 'http://127.0.0.1:8080';
let session = '';
export function setSession(token: string) { session = token; }
export async function api<T>(path: string, method = 'GET', body?: unknown): Promise<T> {
  const controller = new AbortController(); const timer = setTimeout(() => controller.abort(), 40000);
  try {
    const response = await fetch(`${API}/api/v1${path}`, { method, headers: { 'Content-Type': 'application/json', ...(session ? { Authorization: `Bearer ${session}` } : {}) }, body: body === undefined ? undefined : JSON.stringify(body), signal: controller.signal });
    const data = await response.json().catch(() => null);
    if (!response.ok) { if (response.status === 401 && session) window.dispatchEvent(new Event('session-expired')); throw new Error(data?.error?.message || `Yêu cầu thất bại (${response.status})`); }
    return data as T;
  } catch (e) { if (e instanceof DOMException && e.name === 'AbortError') throw new Error('Yêu cầu quá thời gian chờ'); throw e; } finally { clearTimeout(timer); }
}
