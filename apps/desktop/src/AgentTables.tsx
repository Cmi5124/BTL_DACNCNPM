import type { AgentTable } from './lib/agentTables';
import { agentCell } from './lib/agentTables';
import { qty } from './lib/utils';

export default function AgentTables({ tables }: { tables: AgentTable[] }) {
  return <div className="agent-tables">{tables.map(table => <section className="agent-result" key={table.id} aria-label={table.title}>
    <div className="agent-result-heading"><h3>{table.title}</h3><span>{table.context}</span></div>
    {table.note && <p className="muted small">{table.note}</p>}
    <div className="table-scroll" role="region" aria-label={'Bảng ' + table.title} tabIndex={0}><table>
      <caption className="sr-only">{table.title}</caption>
      <thead><tr><th scope="col">STT</th>{table.columns.map(column => <th scope="col" key={column.key} className={['quantity', 'money', 'decimal'].includes(column.format || '') ? 'numeric' : undefined}>{column.label}</th>)}</tr></thead>
      <tbody>{table.rows.length ? table.rows.map((row, index) => <tr key={index}><td>{qty((table.page - 1) * table.limit + index + 1)}</td>{table.columns.map(column => <td key={column.key} className={['quantity', 'money', 'decimal'].includes(column.format || '') ? 'numeric' : undefined}>{agentCell(row[column.key], column.format)}</td>)}</tr>) : <tr><td colSpan={table.columns.length + 1} className="empty">Không có bản ghi phù hợp trong phạm vi đã chọn.</td></tr>}</tbody>
    </table></div>
    <p className="agent-result-count">Hiển thị {qty(table.rows.length)}{table.total !== null ? ' / ' + qty(table.total) : ''} bản ghi · Trang {qty(table.page)}{table.truncated ? ' · Danh sách còn kết quả hoặc đang được giới hạn.' : ''}</p>
  </section>)}</div>;
}
