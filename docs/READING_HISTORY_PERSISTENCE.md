# Reading History and Local Persistence

## Storage boundary

The Rust application layer uses the existing bundled `rusqlite` dependency. The single database is `reading-history.sqlite3` under Tauri's platform-specific `app_data_dir()`; no database is created in the repository. The app-data directory is created on first launch. SQLite foreign keys, a five-second busy timeout, WAL journaling, and `synchronous=FULL` are enabled. This is local storage, not encrypted storage. Users should back up the database only while the app is closed; WAL sidecar files may exist while it is running. There is no cloud copy or recovery from device loss.

## Schema and migration

`PRAGMA user_version` is the migration marker. Version 1 creates `readings`, `reading_snapshots`, and `interpretations`; version 2 adds `reading_requests`, in transactional migrations. The reading row stores its stable ID, question and analysis, deck/tradition/spread identifiers and versions, timestamp, status, title, and card count. The snapshot row stores the exact serialized snapshot and spread. Interpretation rows are keyed by reading, locale, engine, and knowledge version. Foreign-key cascades remove child rows on deletion.

The schema version is read before WAL mode is changed. A future schema is rejected before persistent journal-mode changes or migrations; opening may still create a missing app-data parent directory and SQLite may perform its normal file-open/lock bookkeeping. No table, schema version, journal mode, or replacement database is intentionally changed for a future schema. Startup keeps the shell available in degraded mode rather than creating a replacement database. Malformed or inconsistent stored JSON returns an explicit error; restoration never redraws, substitutes, repairs, or deletes the record.

## Draw lifecycle and idempotency

Before drawing, the application reserves the unique request ID using an immediate SQLite transaction and stores the question analysis and exact spread input. Only the reservation owner may draw. Snapshot insertion and reservation completion are committed together. A failed final save can retry the same in-memory snapshot with the same owner token. Repeated completed requests return the saved reading; in-progress or unknown IDs never draw in a competing process.

A reservation left `reserved` after a crash has an unknown draw outcome. The app never reclaims it or draws again under that ID; the user must explicitly start a new reading with a new ID. If termination occurs before the snapshot transaction commits, the drawn result may be unrecoverable. Exactly-once draw completion across this crash window is not claimed.

### User-visible recovery states

- **Interrupted reservation:** the row remains `reserved` (or is read as `interrupted` if a future recovery path marks it). History lists it as outcome-unknown with its request ID, question, and spread.
- **Outcome unknown:** retrying that request ID cannot draw. The UI explains that it will not draw again and offers History or an explicit new-reading action.
- **Completed request:** a repeated request with matching inputs returns the committed reading and snapshot; it does not draw again.
- **New request after interruption:** choosing to start a new reading clears the old request ID. The next draw receives a new UUID-based request ID. The old reservation remains visible and unresolved.
- **Draw finished, snapshot commit missing:** the process may have drawn cards only in memory. After a crash, that snapshot may be lost; the app cannot recover or prove those cards and must not redraw under the old ID. The user may start a separate reading with a new ID.

An owner retry while the process still holds the exact in-memory snapshot can save that same result. This is distinct from replaying an outcome-unknown request after restart.

On load, serialized snapshot identity, deck/spread versions, timestamp, question, analysis locale/context, count, and position mapping are compared with the database row and saved spread. The application checks canonical deck membership before restoring or interpreting. Cached interpretation lookup requires the current engine and knowledge versions; the serialized result is checked against its row key and then against the saved reading, question analysis, tradition, locale, and every position's card, orientation, order, and ID. Invalid history is reported without repair or redraw. Older version rows remain stored but are not returned as a current-version cache hit.

## Commands and UI

Tauri commands list newest-first history and outcome-unknown reservations, restore by reading ID or request ID, interpret a validated saved snapshot, retry the initial save, rename a title, and delete a reading. Database work runs in Tauri's blocking worker pool. The Reading Journal view shows question/title, date, spread, card count, context, status, and actions to open, rename, or delete with confirmation. History labels and confirmation text are localized in English, Russian, and Ukrainian. Filters are not included in this focused first version. Deletion remains authoritative in SQLite even if best-effort in-memory cache invalidation cannot acquire a poisoned lock; the UI reloads persisted history after success.

## Privacy and verification

Reading content remains in the local app-data database. The application does not upload readings, emit question text to diagnostics, synchronize accounts, or invoke an AI provider as part of history. Deletion is explicit and transactional. The database is not encrypted by this implementation. Seven focused Task 009A Rust regression tests are authored but not run. They cover future-schema/WAL preservation, reservation restart and race ownership, completed-request reuse, row and interpretation metadata mismatch, cached position mismatch, and degraded service startup. UI tests for restore errors/localized degraded notices, a poisoned-cache deletion test, and an end-to-end draw-to-commit crash test remain absent. No UI test harness is established, and no new test framework was added. See the manual handoff below; all scenarios remain unexecuted. Rust compilation and frontend type checking have not been run.

### Manual owner handoff (not executed)

Use a disposable profile for fault and schema scenarios; never alter the real reading-history database.

1. Create a reading and record its reading ID and cards.
2. Restart the app and restore it from History.
3. Compare card IDs, order, orientations, and spread positions.
4. Switch EN/RU/UK and confirm the saved snapshot stays unchanged.
5. Retry interpretation after a safe failure and confirm no new draw occurs.
6. In a disposable profile, interrupt a reservation/save; confirm it remains outcome-unknown, the same ID cannot draw, and a new-reading action uses a new request ID.
7. Exercise a historical restore failure and confirm the ID/context and History return action render.
8. Test unsupported schema using only a disposable database copy; confirm degraded startup and no schema/WAL replacement.
9. Delete one reading and confirm SQLite-backed History retains the other entries.
