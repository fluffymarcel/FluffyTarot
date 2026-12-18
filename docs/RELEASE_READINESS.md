# Release readiness

## Major Fix 08 — Preview stabilization

December 14, 2026. Builds on persistent Yumiko opt-in and scaling (04), verified Tarot recovery and the canonical updater (05), the two-model evaluation (06), and Windows Appearance acceptance (07). The Qwen3 Q2_K model stays experimental.

New Yumiko replies are kept as plain text. Rust rejects generated URLs and link-like markup before a reply is made available to the conversation store. Regression cases cover the reported Kenya URL, Markdown, HTML, encoded and obfuscated links, ordinary multilingual replies, and a user-provided URL. Chat rejects a token limit, interrupted stream, or unknown stop reason. Existing stored messages and user text are retained. Direct link-verification claims in English, Russian, and Ukrainian have focused regression cases as well.

The local Windows regression reached the four Yumiko styles, drag, scale, and Classic reading checks in the existing runner. An AI-ready restart in that runner exceeded its close timeout once. A separate native close while the verified model was ready completed with exit code zero. In an isolated recovered profile, Journal reopened the recovered Tarot entry, Chat restored three original messages, and explicit opt-in produced a saved friendly reply. A user URL remained intact, and an assistant write for a cancelled request was rejected. Windows also retrieved the live legacy v0.1.1 manifest and displayed the candidate's embedded identity. Same-version matching and refresh used focused updater fixtures. The public manifest still lacks a build ID and cannot prove a same-version refresh.

