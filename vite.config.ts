import { fileURLToPath, URL } from 'node:url';

import react from '@vitejs/plugin-react';
import { defineConfig } from 'vitest/config';

const devServerPort = 1420;

// Tauri drives the dev server, so the port must be fixed and the terminal output
// must stay visible for Rust-side errors.
export default defineConfig({
  plugins: [react()],
  // The layout contract tests in src/ui read stylesheets as text (`?raw`); without
  // this, Vitest replaces every CSS import with an empty string.
  test: { css: true },
  resolve: {
    alias: {
      '@': fileURLToPath(new URL('./src', import.meta.url)),
    },
  },
  clearScreen: false,
  server: {
    port: devServerPort,
    strictPort: true,
    host: '127.0.0.1',
    watch: {
      ignored: ['**/src-tauri/**'],
    },
  },
  envPrefix: ['VITE_', 'TAURI_ENV_'],
  build: {
    // Windows targets WebView2 (Chromium) and Android targets Chromium, so a
    // modern baseline keeps bundles small without polyfills.
    target: 'chrome105',
    sourcemap: true,
  },
});
