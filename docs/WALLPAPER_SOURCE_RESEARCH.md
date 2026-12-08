# Wallpaper Source Research and Bundle Status

**Status:** ten human-made photographs are bundled and listed in
`assets/wallpapers/manifest.json`: the original three Wikimedia Commons assets
plus seven public-domain National Park Service photographs. Originals are
preserved unchanged and local proportional JPEG derivatives are used by the
gallery. The historical Commons candidate table below remains research-only
except for the three existing Commons assets. The bundle contains no furry
illustration.

The historical candidates below were researched on individual Wikimedia
Commons file pages; unbundled candidates remain unapproved. All ten bundled
photos have source-page and rights metadata in the manifest. The updated
contact sheet was screened for obvious watermarks, duplicates and unsuitable
content; owner acceptance and runtime review remain pending. No AI image
generation, inpainting, style transfer, or generative editing was used.

| Candidate title | Creator | Original size | Original source page | License and obligations |
|---|---|---:|---|---|
| In the enchanted forest | Anna.Massini | 4,624 × 1,942 | [Commons file page](https://commons.wikimedia.org/wiki/File:In_the_enchanted_forest.jpg); [original JPEG](https://upload.wikimedia.org/wikipedia/commons/e/ef/In_the_enchanted_forest.jpg) | CC BY 4.0. Adaptation permitted. Credit creator/title/source/license and identify resizing or conversion. [License](https://creativecommons.org/licenses/by/4.0/) |
| Waterfall in forest | Martin Eklund | 3,801 × 2,455 | [Commons file page](https://commons.wikimedia.org/wiki/File:Waterfall_in_forest.jpg); [original JPEG](https://upload.wikimedia.org/wikipedia/commons/8/8b/Waterfall_in_forest.jpg) | CC0 1.0. Derivatives permitted; no mandatory attribution. Keep courtesy creator/source metadata. [License](https://creativecommons.org/publicdomain/zero/1.0/) |
| Lavender field in bloom | Robert Brink | 3,264 × 2,448 | [Commons file page](https://commons.wikimedia.org/wiki/File:Lavender_field_in_bloom.jpg); [original JPEG](https://upload.wikimedia.org/wikipedia/commons/2/2f/Lavender_field_in_bloom.jpg) | CC0 1.0. Derivatives permitted; courtesy creator/source metadata retained. [License](https://creativecommons.org/publicdomain/zero/1.0/) |
| Moonlight in the woods | Chaste Fabrice | 1,920 × 1,440 | [Commons file page](https://commons.wikimedia.org/wiki/File:Moonlight_in_the_woods.jpg); stable source identifier: `File:Moonlight in the woods.jpg` | CC BY-SA 4.0. Credit and changes notice required; a distributed resized/re-encoded derivative must remain under CC BY-SA 4.0 or compatible terms. [License](https://creativecommons.org/licenses/by-sa/4.0/) |
| Misty forest | Kanthaja | 4,000 × 2,248 | [Commons file page](https://commons.wikimedia.org/wiki/File:Misty_forest.jpg); [original JPEG](https://upload.wikimedia.org/wikipedia/commons/1/1e/Misty_forest.jpg) | CC BY-SA 4.0. Credit and changes notice required; derivative ShareAlike obligation applies. [License](https://creativecommons.org/licenses/by-sa/4.0/) |
| Night Sky Stars Trees 01 | Michael J. Bennett | 4,166 × 2,598 | [Commons file page](https://commons.wikimedia.org/wiki/File:Night_Sky_Stars_Trees_01.jpg); [original JPEG](https://upload.wikimedia.org/wikipedia/commons/f/fa/Night_Sky_Stars_Trees_01.jpg) | CC BY-SA 3.0. Credit and changes notice required; derivative ShareAlike obligation applies. [License](https://creativecommons.org/licenses/by-sa/3.0/) |
| Winter at Mt Bachelor–Deschutes | U.S. Forest Service, Pacific Northwest Region | 4,368 × 2,912 | [Commons file page](https://commons.wikimedia.org/wiki/File:Winter_at_Mt_Bachelor-Deschutes_(23933936685).jpg); [original JPEG](https://upload.wikimedia.org/wikipedia/commons/9/93/Winter_at_Mt_Bachelor-Deschutes_%2823933936685%29.jpg) | Public domain: U.S. federal work. No mandatory attribution; keep courtesy source/creator information. |
| Flower Meadow | Bernd Thaller | 6,500 × 3,656 | [Commons file page](https://commons.wikimedia.org/wiki/File:Flower_Meadow_(27781724702).jpg); [original JPEG](https://upload.wikimedia.org/wikipedia/commons/c/c4/Flower_Meadow_%2827781724702%29.jpg) | CC BY 2.0. Adaptation permitted. Credit creator/title/source/license and identify changes. [License](https://creativecommons.org/licenses/by/2.0/) |
| Autumn forest | MWolf89 | 4,928 × 3,264 | [Commons file page](https://commons.wikimedia.org/wiki/File:Autumn_forest.jpg); [original JPEG](https://upload.wikimedia.org/wikipedia/commons/f/fd/Autumn_forest.jpg) | CC BY-SA 4.0. Credit and changes notice required; derivative ShareAlike obligation applies. [License](https://creativecommons.org/licenses/by-sa/4.0/) |
| Mountain Lake Sunset | 420 Photography | 6,720 × 4,480 | [Commons file page](https://commons.wikimedia.org/wiki/File:Mountain_Lake_Sunset.jpg); [original JPEG](https://upload.wikimedia.org/wikipedia/commons/b/bd/Mountain_Lake_Sunset.jpg) | CC0 1.0. Derivatives permitted; courtesy creator/source metadata retained. [License](https://creativecommons.org/publicdomain/zero/1.0/) |

## Download, optimization, and integration status

The three Wikimedia originals remain unchanged under
`assets/wallpapers/source/`. No further Wikimedia request was made after the
prior HTTP 429 response. Seven additional human-created photographs were
acquired from NPS individual asset pages with public-domain or full-granting
rights statements. Creator credits, source pages, original download URLs,
license references and both source/derivative integrity metadata are recorded
in `assets/wallpapers/manifest.json`; the same source and rights links are in
the root `CREDITS.md`.

All seven derivatives are proportionally resized to a 1920-pixel maximum edge
and recompressed as JPEG quality 86. The source frames are not cropped or
compositionally edited. The contact sheet at
`assets/wallpapers/review/contact-sheet.jpg` includes all ten bundled images,
fitted inside their tiles without cropping. The seven additional assets are
also wired into the existing local gallery asset map.

The Settings gallery, persistent selected-wallpaper preference, display fit,
position, opacity/overlay and blur controls, per-wallpaper disclosure, global
Credits disclosures, and personal PNG/JPEG/WebP import/removal are now present
in source. Source inspection does not establish runtime acceptance. Custom
images are stored as blobs in IndexedDB, limited to 12 MB and validated by
signature plus browser decoding/dimensions. Custom-image attribution is marked
as user-provided unless the user enters optional creator/source details.

The attempted Commons batch download was stopped after HTTP 429; do not retry
those requests. The bundle now contains ten approved scenic photographs, zero
optional packs and no furry illustration. This satisfies the minimum
collection size but does not provide furry-themed wallpaper art.

Remaining qualification work:

1. Owner-review the contact sheet and gallery at runtime.
2. Re-measure Windows/Linux package sizes with the ten-image bundle.
3. Consider furry-themed photographs or illustrations only after creator,
   source and license verification; none is included or cleared in this bundle.
