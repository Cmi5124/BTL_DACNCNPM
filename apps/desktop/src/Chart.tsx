import { useEffect, useRef } from 'react';
import * as echarts from 'echarts/core';
import { BarChart, PieChart, LineChart } from 'echarts/charts';
import { GridComponent, TooltipComponent, LegendComponent, DataZoomComponent, type DataZoomComponentOption } from 'echarts/components';
import { CanvasRenderer } from 'echarts/renderers';
echarts.use([BarChart, PieChart, LineChart, GridComponent, TooltipComponent, LegendComponent, DataZoomComponent, CanvasRenderer]);
export type Viewport = { start: number; end: number };
type Props = { option: echarts.EChartsCoreOption; label: string; height?: number; resetKey?: string; zoomReset?: number; onClick?: (dataIndex: number) => void; onZoom?: (viewport: Viewport) => void };
export default function Chart({ option, label, height = 304, resetKey = '', zoomReset = 0, onClick, onZoom }: Props) {
  const ref = useRef<HTMLDivElement>(null), instance = useRef<echarts.ECharts | null>(null);
  const callbacks = useRef({ onClick, onZoom }); callbacks.current = { onClick, onZoom };
  useEffect(() => {
    if (!ref.current) return;
    const chart = echarts.init(ref.current); instance.current = chart;
    chart.on('click', params => { if (typeof params.dataIndex === 'number') callbacks.current.onClick?.(params.dataIndex); });
    chart.on('datazoom', () => {
      const current = (chart.getOption() ?? {}) as { dataZoom?: Viewport[] };
      const viewport = current.dataZoom?.[0];
      if (viewport) callbacks.current.onZoom?.({ start: viewport.start, end: viewport.end });
    });
    const observer = new ResizeObserver(() => chart.resize()); observer.observe(ref.current);
    return () => { observer.disconnect(); instance.current = null; chart.dispose(); };
  }, [resetKey]);
  useEffect(() => {
    const chart = instance.current;
    if (!chart) return;
    const previous = ((chart.getOption() ?? {}) as { dataZoom?: Viewport[] }).dataZoom?.[0];
    const next: echarts.EChartsCoreOption & { dataZoom?: DataZoomComponentOption[] } = { textStyle: { fontFamily: 'Segoe UI, Arial, sans-serif', color: '#65776c' }, animation: !window.matchMedia('(prefers-reduced-motion: reduce)').matches, ...option };
    if (previous && Array.isArray(next.dataZoom)) next.dataZoom = next.dataZoom.map(item => ({ ...item, start: previous.start, end: previous.end }));
    chart.setOption(next, { notMerge: true });
  }, [option, resetKey]);
  useEffect(() => { if (zoomReset) instance.current?.dispatchAction({ type: 'dataZoom', start: 0, end: 100 }); }, [zoomReset]);
  return <div className="chart" style={{ height }} role="img" aria-label={label} ref={ref} />;
}
