# Yumiko artwork rights and provenance

Audit date: 2026-12-12. Yumiko is one character with four visual styles. **The creator approved all four styles for FluffyTarrot in-app use, publication of the artwork source files in the public GitHub repository, and redistribution of the artwork in public application releases.**

The FluffyTarrot project owner confirmed in the project chat that they created all four styles and expressly granted these three scopes. Record the creator credit as **fluffymarcel**, consistent with the supplied archive.

## Evidence reviewed

- Supplied archive `Fluffymarcel_Yumiko_Complete_Animation_Pack.zip`, SHA-256 `c72661e645a1292f406f91e2e228a75a451af5a92adc83ee3b19f85512510e69`. All 1,033 entries in its `SHA256SUMS.json` matched.
- The archive-level and per-style author records credit **fluffymarcel** for the new illustrations. `DESIGN_LOCK.md` identifies the shared design and references. `REFERENCES_AND_RIGHTS.md` describes the package as an unofficial fan-art adaptation and reserves underlying rights to the respective holders. The project chat contains the separate FluffyTarrot grant.
- Each style contains a master SVG, 57 pose SVGs, a palette and author record, a v1 WebP atlas, 57 original PNG frames and nine GIF previews, plus 108 complex PNG frames and nine further GIF previews. The SVGs examined contain vector shapes and no embedded raster image elements. This supports the documented production method. It cannot establish that no design elements were traced or adapted.
- Each locally installed Codex `pet.json`, `author_metadata.json`, and `spritesheet.webp` matched the corresponding archive file byte for byte. The Codex installation documents local use.

## Per-style record

Use the public creator name `fluffymarcel` for all four styles. The source pack gives no binding credit placement, public creator profile, or original publication URL for these exports.

| Style and source ID | Provenance | Visible credit |
| --- | --- | --- |
| Main / `fluffymarcel-yumiko` | Created by fluffymarcel from the supplied Yumiko fursona design and palette. The design lock describes a Capri-influenced mane. | Yumiko — Main artwork by fluffymarcel |
| Capri / `fluffymarcel-yumiko-capri` | Created by fluffymarcel. The archive identifies a Capri palette and describes the Capri action sheet as a visual reference. | Yumiko — Capri style artwork by fluffymarcel |
| Misty / `fluffymarcel-yumiko-misty` | Created by fluffymarcel as a Yumiko wardrobe style. The archive includes a supplied flat-vector style reference. | Yumiko — Misty style artwork by fluffymarcel |
| Unicorn / `fluffymarcel-yumiko-unicorn` | Created by fluffymarcel as a pastel horned style based on the shared Yumiko design. | Yumiko — Unicorn style artwork by fluffymarcel |

| Style | FluffyTarrot in-app use | Public GitHub artwork files | Public FluffyTarrot release packages | v1 WebP SHA-256 |
| --- | --- | --- | --- | --- |
| Main | Approved | Approved | Approved | `3604b7fb05fb216713e0f47fec5e98c173277b75e860d29d6217445f18e1b285` |
| Capri | Approved | Approved | Approved | `b76e36192a5a391e105f47d5f4e1107a140f82014bb80cb8383ec89fc94bcf84` |
| Misty | Approved | Approved | Approved | `0be1675c765905137d163d6c154889e8539e56e2d84b71bba04d628eb2819776` |
| Unicorn | Approved | Approved | Approved | `1ee047cfb7e098ec588772ee106010203c0276aa30e5607764d49010748fcc16` |

## Reference files and distribution boundary

The ZIP includes `references/Capri_Original_Action_Sheet.webp`, `references/Approved_Misty_Flat_Vector_Style.png`, `references/Yumiko_Original_Fursona.webp`, and `references/Yumiko_Confirmed_Palette_Board.png`. The archive describes the Capri material as research and says its third-party sprites were not copied into the new Yumiko artwork. The action-sheet image's precise upstream file and rights holder remain unverified. Keep the reference images and complete source ZIP private. The creator's grant applies to the four Yumiko styles and their artwork files. The identified Capri Desktop upstream excludes its character artwork from its code license. [Capri Desktop license](https://github.com/mochiiwuff/capri-desktop/blob/main/LICENSE)

The grant records the three project uses listed above. Terms for standalone redistribution, commercial reuse, and new derivative artwork were outside this confirmation. Production catalog entries and integration remain separate work under the [asset attribution policy](ASSET_ATTRIBUTION_POLICY.md) and [ADR-003](DECISIONS.md#adr-003-artwork-stays-permission-gated).
