import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vite';
import { artworkPluginFor } from './tools/cyberpunk-artwork.mjs';

export default defineConfig(({ command }) => ({
  plugins: [svelte(), artworkPluginFor(command)],
  clearScreen: false,
  // Keep this in lockstep with src-tauri/tauri.conf.json's devUrl.
  // Bind to loopback only and fail rather than silently selecting another port.
  server: { host: '127.0.0.1', port: 1420, strictPort: true, allowedHosts: ['127.0.0.1', 'localhost'] },
  // The desktop frontend uses ESM. Skip the dev optimizer crawl of generated Rust and release files.
  ...(command === 'serve' && {
    optimizeDeps: { noDiscovery: true, exclude: ['svelte'] },
    environments: { ssr: { optimizeDeps: { noDiscovery: true } } },
  }),
  envPrefix: ['VITE_', 'TAURI_'],
  build: { target: 'es2022' }
}));
