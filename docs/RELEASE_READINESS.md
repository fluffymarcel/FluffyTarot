# Release readiness

## Stabilization 02.2 — Rust and SQLite

Verification ran on Windows on `integration/beta-0.1.2` after `f27a430f086abe7887d40a242be7503f197c3c84`. Cargo reused the existing project target directory. SQLite tests used disposable files. The optional inference fixture used a pre-existing, hash-verified model and runtime as read-only inputs for disposable profiles.

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Failed on the existing formatting baseline. Both runs reported 491 hunks across 22 files. No repository-wide reformat was applied. |
| `cargo check --locked --manifest-path src-tauri/Cargo.toml` | Passed. Existing `DrawService` warnings cover two private bounds and an unused non-test constructor. |
| `cargo test --locked --manifest-path src-tauri/Cargo.toml` | Passed with 116 tests passed, zero failed, and one intentionally ignored test that requires the public GitHub release asset. |

### Data integrity

- Yumiko v1 fixtures cover migration of the original conversation ID, message IDs, roles, text, timestamps, reply links, and insertion order. Tests exercise create, list, save, loading a different conversation, reopen, deletion and cascade, and checks for cross-conversation references and late replies. An orphaned v1 reply fixture checks rollback of migration DDL and preservation of the original row and schema version.
- The Tarot fixture restores a saved reading from a v1 database and snapshot JSON without `visualDeck`, using the legacy Heartspun fallback. The saved draw and snapshot metadata are checked after v2 opens. Existing tests cover history reservations, duplicate prevention, and invalid or future-schema data.
- The two stores use separate database files. Native dialog and real-profile upgrade checks remain part of desktop acceptance.

### AI lifecycle

- Source review checked the default-off preference and Rust authorization, explicit startup and model/runtime verification, ready-service checks for chat, and invalidation of authorization on disable.
- Chat scopes the request and completed reply by conversation and request IDs. Switching or closing cancels active generation and discards stale UI responses. Closing the dialog leaves persisted history and the shared service available. The assistant save path accepts only a completed reply, so failed or cancelled generation cannot write partial model output.
- The real Windows smoke test used the pinned Qwen3-0.6B Q2_K model and llama.cpp b13043 runtime. It verified startup from installed assets after explicit opt-in, three English diagnostic cases with at least one substantive response, ready-service authorization, cancellation and service shutdown on disable, storage relocation, and rejection of a corrupted disposable model copy. The model remains unqualified for normal readings. Classic deterministic and multilingual corpus tests passed independently. The desktop chat interactions above were reviewed in source.

Desktop playback and UI behavior, Linux runtime, and release-package acceptance remain open.

## Stabilization 02.3 — Desktop acceptance

Tested on December 13, 2026, starting from integration SHA `f6037fee80bbab08249b7ccfb626a2afba742060`. The beta is still awaiting Linux desktop acceptance and a usable reply from the pinned model in Yumiko Chat.

### Windows x64

Windows 24H2 build 26100.10248 with WebView2 Evergreen 158.0.4370.61. The standard Portable executable was built from the integration checkout and the previously verified integrated `dist/`. The Cargo profile `desktop-acceptance` inherited `dev` with debug symbols and incremental compilation disabled. The profile used the existing project target. The binary was assembled with the same six files as the packaging workflow, then extracted and run from a new folder.

```powershell
$env:TAURI_CONFIG = Get-Content -Raw src-tauri/tauri.windows-portable.conf.json
cargo build --locked --manifest-path src-tauri/Cargo.toml --features tauri/custom-protocol --profile desktop-acceptance --config $profile
Compress-Archive -Path (Join-Path $stage '*') -DestinationPath $zip -CompressionLevel Optimal
Expand-Archive -LiteralPath $zip -DestinationPath $extract
```

