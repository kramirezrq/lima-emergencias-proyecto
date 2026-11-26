/// <reference types="vitest/config" />
import { defineConfig } from 'vite';

// Tauri sirve `ui/dist` en producción y espera el servidor de desarrollo en el puerto 5173.
export default defineConfig({
  clearScreen: false,
  server: { port: 5173, strictPort: true, host: '127.0.0.1' },
  envPrefix: ['VITE_', 'TAURI_ENV_'],
  build: {
    // WebView2 (Windows) es Chromium; WebKitGTK y WKWebView (Linux y macOS) usan Safari 16+.
    target: ['es2022', 'chrome110', 'safari16'],
    chunkSizeWarningLimit: 1500,
  },
  test: { environment: 'node', include: ['src/**/*.test.ts'] },
});
