# Changelog

Notable changes to FluffyTarrot.

## Unreleased — beta integration

- Integrates persistent, opt-in local Yumiko chat and four animated companion styles. Model diagnostics remain available through the shared local inference service. Classic readings remain deterministic and work without AI.
- Combines System, Light, and Dark modes, live palette previews, and semantic UI tokens with Cyberpunk Neon, five illustrated ornaments, and the two Cyberpunk card skins.
- Retains the 38 authorized Cyberpunk illustrations, released package metadata, and EN/RU/UK documentation. Stabilization and desktop runtime verification are pending.

## 0.1.1 Preview

- Includes all 38 original Cyberpunk 2077 in-game Tarot illustrations: 22 Major Arcana, four Phantom Liberty Kings, and twelve Update 2.5 court cards. The 40 remaining cards have no Cyberpunk illustration.
- Includes the separate 78-card Heartspun and Rider–Waite–Smith visual decks, offline deterministic readings, saved readings, the Journal, and Card Cabinet. Available in English, Russian, and Ukrainian.
- Update checks read the stable release manifest from GitHub. Downloads remain manual.
- Windows x64 ships as a Portable ZIP. Linux x86_64 packages are AppImage, DEB, RPM, and Pacman. Linux desktop runtime compatibility remains unverified.
- The optional Local AI Manager is experimental. AI is not approved for normal readings, and answers may need refinement. Persistent Yumiko conversations and beginner lessons are still pending.

## 0.1.0 Preview

- Offline deterministic tarot readings, a 78-card knowledge catalog, and separate 78-card Heartspun and Rider–Waite–Smith visual decks.
- Saved readings, Journal and Card Cabinet. English, Russian and Ukrainian. Themes, card frames, wallpapers and settings.
- Manual and automatic checks for stable updates. Download updates manually from GitHub Releases.
- Windows x64 Portable ZIP for extraction and use without an installer. Linux x86_64 AppImage, DEB, RPM and Pacman packages still need real-host runtime validation.
- The optional Local AI Manager is experimental and Local AI is unapproved for normal reading generation. AI answers and deterministic interpretations may need further refinement.
- At the time of this release, Cyberpunk 2077 artwork was awaiting permission (0/38 authorized images). All 38 in-game illustrations were integrated in 0.1.1 Preview. Persistent Yumiko conversations and beginner lessons were still pending.

## Earlier development

- Established the Phase 0 repository, application shell, architecture and content schemas.
- Added artwork research and explicit licensing records.
- Added the 78-card Rust identity catalog, independent deck definitions, and typed spread/reading contracts with validation rules.
- Documented the consultation, beginner onboarding, AI boundaries, and separate chat/reading persistence model.
