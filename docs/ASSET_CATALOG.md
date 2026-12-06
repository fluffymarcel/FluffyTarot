# Asset catalog policy

The single machine-readable candidate list lives in `content/asset-catalog.json` and follows `content/schemas/asset-catalog.schema.json`. Contributors and license facts are described by the adjacent contributor and license schemas. Each candidate separates its original publication URL from a secondary/discovery URL. A null original URL means it was not verified.

Discovery status is not permission. `permissionStatus` and `productionStatus` must both be `approved` before production. The schema and frontend `isProductionAsset` gate require a reviewed SFW image, local file, documented commercial redistribution permission, identified contributors, source URL, and exact visible credit. See [the attribution policy](ASSET_ATTRIBUTION_POLICY.md), [licensing workflow](LICENSING_WORKFLOW.md), and [research snapshot](ASSET_RESEARCH.md). No catalog candidate is currently approved.
