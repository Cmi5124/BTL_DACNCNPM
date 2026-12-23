import type { AgentSource, Row } from '../api';
import { display, qty, vnd } from './utils';

type Format = 'text' | 'quantity' | 'money' | 'date' | 'datetime' | 'kind' | 'status' | 'decimal';
export type AgentColumn = { key: string; label: string; format?: Format };
export type AgentTable = { id: string; title: string; columns: AgentColumn[]; rows: Row[]; total: number | null; page: number; limit: number; truncated: boolean; context: string; note?: string };
type Definition = { key: string; title: string; columns: AgentColumn[]; current?: boolean; note?: string };
const c = (key: string, label: string, format: Format = 'text'): AgentColumn => ({ key, label, format });
const product = [c('sku', 'Mã sản phẩm'), c('name', 'Sản phẩm'), c('warehouse_code', 'Kho')];
const flow = [c('opening_stock', 'Đầu kỳ', 'quantity'), c('inbound', 'Nhập', 'quantity'), c('outbound', 'Xuất', 'quantity'), c('closing_stock', 'Cuối kỳ', 'quantity')];
const activity = [...product, c('quantity', 'Tồn cuối kỳ', 'quantity'), c('outbound_90d', 'Xuất trong 90 ngày', 'quantity'), c('last_outbound', 'Lần xuất gần nhất', 'date')];
const definitions: Record<string, Definition[]> = {
  get_storage: [
    { key: 'items', title: 'Các ô chứa / phiếu trong kho đã chọn', current: true, columns: [c('code', 'Mã ô / phiếu'), c('sku_quantity', 'Tồn mã hàng tại ô', 'quantity'), c('occupancy_state', 'Tình trạng', 'status'), c('used_capacity', 'Đã dùng', 'quantity'), c('maximum_capacity', 'Sức chứa', 'quantity'), c('status', 'Trạng thái', 'status')] },
    { key: 'children', title: 'Sơ đồ kho', columns: [c('label', 'Khu / dãy / kệ / ô'), c('locations', 'Số ô', 'quantity'), c('occupied', 'Ô có hàng', 'quantity'), c('used_capacity', 'Đã dùng', 'quantity'), c('maximum_capacity', 'Sức chứa', 'quantity')] },
    { key: 'inventory', title: 'Hàng tại ô', current: true, columns: [c('sku', 'Mã hàng'), c('name', 'Sản phẩm'), c('quantity', 'Tồn tại ô', 'quantity')] },
    { key: 'allocations', title: 'Đề xuất phân bổ vị trí', columns: [c('code', 'Mã ô'), c('quantity', 'Lượng đề xuất', 'quantity'), c('available_quantity', 'Có thể phân bổ', 'quantity'), c('warning', 'Lưu ý')], note: 'Chưa giữ chỗ. Kiểm tra và xác nhận trên form; backend kiểm lại khi duyệt.' },
    { key: 'recommendations', title: 'Đề xuất sắp xếp kho', columns: [c('sku', 'Mã hàng'), c('source_code', 'Từ ô'), c('destination_code', 'Đến ô'), c('quantity', 'Số lượng', 'quantity'), c('bins_reduced', 'Giảm số ô của mã', 'quantity')] },
    { key: 'zones', title: 'Sức chứa theo khu', columns: [c('zone', 'Khu'), c('locations', 'Số ô', 'quantity'), c('occupied', 'Ô có hàng', 'quantity'), c('used_capacity', 'Đã dùng', 'quantity'), c('maximum_capacity', 'Sức chứa', 'quantity')] },
    { key: 'states', title: 'Tình trạng ô chứa', columns: [c('state', 'Tình trạng', 'status'), c('locations', 'Số ô', 'quantity')] },
    { key: 'fragmented', title: 'Mã hàng nằm ở nhiều ô', columns: [c('sku', 'Mã hàng'), c('name', 'Sản phẩm'), c('bins', 'Số ô', 'quantity')] },
    { key: 'movements', title: 'Biến động vật lý tại ô', columns: [c('occurred_at', 'Thời điểm', 'datetime'), c('sku', 'Mã hàng'), c('reason', 'Loại'), c('quantity_delta', 'Biến động', 'quantity'), c('balance_after', 'Tồn sau', 'quantity')] },
  ],
  get_inventory_summary: [
    { key: 'positions', title: 'Tồn kho theo sản phẩm', current: true, columns: [...product, c('quantity', 'Tồn hiện tại', 'quantity'), c('average_cost', 'Giá vốn', 'money'), c('inventory_value', 'Giá trị tồn', 'money')] },
    { key: 'groups', title: 'Nhóm hàng', current: true, columns: [c('name', 'Tên nhóm'), c('skus', 'Số mã sản phẩm', 'quantity')] },
  ],
  get_inventory_alerts: [{ key: 'positions', title: 'Cảnh báo tồn kho', current: true, columns: [...product, c('quantity', 'Tồn hiện tại', 'quantity'), c('minimum_stock', 'Tối thiểu', 'quantity'), c('maximum_stock', 'Tối đa', 'quantity'), c('recommended_quantity', 'Đề xuất bổ sung', 'quantity'), c('stock_status', 'Tình trạng', 'status')] }],
  get_restock_recommendations: [{ key: 'recommendations', title: 'Đề xuất bổ sung hàng', current: true, columns: [...product, c('quantity', 'Tồn hiện tại', 'quantity'), c('recommended_quantity', 'Cần bổ sung', 'quantity'), c('estimated_restock_cost', 'Chi phí ước tính', 'money')], note: 'Chi phí giả định theo giá vốn hiện tại; chưa tạo đơn mua.' }],
  get_top_outbound_products: [{ key: 'ranking', title: 'Sản phẩm xuất kho nhiều nhất', columns: [c('sku', 'Mã sản phẩm'), c('name', 'Sản phẩm'), c('quantity', 'Số lượng xuất', 'quantity')], note: 'Xếp hạng theo lượng xuất kho đã duyệt trong kỳ. Hệ thống chưa có dữ liệu bán hàng hoặc doanh thu.' }],
  get_stock_movements: [{ key: '', title: 'Lịch sử biến động kho', columns: [c('occurred_at', 'Ngày nghiệp vụ', 'datetime'), c('code', 'Mã phiếu'), ...product, c('kind', 'Loại', 'kind'), c('quantity_delta', 'Biến động', 'quantity'), c('balance_after', 'Tồn sau giao dịch', 'quantity')] }],
  get_warehouse_comparison: [
    { key: 'current_positions', title: 'Tồn kho hiện tại theo kho', current: true, columns: [c('code', 'Mã kho'), c('name', 'Kho'), c('quantity', 'Tồn hiện tại', 'quantity'), c('value', 'Giá trị tồn', 'money')] },
    { key: 'period_flows', title: 'Nhập xuất theo kho trong kỳ', columns: [c('code', 'Mã kho'), c('name', 'Kho'), c('inbound', 'Nhập', 'quantity'), c('outbound', 'Xuất', 'quantity'), c('document_count', 'Số phiếu', 'quantity')] },
  ],
  get_category_summary: [{ key: 'categories', title: 'Nhập xuất theo nhóm sản phẩm', columns: [c('name', 'Nhóm sản phẩm'), c('inbound', 'Nhập', 'quantity'), c('outbound', 'Xuất', 'quantity'), c('active_skus', 'Số mã phát sinh', 'quantity'), c('document_count', 'Số phiếu', 'quantity')] }],
  get_product_history: [
    { key: 'positions', title: 'Nhập xuất tồn theo sản phẩm và kho', columns: [...product, ...flow] },
    { key: 'timeline', title: 'Lịch sử nhập xuất theo kỳ', columns: [c('range_start', 'Từ ngày', 'date'), c('range_end', 'Đến ngày', 'date'), ...flow] },
    { key: 'daily_rolling', title: 'Xu hướng lượng xuất theo ngày', columns: [c('business_day', 'Ngày', 'date'), c('inbound', 'Nhập', 'quantity'), c('outbound', 'Xuất', 'quantity'), c('ma7', 'Trung bình 7 ngày', 'decimal'), c('ma30', 'Trung bình 30 ngày', 'decimal')] },
  ],
  get_purchase_price_trend: [{ key: 'monthly_prices', title: 'Giá nhập theo tháng', columns: [c('bucket', 'Tháng', 'date'), c('sku', 'Mã sản phẩm'), c('received_quantity', 'Lượng nhập', 'quantity'), c('weighted_purchase_price', 'Giá nhập bình quân', 'money'), c('minimum_price', 'Thấp nhất', 'money'), c('maximum_price', 'Cao nhất', 'money')] }],
  get_slow_moving_products: [{ key: 'positions', title: 'Hàng luân chuyển chậm', columns: activity }],
  get_dead_stock_products: [{ key: 'positions', title: 'Hàng không luân chuyển', columns: activity }],
};
function object(value: unknown): Row | null { return value !== null && typeof value === 'object' && !Array.isArray(value) ? value as Row : null; }
function count(value: unknown): number | null { return typeof value === 'number' && Number.isSafeInteger(value) && value >= 0 ? value : null; }
export function agentCell(value: unknown, format: Format = 'text'): string {
  if (value === null || value === undefined || value === '') return '—';
  if (typeof value !== 'string' && typeof value !== 'number' && typeof value !== 'boolean') return '—';
  if (format === 'money') return vnd(value);
  if (format === 'quantity' || format === 'decimal') return typeof value === 'boolean' ? '—' : qty(value);
  if (format === 'kind') return value === 'IN' ? 'Nhập' : value === 'OUT' ? 'Xuất' : display(value);
  if (format === 'status') return ({ LOW_STOCK: 'Thiếu hàng', OVERSTOCK: 'Dư hàng', NORMAL: 'Bình thường', EMPTY: 'Trống', PARTIAL: 'Đang chứa', NEAR_FULL: 'Gần đầy', FULL: 'Đầy', INACTIVE: 'Ngừng hoạt động', DRAFT: 'Nháp', PENDING: 'Chờ duyệt', POSTED: 'Đã duyệt', CANCELLED: 'Đã từ chối', REVIEWED: 'Đã xem xét' } as Record<string, string>)[String(value)] ?? display(value);
  if (format === 'date' || format === 'datetime') {
    const date = new Date(format === 'date' ? String(value) + 'T00:00:00+07:00' : String(value));
    if (!Number.isFinite(date.getTime())) return '—';
    return format === 'date' ? date.toLocaleDateString('vi-VN', { timeZone: 'Asia/Ho_Chi_Minh' }) : date.toLocaleString('vi-VN', { timeZone: 'Asia/Ho_Chi_Minh' });
  }
  return display(value);
}
export function agentTables(sources: AgentSource[]): AgentTable[] {
  return sources.flatMap((source, index) => {
    if (source.authority !== 'LIVE_DATABASE') return [];
    return (definitions[source.tool] ?? []).flatMap(def => {
      const collection = def.key ? object(source.data[def.key]) : source.data;
      if (!collection || !Array.isArray(collection.records) || collection.omitted_by_budget === true) return [];
      const rows = collection.records.filter((row): row is Row => object(row) !== null);
      const period = object(source.data.period);
      const context = def.current ? 'Tồn kho hiện tại' : period?.start && period?.end ? agentCell(period.start, 'date') + ' – ' + agentCell(period.end, 'date') : source.data.as_of_date ? 'Tại ngày ' + agentCell(source.data.as_of_date, 'date') : '';
      return [{ id: source.tool + '-' + index + '-' + def.key, title: def.title, columns: def.columns, rows, total: count(collection.total), page: count(collection.page) || 1, limit: count(collection.limit) || 20, truncated: collection.truncated === true || collection.has_more === true || collection.omitted_by_budget === true, context, note: def.note }];
    });
  });
}
