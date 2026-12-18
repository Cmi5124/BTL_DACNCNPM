import { describe, it, expect } from 'vitest';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import AgentAnswer from '../AgentAnswer';
import type { AgentResponse, AgentSource, Row } from '../api';
import { agentCell, agentTables } from './agentTables';

function source(tool: string, data: Row): AgentSource { return { tool, data, authority: 'LIVE_DATABASE', source: 'Fixture', as_of: '2026-11-30T00:00:00Z', scope: {}, partial: false }; }
describe('Authorized Agent list tables', () => {
  it('shows physical SKU quantities and does not mislabel omitted collections as empty data', () => {
    const tables = agentTables([source('get_storage', { operation: 'find_product', items: { records: [{ code: 'WH001-A-01-R01-T01-B01', sku_quantity: 12 }], total: 3, limit: 1, truncated: true }, movements: { records: [], total: 10, omitted_by_budget: true } })]);
    expect(tables).toHaveLength(1); expect(tables[0].rows[0].sku_quantity).toBe(12); expect(tables[0].total).toBe(3); expect(tables[0].truncated).toBe(true); expect(tables[0].columns.some(c => c.key === 'sku_quantity')).toBe(true);
    expect(agentCell('FULL', 'status')).toBe('Đầy');
  });
  it('preserves product names, separate warehouse rows, quantities and source order', () => {
    const rows = [{ sku: 'SP001', name: 'Bàn phím', warehouse_code: 'WH002', quantity: 0, recommended_quantity: 20 }, { sku: 'SP001', name: 'Bàn phím', warehouse_code: 'WH001', quantity: 4, recommended_quantity: 16 }];
    const [table] = agentTables([source('get_inventory_alerts', { positions: { records: rows, returned: 2, total: 216, limit: 2, page: 1, truncated: true } })]);
    expect(table.rows).toEqual(rows); expect(table.rows[0]).toBe(rows[0]); expect(table.total).toBe(216); expect(table.truncated).toBe(true);
    expect(table.columns.map(c => c.label)).toContain('Sản phẩm'); expect(table.context).toBe('Tồn kho hiện tại');
  });
  it('renders every existing business-list projection, including multi-collection tools', () => {
    const cases: [string, string[]][] = [['get_inventory_summary', ['positions']], ['get_inventory_alerts', ['positions']], ['get_restock_recommendations', ['recommendations']], ['get_top_outbound_products', ['ranking']], ['get_warehouse_comparison', ['current_positions', 'period_flows']], ['get_category_summary', ['categories']], ['get_product_history', ['positions', 'timeline', 'daily_rolling']], ['get_purchase_price_trend', ['monthly_prices']], ['get_slow_moving_products', ['positions']], ['get_dead_stock_products', ['positions']]];
    for (const [tool, keys] of cases) {
      const data = Object.fromEntries(keys.map(key => [key, { records: [{ sku: 'SP001' }], total: 1 }]));
      expect(agentTables([source(tool, data)])).toHaveLength(keys.length);
    }
    expect(agentTables([source('get_stock_movements', { records: [{ sku: 'SP001' }], has_more: true })])[0].truncated).toBe(true);
  });
  it('does not turn unapproved or malformed payloads into business facts', () => {
    const unapproved = { ...source('get_inventory_alerts', { positions: { records: [{ quantity: 999 }] } }), authority: 'MODEL' };
    expect(agentTables([unapproved, source('unknown_tool', { records: [{ quantity: 999 }] }), source('get_inventory_alerts', { positions: null })])).toEqual([]);
    const [table] = agentTables([source('get_inventory_alerts', { positions: { records: [null, 'not a row'], total: '999' } })]);
    expect(table.rows).toEqual([]); expect(table.total).toBeNull(); expect(agentCell(null, 'quantity')).toBe('—'); expect(agentCell(0, 'quantity')).toBe('0'); expect(agentCell({}, 'text')).toBe('—');
  });
  it('formats exact money and business dates without replacing null with zero', () => {
    expect(agentCell('999999999999999999.500000', 'money')).toContain('1.000.000.000.000.000.000');
    expect(agentCell('2026-11-30T17:30:00Z', 'datetime')).toContain('1/12/2026');
    expect(agentCell('invalid', 'date')).toBe('—'); expect(agentCell(null, 'money')).toBe('—');
  });
  it('shows an accessible empty table and escapes names as React text', () => {
    const result: AgentResponse = { status: 'SUPPORTED', answer: 'Đã tra cứu.', model_status: 'degraded', planner: 'deterministic', model_assisted_planning: 'DISABLED_EXECUTION_AUTHORITY', trace: {}, data: [source('get_top_outbound_products', { ranking: { records: [{ sku: 'SP001', name: '<img src=x onerror=alert(1)>', quantity: 5 }], total: 1 } })] };
    const html = renderToStaticMarkup(createElement(AgentAnswer, { question: 'Hàng bán chạy?', result }));
    expect(html).toContain('<table>'); expect(html).toContain('scope="col"'); expect(html).toContain('Số lượng xuất'); expect(html).toContain('&lt;img'); expect(html).not.toContain('<img'); expect(html).not.toContain('dangerouslySetInnerHTML');
    result.data = [source('get_top_outbound_products', { ranking: { records: [], total: 0 } })];
    expect(renderToStaticMarkup(createElement(AgentAnswer, { question: 'Danh sách', result }))).toContain('Không có bản ghi phù hợp');
  });
});
