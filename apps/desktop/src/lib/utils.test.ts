import { describe, it, expect } from 'vitest';
import { vnd, qty, display } from './utils';
describe('Vietnamese formatting', () => {
 it('formats golden valuation', () => expect(vnd('95350000.000000')).toContain('95.350.000'));
 it('handles zero and invalid input', () => { expect(qty(0)).toBe('0'); expect(vnd('invalid')).toBe('—'); expect(display(null)).toBe('—'); });
 it('preserves strings for React text rendering', () => expect(display('<script>alert(1)</script>')).toBe('<script>alert(1)</script>'));
 it('formats large money without floating point loss', () => { expect(vnd('999999999999999999.500000')).toContain('1.000.000.000.000.000.000'); expect(vnd('1.500000')).toContain('2'); });
});
