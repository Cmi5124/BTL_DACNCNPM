import { useEffect, useMemo, useState } from 'react';
import type { EChartsCoreOption } from 'echarts/core';
import type { Analytics, Row } from './api';
import Chart from './Chart';
import Pagination from './Pagination';
import { Button } from './components/ui/button';
import { display, qty, vnd } from './lib/utils';

type Column = [string, string, ('quantity' | 'money')?];
function HistoryTable({ rows, columns }: { rows: Row[]; columns: Column[] }) {
  const [page, setPage] = useState(1), [size, setSize] = useState(25);
  useEffect(() => setPage(1), [rows, size]);
  return <><div className="table-scroll"><table><thead><tr>{columns.map(([key, title, format]) => <th key={key} className={format ? 'numeric' : ''}>{title}</th>)}</tr></thead><tbody>{rows.slice((page - 1) * size, page * size).map((row, index) => <tr key={String(row.id ?? `${row.warehouse_id}:${row.product_id}:${index}`)}>{columns.map(([key, , format]) => <td key={key} className={format ? 'numeric' : ''}>{format === 'money' ? vnd(row[key]) : format === 'quantity' ? qty(row[key]) : display(row[key])}</td>)}</tr>)}</tbody></table>{!rows.length && <p className="empty">Không có dữ liệu phù hợp trong phạm vi này.</p>}</div><Pagination page={page} pageSize={size} total={rows.length} onPage={setPage} onPageSize={setSize}/></>;
}
function trendOption(rows: Row[], dateKey: string, series: { field: string; label: string; color: string }[], monetary = false): EChartsCoreOption {
  return {
    animation: false,
    legend: { top: 0, itemWidth: 12, textStyle: { fontSize: 11, color: '#52665b' } },
    grid: { top: 40, left: 12, right: 20, bottom: rows.length > 24 ? 65 : 30, containLabel: true },
    tooltip: { trigger: 'axis', renderMode: 'richText', confine: true, formatter: (raw: unknown) => {
      const points = (Array.isArray(raw) ? raw : [raw]) as { dataIndex: number; seriesIndex: number }[];
      const row = rows[points[0]?.dataIndex];
      if (!row) return '';
      return [String(row[dateKey]), ...points.map(point => {
        const item = series[point.seriesIndex];
        const value = row[item.field];
        return `${item.label}: ${value == null ? 'Không đủ lịch sử' : monetary ? vnd(value) : qty(value)}`;
      })].join('\n');
    } },
    xAxis: { type: 'category', boundaryGap: false, data: rows.map(row => String(row[dateKey])), axisLabel: { hideOverlap: true, color: '#7a8a80', fontSize: 10 }, axisTick: { show: false }, axisLine: { lineStyle: { color: '#dde5e0' } } },
    yAxis: { type: 'value', min: 0, axisLabel: { formatter: (value: number) => monetary ? vnd(value) : qty(value), fontSize: 10, color: '#7a8a80' }, splitLine: { lineStyle: { color: '#edf1ee', type: 'dashed' } } },
    dataZoom: rows.length > 24 ? [{ type: 'slider', start: 0, end: 100, bottom: 4, height: 18, showDetail: false }, { type: 'inside', zoomOnMouseWheel: false, moveOnMouseMove: true }] : [],
    series: series.map(item => ({ name: item.label, type: 'line', showSymbol: false, connectNulls: false, lineStyle: { width: 1.7, color: item.color }, itemStyle: { color: item.color }, data: rows.map(row => row[item.field] == null ? null : Number(row[item.field])) })),
  };
}

