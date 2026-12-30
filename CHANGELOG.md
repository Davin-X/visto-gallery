# Changelog

All notable changes to VistoGallery are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added
- **Windows:** the installer now includes FFmpeg, so videos the built-in player can't open can be repackaged or converted, and get a preview in the grid.

### Fixed
- The **View** button in the selection bar is readable again in dark mode.
- **Windows:** video and folder access errors no longer mention macOS.
- **Windows:** MKV videos play in the viewer when the built-in player can decode them.
- **Windows:** videos show a preview in the grid instead of a solid colour.
- **Windows:** wording now says Recycle Bin and File Explorer, and counts and scrollbars match the rest of the app.
- Windows experimental builds now start with platform-supported native menus and can maximize or restore the window from the View menu and top bar without hiding the menu bar.
- Windows builds no longer reserve space for the macOS traffic lights in the top bar; macOS is unchanged.
- Saved window frames are now clamped to the available display area so fullscreen-sized frames cannot hide the title bar on relaunch.
- On Windows, the window no longer resizes itself after being maximized, no longer grows at each launch, and opens no larger than the screen.
- On Windows, exporting photos and reverting edits no longer fail with "Access is denied".
- On Windows, **Window > Zoom** restores a maximized window instead of only maximizing it.
- On Windows, folders, sources, search and clean up work with Windows paths and whole drives, and files open in their default app or in File Explorer.
- On Windows, Undo and Restore bring files back from the Recycle Bin, Hidden unlocks with Windows Hello, and updates offer the Windows installer.
- The Slideshow button in the compact Library toolbar is readable in the dark theme.

## [0.10.0] - 2026-12-25

### Added
- Opening a photo or video from Finder offers **View all in folder** (also on right-click and ⇧⌘O) without adding the folder to the library.
- **Search what is in photos** (Settings, off by default): finds text and subjects, recognised on this Mac.
- Smart albums: AND / OR / NOT rules for source, size and video length.
- Batch: preview output size, metadata changes and failures before exporting.
- Editing: saved versions of an edit, and side-by-side before/after with shared zoom.
- Clean up: why a copy is kept, a review of every file before it moves to the Trash, and a **Recently trashed** list with Restore.
- Sources: no-access state, last scan time and full paths.

### Changed
- Albums: one **…** button per card and row holds every album action (also on right-click), replacing the rows of buttons.
- Clean up: **Recently trashed** sits under the page heading as a card instead of above the page.
- Sidebar has Browse, Tools and Sources headings; ticking an item also shows it in the inspector; larger text, targets and controls in Settings and Albums.
- A search or filter with no matches says **No results** instead of "Your library is empty".
- Map: the map now fills the window, with photos in a strip underneath grouped by place, larger photo markers, less Antarctica in the world view, a preview you can close, clearer land and sea, and a slimmer zoom toolbar.

## [0.9.0] - 2026-12-12

### Changed
- **Check for updates automatically** is now on by default, including for existing installs. Once a day (retried hourly if it fails) the app asks GitHub for the latest release, and a new one shows an **Update** badge in the sidebar instead of a popup. No library data is sent, and nothing downloads or installs by itself. If you had turned it off, turn it off again in Settings → Privacy.

