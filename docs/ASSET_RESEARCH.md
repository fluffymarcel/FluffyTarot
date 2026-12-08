# Artwork research

Historical research snapshot: 2026-12-04. The canonical candidate records were in `content/asset-catalog.json` (29 records at that snapshot). This captured discovery and attribution research, not legal clearance. At that time no artwork had been downloaded, copied into the repository, or approved for production. The later Heartspun permission and asset integration are recorded in [the current asset catalog notes](ASSET_CATALOG.md#heartspun-tarot-production-integration). Public posts, a deck purchase, portfolio display, and permission to share a photo personally do not by themselves grant software redistribution rights.

## Mandatory production-image attribution

- Every production image must display a visible, readable creator credit directly over the image at the bottom-left. It must never be hover-only. Use a subtle translucent dark backing, keep the text responsive, and place it so it avoids important artwork details.
- The exact visible format is `Credits to: @author` when a verified public handle exists, or `Credits to: Creator Name` otherwise. Link that credit to the verified primary creator profile. Illustrations and tarot art credit the artist; photographs credit the photographer, never only the character owner.
- Keep additional known roles (photographer, character owner, performer/model, fursuit maker, illustrator and other contributors), platform, original publication URL and licensing evidence accessible in expanded attribution details. Do not invent missing identities or credits.
- An asset is eligible only when the central catalog has verified creator identity and profile, original publication URL, local asset path, reviewed SFW status, documented rights for the intended redistribution, and any required depicted-party consent. Missing attribution or unapproved rights block production display.
- Use the existing `AssetAttribution.svelte` component and `isProductionAsset` eligibility gate. Do not create parallel attribution infrastructure. Portfolio and deck-level research entries remain leads, not production assets; approve individual works only after their own source, contributor and rights review.

## Research findings

### Furry and anthropomorphic tarot leads

| Candidate | Evidence and fit | Current status |
|---|---|---|
| [Northern Animal Tarot](https://wilderheartsstudio.com/products/northern-animal-tarot-deck-3rd-edition-copy-update-words) — Linda Ritter / Wilder Hearts | Artist studio describes 78 tarot cards plus extras; hand-drawn anthropomorphic forest characters. | Complete-deck lead; request digital app license; SFW not card-by-card reviewed. |
| [Arcanis Animal Tarot](https://www.penguinrandomhouseretail.com/book/?isbn=9781401971595) — David DePasquale / Hay House | Publisher listing describes 78 furry, scaled, or feathered character cards. | Strong complete-deck lead; rights and SFW review needed. |
| [Divine Animal Tarot](https://www.backerkit.com/c/projects/aero-zero/men-plus-monsters-terato-divine-animal-celestial-oracle-fantasy-tarot-reprints) — Aero Zero | Creator campaign describes a complete 78-card anthropomorphic deck and mature nudity across the collection. | Excluded from the default SFW app; any subset needs a new review and license. |
| [Bad Buns Tarot](https://www.backerkit.com/projects/1193186/redirect_to_platform) — Miitsu Juice and Kimaa | Campaign describes 78 cards, with artist and narrative designer roles. | Potential complete-deck lead; verify final delivery, SFW, all rights and current licensing. |
| [Crowtaur Tarot](https://crowtaurtarot.crd.co/) — Crowtaur | Artist page describes cards as individual commissions, not a completed fixed deck. | Good commission lead; each work needs a fresh app license. |
| [RaineShadowpaw Tarot Project](https://inkbunny.net/s/3214734) | Project sales sheet lists a collaborative tarot project and card positions. | Completion and contributor roster unknown; discovery only. |
| [Savage Divination](https://www.infurnation.com/2013/10/03/a-beastly-tarot-deck/) — attributed to Leptailurus / Victoria Gannon | Secondary 2013 report describes a 78-card beast-inspired deck. The original creator publication was not located. | Historical lead; creator attribution/status must be verified from a primary source. |
| [Vulpine Tarot](https://visualtarot.com/decks/vulpine-tarot/) | Secondary catalog attributes an in-progress 78-card fox deck to FoxWing Mabon-Tail. | Original creator source and current status unverified. |
| [Tarot of the Mice](https://flickerdeck.com/decks/tarot-of-the-mice) | Secondary catalog attributes 78 cards plus two end cards to Amanda “Snobahr” Geyer. | Original publication not verified. |
| [Choco Pony Tarot](https://chocoponytarot.wixsite.com/home) | Official storefront lists tarot products; creator and precise full-deck coverage were not verified. | Identity and any franchise rights require review. |

Additional adjacent animal-tarot references in the catalog are [Arcane Wildlife Tarot](https://www.youtube.com/watch?v=rcTktt9Q5Oc), [Universal Folk Tarot](https://www.usgamesinc.com/universal-folk-tarot), and [Spiritsong Tarot](https://www.usgamesinc.com/tarot-and-inspiration/gift-ideas/Gifts-of-Nature/spiritsong-tarot.html). These are useful for studying animal symbolism and deck structure; they are not represented as furry works or cleared for reuse. [Woodland Wardens](https://jessica-roux.squarespace.com/index-1) is a woodland design reference rather than a confirmed furry deck.

### Photographer and illustrator leads

The catalog includes creator-owned portfolios from [Slumber Fox Visions](https://slumberfoxvisions.mypixieset.com/home/), [Rocky Digital Media](https://www.rockydigitalmedia.com/), [AvocadoSnek](https://www.avocadosnek.com/), [FoxLens Photography](https://www.foxlensphotography.com/), [Au Fay](https://aufay.me/), [FurCPhoto](https://www.patreon.com/cw/FurCPhoto), [RykerHusky Photography](https://www.rykerhusky.photos/About-Me), [SeventhLayer](https://seventhlayer.co.uk/), [Ethyos](https://ethyos.gay/), [Lost Fox Captures](https://www.lostfoxphotography.com/), [George’s Photography](https://www.georgeshoots.nl/about-george), and [Replic](https://replic.cat/tos/). These are discovery leads, not blanket licenses for any image in a gallery. A chosen photograph needs the exact original publication URL, photographer, subject/performer, character owner, fursuit maker where identifiable, SFW review, consent, and an image-specific software license.

Artist collaboration leads include [Dbleki](https://dbleki.art/) and [Toxicwaisted Studio](https://toxicwaisted.be/about.html). The catalog points to their public portfolios only; it does not nominate existing portfolio images for use. Commissioning a new work under an explicit written license is preferred.

## Source and identity limitations

- Fur Affinity was inaccessible to the research browser because of robots restrictions. Its public pages were not treated as confirmed evidence for inaccessible image posts or licenses.
- A few historic or independent deck records are backed only by secondary directories. Their `originalPublicationUrl` is explicitly null and their secondary discovery link is retained separately.
- Portfolio-level records are not individual image approvals. Photographer, model, performer, character owner, and maker roles must be checked on each selected photograph.
- SFW status remains `unreviewed` unless the record explicitly notes otherwise. SFW suitability is not a license.
- No creator was contacted, and no legal clearance was performed.

## Next research actions

1. For complete-deck candidates, locate current rights holders and request permission for offline desktop distribution, commercial use, local packaging, resizing/cropping, credit wording, duration, territory, and renewal.
2. For commissioned cards and Yumiko artwork, use a written brief and grant describing deliverables, source files, future revisions, app distribution, and visible credit.
3. For photography, select individual original posts, confirm privacy preferences and permissions from photographer and depicted parties, and record suit-maker/character-owner credits where relevant.
4. Keep the standard app SFW; reject mature/unclear assets unless product policy and explicit consent later permit a separately reviewed treatment.