export default function HistoricalInsights({ data, detailed = false }: { data: Analytics; detailed?: boolean }) {
  const [activity, setActivity] = useState<'dead' | 'slow'>('dead');
  const [showMA7, setShowMA7] = useState(false), [showMA30, setShowMA30] = useState(false);
  const history = data.historical;
  const rolling = useMemo(() => trendOption(history?.daily ?? [], 'business_day', [{ field: 'outbound', label: 'Xuất mỗi ngày', color: showMA7 || showMA30 ? '#a8b8ae' : '#17695b' }, ...(showMA7 ? [{ field: 'ma7', label: 'Trung bình 7 ngày', color: '#17695b' }] : []), ...(showMA30 ? [{ field: 'ma30', label: 'Trung bình 30 ngày', color: '#d49c4c' }] : [])]), [history?.daily, showMA7, showMA30]);
  const price = useMemo(() => trendOption(history?.purchase_price_trend ?? [], 'bucket', [{ field: 'weighted_purchase_price', label: 'Giá nhập bình quân', color: '#17695b' }], true), [history?.purchase_price_trend]);
  if (!history) return null;
  const metrics = history.metrics;
  const activityRows = activity === 'dead' ? history.dead_stock : history.slow_moving;
  return <>
    <div className="history-comparisons">{history.comparisons.map(row => <article key={String(row.label)}><span>Lượng xuất · {row.label === 'MoM' ? 'so với khoảng lùi 1 tháng' : 'so với cùng khoảng năm trước'}</span><strong>{row.status === 'DEFINED' ? `${new Intl.NumberFormat('vi-VN', { maximumFractionDigits: 2, signDisplay: 'exceptZero' }).format(Number(row.outbound_growth_percent))}%` : '—'}</strong><small>{row.status === 'DEFINED' ? `${qty(row.previous_outbound)} → ${qty(row.current_outbound)} đơn vị` : row.status === 'UNDEFINED_ZERO_DENOMINATOR' ? 'Kỳ trước bằng 0, không tính tỷ lệ tăng trưởng' : 'Chưa đủ lịch sử để so sánh'}</small><small>{String(row.previous_start)} → {String(row.previous_end)}</small></article>)}</div>
    {detailed && <>
      <div className="history-metrics">{[['inbound_documents', 'Phiếu nhập'], ['outbound_documents', 'Phiếu xuất'], ['active_skus', 'SKU phát sinh'], ['net_movement', 'Biến động ròng đang lọc'], ['days_without_movement', 'Ngày không phát sinh']].map(([key, label]) => <div key={key}><span>{label}</span><b data-testid={`historical-${key}`}>{qty(metrics[key])}</b></div>)}</div>
      <section className="panel"><div className="panel-heading"><div><h2>Xuất kho và trung bình trượt</h2><p>7 và 30 ngày lịch, tính cả ngày không phát sinh. Khoảng chưa đủ lịch sử để trống.</p></div></div><div className="trend-controls"><label><input type="checkbox" checked={showMA7} onChange={event => setShowMA7(event.target.checked)}/>Trung bình 7 ngày</label><label><input type="checkbox" checked={showMA30} onChange={event => setShowMA30(event.target.checked)}/>Trung bình 30 ngày</label><span>Chuỗi theo ngày · độc lập nhóm thời gian của biểu đồ tổng quan</span></div><Chart label="Xuất kho và trung bình trượt" option={rolling} height={280} resetKey={`${data.period.start}:${data.period.end}:${JSON.stringify(data.historical?.coverage)}`}/></section>
      <div className="history-grid"><section className="panel"><h2>Nhập – xuất theo kho</h2><HistoryTable rows={history.warehouse_flows} columns={[["code", "Kho"], ["inbound", "Nhập", "quantity"], ["outbound", "Xuất", "quantity"], ["document_count", "Phiếu", "quantity"]]}/></section><section className="panel"><h2>Nhập – xuất theo danh mục</h2><HistoryTable rows={history.category_flows} columns={[["name", "Danh mục"], ["inbound", "Nhập", "quantity"], ["outbound", "Xuất", "quantity"], ["document_count", "Phiếu", "quantity"]]}/><p className="muted small">Một phiếu có thể thuộc nhiều danh mục; không cộng số phiếu giữa các danh mục.</p></section></div>
      <section className="panel"><div className="panel-heading"><div><h2>Luân chuyển chậm và hàng không xuất</h2><p>Đối chiếu tại {data.period.end}; cần ít nhất 90 ngày lịch sử. Danh sách chỉ thuộc kho được cấp quyền.</p></div><div className="segmented"><Button size="sm" variant={activity === 'dead' ? 'default' : 'ghost'} onClick={() => setActivity('dead')}>Không xuất 90 ngày ({qty(metrics.dead_stock_count)})</Button><Button size="sm" variant={activity === 'slow' ? 'default' : 'ghost'} onClick={() => setActivity('slow')}>Luân chuyển chậm ({qty(metrics.slow_moving_count)})</Button></div></div>
        <HistoryTable rows={activityRows} columns={[["sku", "SKU"], ["name", "Sản phẩm"], ["warehouse_code", "Kho"], ["quantity", "Tồn tại cuối kỳ", "quantity"], ["first_seen", "Lịch sử từ"], ["last_outbound", "Xuất gần nhất"], ["outbound_90d", "Xuất 90 ngày", "quantity"]]}/><p className="muted small">Hàng không xuất: tồn dương và không xuất ít nhất 90 ngày. Luân chuyển chậm: tồn dương, xuất 1–5 đơn vị trong 90 ngày; có thể đồng thời thuộc trạng thái tồn kho khác. Mốc quan sát nguồn: {display(history.coverage.first_movement)} → {display(history.coverage.last_movement)}.</p>
      </section>
      <section className="panel"><div className="panel-heading"><div><h2>Lịch sử giá nhập theo SKU</h2><p>Giá bình quân gia quyền theo lượng nhập trong từng tháng, lấy từ phiếu nhập đã ghi sổ.</p></div></div>{history.purchase_trend_requires_sku ? <p className="empty">Chọn một SKU ở bộ lọc để xem lịch sử giá nhập.</p> : history.purchase_price_trend.length ? <><Chart label="Lịch sử giá nhập theo SKU" option={price} height={260}/><HistoryTable rows={history.purchase_price_trend} columns={[["bucket", "Tháng"], ["sku", "SKU"], ["received_quantity", "Lượng nhập", "quantity"], ["weighted_purchase_price", "Giá bình quân", "money"], ["minimum_price", "Thấp nhất", "money"], ["maximum_price", "Cao nhất", "money"]]}/></> : <p className="empty">SKU không có phiếu nhập trong kỳ đã chọn.</p>}<p className="muted small">Nguồn giá chỉ tính phiếu nhập, độc lập bộ lọc loại phiếu. Tiền hiển thị làm tròn VND; đây là giá nhập, không phải định giá tồn kho lịch sử hoặc doanh thu.</p></section>
    </>}
    <p className="muted small history-source">Nguồn: sổ kho đã ghi sổ · {data.period.start} → {data.period.end} · Cập nhật {new Date(data.as_of).toLocaleString('vi-VN', { timeZone: 'Asia/Ho_Chi_Minh' })}</p>
  </>;
}
