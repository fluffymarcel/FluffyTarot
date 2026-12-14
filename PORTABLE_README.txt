FluffyTarrot portable Windows build

1. Extract this ZIP to a folder you can write to.
2. Open FluffyTarrot.exe from that folder.

This package does not include an installer or the Microsoft Edge WebView2
Runtime. Windows 10/11 systems normally receive the Evergreen Runtime through
Windows Update. If the app reports that WebView2 is missing, install the
official Microsoft Edge WebView2 Evergreen Runtime, then run the app again.

Reading history, Yumiko Chat, and appearance preferences are stored per Windows
user under %APPDATA%\org.furryarcana.twilightarchive\profiles-v1.
You can extract a newer ZIP to a different directory and open it under the
same Windows account to keep using that profile.

If the app finds older data, it offers profile recovery. To find another
profile, use Settings and select the older profile folder or the app-data
folder beside the old executable. Close the old app before copying. Check the
reading and chat counts, select the intended profile, and restart. Recovery
makes a verified backup and opens a separate copy. Keep the old folder until
you have confirmed that your data opens in the updated app.

Local AI uses the Windows per-user local data directory under
org.furryarcana.twilightarchive\FluffyTarrot\local-ai by default. It stays in
place when you replace the executable or move its folder. Settings shows the
current path and offers an optional custom folder. The first Local AI check
after an upgrade looks in the previous portable install for reusable model and
runtime files and leaves the originals in place.

The app does not require an account or network connection for card meanings,
spreads, card draws, saved readings, or Classic interpretations. External credit
links open in the system browser and require network access.

Artwork credits and license notes are in CREDITS.md. Do not redistribute the
artwork separately from the rights stated there.
