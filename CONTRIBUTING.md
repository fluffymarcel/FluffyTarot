# Contributing

Contributions are welcome as the project develops. Before starting a large change, check `docs/ROADMAP.md` and open a focused discussion or issue.

## Principles

- Keep the core usable offline and independent from AI.
- Keep tarot domain rules out of Svelte components.
- Validate content against `content/schemas/` and use stable IDs.
- Include only locally distributed artwork when its exact license permits the intended use; record credits and permissions first.
- Preserve accessible contrast, keyboard use, reduced motion, and localized UI conventions.
- Do not add telemetry, required accounts, generated art, or speculative dependencies.

## Local setup

Install Node.js LTS, pnpm, Rust stable/MSVC, and the platform prerequisites. Reuse the existing dependencies or run `pnpm install --frozen-lockfile` in the repository root when restoration is needed. Start the app with `pnpm tauri dev`. [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/)

Use the shared build locations and cleanup checkpoints in the [project storage policy](AGENTS.md#storage-hygiene).

Please describe the change and any manual verification in your pull request. Do not report a platform build as verified unless it was built on that platform.
