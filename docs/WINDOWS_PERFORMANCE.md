# Windows startup and build measurements

Baseline revision `d2efd74ce4a609d312d63ae2b6caf889d9977018`. Measurements use Windows x64 and the installed Evergreen WebView2 runtime. Cold startup means a fresh app profile, including a new WebView profile and SQLite database. The OS and build caches were left intact. Elapsed measurements use a monotonic clock in the build and WebView, with an external launch-to-DOM probe for process timing.

## Startup and frontend payload

| Measurement | Baseline | Candidate |
|---|---:|---:|
| Cold launch to interactive Archive | 2,308 ms | 1,597 ms |
| Warm launch to interactive Archive | 857 ms | 852 ms (841 ms on second warm launch) |
| Cold WebView first contentful paint, navigation-relative | 372 ms | Unavailable at probe time |
| Warm WebView first contentful paint, navigation-relative | 204 ms | 152 ms on second warm launch |
| Production entry JavaScript | 2,725,520 bytes (Vite display precision) | 680,285 bytes |

The homepage used to import both Cabinet and Settings before either was opened. Cabinet includes the entire multilingual knowledge JSON. Navigation imports now defer 2,015,732 bytes of Cabinet code and content and 42,159 bytes of Settings JavaScript. The benefit is a smaller initial payload. The first Cabinet or Settings visit now loads its local chunk on demand. The retained Vite large-chunk diagnostic describes the deferred Cabinet asset.

ReadingFlow used to query history status and both catalogs even when hidden on the Archive. It now requests the catalogs during first use. The optional AI manager used to synchronously create and inspect its directory and discover the runtime during Tauri setup. An initialized-on-demand state now defers that work until an AI status check or explicit AI action. Startup performs no AI download or model loading.

The candidate’s cold startup trace recorded Tauri setup entry at 485.715 ms, catalog loading at 9.748 ms, SQLite initialization at 16.548 ms, Classic ready at 523.559 ms, and optional AI registration at 528.247 ms. These intervals overlap the process launch and page-navigation clocks. The fresh Archive did not create `app-data/local-ai`. One cold and two warm samples are too few to characterize variance.

## Build measurements

| Stage | Baseline | Candidate |
|---|---:|---:|
| Vite production compilation, tool timer | 4.20 s | 7.61 s |
| Full Rust release compilation, previous Phase B clean archive | 4m 42s | 88 s for cached release recompilation with prebuilt frontend |
| Debug application tests, compile + lock wait + tests | — | 409.61 s wall, 0.16 s test execution |
| Rust cache reuse, same test target, no test execution | — | 1.487 s wall |
| Standalone Vite cold server and first transform | — | 22.826 s |
| Standalone Vite incremental HMR and updated transform | — | 74 ms |
| Windows staging, ZIP, integrity validation and extract check | — | 112 ms staging, 1,920 ms ZIP, 188 ms integrity, 727 ms extraction and EXE comparison |

The complete instrumented packaging run required 91.099 s for the Tauri build against the already-built frontend. The first attempt used a drive-letter URL and produced an executable without embedded frontend files. Its 301.954 s wall time includes the initial application build and is recorded separately from the usable candidate.

The observed Rust lock wait came from overlapping cargo invocations sharing the build directory. Cargo logged the lock wait before either the focused tests or release work proceeded. The release logs showed an application crate build and Windows linking with cached dependencies. The evidence does not establish the cause of the reported 30-minute incidents, Defender overhead, or a before-and-after Rust linker improvement. No compiler, linker, Defender or Rust profile setting was changed. Vite build time varied despite the much smaller entry script.

## Reproduction

1. Run `pnpm exec vite build --outDir <new-output-directory>`. Record Vite’s reported time, the timer around the process and the entry and route-chunk sizes.
2. Launch the extracted portable EXE in a fresh writable directory, then close and relaunch it in the same folder. Measure process launch to the first available Archive action. In a disposable WebView profile, browser performance entries expose navigation, DOM and paint timing. With `FLUFFYTARROT_PROFILE_STARTUP=1`, redirect stderr to measure Tauri setup entry, Classic catalog validation, SQLite open/migration, and optional AI manager registration. The probe clocks are separate from the page’s navigation clock.
3. For UI-only iteration, run `pnpm dev` and measure a real Svelte HMR update. The 74 ms result uses an isolated Svelte fixture with the repository’s Vite configuration. It measures the UI lane without a Rust process. The native Tauri watcher was not exercised with an edited Svelte file in this run.
4. For desktop development use `pnpm tauri dev` and retain the workspace’s Rust build directory. The installed CLI exposes `--no-watch` for a session where only frontend HMR is desired. Keep the package build separate from a development or test job sharing the same Cargo directory. Separate target directories enable simultaneous builds at the cost of duplicated cache storage and cold builds.
5. Run `pnpm tauri build --no-bundle --config src-tauri/tauri.windows-portable.conf.json` for packaging. Time ZIP assembly and `tools/release_artifacts.py` separately. Give Tauri a relative path to a local frontend directory if overriding `frontendDist` on Windows. A drive-letter URI-style value can select its external-URL variant, which yields an executable without embedded frontend files.

These are host-specific samples, not timing guarantees. Detailed process timing for historical runs, initial proc-macro compilation and Windows Defender scanning remains unavailable.
