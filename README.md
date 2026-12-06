# FURRY ARCANA

**The Twilight Archive · Сумеречный Архив**

An offline-first tarot desktop app for Windows and Linux, built around a reliable 78-card system, contextual readings, independent deck content, and Nox, a silver-fox archivist. Its reading engine is intended to work without AI or a network connection. This repository is the Phase 0 foundation; readings, persistence, and card artwork are not implemented yet.

## Project status

The repository contains a Tauri 2 + Rust shell, a Svelte 5 + TypeScript + Vite interface, and the initial 78-card Rust domain catalog with validation rules. Secure drawing, interpretations, persistence, chats, onboarding, and AI are not implemented yet. SQLite is planned through bundled `rusqlite`; no deck artwork is shipped. See [the roadmap](docs/ROADMAP.md) for actual progress and limitations.

## Development

Install Node.js LTS, pnpm, Rust stable with the MSVC toolchain, and the Windows C++ Build Tools and WebView2 runtime (Windows). Linux development also needs the system libraries listed in the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).

```powershell
pnpm install
pnpm tauri dev
```

The repository targets a Windows portable ZIP and installer, plus Linux AppImage and DEB packages. These release formats have not yet been built or verified.

## Artwork and licenses

Code is offered under the MIT License. Artwork licenses are separate. Research candidates in `docs/ASSET_RESEARCH.md` are not approved for redistribution. See `docs/ASSET_CREDITS.md` and `content/asset-catalog.json` before adding any artwork.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md), [the architecture](docs/ARCHITECTURE.md), and [project instructions](AGENTS.md).
