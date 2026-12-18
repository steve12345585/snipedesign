# SnipeDesign app icon

**The Snipe "SDe" monogram tile**: the letters "SDe" in bold green above a spiral motif, on a
light rounded-square tile. This is interim raster artwork from the Snipe brand pass
(`SNIPEdesign-icon.png`); the SVG masters are vector-traced from the raster masters.

## Geometry

The masters are square tiles. Windows and Linux use the full tile. The macOS icons (`.icns`,
`snipedesign-macos-512.png`) sit on Apple's grid: the art at ~83% of a transparent canvas.

## Provenance

Original artwork made for the Snipe fork by the project owner, supplied as raster masters
(`SNIPEdesign-icon.png`, `SNIPESdesign-WORD.png` in the brand export). `snipedesign.svg` and
`snipedesign-small.svg` embed the raster PNG (`<image>`), which resvg renders for packaging.

## Files

| File | Use |
|---|---|
| `snipedesign.svg` | Canonical artwork (raster-embedded) |
| `snipedesign-small.svg` | 256 px raster-embedded; also `hicolor/scalable` |
| `snipedesign-1024.png` | 1024 px render of the full tile |
| `snipedesign-macos-512.png` | Runtime Dock icon on macOS (embedded by `apps/snipedesign`) |
| `snipedesign.icns` | macOS bundle icon (`CFBundleIconFile`) |
| `snipedesign.ico` | Windows exe icon, 16–256 px (embedded by `apps/snipedesign/build.rs`) |
| `snipedesign-nightly.png`, `-1024.png`, `.ico`, `.icns` | Launcher Nightly icons (same art as stable for now) |
| `hicolor/<size>/apps/com.snipebrowser.snipedesign.png` | Linux icon theme, 16–512 px; the 128 px one is also the runtime window icon |
| `hicolor/scalable/apps/com.snipebrowser.snipedesign.svg` | Linux scalable icon |
| `LICENSE.txt` | MIT OR Apache-2.0 |

The app ID is `com.snipebrowser.snipedesign`. It's used for the hicolor icon names, the Wayland
app ID and `packaging/linux/com.snipebrowser.snipedesign.desktop`.

## Regenerate

The masters come from the Snipe brand export (`F:\craftapps\logo-assets-export\Craft\`):
`scripts/snipedesign_icons.py` in the craftapps workspace rewrites every file here. Upstream's
`packaging/icons.sh` (resvg + iconutil + `cargo xtask ico`) still works when true vector masters
exist.

## Nightly channel

`snipedesign-nightly.png`, `-1024.png`, `.ico` and `.icns` are the Launcher Nightly's icons. They
currently carry the same art as stable — upstream's deeper-field derivation
(`nightly-provenance.json`, kept as a historical record of the old art) is not reproducible
from the raster masters. `build.rs` embeds `snipedesign-nightly.ico` into a nightly
`snipedesign.exe`, and the nightly bundle uses `snipedesign-nightly.icns`.
