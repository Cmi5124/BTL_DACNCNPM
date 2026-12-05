import type { AgentResponse, TransactionProposal } from './api';
import { Button } from './components/ui/button';
import { qty, vnd } from './lib/utils';

const outcomes: Record<string, string> = {
  SUPPORTED: 'Đã tra cứu', PARTIALLY_SUPPORTED: 'Kết quả có giới hạn',
  NEEDS_CLARIFICATION: 'Cần thêm thông tin', INSUFFICIENT_DATA: 'Chưa đủ dữ liệu',
  FORBIDDEN_ACTION: 'Yêu cầu vượt quyền của trợ lý', UNSUPPORTED_CAPABILITY: 'Chưa hỗ trợ', OUT_OF_DOMAIN: 'Ngoài phạm vi dữ liệu kho',
};
const tools: Record<string, string> = {
  get_inventory_summary: 'Tồn kho hiện tại', get_inventory_alerts: 'Cảnh báo tồn kho',
  get_restock_recommendations: 'Đề xuất bổ sung', get_period_summary: 'Đối soát trong kỳ',
  get_stock_movements: 'Các biến động đã ghi sổ', compare_periods: 'So sánh hai kỳ',
  get_warehouse_comparison: 'So sánh kho', get_category_summary: 'Tổng hợp danh mục',
  get_top_outbound_products: 'Sản phẩm xuất nhiều', get_product_history: 'Lịch sử SKU',
  get_purchase_price_trend: 'Giá nhập theo tháng', get_slow_moving_products: 'Hàng luân chuyển chậm',
  get_dead_stock_products: 'Hàng không luân chuyển', get_knowledge: 'Tri thức đã duyệt',
  get_supported_capabilities: 'Chức năng và giới hạn',
};

export default function AgentAnswer({ question, result, onPrepare, prepared }: { question: string; result: AgentResponse; onPrepare?: (proposal: TransactionProposal) => void; prepared?: boolean }) {
  const executed = Array.isArray(result.trace.executed_tools) ? result.trace.executed_tools.filter((name): name is string => typeof name === 'string') : [];
  return <article className="message">
    <b>{question}</b>
    {result.model_answer && <div className="agent-model"><p>{result.model_answer}</p></div>}
    {result.model_status === 'degraded' && <p className="muted small">AI chưa tạo được phần giải thích cho lượt này. Số liệu đã xác thực vẫn hiển thị bên dưới.</p>}
    <p className="agent-answer">{result.answer}</p>
    {result.transaction_proposal && <div className="agent-proposal">
      <p><b>{result.transaction_proposal.kind === 'IN' ? 'Phiếu nhập' : 'Phiếu xuất'}</b> · {result.transaction_proposal.warehouse_code} · {result.transaction_proposal.warehouse_name}</p>
      {result.transaction_proposal.supplier_name && <p>Nhà cung cấp: {result.transaction_proposal.supplier_name}</p>}
      <div className="table-scroll"><table><thead><tr><th>Mã sản phẩm</th><th>Sản phẩm</th><th>Số lượng</th><th>Tồn hiện tại</th>{result.transaction_proposal.kind === 'IN' && <th>Đơn giá dự kiến</th>}</tr></thead><tbody>{result.transaction_proposal.items.map(item => <tr key={item.product_id}><td>{item.sku}</td><td>{item.name}</td><td>{qty(item.quantity)}</td><td>{qty(item.available_quantity)}</td>{result.transaction_proposal?.kind === 'IN' && <td>{vnd(item.unit_cost)}</td>}</tr>)}</tbody></table></div>
      {result.transaction_proposal.warnings.map((warning, index) => <p className="muted small" key={index}>{warning}</p>)}
      <Button type="button" disabled={prepared || !onPrepare} onClick={() => { if (result.transaction_proposal) onPrepare?.(result.transaction_proposal); }}>{prepared ? 'Đã tạo phiếu từ yêu cầu này' : 'Kiểm tra phiếu'}</Button>
    </div>}
    {result.data.map((source, index) => <details className="agent-source" key={`${source.tool}-${index}`}>
      <summary>{tools[source.tool] || source.tool} · {source.authority === 'LIVE_DATABASE' ? 'Dữ liệu từ PostgreSQL' : 'Nguồn đã duyệt'}{source.partial ? ' · Danh sách có giới hạn' : ''}</summary>
      <p className="muted small">{source.source}{source.as_of ? ` · ${new Date(source.as_of).toLocaleString('vi-VN', { timeZone: 'Asia/Ho_Chi_Minh' })}` : ''}</p>
      <div className="agent-source-data"><p>Phạm vi đã xác thực</p><pre>{JSON.stringify(source.scope, null, 2)}</pre><p>Kết quả nguồn</p><pre>{JSON.stringify(source.data, null, 2)}</pre></div>
    </details>)}
    <details className="agent-source"><summary>Xem quá trình tra cứu</summary>
      <p className="muted small">{outcomes[result.status] || result.status} · {result.model_status === 'used' ? 'Đã gọi Qwen local' : result.model_status === 'degraded' ? `AI fallback: ${result.fallback_reason || 'không khả dụng'}` : 'Chưa gọi mô hình cho yêu cầu này'}</p>
      <p>{executed.length ? `Đã tra cứu: ${executed.map(name => tools[name] || name).join(', ')}.` : 'Không chạy công cụ tra cứu cho yêu cầu này.'}</p>
      <p>Kết quả: {outcomes[result.status] || result.status}. Yêu cầu AI: {Number(result.trace.llm_attempts) || 0}; phản hồi mô hình đã nhận: {Number(result.trace.llm_calls) || 0}.</p>
      <details><summary>Chi tiết kỹ thuật (JSON)</summary><pre>{JSON.stringify(result.trace, null, 2)}</pre></details>
    </details>
  </article>;
}