- `FluffyTarrot-Windows-x64-acceptance.zip` SHA-256 `c12f68ef4b320df9cb6e0abf889693aeee0ddca8336d90f1c6daee5d0f9707a7`. Extracted executable SHA-256 `7d65e944d15b14ce54cdcba6aa7247344d0fc227fb7a7cfad30b2120c42e8531`. This is a local acceptance build.
- Settings and AI used a second build with the same Portable override and temporary identifier `org.furryarcana.stabilization023.verifyfd65`. This separated its managed AI directory from the real profile. Its pre-fix executable SHA-256 was `9c1379da5dc7fb86fc1fc048640504df267bd546021fb2d15c4b0f94d8b78dcd`. The rebuilt executable with the reply-validation fix had SHA-256 `5f7c31c76d1ca978479bacdfc8c7a31aa07e4afd812da29bb3483818d1d1d772`.
- Launched the executables with process-local HTTP/HTTPS and WebView2 proxies pointed to `127.0.0.1:9`, with localhost bypassed for application IPC and local inference. WebView2 exposed local automation ports 49371 and 49372. The app update command returned `offline` while the Archive and Classic reading flow operated. The host network and system appearance settings were left alone. Both intermediate restarts completed. During final cleanup the instrumented processes stayed alive after a close request and were stopped by their recorded PIDs. A clean Archive launch without the DevTools listener closed normally. Exit behavior after the complete workflow remains unverified without instrumentation.

| Runtime check | Result |
| --- | --- |
| Portable, Archive, and Classic | Passed. Open Archive, begin a reading, enter “What should I reflect on about my relationships today?”, continue with limited context, select Single Card Reflection, review and draw. Journal opened the saved reading. After a graceful process restart, the same reading ID and reversed Nine of Wands restored from the portable database. |
| Settings and modes | Passed in the isolated WebView. With System selected, WebView media emulation changed the applied Light and Dark scheme. Explicit modes ignored emulated changes. Light mode, Unicorn style, and mascot visibility survived process restart. The physical Windows appearance setting was not toggled. |
| Yumiko styles and playback | Passed. Settings rendered Main, Capri, Misty, and Unicorn atlas URLs. The Archive companion greeted, idled, ran to the opposite side after activation, jumped, and returned to idle. Hiding and navigation removed the companion. Emulated reduced motion held the initial idle frame and blocked movement. |
| AI availability and controls | Passed. Fresh Settings showed AI off with a verified copied Qwen3-0.6B Q2_K model and llama.cpp b13043 runtime installed. Opt-in alone left the service stopped. Start model reached ready, and opt-out returned it to stopped. The original local model and runtime were used only as copy sources. |
| Chat lifecycle | Passed for opening, sending the user turn, switching conversations, stopping with no partial assistant save, closing without stopping the ready service, reopening, and restoring the selected history after a full restart. A successful normal assistant reply remains blocked by the model behavior below. |

**Reproduced chat failure.** In a fresh conversation with the pinned model ready, send “Hello Yumiko Please say hello in one short sentence”. Before the fix, the desktop app displayed and saved two `</think>` delimiters as an assistant turn. The validator handled opening reasoning tags, but accepted the letters in an unmatched closing delimiter as reply text. The fix strips closing reasoning delimiters and rejects output without usable text. After rebuilding, the same prompt and “Write one word: Hello.” both produced the existing friendly error, with only their user turns in SQLite. The targeted `cargo test --locked --manifest-path src-tauri/Cargo.toml --lib reply_discards_reasoning_and_rejects_delimiter_only_output` passed. The pinned model remains experimental and unqualified for normal Tarot readings.

### Linux x86_64

Ubuntu 24.04.5 LTS (Noble) on WSL2, x86_64, with WSLg display sockets and GTK 3.24.41. WebKitGTK 4.1 was absent. There was no integrated Linux package available. The official [0.1.1 Preview](https://github.com/fluffymarcel/FluffyTarot/releases/tag/v0.1.1) `FluffyTarrot_0.1.1_amd64.deb` was used for a package preflight only. SHA-256 `7f42a1a3979bb95203c5911ecccf4a75b5e7dc318b741329333d48e7be233966` matched GitHub. The release also lists AppImage, RPM, and Pacman packages. Those formats were not executed.

In Ubuntu, `dpkg-deb --field` reported `amd64` and dependencies on `libwebkit2gtk-4.1-0` and `libgtk-3-0`. Ran `dpkg-deb -x <verified.deb> <scratch>` and `timeout 8s <scratch>/usr/bin/furry-arcana` with disposable Home and XDG directories. The loader exited 127 with `libwebkit2gtk-4.1.so.0: cannot open shared object file`. System installation, graphical startup, scaling and clipping, navigation, dialogs, scheme changes, and restart persistence remain unverified. The attempted start used the public preview, so the loader result is an environment prerequisite check and does not establish a beta regression.
