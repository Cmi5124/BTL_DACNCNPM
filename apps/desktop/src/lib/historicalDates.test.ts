import { describe, expect, it } from 'vitest';
import { bucketLabel, bucketRange, periodPreset } from './dates';

describe('Historical calendar and bounded drill-down', () => {
  it('uses ISO week-year at calendar-year boundaries', () => {
    expect(bucketLabel('2021-01-01', 'week')).toBe('W53/2020');
    expect(bucketLabel('2023-11-27', 'week')).toBe('W48/2023');
    expect(bucketLabel('2026-11-30', 'week')).toBe('W49/2026');
  });
  it('labels quarters and retains the old month/year labels', () => {
    expect(bucketLabel('2025-04-01', 'quarter')).toBe('Q2/2025');
    expect(bucketLabel('2026-10-01', 'quarter')).toBe('Q4/2026');
    expect(bucketLabel('2026-11-01', 'month')).toBe('11/2026');
  });
  it('clips partial first and last ISO weeks to the selected range', () => {
    expect(bucketRange('2023-11-27', 'week', '2023-12-01', '2026-11-30')).toEqual({ start: '2023-12-01', end: '2023-12-03' });
    expect(bucketRange('2026-11-30', 'week', '2023-12-01', '2026-11-30')).toEqual({ start: '2026-11-30', end: '2026-11-30' });
  });
  it('handles leap months and a partial quarter without spilling into another period', () => {
    expect(bucketRange('2024-02-01', 'month', '2024-01-01', '2024-12-31')).toEqual({ start: '2024-02-01', end: '2024-02-29' });
    expect(bucketRange('2025-02-01', 'month', '2025-01-01', '2025-12-31')).toEqual({ start: '2025-02-01', end: '2025-02-28' });
    expect(bucketRange('2026-10-01', 'quarter', '2026-10-20', '2026-11-30')).toEqual({ start: '2026-10-20', end: '2026-11-30' });
  });
  it('rejects an invalid bucket and ignores a bucket outside the chosen range', () => {
    expect(() => bucketRange('2026-02-30', 'month', '2026-01-01', '2026-12-31')).toThrow();
    expect(bucketRange('2026-10-01', 'month', '2026-11-01', '2026-11-30')).toBeNull();
  });
  it('provides the approved historical period without changing existing presets', () => {
    expect(periodPreset('historical')).toEqual({ start: '2023-12-01', end: '2026-11-30' });
    expect(periodPreset('week', new Date('2024-03-01T12:00:00Z'))).toEqual({ start: '2024-02-24', end: '2024-03-01' });
  });
});
