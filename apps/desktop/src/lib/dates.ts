export type Granularity = 'day' | 'week' | 'month' | 'quarter' | 'year';
export type GranularitySelection = 'auto' | Granularity;
export function inclusiveDays(start: string, end: string): number | null {
  const first = new Date(`${start}T00:00:00Z`), last = new Date(`${end}T00:00:00Z`);
  if (![start, end].every(value => /^\d{4}-\d{2}-\d{2}$/.test(value)) || !Number.isFinite(first.getTime()) || !Number.isFinite(last.getTime()) || first.toISOString().slice(0, 10) !== start || last.toISOString().slice(0, 10) !== end || last < first) return null;
  return (last.getTime() - first.getTime()) / 86400000 + 1;
}
export function autoGranularity(start: string, end: string): Granularity | null {
  const days = inclusiveDays(start, end);
  return days == null ? null : days <= 31 ? 'day' : days <= 180 ? 'week' : 'month';
}
export function detailGranularity(group: Granularity): Granularity {
  return group === 'year' ? 'quarter' : group === 'quarter' ? 'month' : 'day';
}
export function vietnamDateTime(now = new Date()) {
  const values = Object.fromEntries(new Intl.DateTimeFormat('en-CA', { timeZone: 'Asia/Ho_Chi_Minh', year: 'numeric', month: '2-digit', day: '2-digit', hour: '2-digit', minute: '2-digit', hourCycle: 'h23' }).formatToParts(now).map(part => [part.type, part.value]));
  return `${values.year}-${values.month}-${values.day}T${values.hour}:${values.minute}`;
}
export function businessInstant(local: string) {
  if (!/^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}$/.test(local)) throw new Error('Ngày giờ nghiệp vụ không hợp lệ');
  const date = new Date(`${local}:00+07:00`);
  if (!Number.isFinite(date.getTime()) || vietnamDateTime(date) !== local) throw new Error('Ngày giờ nghiệp vụ không hợp lệ');
  return date.toISOString();
}
export function bucketLabel(bucket: string, group: Granularity, includeYear = false) {
  const [year, month, day] = bucket.split('-');
  if (group === 'year') return year;
  if (group === 'quarter') return `Q${Math.floor((Number(month) - 1) / 3) + 1}/${year}`;
  if (group === 'month') return `${month}/${year}`;
  if (group === 'week') {
    const thursday = new Date(`${bucket}T00:00:00Z`);
    thursday.setUTCDate(thursday.getUTCDate() + 4 - (thursday.getUTCDay() || 7));
    const isoYear = thursday.getUTCFullYear();
    const week = Math.ceil(((thursday.getTime() - Date.UTC(isoYear, 0, 1)) / 86400000 + 1) / 7);
    return `W${String(week).padStart(2, '0')}/${isoYear}`;
  }
  return `${day}/${month}${includeYear ? `/${year}` : ''}`;
}
export function bucketRange(bucket: string, group: Granularity, selectedStart: string, selectedEnd: string) {
  const first = new Date(`${bucket}T00:00:00Z`);
  if (!/^\d{4}-\d{2}-\d{2}$/.test(bucket) || !Number.isFinite(first.getTime()) || first.toISOString().slice(0, 10) !== bucket) throw new Error('Kỳ báo cáo không hợp lệ');
  const next = new Date(first);
  if (group === 'year') next.setUTCFullYear(next.getUTCFullYear() + 1);
  else if (group === 'quarter') next.setUTCMonth(next.getUTCMonth() + 3);
  else if (group === 'month') next.setUTCMonth(next.getUTCMonth() + 1);
  else next.setUTCDate(next.getUTCDate() + (group === 'week' ? 7 : 1));
  next.setUTCDate(next.getUTCDate() - 1);
  const start = bucket < selectedStart ? selectedStart : bucket;
  const last = next.toISOString().slice(0, 10);
  const end = last > selectedEnd ? selectedEnd : last;
  return start <= end ? { start, end } : null;
}
export function periodPreset(preset: string, now = new Date()) {
  if (preset === 'historical') return { start: '2023-12-01', end: '2026-11-30' };
  const today = vietnamDateTime(now).slice(0, 10), [year, month] = today.split('-');
  if (preset === 'month') return { start: `${year}-${month}-01`, end: today };
  if (preset === 'year') return { start: `${year}-01-01`, end: today };
  const end = new Date(`${today}T00:00:00Z`); end.setUTCDate(end.getUTCDate() - (preset === 'week' ? 6 : 29));
  return { start: end.toISOString().slice(0, 10), end: today };
}
