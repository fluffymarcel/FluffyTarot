# Third-Party Notices

FluffyTarrot application code is provided under the MIT License in `LICENSE`. Artwork and other content have separate rights and are listed in `CREDITS.md` and the asset catalog.

The following direct software dependencies are used by the current locked manifests. Their transitive dependencies have their own licenses; this concise inventory is not a substitute for the full generated license inventory required before a public release.

| Component | Locked version | License | Project |
| --- | --- | --- | --- |
| Tauri | 2.13.0 | MIT OR Apache-2.0 | [tauri.app](https://tauri.app/) |
| Tauri Opener plugin | 2.7.2 | MIT OR Apache-2.0 | [tauri-apps/plugins-workspace](https://github.com/tauri-apps/plugins-workspace) |
| rusqlite | 0.43.0 | MIT | [rusqlite](https://github.com/rusqlite/rusqlite) |
| reqwest | 0.13.5 | MIT OR Apache-2.0 | [reqwest](https://github.com/seanmonstar/reqwest) |
| serde / serde_json | 1.0.229 / 1.0.149 | MIT OR Apache-2.0 | [serde-rs](https://github.com/serde-rs/serde) |
| Svelte | 5.57.1 | MIT | [svelte.dev](https://svelte.dev/) |
| Vite | 8.4.1 | MIT | [vite.dev](https://vite.dev/) |
| TypeScript | 6.0.3 | Apache-2.0 | [typescriptlang.org](https://www.typescriptlang.org/) |
| SQLite amalgamation (bundled by rusqlite) | determined by locked rusqlite build | Public domain | [sqlite.org](https://sqlite.org/) |

The application does not include telemetry SDKs. Optional model downloads are a user-initiated network operation; normal tarot readings and saved reading history remain local. The current experimental model candidate is not approved for normal readings, and user-facing download controls remain gated pending the quality and size requirements.

## Release gate

Before distributing a public release, generate and review a complete notice inventory for every package in `pnpm-lock.yaml` and `src-tauri/Cargo.lock`, including transitive dependencies and bundled system components. Verify the license metadata against the upstream package sources and preserve any required notices. This repository file intentionally does not claim that transitive-license review has been completed.
