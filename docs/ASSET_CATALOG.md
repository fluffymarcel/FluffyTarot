# Asset catalog policy

The single machine-readable candidate list lives in `content/asset-catalog.json` and follows `content/schemas/asset-catalog.schema.json`. Contributors and license facts are described by the adjacent contributor and license schemas. Each candidate separates its original publication URL from a secondary/discovery URL. A null original URL means it was not verified.

Discovery status is not permission. `permissionStatus` and `productionStatus` must both be `approved` before production. The schema and frontend `isProductionAsset` gate require a reviewed SFW image, local file, documented commercial redistribution permission, identified contributors, source URL, and exact visible credit. See [the attribution policy](ASSET_ATTRIBUTION_POLICY.md), [licensing workflow](LICENSING_WORKFLOW.md), and [research snapshot](ASSET_RESEARCH.md). No catalog candidate is currently approved.
## Heartspun Tarot reference registry

`content/decks/heartspun_tarot.json` maps the 78 official gallery card titles to existing stable card IDs. The matching image URL and Erin Haldane attribution are recorded per card in `content/asset-catalog.json`. This is a research and identity-mapping registry only: every image remains `permission_required`, `reference_only`, SFW-unreviewed, and without a local asset path. URLs are not production UI sources, and the deck is not eligible for selection or display. No art files were downloaded. See the [permission request draft](licensing/HEARTSPUN_TAROT_PERMISSION_REQUEST.md); it has not been sent.
