export type Granularity = 'day' | 'month' | 'year';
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
export function bucketLabel(bucket: string, group: Granularity) { const [year, month, day] = bucket.split('-'); return group === 'year' ? year : group === 'month' ? `${month}/${year}` : `${day}/${month}`; }
export function periodPreset(preset: string, now = new Date()) {
  const today = vietnamDateTime(now).slice(0, 10), [year, month] = today.split('-');
  if (preset === 'month') return { start: `${year}-${month}-01`, end: today };
  if (preset === 'year') return { start: `${year}-01-01`, end: today };
  const end = new Date(`${today}T00:00:00Z`); end.setUTCDate(end.getUTCDate() - (preset === 'week' ? 6 : 29));
  return { start: end.toISOString().slice(0, 10), end: today };
}