December 15, 2026. The five package jobs and combined manifest verification passed for source commit 18d2d3e9022567f64b215065a19281388dd9575d and build github-49335066378-1. I downloaded the original combined artifact and independently checked all five byte counts and SHA-256 hashes. The matrix extracted the payloads, checked architecture, WebKitGTK and GTK dependencies, verified their embedded build identity, and enforced the package exclusions for model weights, databases, development files, and temporary output. Windows desktop acceptance of the matrix ZIP passed. [Package matrix and archive](https://github.com/fluffymarcel/FluffyTarot/actions/runs/49335066378)

| Download | Bytes | SHA-256 |
| --- | ---: | --- |
| windows-zip | 48,791,716 | b0405a4e1c78a4c1fb049afdd491d9ea91d048423c67e3fe667d989db6627bf2 |
| appimage | 128,379,384 | b5a1e04b5440fcccad90271cbb9bd5245f5d244348edaf91e6bfdc2af179cab9 |
| deb | 50,767,744 | b69511a175565f82fb7bc194a547eb60e0615bcb2aa7e97d4e9b6a2ef6b9e229 |
| rpm | 50,772,524 | 26fe3d074c63819394569d7aad7ff6403ea8de7a686852b2dc0578a0ee49caad |
| pacman | 49,948,122 | 0507faa116ae25440d690b48c2b18d6aa7a5fab3974a69147d1396fdf3e82940 |
| Release manifest | 3,075 | e2ace4f4c46bebcf46e7305efd56f3fe1e686f3372cc79c345e008f1a78261ab |

The original matrix ended with an Arch harness failure. The corrected Arch-only run reused the same Pacman bytes and passed installation and GUI checks in Arch Linux x86_64 under Xvfb, with WebKitGTK 4.1 version 2.54.5-1 and GTK 3 version 1:3.24.52-2. Archive, Reading, all 78 Cabinet cards, Journal, Settings, and Yumiko Chat rendered. Captures showed Cyrillic text, borders, card frames, and ornaments at 100% and 125% GDK DPI scale, including resizing to 900 × 650. The theme remained applied after restart. The file dialog was not reached by the test. Native hardware and Wayland remain unverified, and DEB, RPM, and AppImage have package verification only in this run. [Arch desktop run and evidence](https://github.com/fluffymarcel/FluffyTarot/actions/runs/49477485862)

The public release is still v0.1.1, annotated tag object `fe2a08940d6760779f50e8e73561a8897a13ed16` pointing to `14e40e0a393ff4c5c6d8852d7c826c0e49c79fa2`. The rollback copy of its Windows ZIP and manifest matched the public SHA-256 values `2b809f0fd55ede8b65a51ffbdfccab40fb0043ce3985816313e49acc28d2ddf0` and `80e993e9a33ef6a01a7b745f26f5730f2f3709a0d32ab5cbbe3faa91188f00ed`. The protected replacement workflow still expects prior tag object fd2ab42f71f31ecacc57bc5d428d4e25ca25bd5d, builds a separate Windows-only candidate, and would force-move the tag. No deployment is queued. A reviewed publication path must consume the verified candidate set and address the tag mismatch before owner approval.

## Major Fix 07 — Appearance and ornament controls

December 14, 2026. The Windows baseline reproduced Cyrillic labels extending past their cards and decorative artwork crossing the preview text and rail labels. Appearance now has wider, wrapping ornament choices and grouped mode, theme, ornament, and Yumiko controls. Ornament size persists from 50% to 200% at a 100% default. Intensity controls opacity, and a separate visibility toggle hides the header and sidebar art while leaving the live sample visible. Reset restores the floral style, 48% intensity, and 100% size. The ornament art fits within dedicated, bounded regions.

On Windows WebView2, isolated before and after builds were captured at 100% and 125% device scale. The [focused appearance check](../tools/appearance-acceptance.mjs) exercised all ten ornaments, all eight theme IDs, Light, Dark, and System, keyboard selection, independent sliders, legacy preferences, and repeated restarts. Russian and Ukrainian labels fit at both scales and at emulated 600 and 480 CSS-pixel widths. The Cyberpunk Neon and Cyberpunk 2077 renders and the header at 200% were inspected. The captures and SHA-256 manifest were retained locally. Both frontend checks and the Windows executable build passed.

Ubuntu 24.04 WSLg was available. WebKitGTK 4.1 and the Linux build tools were absent, so the current Linux runtime and Arch rendering remain unverified.

## Major Fix 06 — Yumiko model comparison

December 14, 2026. Both pinned Q4_K_M candidates loaded on the Windows llama.cpp b13043 runtime, completed repeated requests, and served a complete reply after cancellation. Neither qualified for Yumiko Chat because both produced garbled or mixed-language Ukrainian in ordinary dialogue. Qwen2.5 also lost Russian context and fabricated a Tarot draw. The Q2_K baseline stays experimental and the installed model selection remains unchanged. [Exact pins, measurements and validation](LOCAL_MODEL_EVALUATION.md)

## Major Fix 05B — GitHub update checks

December 14, 2026. The previous checker started on the retired repository spelling and required every GitHub redirect to already contain a release tag. GitHub's first HTTP 301 changed only the repository spelling, so the checker returned its generic service error before fetching any manifest. The canonical latest-manifest URL returns HTTP 302 to the tagged asset, then HTTP 302 to GitHub's signed release CDN, then HTTP 200. The published manifest is readable and its downloaded bytes match the GitHub asset digest. Its old release-page URL is accepted and normalized to the canonical repository. [Public manifest](https://github.com/fluffymarcel/FluffyTarot/releases/latest/download/FluffyTarrot-release-manifest.json)

New verification builds embed the source commit, build ID, and UTC build timestamp. Packaging checks that the binary carries that identity and uses it in the manifest. A different compatible build of the same version is offered only when its timestamp is newer. Matching builds are current. Comparing equal versions with incomplete build metadata yields an explicit unverified-build status. The public v0.1.1 manifest includes a source commit and timestamp but no build ID. Update checking uses system proxy settings and provides the GitHub release page for manual installation.

Local Windows evidence used an isolated application identifier and the executable extracted from the verification ZIP. The manual Settings button retrieved the public manifest, showed the embedded build ID, and explained that the public build could not be compared. An unreachable proxy produced the offline status and preserved the last successful check. Both statuses were verified in EN/RU/UK. Five focused Rust tests covered same-version refresh, matching and older builds, platform filtering, semantic versions, invalid metadata, redirect validation, and HTTP status classification. A separate Rust test retrieved the live manifest. Frontend checks and the Windows build passed. Linux updater runtime remains unverified.

## Major Fix 05A — Legacy Tarot recovery

December 14, 2026. One saved reading was recovered from the older Roaming profile into the existing Windows Portable Journal. The import preserved the original reading and request IDs, question and context, timestamp and title, complete spread and card snapshot, draw order and orientations, saved interpretation metadata, and the completed request row. Portable Yumiko Chat retained its original conversation and all three messages. The original Roaming database and WAL remained unchanged.

- Verified the existing SQLite backups, checksums, integrity, and foreign keys. On disposable copies, the transactional import preserved exact rows, added zero rows on replay, and rolled back on a conflicting row. The published Windows Preview reopened the recovered reading in the actual Journal after a restart using a disposable copy.
- The corrected app keeps native databases and WebView preferences under the Tauri per-user app-data directory in `profiles-v1`. The executable can move independently. Recognized legacy sources include the former per-user storage and `app-data` beside an older executable. Settings also offers a folder picker. When multiple sources exist, the user selects which one to back up and open as a separate profile. Source databases are opened read-only and the selected copy becomes active after verification and restart.
- `pnpm check` reported zero errors and warnings. The frontend build passed with the existing chunk-size advisory. `cargo check --locked` passed with existing drawing-module warnings.
- `cargo test --locked --manifest-path src-tauri/Cargo.toml --lib profile_recovery::tests` passed both focused tests. The Windows custom-protocol build passed. In a disposable profile, the corrected app reopened the reading and all three Chat messages after launching from a second directory with no adjacent `app-data`. The repaired Portable profile is now selected in the real per-user store. Its SQLite rows and backup checksums were verified against the source data. The published Preview executable and release assets were left in place. Linux runtime was outside this verification.

## Finalization 03.1 — Main and release acceptance

December 14, 2026. Merge `a000db9694abfaf98b7c74d394e07bf57c8d0c15` integrated Finalization 03 into `main` with both histories intact. The merged remote branches and unused clean worktree were retired. The original dirty checkout stays local with its five modified files and untracked `tmp/` and `release-output/`.

- Windows WebView2. The baseline showed Yumiko on Archive and reproduced her absence on the Reading question screen. The corrected Portable ZIP passed both screens, shared position, all four styles, drag, visibility after resizing to 800 × 600 at 125%, and a full restart. Before and after captures were inspected. `pnpm check` reported zero errors and warnings. `pnpm build` passed with the existing large-chunk advisory.
- Cyberpunk 2077 Dark uses an opaque burgundy-to-black base with adjustable wallpaper composited above it, opaque content panels, and a plain surface fallback for engines without `color-mix()`. Frame and ornament clipping uses overflow on the containing element. The original Cyberpunk Neon palette and both theme IDs stay intact.
- [Windows release verification](https://github.com/fluffymarcel/FluffyTarot/actions/runs/49231983125) and the [Arch fixture](https://github.com/fluffymarcel/FluffyTarot/actions/runs/49232056856) run on GitHub. The first Arch fixture installed and launched the real x86_64 package in Arch X11 with WebKitGTK 2.54.4 and GTK 3.24.52. Archive rendered and resized to 900 × 650. The first captured navigation attempt remained on Archive. The local machine had Ubuntu WSL2 and an inactive Docker daemon. Native Arch desktop acceptance remains open. The first hosted Windows run failed to attach to WebView2 because elevated hosts discard the debugger flag. The gate now starts the same packaged executable at standard integrity with a pinned CI-only tool.

To reproduce the Arch report, download `arch-manual-acceptance-fixture` from the workflow. In a disposable Arch x86_64 desktop or VM, run `sha256sum -c SHA256SUMS` and `sudo pacman -U -- ./*.pkg.tar.zst`, then launch `furry-arcana` as a regular user. Record `pacman -Q webkit2gtk-4.1 gtk3`, the session type, and display scale. Turn on Show furry mascot and compare Archive, Reading, and Card Cabinet at 100% and 125%. Switch between Cyberpunk Neon and Cyberpunk 2077 Dark and capture any clipped controls, missing borders, or unreadable text. The fixture is intended for manual acceptance.

The public [0.1.1 Preview](https://github.com/fluffymarcel/FluffyTarot/releases/tag/v0.1.1) remains at annotated tag object `fd2ab42f71f31ecacc57bc5d428d4e25ca25bd5d`, targeting `b780d92ec6a3532db784a1ef551c7c7bfef2694a`. The six public asset hashes are recorded below. The owner authorized a one-time force update of the `v0.1.1` tag only. The replacement job still requires a successful Windows run, a verified backup of the current Windows asset and manifest, and approval in GitHub's `public-release` environment. The repository owner is the required reviewer and only `main` may deploy. The approved job stages, promotes, and verifies the new assets before moving the tag with an exact lease on its original annotated object. If the original tag still points to the old commit on failure, the job attempts to restore the original filenames and release notes. The existing Linux downloads are identified in the new notes as older builds.

## Finalization 03 — Windows acceptance and package verification

December 13–14, 2026. Product source `ab6934bd3e07765a72926c852dcc7805d04efe56` on `integration/beta-0.1.2`. The user’s original worktree, profiles, models, and release files were kept separate.

### Windows x64 runtime

Windows 24H2 build 26100.10248 and WebView2 Evergreen 158.0.4370.61. Ran `pnpm check`, `pnpm build`, and `cargo build --locked --manifest-path src-tauri/Cargo.toml --features tauri/custom-protocol --profile desktop-acceptance --config <temporary-profile>`. The profile inherits dev with debug symbols and incremental compilation disabled, using the project’s existing Cargo target. The Portable Tauri override used the disposable identifier `org.furryarcana.finalization03.verify678`. The six-file acceptance ZIP contained the executable, portable README, and four license or credit documents.

| Check | Evidence |
| --- | --- |
| Offline startup and Classic Tarot | The embedded desktop WebView started with process-local HTTP, HTTPS, and WebView2 proxies set to the closed loopback port 9. Loopback IPC and inference remained available. The update command returned `offline`. A Single Card Reflection saved successfully. The Journal restored the exact snapshot and reopened the entry after a process restart. |
| Appearance | The running WebView exposed all eight presets and rendered the new theme description and reset control in EN, RU, and UK. Cyberpunk 2077 Dark used a burgundy-to-black gradient, the supplied signal colors, and local font fallbacks. Visual inspection exposed a light backdrop showing through the gradient. Applying the theme background to the app shell removed the bleed. The final render showed the sharp panels. Its background was `#080206` while Cyberpunk Neon retained `#10080e`. Explicit Light and Dark and emulated System changes applied the corresponding scheme. Cyberpunk 2077, System mode, and Unicorn survived restart. The OS setting was left alone. |
| Yumiko | All four atlas URLs rendered. A pointer drag moved both axes without starting a run. Normal activation still moved Yumiko and returned to idle. Arrow keys moved within the lane with reduced motion emulated, reset restored the origin, the sprite fit at 800 × 600 CSS pixels, and the saved normalized position restored after restart. Reduced motion used the first idle frame. |
| Chat | The pre-existing, verified Qwen3-0.6B Q2_K and llama.cpp b13043 files were copied into the disposable profile. AI started off, opt-in kept the service stopped, explicit Start reached ready, and opting out stopped it. In a fresh conversation, “Hello!” produced a visible friendly reply. Its exact text persisted in SQLite, returned on switching conversations, and restored after restart. Stopping a separate generation saved no assistant turn. |
| Shutdown | The Windows fixture accepted CloseMainWindow and exited normally after the Chat and Classic/Journal workflow. The final build also exited normally before the appearance and position restoration check. |

The earlier greedy request returned HTTP 200 with only repeated `</think>` text in both streaming and non-streaming probes. Chat now uses bounded sampling and a concise prompt. Control markers and token-limit endings are rejected before saving. The pinned model still produces weak or inappropriate replies on some prompts and remains experimental. Classic readings stay independent.

The final Windows fixture ZIP SHA-256 was `252bf0640aa53ae5a5601997aa560f3c93b0b16583f8cbc7d92db6a8fcc91346`. Its executable SHA-256 was `8fa1b30baa16e1c32d3d9171522ee6484a20204ea881759e83477d18cb35281a`. This is an isolated acceptance fixture.

The frontend check reported zero errors and warnings. Vite issued its existing large-chunk advisory. The focused Rust reply-validator regression passed.

### Linux and GitHub Actions

Ubuntu 24.04.5 LTS x86_64 in WSL2 with WSLg and GTK 3.24.41. The published DEB declared `libwebkit2gtk-4.1-0` and `libgtk-3-0`. The initial loader failure was reproduced without system WebKitGTK. With Ubuntu WebKitGTK 4.1 version `2.52.6-0ubuntu0.24.04.2` and its dependencies extracted into a temporary directory, `ldd` resolved runtime libraries. A PRoot bind made the WebKit helper path available within the test process. The published DEB executable ran until the 18-second timeout with WSLg DRI3 warnings. The same isolated runtime started the integrated DEB from the exact-source workflow. The native X11 window opened at 1280 × 820 and accepted a resize to 900 × 650. It created a disposable Tarot database and ran until the 24-second timeout with DRI3 warnings. Its SHA-256 was `2f379e909f0120362b710800fbb02225df960704b9cc81fc983c41431f45a5ca`. System installation needs sudo authorization on this host. On the integrated DEB, actual WSLg interaction opened Archive and Settings and selected Cyberpunk 2077. Its System Light Settings rendered in two columns at 900 × 650. The same theme restored from WebKit local storage and rendered after a fresh process start. Native dialogs, OS scheme switching, and other screen sizes remain open. The integrated AppImage extracted and opened a native window, then aborted with missing `libGLESv2.so.2` on the stock WSLg fixture. Exposing only Ubuntu’s existing `libgles2` file from the disposable runtime let the AppImage open, resize to 900 × 650, create a test database, and run to the 20-second timeout. The DRI3 warning remained. Neither the system nor AppImage was modified. RPM and Pacman were checked in CI; their desktops were not run.

[First integration dispatch](https://github.com/fluffymarcel/FluffyTarot/actions/runs/49146786864) failed before packaging. The output had 160 non-Cyberpunk WebPs because the Tarot verifier counted four Yumiko atlases along with the 156 cards. The verifier now checks the four original hashes separately. `node tools/verify-heartspun-webp.mjs --check-dist` and `node tools/cyberpunk-artwork.mjs --verify-dist` passed on a fresh production build. The [final product dispatch](https://github.com/fluffymarcel/FluffyTarot/actions/runs/49148362209) passed artwork reproducibility, frontend and Rust verification, all five package jobs, and the combined release-set check. Its publish job was skipped because it ran on the integration branch.

The five packages downloaded from the combined CI artifact matched the manifest byte counts and SHA-256 values. The Windows ZIP contained six expected files and a PE x64 executable. These are unpublished integration artifacts. The generated manifest still uses the original Preview release notes for version 0.1.1.

| Candidate package | Bytes | SHA-256 |
| --- | ---: | --- |
| Windows Portable ZIP | 48,711,042 | `648f90a2d44169d6f42941295f6fc3de7a73d09e7004be2d1067894249182df3` |
| AppImage | 128,301,560 | `f330517201bac28456f23f4dfe4423bcc46f22a27f9a3860f7715785ef54a2d6` |
| DEB | 50,675,002 | `2f379e909f0120362b710800fbb02225df960704b9cc81fc983c41431f45a5ca` |
| RPM | 50,679,597 | `c087cedcbd6c3f319972ca8ca0a64b8de0e0472dffde3d647b543f259ac9c44c` |
| Pacman | 49,865,578 | `31e1cad2b7332a820b3dd3fd40f8f3c6e49304099939f84696d85db71cde4138` |

### Publication

The published [0.1.1 Preview](https://github.com/fluffymarcel/FluffyTarot/releases/tag/v0.1.1) uses `v0.1.1`, which peels to `b780d92ec6a3532db784a1ef551c7c7bfef2694a`. Replacing its assets with the integration changes would mismatch the tag and build source. The tag, release notes, and existing assets were left in place.

| Published asset | SHA-256 |
| --- | --- |
| `FluffyTarrot-Windows-x64.zip` | `d848da4506e29ce6e1d7a15d5123f80ed401d6b17ee49565472adc44a1ff8cbd` |
| `FluffyTarrot_0.1.1_amd64.AppImage` | `f2162438437f0ddd0746d06abed15a5b18d09d3640b170b48c36ce6b244e3f6c` |
| `FluffyTarrot_0.1.1_amd64.deb` | `7f42a1a3979bb95203c5911ecccf4a75b5e7dc318b741329333d48e7be233966` |
| `FluffyTarrot-0.1.1-1.x86_64.rpm` | `66edf1550c144f4ef3c8b00d4585c8654c1864b891bca0b12d75c38b2c0dfc47` |
| `fluffy-tarrot-bin-0.1.1-1-x86_64.pkg.tar.zst` | `52c4e241b7200f39bc5fac48062a38a84d2a1ede88a0c0c62e639ab84a4edf07` |
| `FluffyTarrot-release-manifest.json` | `1c8cb1544c47a0f9f69f6ca126bcff06a795d13f4e0dc233cdc4a9e5d7400c60` |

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

## Major Fix 09 — Guarded in-place Preview publication

The approved package source is `18d2d3e9022567f64b215065a19281388dd9575d`, build `github-49335066378-1`. Between that source and `e0a5cbb0dbf004cac49efd847f2debab2c417254` only Arch acceptance tooling, its workflow wiring, and the readiness and roadmap documents changed. The packages retain their original source identity.

The [package matrix](https://github.com/fluffymarcel/FluffyTarot/actions/runs/49335066378) passed all five package jobs and combined verification. Its Arch acceptance job failed and the [independent Arch retry](https://github.com/fluffymarcel/FluffyTarot/actions/runs/49477485862) passed with the same Pacman bytes under Xvfb, WebKitGTK 2.54.5-1 and GTK 3.24.52-2. The [Windows gate](https://github.com/fluffymarcel/FluffyTarot/actions/runs/49335064421) passed. Wayland, physical graphics and native file dialogs remain unverified. DEB, RPM and AppImage have package verification only in this matrix.

The guard downloads artifact `16783956255` from the matrix, verifies the pinned manifest and all package sizes and SHA-256 values, checks the original public assets against retained rollback hashes, and records the annotated tag and current main SHA. It permits only the reviewed verification and documentation paths to differ from the package source. The protected `public-release` job rechecks the receipt and live state before staging assets and checking server-side digests. It never changes a Git ref. A failed swap attempts to restore original asset names using their IDs; the verified rollback artifact is retained for recovery. Asset renames are sequential and GitHub does not provide an atomic multi-asset transaction.

Release `477117859` remains `v0.1.1`. The observed annotated tag object is `fe2a08940d6760779f50e8e73561a8897a13ed16`, targeting `14e40e0a393ff4c5c6d8852d7c826c0e49c79fa2`. The candidate source is `18d2d3e9022567f64b215065a19281388dd9575d`. Asset-only publication leaves the tag and source archive at the older target. Aligning the tag to the candidate would require a separately authorized ref change. The workflow offers a read-only preflight and a separate owner-reviewed replacement. Publication requires explicit owner approval of the final details.

## Major Fix 10A — Local AI runtime

The focused direct and Rust-manager comparisons used the installed pinned model and runtime. The server stayed alive through sequential requests and cancellation. The Ukrainian greeting reached the 256-token limit in both paths. The application now reports incomplete output, distinguishes a degraded response from a dead process, and keeps the model unqualified. English, Russian and two synthetic Tarot prompts passed structural chat validation. Full language and Tarot quality approval remains open.

The manager drains both process pipes and exposes only fixed stderr categories, process and request metrics, and redacted startup arguments. It checks authenticated slot status after cancellation. The focused Rust comparison and five diagnostic tests passed, and `pnpm check` reported zero errors and warnings. The comparison used disposable copies and the production chat adapter without modifying chat history. Windows UI interaction and Linux runtime behavior were not retested.


## V6 Preview continuation — 2026-12-18

The mixed-work-friendships development-corpus expectation now reflects the existing conservative General lens for two explicit topics, retaining both candidate topics. Targeted verification also exposed missing-subject decision scaffolding and a study-habit double classification. The classifier now asks for the missing subject and uses the existing domain-aware practice fallback. EN/RU/UK regression coverage includes friendship nouns.

Preview publication now requires an explicit successful build.yml run on exact current main, its exact attempt and successful package/acceptance jobs, and the verified-release-set artifact digest. Candidate source/build identity and all five package hashes are checked. The existing release ID, annotated tag, metadata, staged uploads, verified rollback, rename order and protected public-release approval remain guarded. Publication is not accepted until the complete package workflow and preflight succeed.

The previous Windows timeout identified an unobserved debugging endpoint while the process was alive; it did not establish native WebView failure. The harness now retains bounded process output and endpoint probe evidence on failure. Its acceptance assertions remain required. No real user profile is used for CI desktop acceptance.
