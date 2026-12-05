import { useEffect, useState, type FormEvent } from 'react';
import { ChevronLeft, ChevronRight, ChevronsLeft, ChevronsRight } from 'lucide-react';
import { Button } from './components/ui/button';
import { qty } from './lib/utils';

export function pageNumbers(page: number, pages: number): (number | 'gap-left' | 'gap-right')[] {
  if (pages <= 7) return Array.from({ length: pages }, (_, i) => i + 1);
  const middle = Array.from({ length: 3 }, (_, i) => Math.min(pages - 2, Math.max(3, page)) - 1 + i);
  return [1, ...(middle[0] > 2 ? ['gap-left' as const] : []), ...middle, ...(middle[2] < pages - 1 ? ['gap-right' as const] : []), pages];
}
export default function Pagination({ page, pageSize, total, busy = false, onPage, onPageSize }: { page: number; pageSize: number; total: number; busy?: boolean; onPage: (page: number) => void; onPageSize: (size: number) => void }) {
  const pages = Math.max(1, Math.ceil(total / pageSize));
  const [jump, setJump] = useState(String(page));
  useEffect(() => setJump(String(page)), [page]);
  function go(event: FormEvent) { event.preventDefault(); const value = Number(jump); if (Number.isInteger(value) && value >= 1 && value <= pages) onPage(value); }
  return <div className="pagination-bar">
    <div className="pagination-summary"><span>{total ? `${qty((page - 1) * pageSize + 1)}–${qty(Math.min(page * pageSize, total))}` : '0'} / <b>{qty(total)}</b> bản ghi</span><label>Số dòng<select aria-label="Số dòng mỗi trang" value={pageSize} disabled={busy} onChange={e => onPageSize(Number(e.target.value))}>{[10, 25, 50, 100].map(n => <option key={n} value={n}>{n}</option>)}</select></label></div>
    <nav className="page-controls" aria-label="Phân trang">
      <Button variant="outline" size="sm" aria-label="Trang đầu" disabled={busy || page <= 1} onClick={() => onPage(1)}><ChevronsLeft size={16} /></Button>
      <Button variant="outline" size="sm" aria-label="Trang trước" disabled={busy || page <= 1} onClick={() => onPage(page - 1)}><ChevronLeft size={16} /></Button>
      {pageNumbers(page, pages).map(n => typeof n === 'number' ? <Button key={n} size="sm" variant={n === page ? 'default' : 'outline'} aria-label={`Trang ${n}`} aria-current={n === page ? 'page' : undefined} disabled={busy} onClick={() => onPage(n)}>{n}</Button> : <span className="page-ellipsis" key={n}>…</span>)}
      <Button variant="outline" size="sm" aria-label="Trang sau" disabled={busy || page >= pages} onClick={() => onPage(page + 1)}><ChevronRight size={16} /></Button>
      <Button variant="outline" size="sm" aria-label="Trang cuối" disabled={busy || page >= pages} onClick={() => onPage(pages)}><ChevronsRight size={16} /></Button>
    </nav>
    <form className="page-jump" onSubmit={go}><label htmlFor="page-jump">Đến trang</label><input id="page-jump" aria-label="Đến trang" type="number" min={1} max={pages} step={1} required value={jump} disabled={busy} onChange={e => setJump(e.target.value)} /><span>/ {qty(pages)}</span><Button type="submit" variant="outline" size="sm" disabled={busy}>Đi</Button></form>
  </div>;
}
