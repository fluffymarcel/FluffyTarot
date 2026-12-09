# Cyberpunk 2077 Tarot artwork

The third Card Artwork option, `cyberpunk_2077_game` version 1, refers to the in-game collection. The legacy `heartspun_cyberpunk` preference still resolves to the Heartspun artwork with its neon frame.

| Collection | Scope |
|---|---|
| Cyberpunk 2077 base game | 22 Major Arcana, including two associated with endings. [Card reference](https://cyberpunk.fandom.com/wiki/Tarot_Cards) |
| Phantom Liberty | Four Kings from Dogtown. [Card reference](https://cyberpunk.fandom.com/wiki/Tarot_Cards) |
| Game update 2.5 | Twelve more Minor Arcana, comprising the Pages, Knights and Queens of all four suits. [Publisher’s patch notes](https://www.cyberpunk.net/en/news/52120/check-out-whats-coming-to-night-city-in-the-edgerunners-2-update-for-cyberpunk-2077/) · [Individual card reference](https://holdtoreset.com/cyberpunk-2077-all-minor-arcana-tarot-card-locations-update-2-5/) |
| Cyberpunk 2077 Tarot Deck & Guidebook | Separate 78-card physical edition with new artwork by Jakub Rebelka. [Publisher’s edition](https://www.penguinrandomhouse.com/books/846088/cyberpunk-2077-tarot-deck-and-guidebook-by-various/9781506750071/) |

The repository contains **0 of 38** in-game images. All 38 are listed in the [asset inventory](CYBERPUNK_GAME_ART_INVENTORY.csv), including source references and the expected filename stems. Image paths, dimensions, and formats are blank until actual files are supplied. The 40 pip cards are outside the documented game collection. They retain their original Classic meanings and have a text-only display in this artwork style. [CD PROJEKT RED fan content guidelines](https://www.cdprojektred.com/en/fan-content).

In Settings → Card Artwork, import PNG, JPEG or WebP files that you are permitted to use. Name each by its listed stable ID, for example `major-00-the-fool.webp`. The importer validates allowed IDs, file signatures and dimensions. It rejects duplicate card assignments and byte-identical images assigned to different cards before saving the batch. A filename is an explicit user mapping. The app cannot authenticate that the pixels match the named card.

Imported images live in the WebView’s local IndexedDB. The release contains no imports and never fetches artwork from the publisher. Once at least one supported image is imported, the artwork choice is selectable. Coverage shows how many images have been imported. Missing cards use the named text fallback, including when restoring a reading on a profile without its artwork.
