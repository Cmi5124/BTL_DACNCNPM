import type { EChartsCoreOption } from 'echarts/core';
import type { Row } from '../api';
import { bucketLabel, type Granularity } from './dates';
import { qty, vnd } from './utils';

export const categoryPalette = ['#17695b', '#6b9c8a', '#789cb2', '#c29c59', '#ad8270', '#777e9f', '#92a37b', '#b09ba8'];
export function donutSeriesData(rows: { name: string; value: number; exact?: unknown }[], colors: string[]) {
  return rows.map((row, index) => ({ name: row.name, value: row.value, ...(row.exact !== undefined ? { exact: row.exact } : {}), itemStyle: { color: colors[index % colors.length] } })).filter(row => row.value > 0);
}
export function donutTooltipContent(raw: unknown, monetary: boolean): string {
  const point = (Array.isArray(raw) ? raw[0] : raw) as { name?: unknown; value?: unknown; data?: { exact?: unknown } } | null;
  const escape = (value: unknown) => String(value ?? '').replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]!);
  const value = monetary ? vnd(point?.data?.exact ?? point?.value) : `${qty(point?.value)} vị trí`;
  return `<div class="donut-tooltip-name">${escape(point?.name)}</div><strong class="donut-tooltip-value">${escape(value)}</strong>`;
}
export function movementOption(rows: Row[], granularity: Granularity): EChartsCoreOption {
  const zoom = rows.length > 1;
  const line = ['month', 'quarter', 'year'].includes(granularity);
  const multiYear = rows.length > 1 && String(rows[0].bucket).slice(0, 4) !== String(rows.at(-1)?.bucket).slice(0, 4);
  return {
    color: ['#17695b', '#d49c4c'],
    tooltip: { trigger: 'axis', renderMode: 'richText', confine: true, backgroundColor: '#fff', borderColor: '#dce4df', padding: 12, valueFormatter: qty, axisPointer: { type: line ? 'line' : 'shadow', shadowStyle: { color: '#17695b08' } }, formatter: (raw: unknown) => {
      const points = (Array.isArray(raw) ? raw : [raw]) as { dataIndex: number }[];
      const row = rows[points[0]?.dataIndex];
      if (!row) return '';
      const bucket = String(row.bucket);
      const title = granularity === 'day' ? bucketLabel(bucket, 'day', true) : bucketLabel(bucket, granularity);
      const range = row.range_start && row.range_end ? `\n${row.range_start} → ${row.range_end}` : '';
      return `${title}${range}\nNhập: ${qty(row.inbound)}\nXuất: ${qty(row.outbound)}\nĐơn vị hàng hóa`;
    } },
    legend: { top: 0, right: 0, itemWidth: 10, itemHeight: 10, icon: 'roundRect', itemGap: 24, textStyle: { color: '#52665b', fontSize: 12 } },
    grid: { top: 48, left: 12, right: 20, bottom: zoom ? 72 : 28, containLabel: true },
    xAxis: { type: 'category', boundaryGap: !line, data: rows.map(r => bucketLabel(String(r.bucket), granularity, multiYear)), axisTick: { show: false }, axisLine: { lineStyle: { color: '#dde5e0' } }, axisLabel: { interval: 'auto', color: '#7a8a80', margin: 14, hideOverlap: true, fontSize: 11 } },
    yAxis: { type: 'value', name: 'Số lượng', nameTextStyle: { color: '#829087', align: 'left', padding: [0, 0, 8, -4] }, minInterval: 1, splitLine: { lineStyle: { color: '#edf1ee', type: 'dashed' } }, axisLabel: { formatter: qty, color: '#829087', fontSize: 11 } },
    dataZoom: zoom ? [{ type: 'slider', bottom: 4, height: 18, borderColor: 'transparent', backgroundColor: '#f1f5f2', fillerColor: '#17695b17', handleStyle: { color: '#6b9c8a', borderColor: '#6b9c8a' }, showDetail: false, start: 0, end: 100, minValueSpan: 1 }, { type: 'inside', zoomOnMouseWheel: true, moveOnMouseWheel: false, moveOnMouseMove: true, minValueSpan: 1 }] : [],
    series: [
      { name: 'Nhập', type: line ? 'line' : 'bar', smooth: false, showSymbol: rows.length <= 12, symbolSize: 5, lineStyle: { width: 2 }, barMaxWidth: 20, barGap: '35%', itemStyle: { borderRadius: [3, 3, 0, 0] }, emphasis: { focus: 'series' }, data: rows.map(r => Number(r.inbound)) },
      { name: 'Xuất', type: line ? 'line' : 'bar', smooth: false, showSymbol: rows.length <= 12, symbolSize: 5, lineStyle: { width: 2 }, barMaxWidth: 20, itemStyle: { borderRadius: [3, 3, 0, 0] }, emphasis: { focus: 'series' }, data: rows.map(r => Number(r.outbound)) },
    ],
  };
}
export function topOutboundOption(rows: Row[]): EChartsCoreOption {
  const ordered = [...rows].reverse();
  return {
    tooltip: { trigger: 'axis', renderMode: 'richText', confine: true, valueFormatter: qty, axisPointer: { type: 'shadow' } },
    grid: { top: 8, left: 0, right: 40, bottom: 12, containLabel: true },
    xAxis: { type: 'value', minInterval: 1, axisLabel: { formatter: qty, color: '#829087', fontSize: 11 }, splitLine: { lineStyle: { color: '#edf1ee', type: 'dashed' } } },
    yAxis: { type: 'category', data: ordered.map(r => `${r.sku} · ${r.name}`), axisTick: { show: false }, axisLine: { show: false }, axisLabel: { color: '#52665b', width: 185, overflow: 'truncate', fontSize: 12, margin: 16 } },
    series: [{ name: 'Số lượng xuất', type: 'bar', barMaxWidth: 14, showBackground: true, backgroundStyle: { color: '#f3f6f4', borderRadius: 3 }, itemStyle: { color: '#458473', borderRadius: [0, 3, 3, 0] }, label: { show: true, position: 'right', color: '#52665b', fontSize: 11, formatter: (p: { value: unknown }) => qty(p.value) }, data: ordered.map(r => Number(r.quantity)) }],
  };
}
