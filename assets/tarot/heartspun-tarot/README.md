# The Heartspun Tarot

The local visual deck maps all 78 canonical card IDs to Erin Haldane's official Heartspun Tarot gallery. Original JPEGs are retained unchanged under `source/`. The application imports only the 78 Q84 WebP derivatives under `exports/`, resized to a maximum long side of approximately 1200 px. Original JPEG export copies remain as provenance/reference material and are excluded from the frontend glob.

The artwork catalog at `content/asset-catalog.json` records the verified creator profile, gallery, original publication URL, and owner-reported oral permission scope for each card. The artist is credited in the application Credits section and the expandable per-card attribution identifies the artist and source. No permission date or written instrument is claimed. Encoder settings and file hashes are recorded in `exports/WEBP_MANIFEST.json`.
