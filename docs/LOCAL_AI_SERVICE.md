# Local model service

Classic Tarot stays the default. In Settings → Local AI, download the verified GGUF and CPU runtime separately. Turn on **Enable Yumiko AI**, then select **Start model** to load the model into the app-managed service. The opt-in is saved for the profile. Start is required each session. The UI shows Ready after the runtime returns a successful health check and passes authenticated API checks. **Run model test** displays a short local response. The experimental action on a completed reading applies to that reading and keeps the saved Classic interpretation. Turning AI off cancels inference and stops the service. The installed assets stay available for later use.

## Runtime and qualification

- The existing llama.cpp CPU archives remain pinned to build **b13043**, commit **6606b17dd**. The Windows x64 launcher is `llama-server.exe`, SHA-256 `af418a9d7aa3330cd7d1e7736a3b529cc981297db3f240d9f772dd2b305d6908`. The Ubuntu x64 archive contains `llama-server` and its libraries. [Pinned release](https://github.com/ggml-org/llama.cpp/releases/tag/b13043)
- Start verifies the GGUF and installed runtime files against pinned SHA-256 manifests. Linux aliases must match the exact relative links in the verified archive. The child binds to a dynamic loopback port, uses an ephemeral Rust-managed API key and disables the browser UI and agent features. Requests go through a fixed loopback-only HTTP client with redirects and proxies disabled. Stop and normal app exit reap the child. The health route only reports readiness. The authenticated completion endpoint receives the inference prompt.
- Qwen3-0.6B Q2_K stays **rejected** for ordinary readings. It exceeds the 250 MB gate and lacks a qualifying Russian, Ukrainian and tarot-grounding result. The smoke test only proves model transport and text generation. An experimental response must pass the existing locale, schema, and immutable draw-reference checks. Owner approval and held-out evaluation are outstanding.

## Storage

The default is `local_data_dir()/org.furryarcana.twilightarchive/FluffyTarrot/local-ai`. Tauri resolves the per-user local data directory to Local AppData on Windows and the XDG data directory on Linux. Windows Portable keeps reading history and its WebView profile in `app-data` beside the executable. Keep that directory with the executable when moving the app. The AI installation stays in the per-user location. First use creates `models`, `runtime`, `cache`, `staging`, and `logs`. Downloads write partial files in staging and install only after their checks pass.

On first access after an upgrade, the manager reads a previous custom-location pointer or verifies the older default's files against the current pins. The default migration copies verified files and keeps the previous installation. A missing marker can be rebuilt after verification. A conflicting or corrupt file pauses migration and is retained. The per-user location record stores schema version 1, the root, the pinned relative artifact paths, model revision and checksum, and runtime version and archive checksum. The CPU runtime has no GPU or device preference.

If a custom directory is unavailable, an explicit Restore default location switches back to the per-user directory and leaves the inaccessible path alone. A new custom location must be outside the Portable executable's folder. A previous installation available only at the legacy path can still be used while resolving migration. New downloads require persistent storage.

The native picker selects a parent folder and FluffyTarrot creates a dedicated `FluffyTarrot-local-ai` child there. Migration checks free space, verifies the current artifacts, copies the installed pins into staging, verifies the copies and only then replaces the saved location pointer. Restore default uses the same operation. Both operations preserve the previous installed files. Downloads and migration are blocked during incompatible operations. A conflicting destination file must be resolved before migration can proceed.

The native picker uses Tauri’s backend dialog API. The WebView has no general filesystem or dialog permission. The dialog plugin uses the GTK bindings compatible with the existing Tauri version. Its dependency requires Rust 1.94, so the declared minimum is 1.94. The workspace stable toolchain remains in use.

## Phase E Windows Portable verification before moving AI data

- The `windows-zip` verifier accepted the 27,154,377-byte candidate. Its SHA-256 is `8f6d7d7d49c470addf89bfee29a950f1481e9f19c0827641c583305161343bf3`. The clean extraction reached Archive before creating the optional AI directory. A separate disposable profile downloaded the model and runtime from their pins. The final executable accepted the verified assets and loaded the service on explicit Start.
- In the final Windows run, Start created the child at 1,752 ms and passed readiness at 3,474 ms. A subsequent Start passed readiness at 1,407 ms. The test prompt produced its first token at 89 ms and completed at 1,572 ms. The response consisted mostly of punctuation and repeated thinking markers. The experimental reading produced its first token at 1,584 ms and completed at 3,642 ms. The grounding validator rejected it with `GeneratedCanonicalLabel`, and the Classic result stayed available.
- Cancellation left the service ready. Stop reaped the process in 131 ms. Closing the app with the model loaded also reaped the process. An unauthenticated request to the protected loopback route returned HTTP 401 and the authenticated request returned HTTP 200.
- On Windows, the native picker copied 296,237,984 model bytes and 67,353,437 runtime bytes. Both installations were recognized after restarting the app with the custom location. Restore default returned to the original path with both assets available. Replacing the prior Portable executable with the final candidate preserved a saved reading, a card frame preference, and both the GGUF and server file hashes.
- All 29 targeted Rust tests passed, including an actual-server migration test with a verified fixture. The final Svelte check reported zero errors and warnings. English, Russian and Ukrainian service headings were exercised in the final Portable build. The Linux archive checksum, executable and library aliases were verified. Linux execution and the Linux picker still need platform testing.

## Startup measurements

Measurements used Windows Portable ZIP extractions, a loopback WebView2 probe, and the existing opt-in Rust startup checkpoints. Cold here means a new app data profile. The OS file cache and background activity were uncontrolled.

| Windows metric | Previous bundled build | Phase E |
| --- | ---: | ---: |
| Cold launch to Archive button available | 2,038 ms | 2,108 ms |
| First warm launch to Archive button available | 1,023 ms | 1,102 ms |
| Settings from a running Archive in the update test | 267 ms | 258 ms |

In the measured Phase E cold run, the process launch returned at 1,370 ms, the WebView target was observed at 1,946 ms, and navigation reached DOM interactive 77 ms after navigation began. Tauri recorded setup entry at 515 ms, Classic readiness at 548 ms, and AI state registration at 551 ms on its internal clock. A later warm launch reached Archive at 883 ms. The 2-second cold and 1-second warm targets were missed in the paired samples. The trace places the delay around process and WebView startup. The Classic catalogs and SQLite each took under 16 ms, and starting the app did not load a model. Defender overhead was not isolated.

The final optimized Rust build took 4 min 20 sec with existing dependency caches. Staging, compression, manifest verification, and extraction with an executable hash comparison took about 5.4 sec. An independent, clean Rust target compiled offline in 2 min 40 sec without clearing the project's caches. Vite reported 111.3 sec to listen on the first development run, before Tauri launched Cargo.

## Portable relocation verification

An optimized verification ZIP used a distinct Tauri identifier to isolate its per-user AI files. The test replaced the preceding optimized Portable executable, then moved the entire extracted folder with its reading profile. The replacement and relocation preserved the saved reading, its Classic interpretation, a frame preference, and SHA-256 hashes for all 55 installed model and runtime files. The runtime started from the copied assets with an outbound-blocking test proxy. A separate upgrade adopted a previously selected custom root into the new versioned record and started the runtime from that directory.

| Windows metric | Previous Portable | Relocation candidate |
| --- | ---: | ---: |
| Fresh profile launch to Archive | 2,517 ms | 2,471 ms |
| Warm launch to Archive | 1,410 ms | 1,477 ms |

The relocated runtime passed readiness in 2,288 ms. The first Start after upgrading created the child at 731 ms and passed readiness at 3,524 ms. A smoke request emitted its first token at 165 ms and completed at 4,644 ms. The candidate remains rejected for ordinary readings.

The optimized Rust build took 9 min 39 sec. Vite's production build took 19.88 sec. ZIP staging, compression, manifest verification and extraction with a binary hash comparison took 5.4 sec. A scoped incremental Rust test build took 1 min 5 sec. The development server reached its listener in 1.108 sec in a run with the optimizer change. A separate Svelte hot-update fixture took 190 ms. The measurements do not establish that the historic 30-minute build delays are resolved.

A subsequent debug Portable build verified recovery from an unavailable custom location and the native picker checks. The final debug ZIP is 29,420,697 bytes with SHA-256 `0efd56021a892c57759566bb062f73b84dd490b01e1b9adc2d005151235d36aa`. Both verification packages used the separate test identifier.
