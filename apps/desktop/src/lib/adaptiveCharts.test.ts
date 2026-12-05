import { describe, expect, it } from 'vitest';
import { autoGranularity, bucketLabel, bucketRange, detailGranularity, inclusiveDays } from './dates';
import { movementOption } from './analyticsCharts';

function range(days: number) {
  return ['2024-01-01', new Date(Date.UTC(2024, 0, days)).toISOString().slice(0, 10)] as const;
}
describe('VIS: adaptive grouping and exact source chart encoding', () => {
  it('VIS01–04 selects inclusive calendar thresholds without dropping the full period', () => {
    for (const [days, expected] of [[1, 'day'], [31, 'day'], [32, 'week'], [180, 'week'], [181, 'month'], [365, 'month'], [366, 'month']] as const) {
      const [start, end] = range(days);
      expect(inclusiveDays(start, end)).toBe(days);
      expect(autoGranularity(start, end)).toBe(expected);
    }
    expect(inclusiveDays('2023-12-01', '2026-11-30')).toBe(1096);
    expect(autoGranularity('2023-12-01', '2026-11-30')).toBe('month');
  });
  it('VIS18 rejects incomplete/invalid/reversed ranges without a fabricated count', () => {
    for (const [start, end] of [['', '2026-11-30'], ['2026-02-30', '2026-03-01'], ['2026-11-30', '2026-11-01']]) {
      expect(inclusiveDays(start, end)).toBeNull();
      expect(autoGranularity(start, end)).toBeNull();
    }
  });
  it('VIS05/14 monthly overview is unsmoothed line data, unchanged at first and last bucket', () => {
    const rows = Array.from({ length: 36 }, (_, i) => ({ bucket: new Date(Date.UTC(2023, 11 + i, 1)).toISOString().slice(0, 10), inbound: i * 17, outbound: i * 13 }));
    const option = movementOption(rows, 'month') as Record<string, any>;
    expect(option.series.map((s: any) => s.type)).toEqual(['line', 'line']);
    expect(option.series.every((s: any) => s.smooth === false && s.sampling == null && s.stack == null)).toBe(true);
    expect(option.series[0].data).toEqual(rows.map(row => row.inbound));
    expect(option.xAxis.data).toHaveLength(36);
    expect(option.xAxis.data[0]).toBe('12/2023'); expect(option.xAxis.data.at(-1)).toBe('11/2026');
    expect(option.dataZoom[0]).toMatchObject({ start: 0, end: 100 });
  });
  it('VIS06/10/16 daily detail preserves 1096 values, zero days, full years and exact tooltip', () => {
    const rows = Array.from({ length: 1096 }, (_, i) => ({ bucket: new Date(Date.UTC(2023, 11, i + 1)).toISOString().slice(0, 10), inbound: i === 1095 ? 1234567 : 0, outbound: i === 1095 ? 7654321 : 0 }));
    const option = movementOption(rows, 'day') as Record<string, any>;
    expect(option.series[0].type).toBe('bar'); expect(option.series[0].data).toHaveLength(1096);
    expect(option.series[0].data.filter((n: number) => n === 0)).toHaveLength(1095);
    expect(option.xAxis.data[0]).toBe('01/12/2023'); expect(option.xAxis.data.at(-1)).toBe('30/11/2026');
    const tooltip = option.tooltip.formatter([{ dataIndex: 1095 }]);
    expect(tooltip).toContain('30/11/2026'); expect(tooltip).toContain('1.234.567'); expect(tooltip).toContain('7.654.321'); expect(tooltip).toContain('Đơn vị hàng hóa');
  });
  it('VIS08/09/13 weekly detail clips parent boundaries and retains ISO week-year', () => {
    const rows = [{ bucket: '2024-12-30', range_start: '2025-01-01', range_end: '2025-01-05', inbound: 17, outbound: 9 }];
    const option = movementOption(rows, 'week') as Record<string, any>;
    expect(option.series[0].type).toBe('bar'); expect(option.xAxis.data).toEqual(['W01/2025']);
    expect(option.tooltip.formatter([{ dataIndex: 0 }])).toContain('2025-01-01 → 2025-01-05');
    expect(bucketRange('2024-12-30', 'week', '2025-01-01', '2025-01-31')).toEqual({ start: '2025-01-01', end: '2025-01-05' });
    expect(bucketLabel('2024-02-29', 'day', true)).toBe('29/02/2024');
  });
  it('VIS12 follows year→quarter→month→day with an independent week option', () => {
    expect(detailGranularity('year')).toBe('quarter'); expect(detailGranularity('quarter')).toBe('month');
    expect(detailGranularity('month')).toBe('day'); expect(detailGranularity('week')).toBe('day');
    expect(bucketRange('2024-02-01', 'month', '2023-12-01', '2026-11-30')).toEqual({ start: '2024-02-01', end: '2024-02-29' });
  });
  it('supports wheel zoom even for a short daily range, without dropping source values', () => {
    const rows = Array.from({ length: 7 }, (_, i) => ({ bucket: `2026-11-0${i + 1}`, inbound: i + 3, outbound: i }));
    const option = movementOption(rows, 'day') as Record<string, any>;
    expect(option.dataZoom[1]).toMatchObject({ type: 'inside', zoomOnMouseWheel: true, moveOnMouseWheel: false, minValueSpan: 1 });
    expect(option.series[0].data).toEqual(rows.map(row => row.inbound));
    expect(movementOption([rows[0]], 'day').dataZoom).toEqual([]);
    expect(movementOption([], 'day').dataZoom).toEqual([]);
  });
});
