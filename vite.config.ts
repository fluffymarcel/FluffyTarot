import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vite';

export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  // Keep this in lockstep with src-tauri/tauri.conf.json's devUrl.
  // Bind to loopback only and fail rather than silently selecting another port.
  server: { host: '127.0.0.1', port: 1420, strictPort: true, allowedHosts: ['127.0.0.1', 'localhost'] },
  envPrefix: ['VITE_', 'TAURI_'],
  build: { target: 'es2022' }
});
