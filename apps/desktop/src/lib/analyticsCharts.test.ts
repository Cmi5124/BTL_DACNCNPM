import { describe, it, expect } from 'vitest';
import { donutSeriesData, donutTooltipContent, movementOption, topOutboundOption } from './analyticsCharts';
import { businessInstant, bucketLabel, periodPreset, vietnamDateTime } from './dates';
import { pageNumbers } from '../Pagination';

describe('Chart and reporting behavior', () => {
  it('escapes source names and renders complete exact monetary values', () => {
    const text=donutTooltipContent({ name: '<script>alert(1)</script>', value: 1, data: { exact: '33248487540.600000' } },true);
    expect(text).toContain('&lt;script&gt;');expect(text).not.toContain('<script>');expect(text).toContain('33.248.487.541');
    expect(donutTooltipContent({ name: 'Thiếu hàng', value: 5 },false)).toContain('5 vị trí');
  });
  it('preserves exact monetary data in donut points for full-value tooltips', () => {
    const points=donutSeriesData([{ name: 'Thiết bị văn phòng', value: 33248487540.6, exact: '33248487540.600000' }], ['green']);
    expect(points[0]).toHaveProperty('exact','33248487540.600000');
  });
  it('omits zero sectors while retaining status colors from the legend', () => {
    const rows = [{ name: 'Normal', value: 0 }, { name: 'Low', value: 0 }, { name: 'Over', value: 32 }];
    expect(donutSeriesData(rows, ['green', 'red', 'amber'])).toEqual([{ name: 'Over', value: 32, itemStyle: { color: 'amber' } }]);
    expect(donutSeriesData(rows.map(row => ({ ...row, value: 0 })), ['green', 'red', 'amber'])).toEqual([]);
  });
  it('keeps legend above the plotting area and maps only returned quantities', () => {
    const option = movementOption([{ bucket: '2026-11-10', inbound: 37, outbound: 9 }], 'day') as Record<string, any>;
    expect(option.legend.top).toBe(0); expect(option.grid.top).toBeGreaterThan(32); expect(option.series[0].data).toEqual([37]); expect(option.series[1].data).toEqual([9]); expect(option.xAxis.data).toEqual(['10/11']);
  });
  it('shows late postings in the whole selected period before the user zooms', () => {
    const rows = Array.from({ length: 35 }, (_, index) => ({ bucket: new Date(Date.UTC(2026, 10, 1 + index)).toISOString().slice(0, 10), inbound: index === 34 ? 100 : 0, outbound: index === 34 ? 100 : 0 }));
    const option = movementOption(rows, 'day') as Record<string, any>;
    expect(option.dataZoom[0].start).toBe(0);
    expect(option.dataZoom[0].end).toBe(100);
    expect(option.xAxis.data.at(-1)).toBe('05/12');
    expect(option.series[0].data.at(-1)).toBe(100);
    expect(option.series[1].data.at(-1)).toBe(100);
  });
  it('preserves equal values instead of inventing differences', () => {
    const option = topOutboundOption([{ sku: 'A', name: 'First', quantity: 67 }, { sku: 'B', name: 'Second', quantity: 67 }]) as Record<string, any>;
    expect(option.series[0].data).toEqual([67, 67]); expect(option.yAxis.data).toEqual(['B · Second', 'A · First']);
  });
  it('converts Vietnam business time independently of machine timezone', () => {
    expect(businessInstant('2026-11-01T00:05')).toBe('2026-10-31T17:05:00.000Z'); expect(vietnamDateTime(new Date('2026-10-31T17:05:00Z'))).toBe('2026-11-01T00:05'); expect(() => businessInstant('2026-02-30T12:00')).toThrow(); expect(() => businessInstant('invalid')).toThrow();
  });
  it('handles month, year, leap day and inclusive presets', () => {
    expect(bucketLabel('2026-11-01', 'month')).toBe('11/2026'); expect(bucketLabel('2026-01-01', 'year')).toBe('2026'); expect(periodPreset('week', new Date('2024-03-01T12:00:00Z'))).toEqual({ start: '2024-02-24', end: '2024-03-01' }); expect(periodPreset('year', new Date('2026-01-01T00:00:00Z'))).toEqual({ start: '2026-01-01', end: '2026-01-01' });
  });
  it('shows first/last pages and the current neighborhood', () => {
    expect(pageNumbers(1, 1)).toEqual([1]); expect(pageNumbers(2, 4)).toEqual([1, 2, 3, 4]); expect(pageNumbers(10, 20)).toEqual([1, 'gap-left', 9, 10, 11, 'gap-right', 20]); expect(pageNumbers(20, 20)).toEqual([1, 'gap-left', 17, 18, 19, 20]);
  });
});
