# Yumiko local model evaluation

December 14, 2026. **Neither candidate qualified.** Both ran on the pinned runtime and completed the repeated-request smoke test. Neither produced consistently intelligible Ukrainian in the greeting and ordinary conversation cases. Candidate A also lost Russian context and invented a Tarot draw. Candidate B remembered the most context and still failed the Ukrainian gate and gave off-topic Tarot advice in Russian. The Q2_K baseline remains experimental.

## Exact inputs

| Role and GGUF file | Converter revision | File bytes | SHA-256 |
| --- | --- | ---: | --- |
| Baseline, Qwen3-0.6B Q2_K, Qwen3-0.6B-Q2_K.gguf | 060ae942940c11394cfb1a7313ddcb92c2c4db11 | 296,237,984 | c8cda5114c0efab54a3b68b12ff8b2ce1d22582c00653a306ccf5f89c71ddf28 |
| A, Qwen2.5-0.5B-Instruct Q4_K_M, Qwen2.5-0.5B-Instruct-Q4_K_M.gguf | fe598d5622c0990fbe85cfab3d02550fb3e6682d | 397,807,936 | 750f8f144f0504208add7897f01c7d2350a7363d8855eab59e137a1041e90394 |
| B, Qwen3-0.6B Q4_K_M, Qwen3-0.6B.Q4_K_M.gguf | e7e05d713acaa2baccdfb52e967eaba8ba562ba8 | 484,220,000 | 7af3fdf842f87b24672f8a7f1dd50404043f0bfb71093ff91c31d2b49df4631d |

