# Asset attribution policy

## Default rule

Every production image must be a local asset with an approved catalog record and explicit authorized distribution scopes. Keep production image bytes free of application-added credit overlays. A single global “Show artwork authors” preference is off by default; when enabled, render a small clickable creator-name label in the UI and open the verified profile through the shared HTTP(S) external-link utility. The expandable image information stays available regardless of the preference and contains the illustration title, artist, and source. Do not show a placeholder for an unknown creator. No runtime hotlinking, source watermark removal, or AI-generated replacement art is allowed.

For Heartspun specifically, the project owner reports oral confirmation from Erin Haldane for in-app use, resizing to approximately 1200 px and JPEG-to-WebP recompression, provided the artwork content, composition and colors remain unchanged. Erin Haldane must appear in Settings → Credits, and each card's expandable disclosure must identify the artist and source. This permission is recorded as owner-reported; no date or written instrument is claimed. It does not extend to merchandise, sublicensing, unrelated reuse or other unconfirmed uses. See the per-card records and manifest in `content/asset-catalog.json` and `assets/tarot/heartspun-tarot/exports/WEBP_MANIFEST.json`.

The canonical credit string is stored per asset. A credit is not a substitute for permission. A subject/model, performer, character owner, or fursuit maker may need recognition even when they did not create the photograph. Record each distinct contribution rather than assuming the uploader made every part of the work.

## Attribution component contract

`src/lib/components/AssetAttribution.svelte` accepts an asset record and renders an image only if `isProductionAsset` accepts it. Otherwise it renders an unavailable status message without loading the image. The author label is opt-in and rendered dynamically; the local image itself is not modified. A renderable record must meet all of these runtime gates:

- production and permission status are both `approved`;
- SFW review is `reviewed_sfw`;
- the image path is local, never an HTTP URL;
- human authorship is verified from a primary source and depicted-party consent is documented or not applicable;
- the catalog's creator-credit metadata and original publication URL are present;
- the catalog records the intended in-app, public repository, and release permissions separately from commercial use;
- every listed contributor has a verified public identity and source profile.

The component is currently used for approved card illustrations in saved reading results. The card's bottom chevron is keyboard accessible and reveals the three attribution fields below the image. If private wallpaper or mascot assets are added later, reuse this component and keep their files outside Git and application bundles until distribution rights are cleared.

## Creator identity and attribution fields

Store the verified public creator identity and rights-required credit in the catalog. The optional image label contains only the artist or photographer's public name, not a paragraph or copyright notice. The always-available expanded details provide the localized illustration title, the linked creator identity, and links to the official source page and original publication. For multi-contributor photography, the current three-field card disclosure is not a complete credit treatment; do not add such an asset until the UI can represent all required contributor roles.

Provide accessible alt text and do not infer creator identity from the depicted character.

## SFW default

Production content defaults to SFW. Every image requires an explicit SFW review before approval. “Unreviewed” blocks production. Mature source galleries do not automatically make every individual work mature, but an image must be reviewed directly. Do not silently crop mature work to evade the source’s intended rating or license.

## Catalog status meanings

- `discovery_only`: found and cataloged; identity, rights, or source evidence is incomplete.
- `permission_required`: copyright is known or presumed, but no app license has been recorded.
- `approved`: the image-specific license, identities, SFW review, local file and visible credit all satisfy production requirements.
- `prohibited`: explicit restriction, mature-content policy, privacy concern, or other documented reason bars use.

The separate `productionStatus` values support workflow (`reference_only`, `in_review`, `approved`, `rejected`). An asset cannot enter production by changing only one status. The JSON Schema production conditional and `isProductionAsset` runtime gate require verified human authorship, documented or not-applicable depicted-party consent, an approved permission record with explicit authorized-use scopes, contributor identity, local file, SFW review, source URL and credit. Commercial redistribution remains separately explicit and may stay unknown when it is outside the recorded scope.

## Identity and privacy

Use only creator-chosen public names and handles. Do not record legal names, private contact details, real-world identity, location, or information inferred from an image. A public portfolio or posted photo does not establish consent from a photographed person or character owner. Do not identify private individuals or reveal real identities behind handles.
