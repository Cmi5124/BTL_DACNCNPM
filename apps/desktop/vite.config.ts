import { defineConfig } from 'vitest/config';
import react from '@vitejs/plugin-react';
import tailwindcss from '@tailwindcss/vite';
export default defineConfig(({ mode }) => ({
  plugins: [react(), tailwindcss()],
  server: {
    port: 5173, strictPort: true, watch: { ignored: ['**/src-tauri/**'] },
    ...(mode === 'consumer' ? { proxy: { '/api/v1': 'http://127.0.0.1:18087' } } : {}),
  },
  test: { include: ['src/**/*.test.ts'], reporters: ['default', 'json'], outputFile: '../../artifacts/test-results/vitest.json' },
}));