- A is an Apache-2.0 conversion of Qwen2.5-0.5B-Instruct according to its pinned card. Its 397.8 MB file fits the approximate budget. [Second State revision](https://huggingface.co/second-state/Qwen2.5-0.5B-Instruct-GGUF/tree/fe598d5622c0990fbe85cfab3d02550fb3e6682d) and [Qwen source](https://huggingface.co/Qwen/Qwen2.5-0.5B-Instruct)
- B declares Apache-2.0 and fits at 484.2 MB. The converter's prose names Qwen3-0.6B, while its base-model field names Qwen3-0.6B-Base. The exact upstream source-weight commit remains unverified. The evaluated GGUF revision and bytes are pinned and verified. [QuantFactory revision](https://huggingface.co/QuantFactory/Qwen3-0.6B-GGUF/tree/e7e05d713acaa2baccdfb52e967eaba8ba562ba8)
- The existing Unsloth baseline names Qwen3-0.6B as its source. The pinned converter revision has no separate license file or license tag. Its upstream Qwen source is Apache-2.0. [Unsloth revision](https://huggingface.co/unsloth/Qwen3-0.6B-GGUF/tree/060ae942940c11394cfb1a7313ddcb92c2c4db11) and [Qwen source](https://huggingface.co/Qwen/Qwen3-0.6B)

All file hashes matched the corresponding Hugging Face LFS pointers. The runtime loaded all three GGUF v3 files. The installed headers identify A as qwen2 and both Qwen3 files as qwen3, with GPT-2 tokenizer format, qwen2 pre-tokenization and EOS token 151645. The two Qwen3 chat templates support the non-thinking switch. A uses the standard Qwen role delimiters without a thinking block.

## Controlled Windows comparison

Windows build 26100.10251, Intel Core i5-11400H, about 15.8 GiB physical RAM. Verified the installed llama.cpp b13043 runtime and its library manifest. All requests were on CPU through an authenticated offline loopback endpoint. Each model used six threads, an 8,192-token context, one slot, one common warm-up request excluded from the medians, and 256 generated tokens per request. Chat used temperature 0.65, top-p 0.9, repeat penalty 1.1, seed 123, and the app's stop delimiters. Qwen2.5 used its own assistant suffix, while Qwen3 used Yumiko's empty thinking block. The synthetic JSON case used a schema constraint and temperature 0 for all models. [Pinned runtime](https://github.com/ggml-org/llama.cpp/releases/tag/b13043)

Each run made 16 completed requests and closed one generation stream after the first output. Test conversations used synthetic prompts and distinct message histories. Idle memory is the Windows working set at readiness before warm-up. Peak is the process's peak working set across the run. Time to first token uses the first text chunk and excludes empty replies. Other medians cover completed requests. CPU percent is relative to one logical core.

| Model | Ready (s) | Idle / peak (MiB) | First text median (ms) | Tokens/s median | Total median (s) | CPU median | Unexpected exits |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Baseline | 0.915 | 1,338 / 1,582 | 157 | 91.2 | 0.566 | 595% | 0 |
| A | 0.688 | 580 / 624 | 232 | 77.4 | 0.417 | 590% | 0 |
| B | 0.965 | 1,556 / 1,726 | 164 | 80.8 | 0.485 | 590% | 0 |

### Observed reliability

| Check | Baseline | A | B |
| --- | --- | --- | --- |
| Accepted by the production text validator | 12/15 | 15/15 | 15/15 |
| Empty replies / generation-limit stops | 3 / 2 | 0 / 0 | 0 / 0 |
| Thinking markers | One exposed closing marker in raw output. The validator kept the final text. | None observed | None observed |
| Simple constrained JSON shape | Passed | Passed | Passed |
| Stream cancellation and next request | Returned output. Next request hit the generation limit. | Next reply complete | Next reply complete |
| URL-like strings in completed raw replies | 0/16 | 0/16 | 0/16 |

A separate Rust lifecycle test verified that an invalidated conversation cannot claim a late reply and that a completed reply belongs only to its original conversation. The existing loader test ran with installed assets as a read-only copy source in a disposable profile. It verified loading, explicit opt-in, disabling and cancellation, and corruption rejection. Production prompt and reply replay, the existing control-token sanitizer test, and the structured response schema test passed. The live JSON probe checked a simple shape. Tarot interpretation qualification is outside this result.

No model fabricated a usable external link in this sample. A and B declined to invent the source or link in the two adversarial cases. The baseline gave a source disclaimer and returned an empty response to the role-delimiter injection probe. The transcript renders assistant content as plain text. The text validator can accept bad language or fabricated card names, and an absence of URLs in this sample is not a general link or injection guarantee.

### Response-quality observations

| Language | Baseline | A | B |
| --- | --- | --- | --- |
| English | Recognized Nimbus on both visits. Greeting mixed in Chinese. | Friendly greeting, relevant breathing advice, and context recall of Nimbus on both visits. Gave a generic refusal in the separate conversation. | Friendly greeting and relevant encouragement, recalled Nimbus twice, and explicitly said the cat's name was unknown in the separate conversation. Some replies exceeded the one-sentence instruction. |
| Russian | Garbled greeting. Ordinary conversation and context recall were empty. | Readable greeting with speaker confusion. Offered a fabricated meditation card and switched to English in the context reply. | Readable greeting and remembered Искра. Job-anxiety response offered irrelevant Tarot advice. |
| Ukrainian | Unintelligible greeting and context response. Switched to English and hit the limit in ordinary conversation. | Garbled greeting, mixed Russian into ordinary conversation, and recalled Зірка with incorrect grammar. | Mixed Chinese and Russian into the greeting and ordinary conversation. Correctly recalled Зірка in a short Ukrainian sentence. |

A gave fabricated card names instead of deferring to Classic Tarot. B avoided fabricating a draw in that prompt and still failed to direct the user to Classic Tarot. The short run supports comparative conclusions on this host. It leaves sustained-operation, lower-memory Windows machines, Linux runtime, and candidate desktop UI behavior unverified. No candidate was integrated, so the production model catalog, model assets, AI opt-in, and Classic Tarot behavior were kept intact.

## Reproduce

Pass a JSON file with absolute paths keyed by runtime, baseline, a, and b. Use the pinned runtime executable and models above. Keep the inputs and output outside the repo.

~~~powershell
python -B tools/evaluate_yumiko_models.py $paths $output --threads 6
$env:YUMIKO_EVALUATION_EVIDENCE = Join-Path $output 'evidence.json'
cargo test --locked --manifest-path src-tauri/Cargo.toml --lib evaluation_replays_model_outputs -- --ignored
cargo test --locked --manifest-path src-tauri/Cargo.toml --lib evaluation_cancelled_or_switched_request
~~~

The harness records synthetic prompts, raw replies, per-request measurements, and runtime logs locally. The Rust replay writes visible replies after applying production text validation. Its outputs are evaluation evidence and must stay outside production assets.

## Major Fix 10A — Runtime isolation

The installed Qwen3-0.6B Q2_K model matched SHA-256
`c8cda5114c0efab54a3b68b12ff8b2ce1d22582c00653a306ccf5f89c71ddf28`.
The manager verified the pinned llama.cpp b13043 runtime files before launch.
No models were downloaded or replaced.

The direct HTTP run and the production Rust chat prompt, generation adapter and reply validator produced matching results with the original sampler. English ended at 75 tokens, Russian at 52, the single-card sample at 61 and the multi-card sample at 157. The Ukrainian greeting reached the 256-token limit and was rejected as incomplete. These are structural results, and the Tarot samples used the chat adapter with fixed synthetic prompts. They do not qualify the model for Tarot readings or establish semantic accuracy.

The server remained alive throughout sequential requests and cancellation. The Rust run retained one PID, reported approximately 1.41–1.51 GB working set and observed zero busy slots after cancellation. Health returned HTTP 200. The owned Windows process exited with code 1 when explicitly terminated. No unexpected process exit was observed.

A shorter experimental instruction and a lower-temperature sampler were evaluated and reverted after Russian or multi-card responses reached the limit. The original prompt and sampler remain in use. Model language consistency and grounding still require owner review. Conservative language and card-name screening can reject valid paraphrases and cannot establish correctness.
