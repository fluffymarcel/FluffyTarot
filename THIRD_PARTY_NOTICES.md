# Third-Party Notices

FluffyTarrot application code is provided under the MIT License in `LICENSE`. Artwork and other content have separate rights and are listed in `CREDITS.md` and the asset catalog.

The package includes [THIRD_PARTY_LICENSES.txt](src-tauri/resources/THIRD_PARTY_LICENSES.txt) with identifiers, declared licenses, upstream license texts and notices for the locked Cargo graph and the installed Windows frontend packages. The statically linked WebView2 loader matches Microsoft SDK 1.0.3800.47. Its upstream LICENSE and NOTICE are included. The Evergreen runtime is installed separately.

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

The base package contains no font binaries or model weights. The app uses system fonts, and optional GGUF weights and the llama.cpp CPU runtime are separate downloads. The model remains experimental. The runtime's original notices stay with it.

The [artwork credits](CREDITS.md) record the Heartspun permission scope, RWS archive, wallpaper publications and derived images, and the app icon's owner-confirmed permission. Interface frames and ornaments are original SVG and CSS.
