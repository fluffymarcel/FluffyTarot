# Task 003: Artwork attribution and asset catalog

Build the project foundation for researching and licensing real furry tarot artwork and photography. Do not download or ship artwork in this task.

## Scope

- Review `docs/ASSET_RESEARCH.md`, `docs/ASSET_CREDITS.md`, and `content/asset-catalog.json` before changing the catalog.
- Define a validated catalog for furry tarot decks, individual illustrations, furry photographers/photographers' works, and situational furry photography.
- Record creator identity, platform handle, contributor role(s), original publication/source URL, title, date where known, SFW review, exact license, permission state, allowed edits, commercial redistribution, and required visible credit.
- Support multiple contributors and roles per image, including artist, photographer, subject/model, editor, and rights holder. Keep unknown identities/rights explicitly unknown.
- Require every production image to have a visible credit directly beneath it. Store the exact credit string and validate that it is present before an asset can be marked production-ready.
- Default shipped content to SFW. Do not reuse existing characters/designs without permission. Do not download gallery collections or hotlink assets.
- Keep reference-only, permission-required, approved, and prohibited assets distinct. A physical deck purchase or public post is not a software license.
- Update schemas and example records; document the approval workflow and attribution rendering contract.

## Out of scope

Do not contact artists, make purchases, download artwork, add production images, or implement UI artwork rendering. Do not infer permission from public availability.

Read `AGENTS.md`, the asset research and licensing docs, and the relevant content schemas. Preserve existing research, mark uncertain claims as unverified, and report actual source checks separately from legal clearance.
