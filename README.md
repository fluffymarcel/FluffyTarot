# FluffyTarrot

FluffyTarrot is an offline-first tarot reading desktop app built with Tauri, Rust, Svelte, and SQLite. It includes the complete 78-card Rider-Waite-Smith knowledge catalog and locally bundled 78-card Rider–Waite–Smith and Heartspun artwork decks, secure saved readings, and searchable card meanings.

## Credits

See the [FluffyTarrot Credits](CREDITS.md) page for artwork creators and original sources.

Code is offered under the MIT License; artwork rights are separate. Heartspun and original 1909 Rider–Waite–Smith artwork are available as independent visual decks. A separate original CSS/SVG card-frame selector never changes deck artwork. The separate Cyberpunk 2077 visual deck includes the 38 authorized in-game illustrations. Draws still use the 78-card interpretation catalog. Review [Credits](CREDITS.md), [Third-Party Notices](THIRD_PARTY_NOTICES.md), the [asset catalog](docs/ASSET_CATALOG.md), and the [attribution policy](docs/ASSET_ATTRIBUTION_POLICY.md) before redistributing a build.

## Public Preview

See [GitHub Releases](https://github.com/fluffymarcel/FluffyTarrot/releases) for the Windows x64 Portable ZIP, Linux x86_64 AppImage, DEB, RPM, Pacman package, and SHA-256 manifest. Extract the Windows ZIP to a writable folder and keep its `app-data` folder when upgrading. The app requires Microsoft Edge WebView2 Evergreen Runtime on Windows. Linux packages need runtime validation on their target distributions. The in-app checker looks for stable releases, and downloads are manual.

## Development

Install Node.js, pnpm, Rust, and the platform prerequisites listed in the [Tauri guide](https://v2.tauri.app/start/prerequisites/).

```powershell
pnpm install
pnpm tauri dev
```

See [docs/ROADMAP.md](docs/ROADMAP.md) for current implementation status and [Task 014 release readiness](docs/RELEASE_READINESS_TASK_014.md) for portable-build limits and owner acceptance steps.

See [CONTRIBUTING.md](CONTRIBUTING.md) for contribution guidance and [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for the application boundaries.

## Local verification

```powershell
pnpm check
pnpm build
cargo check --locked --manifest-path src-tauri/Cargo.toml
cargo test --locked --manifest-path src-tauri/Cargo.toml
```

The Rust and frontend checks are automated locally. Tauri desktop packaging and owner acceptance scenarios are tracked separately in the roadmap; a successful build does not imply runtime acceptance.
