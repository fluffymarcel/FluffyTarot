# Design system

## Direction

FluffyTarrot uses a calm lavender identity with white or near-white surfaces, light-blue accents, clear typography, soft lighting, and restrained shadows. Tarot cards and reading content remain the focus. Keep navigation compact and ordinary settings pages in one content column. Remove promotional side panels, redundant breadcrumbs, repeated volume labels, and decorative footer copy.

Yumiko is a calm, intelligent, empathetic female furry tarot companion. Do not introduce another assistant identity. Do not use AI-generated art or invent artwork credits.

## Themes and type

Appearance settings offer Lavender Sky by default, Moonlit Ink, Rose Quartz, Forest Oracle, High Contrast, and a three-color Custom palette. Theme and wallpaper preferences are separate. Custom palettes choose a readable foreground based on contrast; this logic still needs accessibility review.

Use Cinzel Decorative selectively for wordmarks and main headings; use a readable sans-serif for body and interpretation text at 16–18px or larger. No fonts are loaded from a runtime web service. Local font binaries are not yet present; system/serif fallbacks remain until licensed files can be bundled.

## Artwork and interaction

The original local card JPEGs contain no Task 010B-added overlay. The single global “Show artwork authors” setting is default off. When enabled, a creator name may appear as a subtle linked label; the image information disclosure remains available with Illustration, Artist, and Source fields in all cases. Prefer local licensed files and verified creator identities. Keep all links keyboard-accessible and use the shared external-link system.

## Accessibility and localization

Keep visible focus indicators, semantic headings and controls, readable contrast, reduced-motion support, scalable layouts, and touch-friendly navigation. All new user-facing strings are localized in English, Russian, and Ukrainian. Wallpaper, mascot, and expanded tradition support still need implementation and review.
