# Asset attribution policy

## Default rule

Every production image must be a local, specifically licensed asset with an approved catalog record. The app must show its exact `visibleCredit` directly beneath the image, followed by relevant contributor roles and a link to the original publication. No remote hotlinking, gallery scraping, watermark removal, or AI-generated replacement art is allowed.

The canonical credit string is stored per asset. A credit is not a substitute for permission. A subject/model, performer, character owner, or fursuit maker may need recognition even when they did not create the photograph. Record each distinct contribution rather than assuming the uploader made every part of the work.

## Attribution component contract

`src/lib/components/AssetAttribution.svelte` accepts an asset record and renders an image only if `isProductionAsset` accepts it. Otherwise it renders an unavailable status message without loading the image. A renderable record must meet all of these runtime gates:

- production and permission status are both `approved`;
- SFW review is `reviewed_sfw`;
- the image path is local, never an HTTP URL;
- human authorship is verified from a primary source and depicted-party consent is documented or not applicable;
- the exact visible credit and original publication URL are present;
- commercial redistribution is granted by a documented license/permission;
- every listed contributor has a verified public identity and source profile.

The component has not been added to the current home screen: that screen has no production artwork, and adding a decorative asset would imply a licensed asset exists. Use the component at the future point where approved artwork is displayed. Keep attribution visible at every image size; do not hide it behind hover, a menu, or a tooltip.

## Required visible credit

Use the rights holder’s required credit verbatim when the license specifies one. Otherwise define and store a concise readable credit such as:

> Artist: Public name (@handle) · Platform · Original source

For photography, include all relevant credited roles, for example:

> Photographer: Public name (@handle) · Character: Public name · Suit maker: Public name · Original source

The visible original-source link should open the specific original publication, not a search result or aggregator. Provide accessible alt text and do not make creator identity inference from the depicted character.

## SFW default

Production content defaults to SFW. Every image requires an explicit SFW review before approval. “Unreviewed” blocks production. Mature source galleries do not automatically make every individual work mature, but an image must be reviewed directly. Do not silently crop mature work to evade the source’s intended rating or license.

## Catalog status meanings

- `discovery_only`: found and cataloged; identity, rights, or source evidence is incomplete.
- `permission_required`: copyright is known or presumed, but no app license has been recorded.
- `approved`: the image-specific license, identities, SFW review, local file and visible credit all satisfy production requirements.
- `prohibited`: explicit restriction, mature-content policy, privacy concern, or other documented reason bars use.

The separate `productionStatus` values support workflow (`reference_only`, `in_review`, `approved`, `rejected`). An asset cannot enter production by changing only one status. The JSON Schema production conditional and `isProductionAsset` runtime gate require verified human authorship, documented or not-applicable depicted-party consent, an approved license with commercial redistribution, contributor identity, local file, SFW review, source URL and credit.

## Identity and privacy

Use only creator-chosen public names and handles. Do not record legal names, private contact details, real-world identity, location, or information inferred from an image. A public portfolio or posted photo does not establish consent from a photographed person or character owner. Do not identify private individuals or reveal real identities behind handles.