### Removed
- The **Mac storage** cleanup (developer caches, build folders and old installers). **Clean up** now opens Duplicates. For developer disk space, use [Project Purge](https://davin-x.github.io/project-purge/). Anything already moved to the Trash stays there.

## [0.8.0] - 2026-12-12

### Added
- **Map:** sharper offline coastlines (Natural Earth 1:50m), country and city labels, place names beside the photo list ("Lisbon, Portugal"), clearer land and coast colors, and flick-to-coast panning with eased zoom (both skipped under Reduce Motion).
- **Copy path** and, for photos, **Copy image** in the right-click menu.
- **Photo** and **Go** menus in the menu bar: favorite, rate, rotate, hide and move to Trash for the open photo or the Library selection, plus Back and Forward.
- **Help → Ask a Question…** and **Report a Problem…** open the project’s GitHub pages in the browser. Nothing about you or your library is sent.
- A calmer sidebar: **Sources** is now a row in the list with its folder count, and the library stats are one button at the bottom that opens the full numbers.
- The inspector also opens in the viewer, so you can see and change tags, rating and color label while looking at a photo.
- In the viewer and video player: ⌘C copies the photo, ⌥⌘C copies the path, and ⌘⌫ moves a file opened from outside the library to Trash.

### Fixed
- On macOS 27 the app no longer goes blank on launch or crashes on large previews after the Tauri 2.13 update (the WebKit workaround applies to the new wry again).
- Undo from Trash no longer gives a trashed photo's tags, albums or saved original to a different file that now has the same name and size.
- Files opened from outside the library now show thumbnails, and RAW or other formats the viewer can’t decode show a preview.
- **Select all** in the Library and Hidden views now selects every matching item, not just the first 250 loaded, and Batch export and metadata editing receive all of them. The button shows how many items it will select.
- After **Select all**, Favorite, Rating and Hide now change every selected item; items the grid had not loaded yet were skipped without a message. Large selections are also saved in one step instead of one item at a time.
- **View → Zoom In** and **Zoom Out** now use the same steps as the viewer's zoom buttons and keys.
- The sidebar, back and forward buttons in the top bar now have their icons centered, and in narrow windows the bottom of the sidebar is no longer cut off.
- Selection checkboxes on tiles now name their file for VoiceOver (“Select IMG_0042.jpg”) instead of repeating “Add to selection”.
- In Batch, **View all files** and the file names under it are readable in the dark theme; they were dark text on a dark background.
- The Map's sea stays blue whatever accent color is chosen; with an orange or green accent it looked like land.
- The video seek bar speaks the playback position as time (“1:05 of 3:20”) instead of a raw number of seconds.
- The video player's controls sit on one line when there is room, the time is no longer shown twice, and the **Keys** button (also in the photo viewer) is now **Shortcuts** with a keyboard icon.
- MKV, WebM and other videos QuickLook can't open no longer get a black or blank thumbnail when their first moments are empty. Existing video thumbnails are redrawn once.
- Animated GIFs that open on a black frame no longer show as black tiles: the thumbnail uses the brightest of the opening frames. Existing GIF thumbnails are redrawn once.
- **Undo** after moving duplicates or burst shots to Trash now brings back their albums, tags, ratings and edit history, not just the file. Saved edit originals are kept for 30 days after a file goes to Trash.
- Clicking **Replace original** again, or **Restore original**, while a replace is still saving no longer risks overwriting the saved original with half-edited bytes.
- Settings → Catalog backup now says that originals saved by Replace original are not in the backup.
- The details panel labels the containing folder **Folder** instead of “Location”, which was easy to mistake for GPS, and the full modified date shows on hover when it is cut off.
- Burst cleanup now shows the right group count and offers Undo; it used to count only exact duplicates.
- The viewer no longer blows small photos up to fill the screen: Fit stops at 1:1. The zoom value now counts real pixels, so 100% means 1:1 and a large photo fitted to the window shows how far it is scaled down.
- The Trash notice says how much was moved rather than “reclaimed”: the space is freed only when the Trash is emptied.
- While the Map loads, its title shows in place instead of a bare “Loading map…” line in the corner.
- Comparing any files for duplicates now works when the library folder is a symlink, for example to an external drive, instead of saying “Only folders can be compared”.
- Files opened from outside the library now have a right-click menu: Open in default app, Show in Finder, Copy path, Copy image and Move to Trash.
- Map place names no longer hide under photo markers or get cut off at the edge of the map.
- The viewer's bottom bar no longer loses buttons in medium-sized windows; its text labels hide when there is no room. The player's timeline moves to its own row in narrow windows, so it stays usable with extra audio or subtitle tracks.
- Player keys keep working after you click the timeline, Space presses the focused button, and ⌘ shortcuts such as ⌘M no longer trigger player actions.
- ← and → in the player skip 10 seconds, the same as the buttons. Player tooltips show their shortcuts.
- The viewer counts all matching photos (“5 of 460”) instead of “250+”, and the Fit button switches between Fit and Fill; 1:1 has its own button.
- The inspector shows tags right under the rating, keeps file details and file actions in one section, and has one button to open the photo.
- The menu bar has a **File** menu again. About, Check for Updates, Settings and Quit are in the **VistoGallery** menu, and items that do nothing on the current screen are dimmed.
- Clearer icons for auto-advance, date and Open in default app in the viewer and player.
- The sidebar button is at the left of the top bar, above the sidebar. The viewer shows one back arrow instead of two.
- The sidebar keeps the section you came from highlighted while a photo or video is open, and library totals wrap instead of being cut off.
- Favorite, rating, color label and tags now work for photos opened from the Map that the Library has not loaded yet.
- The timeline's **Jump to month** button stays on one line instead of breaking onto three.
- Right-click menus use one style of capitals, and **Copy tags to Finder** appears only when there are tags to copy.

## [0.7.4] - 2026-12-06

### Added
- **Remove location** in Batch export leaves GPS out of exported photos and keeps capture date, camera and titles. In **Keep source** only JPEG copies can be rewritten; videos, RAW files and photos whose location can’t be removed are reported as not exported.
- **Videos on the map**: MP4, MOV, M4V and 3GP files that carry GPS now appear on the Map and open in the player. Existing libraries are filled in once, in the background. Phone videos usually carry a location; most camera footage does not.
- The photo details panel shows aperture and focal length.
- **Edit presets**: save the current light and color adjustments under a name and apply them to other photos. Crop, rotation and flip stay with each photo.
- **Presets in Batch export**: apply a saved preset to every photo you export. Originals are not changed.

### Fixed
- The viewer no longer flashes dark when a photo finishes loading, and RAW files keep their thumbnail on screen while the preview loads.
- The **Unlock** button on the locked Hidden screen sits higher, where it is easier to reach.
- Batch export carries **Edit metadata** changes (capture date, title, keywords and GPS) in an `.xmp` sidecar beside each export, unless **Strip metadata** is on. Existing sidecars are never overwritten.
- Batch export no longer leaves a location you cleared or changed with **Edit metadata** inside the exported file. **Keep source** rewrites only the copy of a JPEG; other files that may still hold the old location are reported as not exported. Re-encoded exports also drop the leftover data of the old EXIF thumbnail.
- Batch export keeps photos upright when it re-encodes ones that store their rotation in EXIF.
- Batch export keeps capture date, camera and GPS (EXIF) and the color profile when it re-encodes JPEG, PNG, WebP or HEIC photos, and **Strip metadata** now also removes them from HEIC photos exported as JPEG or PNG.
- The Library no longer stays on **Refreshing…** when two loads overlap, such as right after opening the app.
- The right-click menu closes when you scroll outside it or switch to another app, instead of staying over thumbnails that have moved.
- Videos remuxed with ffmpeg that carry GPS appear on the Map.
- A location you cleared with **Edit metadata** stays cleared after a rescan or import, instead of coming back from the file. Another app's `.xmp` sidecar without GPS changes nothing. For videos, this applies to locations cleared from now on, so a video you only titled or tagged in 0.7.x keeps the location in its file. Editing the title or tags of one file in a Live Photo or RAW+JPEG pair from now on does not clear the other’s location; a sidecar that 0.7.x wrote for such a pair without GPS still counts as cleared for the photos.
- Deleting, hiding or removing the photo open in the viewer now moves to the next one (or the previous one at the end) instead of jumping back to the first.

## [0.7.3] - 2026-12-04

### Fixed
- **A source that looks empty no longer loses its organizing.** If a drive was left behind as an empty `/Volumes` folder after an unclean eject, a rescan removed that source's tags, albums, ratings and saved edit originals. A scan that finds no files now leaves the catalog alone.
- **The Hidden lock covers more requests.** While Hidden is locked, the app no longer returns hidden items to library filter or item lookups.

## [0.7.2] - 2026-12-02

### Changed
- Opening a photo or video from Finder that is not in one of your sources now just plays it, like Preview, without adding it to the library. Favorites, edits, hiding and the context menu are hidden for these files; use **Add folder** to bring the folder in. Files already in a source open as before.

### Fixed
- **No more duplicate blank tiles on exFAT, FAT and network drives**: the macOS `._` metadata files Finder writes beside every file were cataloged as photos, so a library could show twice its real size. They are skipped now, and existing ones are removed from the catalog when the app starts.
- Scans no longer walk into the Apple Photos library and other macOS packages, `~/Library`, Windows recycle bins, System Volume Information or Synology `@eaDir` thumbnails. A folder of your own named Library is still scanned.
- Importing a camera card no longer copies photos deleted on the card (`.Trashes`) or `._` files.
- **Rescan sources** and **Rebuild** only scan your sources, so a single file opened from Finder no longer comes back as a `~/Library` source.
- The keyboard shortcut list now shows what `0` (Fit) and `1` (1:1 pixels) do in the viewer, and includes `C`, `\` and `B`.
- The release verification guide no longer says every release has a GPG signature.
- The update dialog shows only what's new in the release, not the download and verification instructions with raw HTML tags.

## [0.7.1] - 2026-11-30

### Fixed
- **Batch metadata no longer replaces other apps' XMP sidecars**: editing metadata used to overwrite an existing `.xmp` file and drop Lightroom, Camera Raw and other data. Those sidecars are now left untouched and the item is reported as failed.
- A RAW and JPEG that share one `.xmp` file keep each other's title, keywords, date and location when edited, and dates before 1970 are read back from sidecars.
- Batch metadata lists every file it skipped, and a sidecar with an unreadable date no longer stops the whole batch.

## [0.7.0] - 2026-11-30

### Added
- Show the playing video's thumbnail in macOS Now Playing.
- Allow seeking through the progress bar in macOS Now Playing.
- Timeline now lets you jump directly to any catalog month, with a pinned year bar, a compact year-and-month picker, cover previews for every month by default and photos loaded as you browse.
- **Fast RAW embedded previews**: grid thumbnails and screen-size viewer previews extract embedded JPEGs from DNG, CR2, CR3, NEF, ARW, ORF, PEF, RW2, SRW, and RAF files before falling back to macOS ImageIO.
- **Batch metadata editing**: edit capture date, title, keywords, and GPS location across selected items in **Batch → Edit metadata**, written to `.xmp` sidecar files so originals are never modified.
- **Map view**: browse geotagged photos and RAW files on a built-in offline map, group nearby photos into thumbnail markers, and open a photo in the viewer or show it in Finder.
- **Live Photos**: pair each HEIC with its sibling MOV and play the motion while hovering its tile in the library grid.
- **Import from a camera card**: copy a card's media into date-based folders, skipping duplicates, via Library → Add folder → Import from camera card.
- **RAW + JPEG pair guard**: near-duplicate and camera burst scans now protect companion RAW + JPEG/HEIC pairs (matching stem, capture time, camera) from being flagged as duplicates or pruned in burst selection, honoring the `pair_raw_jpeg` preference.
- **Visual similarity and camera burst detection**: Duplicates screen now detects near-duplicates across folders and rapid camera bursts using persistent 128-bit 2D difference hashing (dHash) and RGB color profiling; multi-core parallel fingerprinting with persistent SQLite cache; manual scan trigger with live progress reporting and true capture-time extraction.
- **Split sources on folder add**: adding or pasting a folder path in Sources adds its immediate subfolders as independent sources, so any subfolder can be removed without dropping the rest; subfolders already registered are skipped, and loose top-level media files are reported in the notice (PR #329).
- **GitHub Pages landing page**: interactive product showcase in `docs/` with dark/light screenshot switching, feature tour, sitemap, and responsive navigation.

### Fixed
- Fix camera-card imports to require a destination choice, work on exFAT cards, preserve colliding files, report unreadable directories, and index copied photos before completion; save ratings, favorites, and color labels for timeline items.
- Keep burst scan results and the Bursts tab selected when returning from an opened photo.
- Keep Any file type folder controls and scan actions aligned in the Clean up header.
- Viewer now clearly indicates whether a RAW (or fallback) photo is showing a screen-size `RAW preview`, `Rendering full RAW…`, or `Full render`, and the bottom filmstrip can be collapsed/expanded via the toolbar button or `B`.
- Viewer now supports side-by-side (`C`) and A/B flip (`\`) shot comparison with synchronized zoom and pan, and returning to the Library scrolls the last-viewed item into view if it was navigated off-screen.
- Viewer now supports Retina-aware `1:1` physical pixel zoom (`1` key or `1:1` button, `0` resets to Fit), shows the cached preview immediately while full-resolution photos load, and prefetches adjacent items with cancellation during rapid navigation.
- Regular grid tiles now use cached video posters (falling back to inline video frames when playable or a clear placeholder otherwise), separate the passive `Video` badge from the hover/focus play button, soften tile captions and gradients, and distinguish inspected tiles from selected tiles.
- Re-opening a paused video from the Library now resumes playback instead of staying paused.
- Set default panel widths to `215px` (sidebar) and `280px` (inspector), added an Inspector width slider and `Open on launch` radio buttons in Settings → General, and aligned Settings radio groups and Advanced action buttons.
- Moved Library search beside the source and import controls, with a full-width search field in narrow panes.
- Paused videos stay paused when the Mac wakes from sleep.
- Fixed the `RAW` badge on library thumbnails so it no longer renders a double orange-on-orange pill, and tightened Inspector action buttons (icon-only top bar + single-line `File` rows).
- Middle-truncated the selected folder name in the Clean up → Duplicates folder picker so long, similar folder names stay distinguishable.
- Library controls compact to the available pane width and keep Filters visible alongside scrolling media types.
- Simplified the scan headers and ready states across all three Duplicates modes.
- Simplified selection controls in Library and albums and made Move to Trash explicit. Long album titles can wrap without clipping the item count.
- Made Settings easier to scan with a narrower content column, tighter spacing, and consistent sliders and menus.
- Aligned Settings controls and section widths across all five tabs, with stacked rows when the settings pane is narrow.
- Simplified screen headers to keep titles, useful context, and controls in view.
- Clarified the Manage sources dialog, added a scroll cue to long folder lists, and separated bulk removal from everyday actions in Library settings.
- Batch metadata preserves existing keywords when Replace is empty. Choose **Clear all keywords** to remove them across the selected files.
- **Gallery navigation and previews**: compact Library view options, collapsible sidebar statistics, keyboard-accessible previews and popup dismissal, and on-demand video queue posters.
- **Review and recovery**: inspect every batch file, pan duplicate comparisons with the keyboard, retry unavailable editor previews or storage usage, and see Finder and cleanup failures.
- **Open failures are reported**: opening a video in another player or opening the Batch export folder now shows an error when macOS cannot open it, instead of doing nothing.
- **Open folder never launches an app**: the Batch export "open folder" action refuses app, installer and other bundles, which macOS treats as folders but would launch or install.
- **Finder tags only touch catalog files**: copying tags to Finder now refuses any file that is not in the library, and the unused raw tag read/write commands are gone.
- **Catalog capture date fallback from filenames**: media items stripped of EXIF timestamps (e.g. edited or batch-exported photos) now automatically extract capture dates from filename patterns (`YYYY-MM-DD[_ -]HH-MM-SS`, `YYYYMMDD_HHMMSS`, and `YYYY-MM-DD`), preventing fallback to filesystem modification time in library sorting and card subtitles.
- **Finder open focus**: opening files from Finder when VistoGallery is already running now brings the main window forward and unminimizes it.
- **Library stats robustness**: sidebar counters safely tolerate partial or loading stats without crashing.
- **Gallery tile double-click**: double-clicking a thumbnail opens the viewer reliably even when nested tile elements establish their own stacking contexts.
- **App signature is valid**: the app bundle is now sealed with an ad-hoc signature, so macOS no longer finds an invalid signature. It is still not notarized, so macOS still blocks the first launch until you allow it.

### Changed
- Sort Sources by name, item count, or size, and clarify path actions.
- Updated the embedded webview to Wry 0.57.4 and kept the macOS 27 workaround for loading app assets and previews.

## [0.6.0] - 2026-11-21

### Added
- **Any-file duplicate scan**: Duplicates screen has an **Any file type** mode next to **Photos & videos**. Pick any folder on the Mac (not just library sources) — sidecars, PDFs, project files, archives are compared; results show folder-relative paths; files move to Trash by scan id; large folders report limits hit (200k files walked, 12k candidates, 40 GB hashed).
- **Per-folder duplicate scope**: scan one library folder instead of the whole catalog; Folder picker in header lists sources; changing folder clears previous results.
- **Default apps in Settings**: Settings → General → Default apps lets Finder open photos (JPEG, PNG, HEIC) or videos (MP4, MOV) in VistoGallery. Groups kept short; types already handled skip the dialog; "All formats…" for others (GIF, WebP, TIFF, MKV).
- **Open media from Finder**: double-click or Open With → VistoGallery opens the file in viewer/player; only that file is imported; non-library folders offer "Add folder"; formats match library acceptance.
- **Cleanup screen for system/dev junk**: new **Cleanup** sidebar row scans Xcode (DerivedData, device support, Archives), dev caches (npm, Yarn, Cargo, Go, pip, Gradle, Homebrew), project build folders (`node_modules`, `target`, `.next`, `.venv`, `Pods`, `.build`), and old installers in Downloads. Categories scan in parallel; sizes in allocated bytes; rows tagged **Regenerates** / **Needs rebuild**; skipped with reason (tool running, Git-tracked, private key, **Never clean**); everything to Trash (Put Back works); free-space preview; Documents/Desktop/Downloads opt-in only.
- **Slideshow overlay with ambient audio**: slideshow hides top bar, fills window, plays ambient audio from selected items; long filenames ellipsize.
- **Back/Forward in top bar**: sidebar Back button, ⌘[/⌘], mouse back/forward buttons remember position including open album.
- **Tag filter chips**: chips show active tag filters; click to remove; multiple tags combine with AND.
- **Smart Albums v2 filters**: Smart Albums now filter by size, extension, animation, location, orientation.
- **Search fixes**: loose files by folder; tag search case-insensitive.
- **Cleanup tabs & remembered tab**: Cleanup has Duplicates + Storage tabs; last-used tab remembered; compact summary shows ready/in use/held back counts.

### Changed
- **Duplicate results paging**: huge scans render in pages of 50 groups with "Show more" button; backend caps groups at 5,000 (largest saving first) and reports when stopped early.

## [0.5.0] - 2026-11-15

### Added
- **Video that used to be unplayable**: WMV, VC-1, Xvid/DivX AVI, MPEG-2 and 10-bit H.264 files are converted once to H.264 with VideoToolbox — with a progress bar and **Cancel** — instead of being handed to another app. The copy is kept in the playback cache and counts toward its size limit. Matroska files keep **every audio track** and their subtitles, and the player now has audio-track and subtitle menus (subtitles are carried into the MP4 as `mov_text`; bitmap subtitles such as PGS are not offered, since macOS cannot draw them in a web view).
- **Hidden lock options**: lock Hidden at any time with the **Lock** button in its header or View → Lock Hidden (⌃⌘L). Settings → Privacy chooses when it locks again after you leave it (as soon as you leave, after 1, 5 or 15 minutes, or only when the screen locks) and can lock it whenever VistoGallery goes to the background.
- **Sharp RAW in the viewer**: RAW files (and photos the web view cannot decode) are shown from a 3072 px render by macOS ImageIO instead of the 1024 px grid thumbnail, and from the full-size render at Actual Size or 150% zoom and beyond. A small **Preview** badge marks a lower-resolution stand-in while the render loads. Renders are cached under `previews/`, counted and cleared with thumbnails in Settings → Storage, and never cached for hidden items.
- **Touch ID lock for Hidden**: Hidden asks for Touch ID or your Mac password before it shows anything, and the sidebar leaves out its count and size while it is locked. It locks again when the screen locks, when the window closes, and 5 minutes after you leave Hidden. Once unlocked, hidden thumbnails show plainly and open without the extra confirmation; with the lock turned off, they stay veiled behind hold-to-reveal as before. Turn the lock off in Settings → Privacy (which asks to unlock first). Hidden files are not encrypted and stay in their folders.
- **Pinch to zoom in the viewer**: pinch on a trackpad or ⌘-scroll to zoom into the point under your fingers or pointer, up to 800%, and two-finger scroll to move around a zoomed photo. The +/− buttons and ↑/↓ keys step more finely (…, 75%, 100%, 125%, 150%, …).
- **Timeline by month**: every month shows its real item count from the catalog, however far you have scrolled, and **Select all** on a month selects the whole month. Months and years fold to a strip of covers (older years start folded; Option-click folds or unfolds everything), and the choice is remembered. A bar at the top jumps to any year in one click, or to any month from its menu. The Timeline always sorts by date, newest first.
- **Storage in Settings → Advanced**: see how much space thumbnails, converted videos, the catalog and edit originals take, and clear the thumbnail or converted-video cache. Videos used in the last three hours are kept so nothing stops mid-play.

### Changed
- The **Maximum cache size** setting now also limits the converted-video cache (it was a fixed 4 GB).

### Fixed
- **One audio track survived a remux**: a Matroska with several audio tracks played only the first, and its subtitles were dropped. Every audio track is now kept — re-encoded individually only when WebKit cannot decode it — and text subtitles come through as captions.
- **Hidden's Timeline** counted only the hidden pages that happened to be loaded, and its **Select all** on a month could select visible-library items from that month. It now uses the hidden collection's own months, counts and whole-month selection, and the month query needs Hidden to be unlocked.
- Thumbnails of hidden items were kept unencrypted in the app's cache folder, readable by anyone browsing it even with Hidden locked. They are now rendered for display only and never stored; hiding an item deletes its cached thumbnails and converted video, and a sweep at launch clears any already there.
- A zoomed photo that still fit the stage sideways could be dragged off-centre, showing an empty band. Panning now follows the photo's fitted size, so it stays centred until it overflows.
- Scrolling a large library could hold gigabytes of thumbnails in memory, because the in-memory cache used the disk budget (5 GB by default). It is now capped at 192 MB.
- When a scan dropped an item whose file was deleted or moved outside VistoGallery, the original saved before an in-place edit stayed in app data forever. It is now deleted with the item.
- The thumbnail and converted-video caches evicted the oldest file written, even if you used it every day. Using a cached file now marks it as recent, and a video that may still be playing is never evicted.

## [0.4.0] - 2026-11-14

### Added
- **Animations filter**: a new `Animations` type chip in the library shows items the catalog treats as animated content. It is a filter over a new `is_animated` catalog flag, not a new media kind — animated items are still `photo`, so Photos counts, the viewer, compare, and edit open them exactly as before.
- **Content-based animation detection**: `is_animated` is decided by reading container headers, never by filename and never by decoding pixels — GIF block walk (a second image descriptor), WebP `VP8X` animation flag / `ANIM` chunk, PNG `acTL` before the first `IDAT` (APNG), and `avis`/`msf1` brands in an AVIF/HEIF `ftyp` box. A still GIF is therefore *not* animated, while an animated WebP/APNG/AVIF *is*.
- Catalog migration `008_add_is_animated` adds `media_items.is_animated` (default 0) and seeds existing `.gif` rows; a one-time `backfill_animation_flags` startup pass then probes every candidate row so upgraded libraries get the real answer, not the filename guess.
- **In-app playback for more videos**: VistoGallery ships its own `ffmpeg`/`ffprobe`. Each video is probed first; containers WebKit can't open (such as MKV, or HEVC tagged `hev1`) are remuxed losslessly into a playback cache, and audio is converted to AAC only when needed. Anything that still can't play offers an external player. Video posters fall back to `ffmpeg` when QuickLook can't decode them.
- **One right-click menu everywhere**: the grid, Hidden, the photo viewer and the video player share the same item menu (rating, colour label, albums, hide, move to Trash). Right-clicking inside a selection acts on every selected item and says how many.
- **Viewer filmstrip, drag-to-pan and shortcuts**: the viewer has a filmstrip that pages through the library, zoomed photos pan by dragging, and the viewer and player gain keyboard shortcuts (`Space`/`J`/`K`/`L`, `↑`/`↓` zoom, `R` rotate, `X` flip, `0` reset). RAW files show previews in the grid, compare and viewer.
- **Duplicates**: the compare view shows only the fields that differ, deleting copies shows a summary first, and the notice offers **Undo** to bring trashed copies back.
- **Albums**: create and edit Smart Albums from the Albums screen, reorder albums by dragging or with Move earlier/later, switch to a table list view, and see when each album was last updated.
- **Back and Forward** that remember where you were, including the album you had open: the sidebar's Back button, `⌘[` / `⌘]`, and a mouse's back/forward buttons.
- **Locate… a missing source**: a source folder that moved or was renamed can be pointed at its new location, and every item keeps its albums, tags and edits.
- **Inspector**: a Location row shows the folder (click it to show the file in Finder), and GPS coordinates open Apple Maps.
- Resizable sidebar and Inspector, and each library view remembers its scroll position.
- Hidden is filtered on the server like the library, and the Inspector shows why an item is hidden.

### Changed
- The Inspector starts closed and remembers your choice, so the grid gets the whole window until you open it (⌘⌥I or the toolbar button).
- Batch exports keep capture date, EXIF, camera and GPS data by default; "Strip metadata" is now the opt-in.
- A slideshow hides the top bar and fills the window, and long filenames ellipsize instead of running over the controls.
- **Move to Trash, not Delete**: menus and dialogs say "Move to Trash…" for anything that goes to the Trash, the confirmation names the files ("“a.jpg”, “b.jpg” and 10 more"), and Finder actions are called "Show in Finder" everywhere. "Delete Library Database…" is now **Reset Library…**, and says your files stay on disk.
- Right-click menus are sized and highlighted like native macOS menus; dialogs share one set of widths; the Filters panel and other popovers take keyboard focus when they open.
- The Viewer is no longer a sidebar destination; it opens from what you select or double-click.
- Settings confirm destructive actions by typing a word.
- The appearance and accent controls are back in the top bar, and the app has a new icon.
- Large duplicate cleanups move files to the Trash 200 at a time instead of 50, and one file that can't be moved no longer makes every file in its batch be retried separately.

### Fixed
- **Moves and renames keep the item**: a file moved or renamed inside a source folder used to be pruned and re-imported under a new id, quietly dropping its favourite flag, rating, tags and album membership. The scan now matches vanished rows against newly appeared files by a content fingerprint (migration `010_add_content_signature`: size plus the first and last 64 KiB, never a full read) and re-keys the surviving row, along with its tags, albums and edit records, to the new path. Matching is only applied when it is unambiguous: a copy next to the original, or two vanished files with the same fingerprint, go through the ordinary import path.
- **Hidden items stayed visible in Smart Albums**: Smart Album grids and cover images included hidden items while their counts left them out. Hidden items are now excluded everywhere unless you're on the Hidden screen.
- **Dimensions for more formats**: HEIC, AVIF, RAW, MP4/MOV and some JPEGs showed "Dimensions: Unknown". They are now read on import, and existing items are filled in in the background on the next launch. Formats without a reader yet (WebM, MKV, AVI, WMV) show "—".
- **Search treats `%` and `_` literally**: searching for `_` no longer matches every item.
- **Cancelling a scan stays cancelled**: starting another scan used to silently resume a cancelled one. Two scans of the same folder now run one after the other.
- **Launch survives a damaged catalog**: a locked or corrupt catalog now shows an error instead of crashing, and one-time catalog updates no longer delay launch.
- **Delete library is all-or-nothing**: it runs as one transaction and also clears Smart Albums, edit records, folder watchers and the thumbnail cache.
- **Camera names, capture dates and GPS from EXIF**: camera and lens names were stored in quotes, no photo ever got a capture date (so "Date captured" sorting and the Timeline used file modification time), and southern/western GPS coordinates had the wrong sign. All three are read correctly now, and existing photos are corrected in the background on the next launch.
- **Dates are unambiguous**: dates show a month name ("11 Jul 2026") everywhere, and capture times show exactly what the camera recorded instead of shifting with your time zone.
- **Show extensions works**: names showed the extension even with the setting off, and twice ("a.jpg.jpg") with it on.
- Long file names in the grid are shortened in the middle, so names that share a prefix stay distinguishable.
- Type chips with nothing to show are dimmed; albums no longer show both Play and Slideshow; thumbnail-size buttons are hidden in Details, where they did nothing.
- The viewer's shortcut legend shows once per session instead of on every mouse move (⌘/ lists every shortcut).
- The sidebar drops the always-zero "Uncategorized" row and the static "Storage Healthy" badge.
- "Smart Albums" heading is readable in dark mode.
- The compare dialog says "1 field differs" instead of "1 fields differ".
- **Edit lists every saved draft**: the Saved drafts list only showed drafts among the photos already loaded in the library (0, 3 or 11 instead of all of them).
- **Undo after a duplicate cleanup works on external drives**: it only looked in your home Trash, while macOS keeps trashed files on their own drive.
- **Notices no longer cut each other short**: a quick "Importing…" notice could clear the 10-second Undo toast early.
- **Rescan no longer cancels other scans**, such as auto-import or the cleanup scan at launch.
- **Settings that did nothing now work**: Restore window size and position, Open on launch → Last, and Enable debug logging.
- Hidden's type chips keep their counts when one type is selected, and the sidebar's library stats add up to their total.
- A deleted or disconnected source folder is shown as missing instead of failing.
- Exports, reverts and in-place edits can no longer leave half-written or damaged files, and temporary export files are cleaned up.
- Tag filters no longer produce invalid SQL that emptied the lists; counts, hidden paging and sort order are consistent across pages.
- The native menu's Zoom, Full Screen, Settings and Shortcuts items work.
- The remove-draft badge, album names on narrow cards, and the slideshow caption are laid out correctly.

### Security
- Saving an edited copy no longer accepts a source or destination path from the interface: the backend shows the save dialog and only moves files it rendered.
- Scanning and importing only accept folders and files you picked in a dialog, dropped on the window, or already added as a source.
- Library sources can only be registered from folders you pick: root mapping and backup restore no longer accept a path from the interface, and backups are opened from an isolated copy.
- Video playback only remuxes files that are in your catalog.
- Undo from the Trash only puts files back inside your library sources, under their own name.

### Performance
- Scans and imports read files off the main async runtime, so large libraries no longer stall other actions.
- The default library sort (capture date) uses an index (migration `011_sort_date_index`) instead of sorting the whole catalog for each page.
- Cached thumbnails are read once instead of three times.
- Only the five newest pre-restore catalog snapshots are kept.

### Known limitations
- A move between two different source folders is still a fresh import: the match only looks at rows that vanished from the folder being scanned. Rows imported before this release have no fingerprint until their file is inspected again (a Rescan fills them in), and macOS `mv` preserves the modification time, which lets them follow a same-volume move in the meantime.
- Detection covers the image containers the catalog imports (GIF, WebP, PNG/APNG, AVIF/HEIF). An unreadable or unrecognised file falls back to the `.gif` filename rule rather than being marked still, so a transient I/O error cannot silently un-animate an item; a rescan corrects it.
- Edit/export still flattens animated files: exporting a GIF through the render/export pipeline loses the loop. Not addressed here.

## [0.3.3] - 2026-11-07

### Changed
- Moved the global “Go back” control into the left sidebar for easier access without overlapping screen headers; hidden on the Video screen where the player has its own back control.

### Fixed
- Restored the main content positioning context so the Video player screen no longer overlaps the visible sidebar.
- Improved collapsed sidebar spacing/alignment for the toggle and back controls.

## [0.3.2] - 2026-11-07

### Added
- **Sidebar rail**: collapse the sidebar to an icon rail with a proper panel toggle, persistent WORKSPACE header behavior, restored Sources entry, rail layout polish, and a **Library stats** chart button that opens a portaled stats popup (escapes clipping, paints above main content, viewport-anchored/clamped, keyboard/outside-click dismissal) with accent styling consistent with Sources.
- **Data integrity / trash (P0)**: id-based “Move to Trash” flow with Finder integration on macOS (Put Back support) and server-side catalog-path resolution/validation. Trash is scoped to catalog rows/registered roots, rejects unsafe paths, and reports per-item refusals/failures.
- **Edit originals journal**: in-place edits journal the true original once per media id in app data (verified by size and SHA-256 on revert) instead of relying on a single `.bak` file; legacy `.bak` still supported; trashing removes journal/backup artifacts.
- **Duplicates**: side-by-side compare overlay with synced zoom/pan and metadata diff, quality-based keeper mode (RAW/TIFF > PNG > JPEG/HEIC, then resolution/size) plus oldest/newest, fan thumbnails/UX polish, and delete confirmations that report reclaimed space.
- **Video player**: paged queue with scroll load-more and queue summary, streamlined header with time/queue pill chips, single stage prev/next controls with SVG chevrons and auto-hide behavior aligned with playback hints/controls.

### Changed
- **Editor redesign/polish**: refreshed header/navigation and metadata tiles, sidebar Edit opens the drafts/selection screen with a scrollable saved-drafts grid, toolbar/canvas/layout polish, and aspect/crop workflow refinements.
- **Duplicates screen**: grouping/keeper logic extracted to `src/engine/duplicates/grouping.ts` with tests; compact 32px toolbar/selection/group control rhythm; top padding aligned with other screens.
- **Top bar / panel controls**: clearer sidebar/inspector toggles with matched panel icons and collapse-direction chevron cues.
- **Playback**: single-instance guard (relaunch focuses existing window) and cross-surface audio exclusivity so the same media doesn’t play/sound from multiple surfaces at once.
- Progress events are treated as presentation-only with **phase-matched guards** (e.g. scan vs trash) to prevent overlay/cancel-target confusion.

### Fixed
- **Trash/delete reliability**: deleting from Duplicates/Hidden no longer fails for items outside the loaded library page; failed trash chunks report all covered ids; catalog failures after files reach Trash are reported as rescan warnings (not failed deletes); hidden item deletes no longer shrink library totals incorrectly.
- **Progress/UI responsiveness**: import progress no longer freezes at 0 (phase mapping); duplicate selection pruned when copies are trashed/hidden; duplicate scanning hashes candidates sequentially in `spawn_blocking` with throttled progress/events to keep UI and playback responsive.
- **Editor**: aspect guide dropdown no longer clips (portal + viewport-aware positioning), crop ratio sizing maximizes correctly within the frame, “Crop to this” applies a single atomic update and matches draggable guide size/position; crop counted as adjustments; draft re-persist race on revert/clear fixed; render-loop risk from inline img ref state updates fixed; crash/error text contrast improved.
- **Hide/Unhide**: selection/state resolves correctly in Hidden view, hide/unhide syncs `hiddenItems`/visible `items` and collections, and collections reload after state changes; Hidden disclaimer spacing tightened.
- **Sidebar rail**: fixed stripe/blank layout when sidebar is hidden and collapsed together; Sources visibility and collapsed layout/restyle fixes.
- **Albums/Viewer/Video**: album type counts remain correct when a zero-count filter is selected; viewer opens duplicates/off-scope items reliably via fresh lookup/fallbacks; Duplicates header docks flush without a floating gap.

## [0.3.0] - 2026-11-04

### Added
- Capture-date range filtering with EXIF capture time and file-modification fallback
- Smart Albums backed by validated, rule-based filter definitions rather than copied item lists
- Versioned catalog backup and restore with integrity/schema validation, transactional restore, automatic pre-restore snapshots, and missing-path reporting
- Explicit moved-source-root mapping with preview, conflict detection, and transactional rewriting of only the selected registered root
- Automatic folder watching for registered library sources, including startup recovery and actionable watcher errors
- Single-file and bulk actions to merge VistoGallery tags into existing Finder tags without deleting Finder-only tags
- Bounded Albums overview cards based on counts and up to four cover candidates per album
- Details and Timeline library views, including sortable details columns and timeline group selection
- Sources manager actions for filtering, rescanning, revealing, and removing indexed folders
- Multi-folder source selection from the native folder picker
- Visible progress for duplicate hashing, including candidate counts, bytes read, and current file
- Cooperative cancel controls for folder scans, file imports, and duplicate hashing
- Picture-in-picture support for viewer and slideshow videos
- Background video playback when the app loses focus
- Video volume controls (ArrowUp/ArrowDown) in viewer and slideshow

### Changed
- Automatic update checks are now opt-in and default off; Help > Check for Updates remains available and Privacy copy describes the GitHub release-metadata request accurately
- Ordinary library refreshes no longer block behind scan/import busy UI; filter changes use a quiet, non-blocking refresh state with a delayed indicator
- Library grid/overview layouts use the virtualized tile window directly, avoiding a redundant progressive-render wall and misleading "remaining" counter
- Album overview cards load a bounded cover set instead of each album's complete membership
- RAW/JPEG pairing and burst-stacking settings are clearly marked unavailable while dormant values remain compatible
- Refined the top bar, compact navigation, source controls, and destructive settings section
- Updated README and release notes to reflect the current views and browser preview limitations
- Built the browser harness as a second Vite entry so it also works with `npm run preview`
- Improved Viewer navigation and filmstrip behavior, with media fit respecting image aspect ratios
- Viewer and slideshow controls now auto-hide and reappear on hover/movement
- Refreshed the app and in-app brand marks; added native macOS and Windows icon bundle assets
- Reduced idle work during window resizing and removed automatic periodic source scans
- Reduced edit-picker work for large libraries by avoiding per-photo draft reads and loading thumbnails lazily
- Library tiles now load cached 512 px thumbnails (1024 px in Overview, 128 px in Details) instead of full-resolution originals
- Scans now prune catalog rows for files that disappeared from disk since the last scan
- Avoided re-reading unchanged media during regular scans; explicit rebuilds still inspect every file
- Limited duplicate hashing to one file at a time to reduce disk contention on large libraries

### Fixed
- File > Export… and Cmd/Ctrl+E now route to Batch Export instead of reporting "coming soon"
- Folder auto-import can process watched-source changes when enabled, coalesces duplicate events, and surfaces scan failures
- Finder-tag copying deduplicates safely, merges into existing tags, and reports per-file failures without discarding unrelated Finder tags
- Context menus and confirmation dialogs provide usable keyboard focus behavior and predictable focus return
- Clear all resets media type, query, source, rating, label, camera, lens, Smart Album, and capture-date filters from one visible action
- Slideshow video playback now advances on the video's ended event and follows play/pause state
- Videos no longer pause automatically when the app loses focus, enabling background playback
- Inspector toggle uses the inspector icon and remains available in narrow windows
- Hidden item details stay concealed in the inspector until the preview is revealed
- Removed unused panel imports, props, CSS rules, and frontend dependencies
- Fixed source-picker errors and made warnings visible above the panel that triggered them
- Fixed multi-folder selection registering all selected folders in a single pass

### Known limitations
- Native Finder tag visibility, folder watcher behavior under macOS permission denial, native menu click-through, and the full VoiceOver pass still require target-Mac validation
- Smart Album restart persistence and dynamic membership are covered only partially; invalid definitions and applied filter behavior are covered
- First useful screen time, thumbnail concurrency, and memory use have not yet been measured; no performance target is claimed for those metrics
- RAW/JPEG pairing and burst stacking are not implemented

## [0.1.0] — 2026-10-19

### Added
- Browser prototype: React 18 + TypeScript + Vite frontend
- Library grid (Grid / Filmstrip / Overview layouts), smart filters, search
- Viewer with navigation, zoom, full-screen
- Non-destructive edit pipeline with export
- Duplicate detection (SHA-256)
- Batch tools, slideshow, dark/light/system theme
- Tauri 2 + Rust backend scaffold with SQLite catalog, EXIF metadata commands, vault commands
