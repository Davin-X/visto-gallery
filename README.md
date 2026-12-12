<p align="center">
  <img src="src-tauri/icons/icon.png" width="112" alt="VistoGallery icon" />
</p>

<h1 align="center">VistoGallery</h1>

<p align="center">
  A fast, private photo and video gallery for macOS.<br/>
  Browse, edit, tag and clean up your library. Everything stays on your disk.
</p>

<p align="center">
  <a href="https://github.com/Davin-X/visto-gallery/releases/latest"><img alt="Download" src="https://img.shields.io/badge/Download-.dmg-blue?style=flat-square"></a>
  <a href="https://davin-x.github.io/visto-gallery/"><img alt="Website" src="https://img.shields.io/badge/Website-VistoGallery-orange?style=flat-square"></a>
  <a href="https://github.com/Davin-X/visto-gallery/actions/workflows/ci.yml"><img alt="CI" src="https://img.shields.io/github/actions/workflow/status/Davin-X/visto-gallery/ci.yml?branch=main&style=flat-square&label=CI"></a>
  <a href="LICENSE"><img alt="License" src="https://img.shields.io/badge/License-MIT-green?style=flat-square"></a>
  <img alt="Platform" src="https://img.shields.io/badge/macOS-13%2B-lightgrey?style=flat-square">
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/library-selected-dark.jpg">
    <img src="docs/screenshots/library-selected-light.jpg" alt="The VistoGallery library: a sidebar with sources and library totals, the All Media grid of landscape, architecture and space photos with ratings and favorite badges, and the Inspector showing the selected photo's rating, camera, lens, exposure and GPS" width="900">
  </picture>
</p>
<p align="center"><sub>Shown in your GitHub theme. Every screen in the <a href="#tour">tour</a> appears in both light and dark.</sub></p>

VistoGallery points at the folders you already have. Browsing leaves your files in place. VistoGallery keeps a local catalog on your Mac so you can browse thousands of photos and videos, organize them, and find duplicates.

## Contents

