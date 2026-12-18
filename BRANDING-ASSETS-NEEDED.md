# Branding assets still needed — SnipeDesign

Working list of everything the rebrand can't finish without new art, a running app, or an
upstream-side decision.

## Done in this pass

- `assets/app-icon/` regenerated from `SNIPEdesign-icon.png`: `snipedesign.svg`,
  `snipedesign-small.svg`, `snipedesign-1024.png`, `snipedesign-macos-512.png`, `snipedesign.ico`,
  `snipedesign.icns`, nightly variants, full hicolor set under `com.snipebrowser.snipedesign`.
- `docs/brand/` Snipe files: `snipe-logo.svg`, `snipe-logo-white.svg`, `snipe-mark.{png,svg}`,
  `snipedesign-icon.png`, `snipedesign-wordmark.png`; the 8 upstream `artcraft-*` marks removed.
- `docs/brand/LICENSE-brand.txt` rewritten for the Snipe marks; `NOTICE` brand clause rewritten.
- `assets/app-icon/README.md` + `LICENSE.txt` rewritten; `ASSETS.md` rows updated for the new
  files (`cargo xtask assets` gate).
- About splash + start screen paint the raster `snipe-mark.png` instead of the code-drawn
  ArtCraft glyph (`crates/ui-egui/src/about.rs::paint_mark_in`).
- File format: writes `.snipedesign`, reads `.snipedesign` and `.designcraft`
  (`craft_designcraft_format::{EXTENSION, LEGACY_EXTENSION}`; `craft-file-formats` maps both
  extensions to `Format::DesignCraft`).
- Settings compat: `DESIGNCRAFT_CONFIG_DIR` env alias, legacy `DesignCraft`/`designcraft`
  platform dirs adopted when present, `DesignCraftData` reused by portable installs.
- All git deps resolve from `steve12345585/snipe-*` forks; `Cargo.lock` has zero storytold
  sources. snipe-libs pinned at `d46b1bf03e` (snipe-sync). `cargo check --workspace` clean
  (x86_64).

## Needs a running app (multipass)

- **UI screenshots/docs images**: `docs/images/*` still show the DesignCraft UI. Re-capture
  after a build runs.
- **Nightly icons**: `snipedesign-nightly-*` carry the stable art for now; upstream's
  deeper-field derivation (`nightly-provenance.json`, kept as history) isn't reproducible
  from raster masters.
- **macOS DMG background**: `packaging/macos/dmg/background.svg` references the new
  `snipedesign.svg` via `<image>`; re-render `background.tiff`.
- **True vector masters**: `snipedesign.svg`/`snipedesign-small.svg`/`snipe-*.svg` embed the
  raster original; replace when a vector trace exists.
- `i686` build lane not yet run.
