FluffyTarrot portable Windows build

1. Extract this ZIP to a folder you can write to.
2. Run FluffyTarrot.exe.

This package does not include an installer or the Microsoft Edge WebView2
Runtime. Windows 10/11 systems normally receive the Evergreen Runtime through
Windows Update. If the app reports that WebView2 is missing, install the
official Microsoft Edge WebView2 Evergreen Runtime, then run the app again.

Reading history is stored in the writable `app-data` folder beside the
executable. Keep that folder with the app when moving it, and back it up before
upgrading or deleting the extracted folder. Appearance preferences are stored
locally by the WebView runtime in its user profile.

Local AI uses the Windows per-user local data directory under
org.furryarcana.twilightarchive\FluffyTarrot\local-ai by default. It stays in
place when you replace the executable or move its folder. Settings shows the
current path and offers an optional custom folder. The first Local AI check
after an upgrade looks in the previous portable install for reusable model and
runtime files and leaves the originals in place.

The app does not require an account or network connection for card meanings,
spreads, drawings, saved readings, or interpretations. External credit links
open in the system browser and require network access.

Artwork credits and license notes are in CREDITS.md. Do not redistribute the
artwork separately from the rights stated there.
