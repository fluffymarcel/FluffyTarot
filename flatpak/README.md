# Flatpak preparation

`org.furryarcana.twilightarchive.metainfo.xml` is the prepared AppStream metadata for the existing Tauri application ID. A Flatpak build manifest is intentionally not supplied yet: the release branch is not available at the requested canonical repository, the complete dependency source closure and license notices have not been generated, and no Linux build has validated the Tauri/WebKitGTK packaging path. Do not publish this metadata or claim Flatpak support until those prerequisites are resolved and a native Linux build is tested.
