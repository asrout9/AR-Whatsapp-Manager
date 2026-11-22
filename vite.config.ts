import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';
import path from 'path';

export default defineConfig({
  plugins: [react()],
  resolve: {
    alias: {
      '@': path.resolve(__dirname, './src'),
    },
  },
  build: {
    outDir: 'dist',
    sourcemap: true,
    rollupOptions: {
      output: {
        manualChunks: {
          'settings': ['src/features/settings'],
          'vendor': ['react', 'react-dom', 'zustand', 'i18next', 'react-i18next'],
        },
      },
    },
  },
  server: {
    port: 1420,
    strictPort: true,
  },
});