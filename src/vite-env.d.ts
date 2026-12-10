/// <reference types="vite/client" />

declare module '*.css' {}

declare module 'virtual:cyberpunk-artwork' {
  const artwork: Readonly<Record<string, { url: string; attribution: string; source?: string }>>;
  export default artwork;
}
