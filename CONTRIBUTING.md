# Contributing to VistoGallery

Thanks for helping. VistoGallery is a local-first macOS photo and video gallery built with Tauri 2: a React + TypeScript + Vite frontend on a Rust + SQLite backend. Changes land through pull requests against `main`.

## Setup

You need macOS 13 or newer, Node.js 22.22 or newer (see `engines` in `package.json`), the [Rust toolchain](https://www.rust-lang.org/tools/install) and the Xcode Command Line Tools (`xcode-select --install`).

Fork the repository on GitHub, then clone your fork:

```bash
git clone https://github.com/<your-username>/visto-gallery.git
cd visto-gallery
npm install
npm run ffmpeg:build
```

`npm run ffmpeg:build` compiles the `ffmpeg` and `ffprobe` sidecars into `src-tauri/binaries/`
(git-ignored, a couple of minutes). The backend needs them for lossless video remuxing and for
video posters, and `cargo build` refuses to run without them because `tauri.conf.json` lists them
as `externalBin`. Pass `VISTO_FFMPEG_FORCE=1` to rebuild after changing `scripts/build-ffmpeg.sh`.

`npm install` also points Git at the tracked hooks in `.githooks/`, which strip AI-assistant `Co-authored-by` trailers from commit messages so they don't show up as repository contributors. Re-run it with `sh scripts/setup-hooks.sh`.

## Running the app

`npm run tauri dev` does not start the frontend for you; it expects the Vite dev server on `http://localhost:5173`. Use two terminals.

Terminal 1, the frontend:

```bash
npm run dev
```

Terminal 2, the native app:

```bash
npm run tauri dev
```

Frontend edits reload instantly. Rust edits rebuild and relaunch the app.

To try the interface without the Rust backend, open `http://localhost:5173/harness.html` while `npm run dev` is running. The harness uses fixture data, so anything that needs the backend (scanning, thumbnails, editing) won't work there.

> **Back up your catalog before testing a migration.** A dev build shares the installed app’s catalog. Quit every copy and back up the full Application Support folder before testing a branch with new migrations. Use the browser harness for fixture-only frontend work. See [Catalog, backups and recovery](./docs/CATALOG.md).

To build a standalone app bundle for local testing, run `npm run tauri build -- --bundles app`. Tauri writes the app under the release target’s `bundle/macos/` directory.

### Running on Windows

Windows is experimental and for testing only. CI compiles the backend and builds an unsigned installer there; it does not run the tests.

To try the app without building it, open the pull request's CI run on GitHub, download the `windows-installer` artifact (kept for 3 days) and install it in Windows Sandbox or a virtual machine.

Smart App Control blocks local builds with "An Application Control policy has blocked this file", because Rust runs new unsigned programs as it compiles. Use the CI installer in that case. To build locally, install the tools in PowerShell as Administrator, then restart:

```powershell
winget install -e --id Git.Git
winget install -e --id OpenJS.NodeJS.LTS
winget install -e --id Rustlang.Rustup
winget install -e --id Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

Clone your fork, then run `npm.cmd ci --ignore-scripts` in it. The flag skips the Git hook setup, which needs `sh`; run `sh scripts/setup-hooks.sh` in Git Bash before you commit. Instead of `npm run ffmpeg:build`, which is for macOS, run `npm.cmd run ffmpeg:windows` before you build. It downloads a pinned LGPL build of FFmpeg (about 80 MB, x64), checks its SHA-256, and puts `ffmpeg`, `ffprobe` and their DLLs in `src-tauri/binaries/` (git-ignored). `cargo build` refuses to run without them. To update FFmpeg, change the tag, name and checksum in `scripts/fetch-ffmpeg-windows.mjs`.

Start the app from two terminals, as above:

```powershell
npm.cmd run dev -- --host localhost
```

```powershell
npx.cmd tauri dev
```

To build the app without an installer, run `npx.cmd tauri build --no-bundle`, then open `src-tauri\target\release\visto-gallery.exe`. For an installer, run `npx.cmd tauri build --bundles nsis`; installing it registers VistoGallery for photo and video files.

> **Test with copied photos only.** Folder paths are not fully handled on Windows yet, so features such as duplicate detection could pick the wrong files. Undo after a delete does not work, and some HEIC and RAW photos may not show.

## Checks

CI runs all of these on every pull request. Run them before you push.

Frontend:

```bash
npm run typecheck
npm run lint
npm test
npm run build
```

Backend:

```bash
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
```

CI also runs `cargo audit` on `src-tauri/Cargo.lock` and `npm audit --omit=dev --audit-level=high`.

### Real-media scan benchmark

```bash
cargo test --manifest-path src-tauri/Cargo.toml --release real_library_scan_benchmark -- --ignored --nocapture
```

The benchmark uses the checked-in screenshot JPEGs by default. Set `VISTOGALLERY_PERF_ROOT` to a fixture directory to measure a different media mix. It times the backend folder walk, file inspection, and SQLite writes for an empty catalog, an unchanged scan, and a forced rescan. It also measures uncached 256 px thumbnail generation and reports how many files produced a thumbnail.

Each run starts with a temporary catalog and thumbnail cache. The fixture files are read-only, and the OS file cache is left intact. The timings exclude frontend and IPC overhead.

## Project layout

### Frontend (`src/`)

| Path | What lives there |
|---|---|
| `src/app/` | App shell, navigation, dialogs, native menu and keyboard wiring |
| `src/screens/` | One component per screen (Library, Albums, Viewer, Edit, Duplicates, Batch, Hidden, Video) |
| `src/design/components/` | Shared UI components and icons |
| `src/design/styles/` | Design tokens (`global.css`) and shared styles |
| `src/engine/stores/` | App state (Zustand) |
| `src/engine/commands/tauri.ts` | Typed wrappers for every backend command |
| `src/engine/types/` | TypeScript types that mirror the Rust IPC structs |
| `src/engine/utils/` | Pure helpers (folder watching, Finder tags, dates, media types) |

### Backend (`src-tauri/`)

| Path | What lives there |
|---|---|
| `src/lib.rs` | App setup, shared state, the command list |
| `src/commands/mod.rs` | IPC structs, shared helpers, supported extensions, path checks |
| `src/commands/access.rs` | Which paths the app may import (picked in a dialog, dropped, or already a source) |
| `src/commands/library.rs` | Scanning, importing, paging and filtering the library, thumbnails, folder watching |
| `src/commands/scan_jobs.rs` | Per-scan cancellation and per-folder scan locks |
| `src/commands/media.rs` | Trash, open and reveal, EXIF, rendering edits |
| `src/commands/*.rs` | Albums, Smart Albums, duplicates, batch export, backups, root mapping, settings, update checks |
| `src/media_*.rs` | Header-only readers: dimensions, animation detection, content signatures |
| `src/db/mod.rs` | Opening the catalog, migrations, one-time backfills |
| `migrations/` | Versioned SQL migrations |
| `vendor/wry/` | A patched `wry` for macOS 27 (see `vendor/wry/VISTO-PATCH.md`) |

## Backend conventions

- **Never edit a migration that has shipped.** Add a new numbered file in `src-tauri/migrations/` instead. Released catalogs record which migrations ran, and an edited or missing one stops the app from starting.
- **Keep blocking work off the async runtime.** Filesystem walks, file reads and image decoding go in `tokio::task::spawn_blocking`.
- **Treat the webview as untrusted.** Commands take catalog ids rather than file paths where they can. When a path must come from the frontend, check it with the helpers in `access.rs` or `validate_path_under_registered_roots`. Let the backend open save dialogs itself rather than accepting a destination path.
- **IPC structs use `#[serde(rename_all = "camelCase")]`** and must match `src/engine/types/`.
- **Every new command** needs an entry in `generate_handler!` in `lib.rs` and a wrapper in `src/engine/commands/tauri.ts`.

## Pull requests

- Branch from `main` and name the branch for the work. Use a descriptive prefix
  such as `feat/`, `fix/`, `docs/`, `refactor/`, `perf/`, `test/`, `ci/`, or
  `chore/` followed by a short kebab-case description (for example
  `fix/viewer-image-fit`). Keep tool, assistant, and agent names out of branch
  names.
- Use [Conventional Commits](https://www.conventionalcommits.org/): `feat:`, `fix:`, `perf:`, `refactor:`, `docs:`, `test:`, `ci:`, `chore:`.
- Keep each commit to one change, and explain why in the body.
- Add or update tests for behavior changes.
- Add a line under **Unreleased** in [CHANGELOG.md](./CHANGELOG.md) for anything a user would notice.
- Include before and after screenshots for UI changes, in light and dark mode.
- For changes to native behavior (Trash, Finder tags, file dialogs, drag and drop), work through the relevant rows of [docs/MAC_NATIVE_VALIDATION.md](./docs/MAC_NATIVE_VALIDATION.md).
- Merge with a merge commit (`gh pr merge <n> --merge --delete-branch`), not a squash: `main` keeps one commit per PR and the branch it came from.

### Checklist

- [ ] All checks in [Checks](#checks) pass
- [ ] New UI uses the design tokens in `src/design/styles/global.css` and works in light and dark mode
- [ ] New icons use the shared `Svg` component in `src/design/components/icons.tsx` (24×24 viewBox, `currentColor`)
- [ ] CHANGELOG updated for user-visible changes
- [ ] Linked to the related issue, if there is one

## Updating README screenshots

README screenshots live in `docs/screenshots/` as `<screen>-light.jpg` and `<screen>-dark.jpg`, captured at 1600 px wide from a demo library with no personal files. The README shows each pair with a `<picture>` element, so GitHub picks the one that matches the reader's theme.

`npm run screenshots` captures every screen in both themes from the running app (it needs Screen Recording and Accessibility permission for your terminal). Capture from a demo library, never your own photos: point the app at a separate catalog by launching it with another home directory, then run the script with the same one.

```bash
open -n -a VistoGallery --env HOME=/Users/Shared/.visto-showcase-home --env CFFIXED_USER_HOME=/Users/Shared/.visto-showcase-home
HOME=/Users/Shared/.visto-showcase-home npm run screenshots          # every screen
HOME=/Users/Shared/.visto-showcase-home npm run screenshots -- --only viewer,player
```

Only use media you may redistribute (public domain, CC0, CC BY, CC BY-SA), and list anything that needs credit in `docs/screenshots/CREDITS.md`.

## Code of conduct

Please follow the [Code of Conduct](./CODE_OF_CONDUCT.md). A conduct problem is reported privately to the maintainer, as that file describes; please do not open a public issue about one.

## Maintainers: issue labels

Dependabot pull requests expect the labels `dependencies`, `npm` and `rust` to exist. Label small, well-scoped tasks `good first issue` or `help wanted` to invite new contributors.

## Questions

Open a [discussion](https://github.com/Davin-X/visto-gallery/discussions) or an issue. [SUPPORT.md](./SUPPORT.md) says where each kind of report belongs and what to include.
