# Final Architecture and Benchmark Plan

Status: Task 016 remains incomplete. The visually reviewed libwebp 1.6.0 Q84,
1200 px derivatives are the sole frontend imports for the 78-card Heartspun
deck. Original JPEG sources remain unchanged. Source/output hashes, canonical
IDs, dimensions, rights scope and production build contents are checked by
`tools/verify-heartspun-webp.mjs`. The Windows portable build and local CPU
model smoke test are verified; AI quality, Linux packaging, signed downloads,
portable updates and owner acceptance remain open.

## Repository and package baseline

Measured on the existing Windows x64 workspace on 2026-12-07. Sizes are exact
file-byte totals from the current working tree and can change after rebuilds.

| Item | Bytes | MiB / GiB |
| --- | ---: | ---: |
| Entire repository tree, including `.git`, dependencies and build outputs | 15,377,856,781 | 14.32 GiB |
| `src-tauri/target/release` (build products and caches) | 6,281,557,597 | 5.85 GiB |
| `.git` | 320,873,516 | 306.0 MiB |
| `node_modules` | 92,482,458 | 88.2 MiB |
| Heartspun source JPEGs, 78 | 120,608,045 | 115.0 MiB |
| Heartspun production WebPs, 78 | 11,163,230 | 10.6 MiB |
| Vite `dist` output, including all 78 WebPs | 13,636,198 | 13.0 MiB |
| Windows release executable | 27,109,376 | 25.9 MiB |
| Extracted portable directory | 27,129,380 | 25.9 MiB |
| Current Windows portable ZIP | 16,828,075 | 16.0 MiB |
| Font directory | 1,185 | 0.001 MiB |
| Linux AppImage artifacts in this workspace | 0 | unavailable |

The original JPEG source files remain byte-identical to the source hashes in
the existing
[`SOURCE_SHA256SUMS.txt`](../assets/tarot/heartspun-tarot/source/SOURCE_SHA256SUMS.txt)
manifest. The 78 production WebPs total 11,163,230 bytes, saving 109,444,815
bytes (90.7442%) versus the source image bytes. The Vite bundle contains the
images once and no card JPEG copies. The temporary build tree is not part of
the portable release.

The measured Windows portable ZIP is below the 200,000,000-byte package gate
and includes no model weights. Keep any optional model files outside the base
executable and portable ZIP. No Linux AppImage artifact is available locally.
The extracted package executable hash matched the build output. It was launched
with PowerShell and left open for owner acceptance; no visual/runtime acceptance
is claimed.

## Artwork optimization status

The original JPEG source directory remains unchanged. Production uses only the
Q84 WebP derivatives under `assets/tarot/heartspun-tarot/exports/`; the
frontend glob does not import the retained JPEG reference copies. The files
were generated under
`assets/tarot/heartspun-tarot/exports/` with the official libwebp 1.6.0 Windows
encoder (`libsharpyuv` 0.4.2). The downloaded official archive SHA-256 was
`48886f506b21f62e4661f0f4cbfca19800897c385128e8902542d29a950c93f1`; the
encoder executable SHA-256 is in `WEBP_MANIFEST.json`.

The 1200 px variants preserve aspect ratio and were generated at Q80/Q84/Q88
with `cwebp -m 6 -metadata icc`. All 78 source files were verified against the
existing source manifest before and after encoding. The candidate totals are:

| Max long side | Quality | 78-image total | Reduction vs. source JPEG total |
| ---: | ---: | ---: | ---: |
| 1200 px | Q80 | 8,836,438 bytes | 92.7% |
| 1200 px | Q84 | 11,163,230 bytes | 90.7% |
| 1200 px | Q88 | 14,512,962 bytes | 88.0% |

The six 1200 px source/Q80/Q84/Q88 contact sheets were visually reviewed at
card-display scale. Enlarged detail comparisons were also inspected for the
High Priestess, Justice and Ten of Swords. Faces, symbols, fine linework,
gradients and card labels remained legible at the review scale; Q84 is the
selected production balance. The sheets and 702-variant experiment report remain in the local temporary benchmark folder
`%TEMP%\\FluffyTarrot-WebP-Run-20261207`.

The owner reports that Erin Haldane orally confirmed this limited derivative
scope: in-app use, resizing to approximately 1200 px and JPEG-to-WebP
recompression, with artwork content, composition and colors unchanged. The
artist is credited in the app Credits section and artist/source are available
in the expandable card disclosure. The catalog does not invent a written
instrument or date and does not grant merchandise, sublicensing, unrelated
reuse or unconfirmed commercial rights. Original JPEGs remain in the
repository; Vite imports only 78 WebPs, so JPEG copies are not emitted in the
frontend bundle. Package-size savings still require an actual rebuilt-package
measurement.

