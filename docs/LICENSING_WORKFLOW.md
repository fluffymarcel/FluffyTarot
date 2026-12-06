# Artwork licensing workflow

Use this workflow for every image, card, font, photograph, or other third-party creative asset. A whole deck may contain multiple works and contributors; rights must cover every included work.

## 1. Discover and preserve provenance

Create one stable catalog record. Store the specific original publication URL and creator profile URL separately from a discovery or secondary-source URL. Mark unknown values as `null` or `unknown`; never turn a directory listing into a supposed original source. Do not download artwork during discovery.

## 2. Verify identities and roles

Confirm each public name, handle, and role from a primary creator or rights-holder source. For a photograph, identify the photographer and, when relevant, the subject/model or performer, character owner, suit maker, editor, and rights holder. Do not assume the uploader owns all rights. Keep unresolved contributors explicit and block production.

## 3. Review content and privacy

Review the exact proposed file for SFW suitability and appropriate context. For identifiable people or characters, confirm that image reuse is allowed and the subject’s privacy preferences are respected. Do not use gallery-wide statements as proof of individual consent.

## 4. Obtain and record permission

Confirm that the grant covers the actual distribution: offline local storage in a desktop app, any commercial use, platforms/territory/duration, resizing and cropping, interface placement, accessibility variants, backups, updates, attribution wording, and termination/renewal. A physical purchase, “share with credit” permission, social-media post, or commission payment alone does not grant these rights. Preserve the signed grant or license as a separate controlled record and put a non-sensitive reference in the catalog’s `proofReference`.

Use `permission_requested` while a request is pending. Use `license_granted`, `permission_granted`, or `public_domain_verified` only after reviewing applicable written evidence. Do not store private contract text or personal contact data in the public asset catalog.

## 5. Prepare local production files

Only after written permission, copy the authorized derivative into the app’s local asset directory. Do not hotlink. Record the local path, exact original source, allowed transformations, SFW review, contributor credits, license URL/name, commercial redistribution status, proof reference, and the exact visible credit required by the grant.

## 6. Approve and render

Set both `permissionStatus` and `productionStatus` to `approved` only after all prerequisites pass. The catalog schema rejects incomplete production records; `isProductionAsset` provides a runtime fail-closed gate. Render images through `AssetAttribution.svelte`, which places the credit directly below the image and links to the specific source.

## 7. Maintain and revoke

Recheck licenses before major releases and after rights-holder notices. If a grant expires, is withdrawn, or becomes disputed, remove or disable the local image and return its status to reference/rejected as appropriate. Preserve the reading/content record without silently replacing the image with another creator’s work. Audit credits whenever contributors or license terms change.

## Status checklist

| Gate | Required evidence |
|---|---|
| Source | Specific original publication URL and creator profile |
| Identity | Verified public identities and all relevant roles |
| Permission | Written application/offline redistribution grant or verified applicable license |
| Commercial use | Explicitly permitted for the intended app distribution |
| Edits | Cropping/resizing/reformatting terms recorded |
| SFW/privacy | Exact asset reviewed; relevant participant consent checked |
| Packaging | Authorized local file; no remote image URL |
| Credit | Exact visible credit below the image, with source link |
