# Project instructions

- Build FURRY ARCANA as an offline-first Windows and Linux desktop app using Tauri 2, Rust, Svelte 5, strict TypeScript, Vite, pnpm, and SQLite via bundled `rusqlite`.
- Keep tarot domain logic independent from UI and AI. Keep all shipped artwork local and licensed; never treat research references as permissions.
- Follow `docs/ARCHITECTURE.md`, `docs/ROADMAP.md`, and the active prompt in `prompts/В_работе/` when relevant. Read only the topic docs needed for a task.
- Do not add AI-generated art, telemetry, remote UI assets, fake functionality, or dependencies without a concrete need.
- Do not claim builds or platform support without verifying them. Do not run tests or builds unless the user asks.
- Use stable IDs, validated structured content, accessible UI, and preserve user data. Record significant architecture changes in `docs/DECISIONS.md`.
