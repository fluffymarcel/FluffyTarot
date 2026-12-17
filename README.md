# FluffyTarrot

**English** · [Русский](README.ru.md) · [Українська](README.uk.md)

FluffyTarrot is a little Tarot app I’m building for Windows and Linux. It works offline, so you can pull a card, look up its meaning, or revisit a reading whenever you like. Yumiko is the fluffy companion along the way.

## Download 0.1.1 Preview

- **Windows x64** — Extract the Portable ZIP into a folder you can write to, then open `FluffyTarrot.exe`. It needs Microsoft Edge WebView2 Evergreen Runtime. Back up the persistent profile before upgrading. [Portable guide](PORTABLE_README.txt)
- **Linux x86_64** — AppImage, DEB, RPM, and Pacman packages are available. Package builds passed. Desktop runtime acceptance on Linux is still open.

Choose your package and find its SHA-256 checksum on the [latest release page](https://github.com/fluffymarcel/FluffyTarot/releases/latest). The app checks GitHub’s stable release channel. You download and install updates yourself.

## What’s inside

- Classic readings use the complete 78-card Rider–Waite–Smith interpretation catalog and give deterministic results offline. Save a reading, revisit it in the Journal, or browse meanings and illustrations in the Card Cabinet.
- Rider–Waite–Smith and Heartspun are separate 78-card illustrated decks. Cyberpunk 2077 has 38 authorized in-game illustrations. Cards outside those 38 still work and show an illustration placeholder when you use that deck.
- The interface is available in English, Russian, and Ukrainian. The Preview has themes, frames, wallpapers, and appearance settings. The app includes two Cyberpunk card skins, five hand-drawn ornament styles, and Light and Dark variants for each theme, including Cyberpunk Neon. System mode follows the device.

The optional Local AI Manager is experimental. The model isn’t approved for normal readings, and Classic remains the default. Animated Yumiko has four styles and opt-in local chat with persistent conversations stored separately from readings. Beginner lessons are planned.

## Persistent data and backups

The active profile lives under the platform application-data directory for `org.furryarcana.twilightarchive`, in `profiles-v1`. The `active-v1` marker selects the profile. Its reading and chat databases and `webview` data should be backed up together with the profile directory. Portable ZIP extraction does not move this directory. Legacy `app-data` profiles can be inspected through Settings → Data recovery.

Close the application before copying a profile, including any SQLite sidecar files. Keep the original backup and verify readings and chat after restoring. Local AI models are stored separately and are optional.

## Behind the scenes

Built with Tauri, Rust, Svelte, and SQLite. See the [roadmap](docs/ROADMAP.md), [architecture](docs/ARCHITECTURE.md), and [contribution guide](CONTRIBUTING.md) if you’re curious about how it fits together.

The code is [MIT-licensed](LICENSE). The illustrations have their own permissions. [Artwork credits](CREDITS.md) · [Third-party notices](THIRD_PARTY_NOTICES.md)