The reproducible encoder harness is
[`tools/benchmark-heartspun-webp.ps1`](../tools/benchmark-heartspun-webp.ps1).
It verifies all 78 source hashes/dimensions before encoding, creates isolated
480 px, 1200 px and 2000 px derivatives at Q80/Q84/Q88, records exact output
sizes and encoder version, verifies source hashes again, and emits three HTML
contact sheets for visual comparison. Run it only with a separately installed
official libwebp `cwebp` executable and a new output directory, for example:

```powershell
.\tools\benchmark-heartspun-webp.ps1 `
  -CwebpExecutable C:\tools\libwebp\bin\cwebp.exe `
  -OutputDirectory "$env:TEMP\FluffyTarrot-WebP-Run-01"
```

The script intentionally refuses to reuse an existing output folder. Compare
faces/eyes, thin lines, gradients, text and symbols on the generated sheets at
the actual card component size before choosing a size/quality. The production
mapping should use thumbnails for grids, standard for reading cards and HD
only for an explicit detail view; do not download HD images automatically.
AVIF was not tested because a compatible Windows WebView2 and Linux
WebKitGTK comparison cannot be made here.

## Local AI runtime and model feasibility

### Runtime facts from upstream documentation

- [`llama.cpp`](https://github.com/ggml-org/llama.cpp) is a native C/C++ GGUF
  runtime. Its current releases list Windows x64 CPU and Ubuntu x64 CPU builds.
  [`llama-cpp-2`](https://github.com/utilityai/llama-cpp-rs) is a Rust binding
  kept close to upstream and explicitly does not promise meaningful semver
  stability; its repository offers MIT and Apache-2.0 licenses.
- [`mistral.rs`](https://github.com/EricLBuehler/mistral.rs) offers an embedded
  Rust SDK, supports GGUF and documents installers for Windows and Linux. Its
  wider server, accelerator and agent feature set would need to be excluded
  from any minimal application integration.
- The Qwen3 model cards describe support for 100+ languages and dialects; the
  [Qwen3 technical report](https://arxiv.org/abs/2505.09388) says the family
  expands multilingual training coverage to 119 languages/dialects. This is a
  model-family statement, not proof of acceptable tarot quality in Russian or
  Ukrainian.
- [`Qwen3-0.6B-GGUF`](https://huggingface.co/Qwen/Qwen3-0.6B-GGUF) is Apache-2.0
  and its published quick-start selects Q8_0. A separate Q4_K_M conversion is
  listed at about 0.48 GB by
  [bartowski](https://huggingface.co/bartowski/Qwen_Qwen3-0.6B-GGUF); this is
  external repository metadata, not a local download or measurement.
- [`ggml-org/Qwen3-1.7B-GGUF`](https://huggingface.co/ggml-org/Qwen3-1.7B-GGUF)
  is Apache-2.0. Its repository lists a Q4_K_M file of 1.28 GB and Q8_0 at
  2.17 GB. These are model-file sizes, not runtime memory requirements.
- Other compact multilingual candidates were screened before shortlisting:
  [Phi-4-mini-instruct](https://huggingface.co/microsoft/Phi-4-mini-instruct)
  lists English, Russian and Ukrainian among 24 supported languages and uses
  MIT licensing, but it is 3.8B parameters and requires a GGUF/runtime check;
  it is a useful quality reference if memory permits. [Gemma 3 1B](https://huggingface.co/google/gemma-3-1b-it)
  advertises 140+ languages, but its license requires accepting Google terms
  and its public model-card evaluation is English-prompt limited. [Llama 3.2
  1B](https://huggingface.co/meta-llama/Llama-3.2-1B-Instruct) officially lists
  eight languages that omit Russian and Ukrainian and is governed by a custom
  community license, so it is not a lead candidate for this app.

### Local benchmark result

The isolated local CLI smoke test is described in
[`LOCAL_AI_POC_REPORT.md`](LOCAL_AI_POC_REPORT.md). The official Windows x64
CPU llama.cpp release (b13042, commit `90a6562cd`) loaded the pinned
Qwen3.5-2B Q4_K_M model on an Intel Core i5-11400H. The 1,312,164,352-byte
model and runtime were kept in a temporary directory and are not in the
repository or base application.

Four constrained generations (English twice, Russian and Ukrainian) returned
JSON that parsed and matched the expected fields. The two identical English
requests produced byte-identical JSON at temperature 0. Observed decode rates
were 11.1-19.0 tokens/s; the first JSON output line arrived 3.08-4.65 seconds
after process start. This is not an isolated model-load measurement or a
token-level TTFT measurement. The runner could not expose the spawned model
process to its memory/CPU monitor, so peak RSS, CPU utilization and separate
model load time remain unmeasured.

The candidate fails the product quality gate: English still inferred current
circumstances despite a prohibition, and Russian/Ukrainian outputs mistranslated
card names. No production runtime is selected, no worker was integrated, and
the model must not be shipped or offered for download. Cancellation, shutdown,
50-request stability, larger contexts, and Linux compatibility remain
unverified. Exact repeated English output is a narrow determinism observation,
not evidence of general stability or quality.

## Interpretation evaluation corpus

[`benchmarks/interpretation-evaluation-v1.json`](../benchmarks/interpretation-evaluation-v1.json)
contains 32 expected-label cases across EN/RU/UK: general reflection,
relationships, career, education, finances, personal development, decisions,
goals, competitive progression, a Dota 2 rank question, a short clarification
follow-up, an unrelated relationship counterexample and a terse ambiguous
question. Its model output contract records fields to score, forbidden
inferences, and a qualitative rubric for question/context relevance, card
fidelity, JSON validity, unsupported claims and latency. This is an evaluation
specification; the rubric is not a score.

The deterministic Rust engine is exercised by
`src-tauri/tests/interpretation_corpus.rs`. Initial corpus runs caught two
expected-label mismatches and one real Russian/Ukrainian goal-stem gap; the
corpus wording was adjusted only where it had accidentally described a
different intent, and `question_analysis.rs` now matches inflected `цели` /
`цілі` using stable stems. The focused 32-case test passes. Model comparison is
blocked until a local runtime and weights are available.

The Dota case must classify to `goalsCompetition` / `goal_progress`, request
current rank or MMR and timeframe before a draw, and keep those values absent
until the user provides them. The follow-up case supplies the user's own
current rank and duration and must resolve without querying or inventing
external rank thresholds. Existing Five of Swords interpretation coverage
checks that its competitive reflection uses team coordination and costly
competitive choices, rather than relationship-trust wording. Tarot output
remains symbolic, not a rank estimate or guaranteed outcome.

## Architecture recommendation

No product architecture changes were applied in this phase. Keep the authority
and failure boundaries as follows:

### Rust core — authoritative and always available

- Canonical card knowledge and validated localized content.
- Question classification, factual/risk boundaries and clarification state.
- Spread catalog, recommendation and manual user choice.
- OS-secure random draw and immutable card/orientation/position snapshots.
- SQLite persistence, migration, idempotency and recovery.
- Structured interpretation evidence and validation of any optional response.

### Optional local-AI adapter — isolated from the core

- May suggest intent/entities/constraints, candidate clarification wording, and
  localized synthesis based only on the saved question, reading snapshot and
  selected card evidence.
- Must return a constrained structure. Rust validates enums, identifiers,
  locale, card evidence, risk rules, length and unsupported outcome claims;
  invalid, timed-out or absent model output falls back to the deterministic
  engine.
- Has no draw/RNG interface, cannot change a card, orientation, spread
  position, saved snapshot or database record, and cannot fetch external facts
  in the offline mode.
- Model weights are explicit opt-in content stored outside the base package.
  No model weights, native runtime, remote provider, telemetry or AI-generated
  artwork are included by this phase.

### Content manager — separate optional assets

- Stores optimized art derivatives, explicit HD packs, future licensed visual
  skins and user-selected model files as versioned local content.
- Retains source SHA-256 records, card IDs, aspect ratio, licensing and
  creator-credit metadata; cache purge or re-download never alters a saved
  reading snapshot.
- HD images and models are never downloaded automatically.

The deterministic consultation remains fully usable if AI is disabled, absent,
too slow, or invalid. Keep the AI/runtime boundary in an optional adapter
crate/process rather than adding a runtime dependency to the tarot domain.

## Remaining gates

1. Run the CI artwork reproducibility job and Linux AppImage packaging; both
   are authored but have not run. The Windows local build, bundle verifier and
   portable ZIP size/hash checks passed.
2. Qualify a multilingual model with human review of card fidelity,
   localization and unsupported claims before implementing an isolated worker.
   The current candidate is rejected for product use.
3. Establish an owner-controlled signing key and release configuration before
   implementing signed content downloads or updates. Do not generate a
   placeholder trust root or publish private signing material.
4. Complete Settings, download/update integration and recovery tests only after
   trust and runtime choices are available; then run owner acceptance and test
   Linux AppImage compatibility on the oldest supported host.

