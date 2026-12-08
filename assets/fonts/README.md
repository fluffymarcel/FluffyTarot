# Local font assets

The UI references Cinzel Decorative for selected headings and Inter for body copy. No font binaries are present, and no runtime font service is used. The installed fallbacks remain Georgia/serif for headings and Segoe UI/system sans-serif for body text.

Required files if added from a verified, licensed distribution:

- `CinzelDecorative-Regular.ttf` from the Cinzel Decorative family by Natanael Gama.
- `Inter-Variable.ttf` from the Inter family by Rasmus Andersson (the upstream variable file is named `Inter[opsz,wght].ttf`).
- `OFL-CinzelDecorative.txt` and `OFL-Inter.txt`, copied unmodified from their respective family directories.

Both families are distributed under the SIL Open Font License 1.1. Sources: [Cinzel Decorative family and license](https://github.com/google/fonts/tree/main/ofl/cinzeldecorative) and [Inter family and license](https://github.com/google/fonts/tree/main/ofl/inter). The previous attempt to retrieve the fonts was blocked by DNS (`No such host is known`); no font binaries or license notices have been added. Preserve the license notices beside any future font files and add the family and designer entries to `CREDITS.md`.