- [Features](#features)
- [Tour](#tour)
- [Install](#install)
- [Supported formats](#supported-formats)
- [Keyboard shortcuts](#keyboard-shortcuts)
- [Privacy](#privacy)
- [Build from source](#build-from-source)
- [How it works](#how-it-works)
- [Troubleshooting](#troubleshooting)
- [Contributing](#contributing)

## Features

- **Private by default.** No account, no cloud, no telemetry. Update checks are off unless you turn them on.
- **Your folders, in place.** Add folders as sources; files are read where they are. Adding a folder automatically registers its immediate subfolders as independent removable sources. Moved or renamed files keep their favorites, tags and albums.
- **Browse your way.** Grid, Details, Timeline, Filmstrip and Overview layouts, sorted by capture date, name, size or type. Timeline jumps straight to any month.
- **Find anything.** Search names, tags, camera and lens. Filter by capture date, rating, color label, camera, lens, source and type (photos, videos, RAW, animations).
- **Inspect and compare.** Open photos with a cached preview, zoom to Retina-aware 1:1 pixels, and pin a reference shot for split or A/B flip comparison. RAW files open from their embedded previews when they have one.
- **Explore on a map.** Browse geotagged photos, RAW files and videos on an offline map with clustered thumbnail markers.
- **Import from a camera card.** Copy media into date-based folders and skip duplicates.
- **Play Live Photos and videos.** Hover a Live Photo in the grid to play its motion, and control videos from macOS Now Playing.
- **Organize.** Albums, Smart Albums that update themselves, tags, favorites, ratings, color labels and hidden items.
- **Edit without fear.** Exposure, contrast, highlights, shadows, warmth, saturation, crop, rotate and flip. Edits are drafts until you save, and the original is kept so you can restore it.
- **Clean up duplicates and bursts.** Find exact copies with SHA-256 matching, detect rapid camera bursts and visually similar photos with 2D difference hashing and color profiles, or scan any folder on your Mac for duplicate files. A side-by-side compare shows what differs with smart keeper recommendations before anything moves to the Trash.
- **Clean up your Mac.** Find Xcode and developer caches (npm, pnpm, Cargo, Homebrew and more), build folders in your projects (`node_modules`, `target`, `.venv` and others) and, if you allow it, old installers in Downloads. Anything in use, tracked by Git or marked Never clean is skipped with the reason; the rest moves to the Trash so Put Back works, after a fresh check in Rust. A library folder is never touched.
- **Export in batches.** Convert to JPEG, PNG or WebP, or keep the original format, with naming patterns, resizing and metadata stripping. Batch metadata edits write XMP sidecars beside the originals.
- **A quick viewer and player for any file.** Open a photo or video from Finder, or make VistoGallery your default app, and it plays right away, like Preview or QuickTime, without adding anything to your library. Arrow keys step through the files you opened.
- **Feels like a Mac app.** Set as default viewer for photos and videos in Settings, Finder tags, Reveal in Finder, Trash with Put Back, light, dark and system themes, and accent colors.
- **Portable catalog.** Back up and restore the catalog, or point it at a library that moved to a new drive.

## Tour

<p align="center">
  <img src="docs/media/vistogallery-tour.gif" alt="A short tour of the Library, photo comparison, video player, Map, Albums, Timeline, editing, Batch, and duplicate comparison" width="720">
</p>

[Watch the MP4 tour with playback controls](https://davin-x.github.io/visto-gallery/#tour-video). The tour is assembled from native app captures.

### Albums and Smart Albums

<table>
  <tr>
    <th>Light</th>
    <th>Dark</th>
  </tr>
  <tr>
    <td><img src="docs/screenshots/albums-light.jpg" alt="Albums screen with a row of Smart Albums above a grid of regular albums (light theme)" width="440"></td>
    <td><img src="docs/screenshots/albums-dark.jpg" alt="Albums screen with a row of Smart Albums above a grid of regular albums (dark theme)" width="440"></td>
  </tr>
</table>

Smart Albums are saved filters (for example "5-star picks" or "Sunsets") that stay current as your library changes.

### Album view

<table>
  <tr>
    <th>Light</th>
    <th>Dark</th>
  </tr>
  <tr>
    <td><img src="docs/screenshots/album-view-light.jpg" alt="The Alpine Weekend album in the library grid, with the sidebar collapsed to icons (light theme)" width="440"></td>
    <td><img src="docs/screenshots/album-view-dark.jpg" alt="The Alpine Weekend album in the library grid, with the sidebar collapsed to icons (dark theme)" width="440"></td>
  </tr>
</table>

Open an album to see just its photos, with the same filters, sorting and layouts as the library. Collapse the sidebar to icons when you want more room.

### Viewer

<table>
  <tr>
    <th>Light</th>
    <th>Dark</th>
  </tr>
  <tr>
    <td><img src="docs/screenshots/viewer-light.jpg" alt="Photo viewer showing a mountain valley, with capture date, size, camera and lens above it, zoom and favorite controls below, and a filmstrip of the library (light theme)" width="440"></td>
    <td><img src="docs/screenshots/viewer-dark.jpg" alt="Photo viewer showing a mountain valley, with capture date, size, camera and lens above it, zoom and favorite controls below, and a filmstrip of the library (dark theme)" width="440"></td>
  </tr>
</table>

Zoom, pan, favorite, and hide without leaving the viewer. Press <kbd>1</kbd> for Retina-aware 1:1 pixels or <kbd>0</kbd> to return to Fit. The viewer can show a cached preview while a sharper image loads.

### Compare photos

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/viewer-compare-dark.jpg">
  <img src="docs/screenshots/viewer-compare-light.jpg" alt="Photo viewer comparing two landscape photos side by side with A and B labels" width="900">
</picture>

Press <kbd>C</kbd> to pin a reference photo and compare it with another shot. Check details with synchronized zoom and pan, or press <kbd>&#92;</kbd> to flip between A and B at full viewer width. Closing the viewer brings the inspected photo into view in the Library.

### Map and Batch

<table>
  <tr>
    <td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/map-dark.jpg"><img src="docs/screenshots/map-light.jpg" alt="Offline Map with geotagged photo clusters and a thumbnail grid" width="440"></picture></td>
    <td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/batch-dark.jpg"><img src="docs/screenshots/batch-light.jpg" alt="Batch export with a file selection, output settings, and a summary" width="440"></picture></td>
  </tr>
</table>

Use **Map** to find photos by location. Use **Batch → Export copies** to rename, resize, or convert a selection, or **Edit metadata** to write dates, text, keywords, or GPS coordinates to XMP sidecars. Photos that already have an `.xmp` from another app, such as Lightroom, are skipped and reported as failed.

### Video player

<table>
  <tr>
    <th>Light</th>
    <th>Dark</th>
  </tr>
  <tr>
    <td><img src="docs/screenshots/player-light.jpg" alt="Video player with an Earth-from-orbit clip, playback time, and a queue of five videos below (light theme)" width="440"></td>
    <td><img src="docs/screenshots/player-dark.jpg" alt="Video player with an Earth-from-orbit clip, playback time, and a queue of five videos below (dark theme)" width="440"></td>
  </tr>
</table>

Videos play in the app, including MKV and HEVC files that the system web view can't open: the bundled ffmpeg repackages them for playback without re-encoding or touching the original. Keep a video playing in the background while you browse.

### Edit

<table>
  <tr>
    <th>Light</th>
    <th>Dark</th>
  </tr>
  <tr>
    <td><img src="docs/screenshots/edit-editor-light.jpg" alt="Editor with light and color sliders, crop tools, and save draft, save copy and restore original actions (light theme)" width="440"></td>
    <td><img src="docs/screenshots/edit-editor-dark.jpg" alt="Editor with light and color sliders, crop tools, and save draft, save copy and restore original actions (dark theme)" width="440"></td>
  </tr>
</table>

Adjustments are saved as drafts, and the Edit screen lists every saved draft so you can pick up where you left off. Save a copy, or replace the file knowing the original is kept and can be restored.

### Duplicates and camera bursts

<table>
  <tr>
    <th>Light</th>
    <th>Dark</th>
  </tr>
  <tr>
    <td><img src="docs/screenshots/duplicates-compare-light.jpg" alt="Compare dialog showing a keeper and a copy side by side with a table of differing metadata (light theme)" width="440"></td>
    <td><img src="docs/screenshots/duplicates-compare-dark.jpg" alt="Compare dialog showing a keeper and a copy side by side with a table of differing metadata (dark theme)" width="440"></td>
  </tr>
</table>

Find exact duplicate copies, cluster rapid camera bursts and near-duplicates using 128-bit visual hashing, or scan arbitrary folders across your Mac. Compare shots side by side with synchronized zoom and smart keeper recommendations before moving redundant copies to the Trash. Undo puts them back, even from an external drive.

### Cleanup

<table>
  <tr>
    <th>Light</th>
    <th>Dark</th>
  </tr>
  <tr>
    <td><img src="docs/screenshots/cleanup-light.jpg" alt="Cleanup screen showing developer caches, build folders, and system junk with reclaimable space previews (light theme)" width="440"></td>
    <td><img src="docs/screenshots/cleanup-dark.jpg" alt="Cleanup screen showing developer caches, build folders, and system junk with reclaimable space previews (dark theme)" width="440"></td>
  </tr>
</table>

Reclaim disk space by scanning Xcode caches, package manager caches (npm, Yarn, Cargo, pip, Go, Homebrew), project build folders (`node_modules`, `target`, `.venv`), and old downloads. Items in use or Git-tracked are safely skipped, and deleted items move to the Trash so Put Back works.

### Timeline and Details

<table>
  <tr>
    <th>Timeline</th>
    <th>Details</th>
  </tr>
  <tr>
    <td><img src="docs/screenshots/library-timeline-dark.jpg" alt="Library timeline grouped by month, November and October 2025, with ratings and favorite badges on each photo" width="440"></td>
    <td><img src="docs/screenshots/library-list-dark.jpg" alt="Library Details view: a sortable table of names, dates, sizes and types" width="440"></td>
  </tr>
</table>

Group the library by month, or switch to a sortable table. Each view remembers where you were.

### Sources

<table>
  <tr>
    <th>Light</th>
    <th>Dark</th>
  </tr>
  <tr>
    <td><img src="docs/screenshots/sources-light.jpg" alt="Sources dialog listing library folders with item counts and sizes (light theme)" width="440"></td>
    <td><img src="docs/screenshots/sources-dark.jpg" alt="Sources dialog listing library folders with item counts and sizes (dark theme)" width="440"></td>
  </tr>
</table>

Add, rescan or remove folders. Removing a source only removes it from the catalog; your files stay on disk. If a folder moves, **Locate…** points the source at its new place and everything keeps its albums, tags and edits.

<sub>The screenshots show a demo library of openly licensed photos and videos from Wikimedia Commons, NASA and rawpixel. Credits are in [docs/screenshots/CREDITS.md](docs/screenshots/CREDITS.md).</sub>

## Install

1. Download the latest `.dmg` from [GitHub Releases](https://github.com/Davin-X/visto-gallery/releases/latest). It runs on Apple Silicon Macs (M1 or later).
2. Open it and drag **VistoGallery.app** into **Applications**.
3. Eject the disk image and open the app.

For updates, use **VistoGallery → Check for Updates**. When a newer release is available, download its DMG and replace the app in Applications. Your catalog lives separately in Application Support.

### macOS Gatekeeper (unsigned build)

VistoGallery is not notarized yet, so macOS blocks the first launch. Open the app once, then go to **System Settings → Privacy & Security** and click **Open Anyway**. Or run:

```bash
xattr -dr com.apple.quarantine /Applications/VistoGallery.app
```

Every release publishes checksums and a build provenance attestation, and a GPG signature of the `.dmg` when the release key is configured (no release so far has one). [docs/VERIFYING_RELEASES.md](docs/VERIFYING_RELEASES.md) shows how to check them.

## Supported formats

| Type | Extensions |
|---|---|
| Photos | AVIF, BMP, GIF, HEIC/HEIF, JPEG (`jpg`, `jpeg`, `jpe`, `jfif`), JPEG XL, PNG, TIFF, WebP |
| RAW | 3FR, ARI, ARW, BAY, CAP, CR2, CR3, DCR, DCS, DNG, DRF, EIP, ERF, FFF, GPR, IIQ, K25, KDC, MDC, MEF, MOS, MRW, NEF, NRW, OBM, ORF, PEF, PTX, PXN, R3D, RAF, RAW, RW2, RWL, SR2, SRF, SRW, X3F |
| Video | 3GP, 3G2, ASF, AVI, FLV, M2TS, M4V, MKV, MOV, MP4, MPEG/MPG, MTS, OGV, TS, VOB, WebM, WMV |

VistoGallery can remux or convert many videos that WebKit cannot play directly. If in-app playback is unavailable, open the file in an installed player. Animated GIF, WebP, APNG and AVIF files are detected from their contents and appear under **Animations**.

## Keyboard shortcuts

| Shortcut | Action |
|---|---|
| <kbd>⌘</kbd> <kbd>O</kbd> | Add a source folder |
| <kbd>⌘</kbd> <kbd>I</kbd> | Import files |
| <kbd>⌘</kbd> <kbd>E</kbd> | Export selection with Batch |
| <kbd>⌘</kbd> <kbd>F</kbd> | Search |
| <kbd>⌘</kbd> <kbd>A</kbd> | Select or deselect all |
| <kbd>⌘</kbd> <kbd>\\</kbd> | Toggle sidebar |
| <kbd>⌘</kbd> <kbd>⌥</kbd> <kbd>I</kbd> | Toggle inspector |
| <kbd>⌘</kbd> <kbd>↩</kbd> | Open the inspected item in the viewer |
| <kbd>←</kbd> <kbd>→</kbd> | Previous or next item in the viewer |
| <kbd>1</kbd> / <kbd>0</kbd> | View at 1:1 pixels / reset to Fit |
| <kbd>C</kbd> / <kbd>&#92;</kbd> | Pin or exit comparison / flip A and B |
| <kbd>Space</kbd> | Play or pause a video |
| <kbd>Esc</kbd> | Close the viewer, inspector or dialog |
| <kbd>⌘</kbd> <kbd>C</kbd> | Copy the photo in the viewer |
| <kbd>⌘</kbd> <kbd>⌥</kbd> <kbd>C</kbd> | Copy the path of the open photo or video |
| <kbd>⌘</kbd> <kbd>⌫</kbd> | Move a file opened from outside the library to Trash |
| <kbd>⌘</kbd> <kbd>/</kbd> | Show all shortcuts |

## Privacy

VistoGallery is local-first. It never uploads photos, metadata or usage data, and it only reads folders and files you choose in a macOS dialog or drop onto the window. The catalog lives in `~/Library/Application Support/com.vistogallery.desktop/`.

Hidden items are hidden inside the app only; the files stay where they are on disk. The only network request the app can make is the optional update check against GitHub Releases.

## Build from source

You need macOS, [Node.js](https://nodejs.org/) LTS, the [Rust toolchain](https://www.rust-lang.org/tools/install) and the Xcode Command Line Tools (`xcode-select --install`).

```bash
npm install
npm run ffmpeg:build
```

The second command compiles the `ffmpeg` and `ffprobe` binaries the app ships. They are
static, contain only the demuxers, decoders and encoders VistoGallery calls, and live in
`src-tauri/binaries/` (git-ignored). Tauri copies them into the app bundle as sidecars and
`cargo` will not build without them, so run it once after cloning. It takes a few minutes
and needs nothing beyond the Xcode Command Line Tools.

In development only, a missing sidecar falls back to a Homebrew `ffmpeg` if you have one,
which is handy while iterating on the player. Bundles never rely on that fallback.

The native app loads the frontend from the Vite dev server, so run it in one terminal:

```bash
npm run dev
```

Then start the app in a second terminal:

```bash
npm run tauri dev
```

To build a `.dmg`:

```bash
npm run tauri build
```

See [CONTRIBUTING.md](./CONTRIBUTING.md) for tests, checks and project layout.

## How it works

VistoGallery is a [Tauri 2](https://tauri.app/) app: a React and TypeScript interface on top of a Rust backend.

- **Catalog.** A SQLite database (WAL mode) stores one row per file with its path, size, dates, dimensions, EXIF and your own data (favorites, ratings, tags, albums). Schema changes are versioned migrations in `src-tauri/migrations/`.
- **Scanning.** Rescans only inspect new or changed files, judged by size and modification time. File reads run off the main async runtime, so large libraries don't stall the app.
- **Thumbnails.** Generated on demand and cached in the app's cache folder, with a size budget.
- **Safety.** The backend only accepts folders you picked or dropped, only opens files that are in the catalog, and moves deleted files to the macOS Trash so you can put them back.
- **.bak files.** When you confirm "Replace original" and a file already exists at the destination, the previous version is copied to `<name>.<ext>.bak` next to the new one before the save. These backups are never deleted automatically — when you're happy with the new render, remove the `.bak` files yourself.

## Troubleshooting

- **macOS blocks the app.** See [Gatekeeper](#macos-gatekeeper-unsigned-build).
- **`npm run tauri dev` shows a blank window.** Start `npm run dev` first; the app loads its interface from `http://localhost:5173`.
- **`npm run tauri dev` fails to compile.** Install Rust and the Xcode Command Line Tools, then try again.
- **`npm install` fails.** Use a current Node.js LTS. If it still fails, delete `node_modules` and reinstall.
- **Still stuck?** Open an [issue](https://github.com/Davin-X/visto-gallery/issues) or start a [discussion](https://github.com/Davin-X/visto-gallery/discussions). [SUPPORT.md](./SUPPORT.md) says what to include and what to expect.

## Contributing

Contributions are welcome. See [CONTRIBUTING.md](./CONTRIBUTING.md) for setup, checks and pull request guidelines, [SECURITY.md](./SECURITY.md) to report a vulnerability privately, and [SUPPORT.md](./SUPPORT.md) for questions and bug reports. [ACCESSIBILITY.md](./ACCESSIBILITY.md) describes keyboard and screen reader support and how to report a barrier.

## More Mac apps by me

| | App | What it does |
|:-:|---|---|
| <a href="https://davin-x.github.io/project-purge/"><img src="https://davin-x.github.io/project-purge/icon.svg" width="40" alt=""></a> | [**Project Purge**](https://davin-x.github.io/project-purge/) | See what's eating your developer disk, and clean it safely |
| <a href="https://davin-x.github.io/dockmission/"><img src="https://davin-x.github.io/icons/dockmission.png" width="40" alt=""></a> | [**Dockmission**](https://davin-x.github.io/dockmission/) | Window switcher where every window keeps its seat |
| <a href="https://davin-x.github.io/mergefolders/"><img src="https://davin-x.github.io/icons/mergefolders.png" width="40" alt=""></a> | [**Merge Folders**](https://davin-x.github.io/mergefolders/) | Merge folders from Finder or Terminal without overwriting files |
| <a href="https://github.com/Davin-X/nymbra"><img src="https://davin-x.github.io/icons/nymbra.png" width="40" alt=""></a> | [**Nymbra**](https://github.com/Davin-X/nymbra) | A native terminal emulator written from scratch |

All of them: [davin-x.github.io](https://davin-x.github.io/)

## License

[MIT](./LICENSE)
