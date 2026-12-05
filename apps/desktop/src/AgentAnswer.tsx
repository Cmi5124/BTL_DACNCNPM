import type { AgentResponse } from './api';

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

export default function AgentAnswer({ question, result }: { question: string; result: AgentResponse }) {
  const executed = Array.isArray(result.trace.executed_tools) ? result.trace.executed_tools.filter((name): name is string => typeof name === 'string') : [];
  return <article className="message">
    <b>{question}</b>
    {result.model_answer && <div className="agent-model"><small>AI local giải thích</small><p>{result.model_answer}</p></div>}
    {result.model_status === 'degraded' && <p className="muted small">AI chưa tạo được phần giải thích cho lượt này. Số liệu đã xác thực vẫn hiển thị bên dưới.</p>}
    <small>Số liệu / nội dung đối chiếu từ hệ thống</small><p className="agent-answer">{result.answer}</p>
    <small className="muted">{outcomes[result.status] || result.status} · {result.model_status === 'used' ? 'Đã gọi Qwen local' : result.model_status === 'degraded' ? `AI fallback: ${result.fallback_reason || 'không khả dụng'}` : 'Chưa gọi mô hình cho yêu cầu này'}</small>
    {result.data.map((source, index) => <details className="agent-source" key={`${source.tool}-${index}`}>
      <summary>{tools[source.tool] || source.tool} · {source.authority === 'LIVE_DATABASE' ? 'Dữ liệu từ PostgreSQL' : 'Nguồn đã duyệt'}{source.partial ? ' · Danh sách có giới hạn' : ''}</summary>
      <p className="muted small">{source.source}{source.as_of ? ` · ${new Date(source.as_of).toLocaleString('vi-VN', { timeZone: 'Asia/Ho_Chi_Minh' })}` : ''}</p>
      <div className="agent-source-data"><p>Phạm vi đã xác thực</p><pre>{JSON.stringify(source.scope, null, 2)}</pre><p>Kết quả nguồn</p><pre>{JSON.stringify(source.data, null, 2)}</pre></div>
    </details>)}
    <details className="agent-source"><summary>Xem quá trình tra cứu</summary>
      <p>{executed.length ? `Đã tra cứu: ${executed.map(name => tools[name] || name).join(', ')}.` : 'Không chạy công cụ tra cứu cho yêu cầu này.'}</p>
      <p>Kết quả: {outcomes[result.status] || result.status}. Yêu cầu AI: {Number(result.trace.llm_attempts) || 0}; phản hồi mô hình đã nhận: {Number(result.trace.llm_calls) || 0}.</p>
      <details><summary>Chi tiết kỹ thuật (JSON)</summary><pre>{JSON.stringify(result.trace, null, 2)}</pre></details>
    </details>
  </article>;
}
