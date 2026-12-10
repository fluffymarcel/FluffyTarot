import type { Plugin } from 'vite';

export function artworkPluginFor(command: 'build' | 'serve'): Plugin;
