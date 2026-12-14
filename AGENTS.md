# Project instructions

- Build FURRY ARCANA as an offline-first Windows and Linux desktop app using Tauri 2, Rust, Svelte 5, strict TypeScript, Vite, pnpm, and SQLite via bundled `rusqlite`.
- Keep tarot domain logic independent from UI and AI. Keep all shipped artwork local and licensed; never treat research references as permissions.
- Follow `docs/ARCHITECTURE.md`, `docs/ROADMAP.md`, and the active prompt in `prompts/В_работе/` when relevant. Read only the topic docs needed for a task.
- Do not add AI-generated art, telemetry, remote UI assets, fake functionality, or dependencies without a concrete need.
- Do not claim builds or platform support without verifying them. Do not run tests or builds unless the user asks.
- Use stable IDs, validated structured content, accessible UI, and preserve user data. Record significant architecture changes in `docs/DECISIONS.md`.

## Mandatory GitHub Synchronization

- Before implementation, verify the canonical GitHub remote is `https://github.com/fluffymarcel/FluffyTarot.git`, fetch, and inspect remote refs, upstream tracking, and branch divergence.
- Commit each completed implementation task separately. Push it directly to `origin/main` and verify both HEADs match. Keep `main` as the only permanent branch. Routine changes do not use a pull request.
- Verify the pushed commit on GitHub and check relevant GitHub Actions. Report failed, pending, or absent runs and any blocker that leaves completed commits local.
- Never force-push, rewrite published history, bypass branch protections, or overwrite user work.
- Publish or replace public release assets only after the required release verification and explicit approval in the protected GitHub environment.

## Storage hygiene

- Reuse the root `node_modules`, `pnpm-lock.yaml`, and `src-tauri/target`. Restore dependencies with `pnpm install --frozen-lockfile` only when needed. Keep package-manager caches at their existing external locations.
- Put disposable experiments in an OS temporary directory named for the task. Record the intended output path and remove disposable output after verification. When the documented private build requires an isolated Cargo target, remove its generated cache after preserving the verified package and evidence.
- Preserve source, original and exported artwork, translations, licenses, models, runtimes, checksums, user profiles and databases, unfinished work, and unique verification records. Keep the latest verified release and a usable rollback package with their versions, dates, and SHA-256 values. Archive older retained deliverables outside the repository only after verifying their integrity and preserving working references.
- Use narrow `.gitignore` rules for reproducible outputs or private inputs. Keep project source, artwork, knowledge, licensing, and required evidence visible to Git review.
- After builds and task completion, and before commits or releases, check for duplicate environments, stale staging copies, and accidental changes to protected paths. Before deleting a generated directory, verify its resolved path and running processes, inspect its contents, and confirm that required files or equivalent verified copies are retained.
- Measure the worktree, Git objects, dependencies, build outputs, and release staging during monthly maintenance and whenever storage grows unexpectedly. Record the largest contributors and investigate the cause before selecting cleanup candidates.
