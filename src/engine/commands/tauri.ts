import type { CameraCardImportResult } from "../../../src-tauri/bindings/CameraCardImportResult";
import { invoke } from "@tauri-apps/api/core";
import type {
  ScanResult,
  MediaItem,
  Album,
  Tag,
  LibraryFilterDTO,
  LibraryItemsPage,
  AlbumOverview,
  PhotoLocation,
  SmartAlbum,
  SmartAlbumFilter,
  BackupInfo,
  RestoreResult,
  RootPathMappingPreview,
  RootPathMappingResult,
  ThumbnailRequest,
  ThumbnailResponse,
  ExifData,
  RenderRequest,
  ExportResult,
  BatchExportRequest,
  BatchExportResult,
  BatchMetadataRequest,
  BatchMetadataResult,
  BatchProgressEvent,
  DuplicateGroup,
  FileDuplicateScan,
  FileDuplicateTrashResult,
  LibraryFolder,
  OpenPath,
  LibraryChangedEvent,
  ImportProgressEvent,
  ThumbnailReadyEvent,
  AppSettings,
  PartialSettings,
  EditValues,
  CropState,
  EditRecipe,
  EditPreset,
  TrashResult,
  TrashRestoreItem,
  TrashRestoreResult,
  UpdateCheckResult,
  LibraryStats,
  ExternalPlayer,
  PreparedPlayback,
  StorageUsage,
  CacheKind,
  ClearCacheResult,
  JunkCategory,
  JunkCategoryReport,
  JunkCleanResult,
  JunkIgnoredItem,
  CleanupOverview,
  TimelineMonth,
  HiddenLockStatus,
  DefaultAppsStatus,
  DefaultAppTarget,
  SetDefaultOutcome,
  DisplayPreview,
  FileDuplicatesProgressEvent,
} from "../types/commands";
import type { SimilarGroup, SimilarScanOptions } from "../types/media";

// Type-safe command wrappers
export const tauri = {
  library: {
    scan: (rootPath: string, force = false): Promise<ScanResult> =>
      invoke("scan_library", { rootPath, force }),

    /** Validate and grant a folder path entered directly by the user. */
    addSourcePath: (path: string): Promise<string> => invoke("add_source_path", { path }),

    splitSource: (path: string): Promise<{ subfolders: string[]; looseMediaCount: number }> =>
      invoke("split_source", { path }),

    cancelScan: (): Promise<void> => invoke("cancel_scan"),

    importFiles: (paths: string[]): Promise<ScanResult> => invoke("import_files", { paths }),

    /** Read Finder-opened files without adding them to the catalog. */
    inspectOpenFiles: (paths: string[]): Promise<MediaItem[]> =>
      invoke("inspect_open_files", { paths }),

    /** Drain the paths Finder handed to the app. Taking them empties the queue. */
    takePendingOpenPaths: (): Promise<OpenPath[]> => invoke("take_pending_open_paths"),

    /** Native folder picker owned by the backend; picked roots are trusted. */
    pickSourceFolders: (): Promise<string[]> => invoke("pick_source_folders"),

    /** Native media-file picker owned by the backend; picked files are trusted. */
    pickMediaFiles: (): Promise<string[]> => invoke("pick_media_files"),

    /** Copy a camera card's media into date-based folders, skipping duplicates. */
    importCameraCard: (source: string): Promise<CameraCardImportResult | null> =>
      invoke("import_camera_card", { source }),

    /** Native audio-file picker for the slideshow ambient track. */
    pickAmbientAudio: (): Promise<string | null> => invoke("pick_ambient_audio"),

    getItems: (filter: LibraryFilterDTO): Promise<LibraryItemsPage> =>
      invoke("get_library_items", { filter }),

    getPhotoLocations: (): Promise<PhotoLocation[]> => invoke("get_photo_locations"),

    getMatchingIds: (filter?: LibraryFilterDTO): Promise<string[]> =>
      invoke("get_matching_ids", { filter }),

    /** A sharp viewer image for a RAW file or a photo the web view can't decode. */
    getDisplayPreview: (itemId: string, full = false): Promise<DisplayPreview> =>
      invoke("get_display_preview", { itemId, full }),

    /** Every Timeline month under `filter`, newest first, with real counts. */
    getTimelineMonths: (filter?: LibraryFilterDTO): Promise<TimelineMonth[]> =>
      invoke("get_timeline_months", { filter }),

    getHiddenItems: (filter?: LibraryFilterDTO): Promise<LibraryItemsPage> =>
      invoke("get_hidden_items", { filter }),

    /** Cataloged items for `ids`, in that order; unknown ids are skipped. */
    getItemsByIds: (ids: string[]): Promise<MediaItem[]> => invoke("get_items_by_ids", { ids }),

    getThumbnail: (request: ThumbnailRequest): Promise<ThumbnailResponse> =>
      invoke("get_item_thumbnail", { request }),

    watchFolder: (path: string): Promise<void> => invoke("watch_folder", { path }),

    unwatchFolder: (path: string): Promise<void> => invoke("unwatch_folder", { path }),

    getFolders: (): Promise<LibraryFolder[]> => invoke("get_library_folders"),

    getRoots: (): Promise<string[]> => invoke("get_library_roots"),

    getStats: (): Promise<LibraryStats> => invoke("get_library_stats"),

    /** Per-kind counts over hidden items (the Hidden screen's type chips). */
    getHiddenStats: (): Promise<LibraryStats> => invoke("get_hidden_stats"),

    removeFolder: (path: string, deleteFiles = false): Promise<number> =>
      invoke("remove_library_folder", { path, deleteFiles }),

    deleteDatabase: (): Promise<void> => invoke("delete_library_database"),

    supportedExtensions: (): Promise<string[]> => invoke("supported_extensions"),
  },

  items: {
    toggleFavorite: (itemIds: string[], favorite: boolean): Promise<void> =>
      invoke("toggle_favorite", { itemIds, favorite }),

    toggleHidden: (itemIds: string[], hidden: boolean): Promise<void> =>
      invoke("toggle_hidden", { itemIds, hidden }),

    setRating: (itemIds: string[], rating: number): Promise<void> =>
      invoke("set_rating", { itemIds, rating }),

    setColorLabel: (itemIds: string[], colorLabel: string | null): Promise<void> =>
      invoke("set_color_label", { itemIds, colorLabel }),

    updateTags: (itemId: string, tags: string[]): Promise<void> =>
      invoke("update_item_tags", { itemId, tags }),

    moveToTrash: (ids: string[]): Promise<TrashResult> => invoke("move_to_trash", { ids }),

    /** Pull the given files out of the Trash and put them back where they
     *  were. Returns the paths actually moved; the caller re-imports them. */
    restoreTrashedItems: (items: TrashRestoreItem[]): Promise<TrashRestoreResult> =>
      invoke("restore_trashed_items", { items }),

    cancelMoveToTrash: (): Promise<void> => invoke("cancel_move_to_trash"),

    revealInFinder: (path: string): Promise<void> => invoke("reveal_in_finder", { path }),

    openFile: (path: string): Promise<void> => invoke("open_file", { path }),

    copyImage: (path: string): Promise<void> => invoke("copy_image", { path }),

    /** For a file opened from outside the library; library items use `moveToTrash`. */
    trashOpenedFile: (path: string): Promise<void> => invoke("trash_opened_file", { path }),

    openWithPlayer: (path: string, player: string): Promise<void> =>
      invoke("open_with_player", { path, player }),

    externalVideoPlayers: (): Promise<ExternalPlayer[]> => invoke("external_video_players"),

    // `forceRemux` re-copies a file that probed as playable but produced no
    // decoded frames — the only reliable way to catch a broken index.
    preparePlayback: (path: string, forceRemux = false): Promise<PreparedPlayback> =>
      invoke("prepare_playback", { path, forceRemux }),

    // Re-encode a file a remux cannot fix. Long-running: progress arrives on
    // the `playback-conversion` event, and cancel stops ffmpeg.
    convertPlayback: (path: string): Promise<PreparedPlayback> =>
      invoke("convert_playback", { path }),

    cancelPlaybackConversion: (path: string): Promise<boolean> =>
      invoke("cancel_playback_conversion", { path }),

    // The webview console is invisible in a Tauri window, so playback problems
    // are relayed to the app log instead.
    logPlaybackDiagnostic: (label: string, payload: string): Promise<void> =>
      invoke("log_playback_diagnostic", { label, payload }),

    openFolder: (path: string): Promise<void> => invoke("open_folder", { path }),
  },

  albums: {
    get: (): Promise<Album[]> => invoke("get_albums"),

    getOverviews: (): Promise<AlbumOverview[]> => invoke("get_album_overviews"),

    getItems: (albumId: string): Promise<MediaItem[]> => invoke("get_album_items", { albumId }),

    getTags: (): Promise<Tag[]> => invoke("get_tags"),

    create: (name: string, colorIndex?: number): Promise<Album> =>
      invoke("create_album", { name, colorIndex }),

    delete: (albumId: string): Promise<void> => invoke("delete_album", { albumId }),

    rename: (albumId: string, name: string): Promise<void> =>
      invoke("rename_album", { albumId, name }),

    // Takes the complete ordered id list so the stored result is always a
    // full permutation.
    reorder: (albumIds: string[]): Promise<void> => invoke("reorder_albums", { albumIds }),

    addItems: (albumId: string, itemIds: string[]): Promise<void> =>
      invoke("add_to_album", { albumId, itemIds }),

    removeItems: (albumId: string, itemIds: string[]): Promise<void> =>
      invoke("remove_from_album", { albumId, itemIds }),
  },

  smartAlbums: {
    get: (): Promise<SmartAlbum[]> => invoke("get_smart_albums"),

    create: (name: string, filter: SmartAlbumFilter): Promise<SmartAlbum> =>
      invoke("create_smart_album", { name, filter }),

    update: (albumId: string, name: string, filter: SmartAlbumFilter): Promise<SmartAlbum> =>
      invoke("update_smart_album", { albumId, name, filter }),

    rename: (albumId: string, name: string): Promise<void> =>
      invoke("rename_smart_album", { albumId, name }),

    delete: (albumId: string): Promise<void> => invoke("delete_smart_album", { albumId }),

    getItems: (albumId: string, limit?: number, cursor?: string): Promise<LibraryItemsPage> =>
      invoke("get_smart_album_items", { albumId, limit, cursor }),
  },

  rootMap: {
    // The new root must come from this native picker; preview and apply only
    // accept a folder the user picked in the current mapping.
    chooseFolder: (oldRoot: string): Promise<string | null> =>
      invoke("choose_root_mapping_folder", { oldRoot }),

    preview: (oldRoot: string, newRoot: string): Promise<RootPathMappingPreview> =>
      invoke("preview_root_path_mapping", { oldRoot, newRoot }),

    apply: (oldRoot: string, newRoot: string): Promise<RootPathMappingResult> =>
      invoke("apply_root_path_mapping", { oldRoot, newRoot }),
  },

  backup: {
    // Both paths come from native dialogs in Rust; the commands reject any
    // other path.
    chooseDestination: (suggestedName: string): Promise<string | null> =>
      invoke("choose_backup_destination", { suggestedName }),

    chooseFile: (): Promise<string | null> => invoke("choose_backup_file"),

    create: (destinationPath: string): Promise<BackupInfo> =>
      invoke("create_catalog_backup", { destinationPath }),

    validate: (path: string): Promise<BackupInfo> => invoke("validate_catalog_backup", { path }),

    restore: (path: string): Promise<RestoreResult> => invoke("restore_catalog_backup", { path }),
  },

  metadata: {
    readExif: (path: string): Promise<ExifData> => invoke("read_exif", { path }),

    backfillMetadata: (): Promise<number> => invoke("backfill_metadata"),
  },

  editing: {
    render: (request: RenderRequest): Promise<ExportResult> => invoke("render_edited", { request }),

    saveExportedFile: (sourcePath: string, suggestedName: string): Promise<string | null> =>
      invoke("save_exported_file", { sourcePath, suggestedName }),
  },

  batch: {
    export: (request: BatchExportRequest): Promise<BatchExportResult> =>
      invoke("batch_export", { request }),

    editMetadata: (request: BatchMetadataRequest): Promise<BatchMetadataResult> =>
      invoke("batch_edit_metadata", { request }),

    chooseFolder: (): Promise<string> => invoke("choose_export_folder"),

    cancel: (): Promise<void> => invoke("cancel_batch_export"),
  },

  duplicates: {
    /** Compare the whole catalog, or only the files inside one folder. */
    scan: (scope?: string | null): Promise<DuplicateGroup[]> =>
      invoke("find_duplicates", { scope: scope ?? null }),

    cancel: (): Promise<void> => invoke("cancel_find_duplicates"),

    /** Find bursts and visually similar photos verified via dHash. */
    scanSimilar: (options?: SimilarScanOptions): Promise<SimilarGroup[]> =>
      invoke("find_similar_photos", { options: options ?? null }),

    cancelSimilar: (): Promise<void> => invoke("cancel_find_similar_photos"),
  },

  /**
   * Duplicates of every file type inside one folder. The backend lists the
   * folder, compares contents with the same header-then-SHA-256 strategy as
   * the media scan, and keeps paths and hashes in memory only: nothing here
   * touches the media catalog.
   */
  fileDuplicates: {
    /** Native folder picker; the folder need not be a library source. */
    chooseFolder: (): Promise<string | null> => invoke("choose_file_duplicate_folder"),

    scan: (scope: string): Promise<FileDuplicateScan> => invoke("find_file_duplicates", { scope }),

    /** Move files from the last scan to the Finder Trash, by scan id. */
    trash: (ids: string[]): Promise<FileDuplicateTrashResult> =>
      invoke("trash_file_duplicates", { ids }),

    /** Show one scanned file in Finder, by scan id (never by path). */
    reveal: (id: string): Promise<void> => invoke("reveal_file_duplicate", { id }),
  },

  finder: {
    /** Merge app tags into existing Finder tags without deleting any. */
    mergeTags: (path: string, tags: string[]): Promise<string[]> =>
      invoke("merge_finder_tags", { path, tags }),
  },

  defaultApps: {
    /** Which app Finder opens each offered photo and video type with. */
    status: (): Promise<DefaultAppsStatus> => invoke("default_apps_status"),

    /** Change one type. macOS may ask the user first; resolves after they answer. */
    set: (uti: string, target: DefaultAppTarget): Promise<SetDefaultOutcome> =>
      invoke("set_default_app", { uti, target }),
  },

  hiddenLock: {
    /** Whether Hidden needs unlocking and whether it is unlocked now. */
    status: (): Promise<HiddenLockStatus> => invoke("hidden_lock_status"),

    /** Show the system Touch ID / password prompt. False when cancelled. */
    unlock: (): Promise<boolean> => invoke("unlock_hidden"),

    /** Activity in Hidden; false once the unlock has expired. */
    keepAlive: (): Promise<boolean> => invoke("keep_hidden_unlocked"),

    lock: (): Promise<void> => invoke("lock_hidden"),
  },

  menu: {
    /** Turn native menu bar items on or off, by id. */
    setEnabled: (items: Record<string, boolean>): Promise<void> =>
      invoke("set_menu_enabled", { items }),
  },

  storage: {
    /** Bytes used by the catalog, caches and saved edit originals. */
    usage: (): Promise<StorageUsage> => invoke("get_storage_usage"),

    /** Delete a cache's files; videos that may still be playing are kept. */
    clear: (kind: CacheKind): Promise<ClearCacheResult> => invoke("clear_cache", { kind }),
  },

  junk: {
    /** Read-only inventory of one category; the screen scans all in parallel. */
    scan: (category: JunkCategory): Promise<JunkCategoryReport> =>
      invoke("scan_junk", { category }),

    /**
     * Move junk ids to the Trash; every id is re-validated in Rust.
     * `force` names the ids the user included despite their being in use;
     * it waives only the busy and recent-activity checks.
     */
    clean: (items: string[], force: string[] = []): Promise<JunkCleanResult> =>
      invoke("clean_junk", { items, force }),

    /** Show one candidate in Finder (same validation as a cleanup). */
    reveal: (id: string): Promise<void> => invoke("reveal_junk", { id }),

    /** Add an id to, or remove it from, the Never clean list. */
    setIgnored: (id: string, label: string, ignored: boolean): Promise<void> =>
      invoke("set_junk_ignored", { id, label, ignored }),

    listIgnored: (): Promise<JunkIgnoredItem[]> => invoke("list_junk_ignored"),

    /** Disk space, library footprint and recent cleanup runs. */
    overview: (): Promise<CleanupOverview> => invoke("get_cleanup_overview"),

    /** Turn scanning of Documents, Desktop and Downloads on or off. */
    setPersonalFolders: (enabled: boolean): Promise<void> =>
      invoke("set_cleanup_personal_folders", { enabled }),

    /** Open the Trash in Finder so moved items can be emptied. */
    openTrash: (): Promise<void> => invoke("open_trash"),
  },

  settings: {
    get: (): Promise<AppSettings> => invoke("get_settings"),

    save: (settings: PartialSettings): Promise<AppSettings> =>
      invoke("save_settings", { patch: settings }),
  },

  edit: {
    saveRecipe: (req: {
      mediaId: string;
      edits: EditValues;
      crop?: CropState;
      history: EditValues[];
      historyIndex: number;
    }) => invoke<EditRecipe>("save_edit_recipe", req),

    getRecipe: (mediaId: string) => invoke<EditRecipe | null>("get_edit_recipe", { mediaId }),

    listRecipes: () => invoke<EditRecipe[]>("list_edit_recipes"),

    deleteRecipe: (mediaId: string) => invoke<boolean>("delete_edit_recipe", { mediaId }),
    revertRecipe: (mediaId: string) => invoke<boolean>("revert_edit_recipe", { mediaId }),

    copyRecipe: (req: { fromMediaId: string; toMediaId: string }) =>
      invoke<EditRecipe>("copy_edit_recipe", req),

    batchApply: (req: { mediaIds: string[]; edits: EditValues; crop?: CropState }) =>
      invoke<number>("batch_apply_edit", req),

    savePreset: (req: { id?: string; name: string; edits: EditValues; crop?: CropState }) =>
      invoke<EditPreset>("save_edit_preset", req),

    listPresets: () => invoke<EditPreset[]>("list_edit_presets"),

    deletePreset: (id: string) => invoke<boolean>("delete_edit_preset", { id }),

    applyPreset: (req: { presetId: string; mediaId: string }) =>
      invoke<EditRecipe>("apply_edit_preset", req),

    vacuumCatalog: () => invoke<void>("vacuum_catalog", {}),
  },

  app: {
    getVersion: (): Promise<string> => invoke("get_version"),

    checkUpdates: (force = false): Promise<UpdateCheckResult> => invoke("check_updates", { force }),

    openExternal: (url: string): Promise<void> => invoke("open_external", { url }),

    exportBytes: (suggestedName: string, bytes: Uint8Array, backup?: boolean): Promise<string> =>
      invoke("export_bytes", {
        suggestedName,
        bytes: Array.from(bytes),
        backup,
      }),
  },
};

import { listen } from "@tauri-apps/api/event";

// Event listeners
export const events = {
  onLibraryChanged: (callback: (event: LibraryChangedEvent) => void) =>
    listen<LibraryChangedEvent>("library-changed", (e) => callback(e.payload)),

  /** Catalog-wide counts may have changed (scan or import added rows). */
  onLibraryCountsChanged: (callback: () => void) =>
    listen("library-counts-changed", () => callback()),

  onImportProgress: (callback: (event: ImportProgressEvent) => void) =>
    listen<ImportProgressEvent>("import-progress", (e) => callback(e.payload)),

  /** Progress for the visual burst & similar photos scan. */
  onSimilarProgress: (callback: (event: ImportProgressEvent) => void) =>
    listen<ImportProgressEvent>("similar-photos-progress", (e) => callback(e.payload)),

  /** Progress for the any-file duplicate scan. A separate stream from imports,
   *  so an unrelated library operation cannot overwrite it. */
  onFileDuplicatesProgress: (callback: (event: FileDuplicatesProgressEvent) => void) =>
    listen<FileDuplicatesProgressEvent>("file-duplicates-progress", (e) => callback(e.payload)),

  onThumbnailReady: (callback: (event: ThumbnailReadyEvent) => void) =>
    listen<ThumbnailReadyEvent>("thumbnail-ready", (e) => callback(e.payload)),

  onBatchProgress: (callback: (event: BatchProgressEvent) => void) =>
    listen<BatchProgressEvent>("batch-progress", (e) => callback(e.payload)),

  onFolderChanged: (callback: (path: string) => void) =>
    listen<string>("folder-changed", (e) => callback(e.payload)),

  onFolderWatchError: (callback: (event: { path: string; message: string }) => void) =>
    listen<{ path: string; message: string }>("folder-watch-error", (e) => callback(e.payload)),

  /** A Finder "Open With" path reached the queue; drain it. */
  onOpenPathsPending: (callback: () => void) => listen("open-paths-pending", () => callback()),
};

// Helper: Build thumbnail data URL from response
export function thumbnailToDataUrl(response: ThumbnailResponse): string {
  return response.dataUrl;
}

// Helper: Default edit values
export const defaultEdits: EditValues = {
  exposure: 0,
  contrast: 0,
  warmth: 0,
  shadows: 0,
  highlights: 0,
  saturation: 0,
  rotation: 0,
  flip: false,
};

// Helper: Format bytes with unit scaling (B → KB → MB → GB → TB)
export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return "0 B";
  const units = ["B", "KB", "MB", "GB", "TB", "PB"];
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit += 1;
  }
  const decimals = unit === 0 ? 0 : 1;
  return `${value.toFixed(decimals)} ${units[unit]}`;
}

// Helper: Format dimensions
export function formatDimensions(item: Pick<MediaItem, "width" | "height">): string {
  return item.width && item.height
    ? `${item.width.toLocaleString()} × ${item.height.toLocaleString()}`
    : "Unavailable";
}

// Helper: Format date
export function formatDate(timestamp: number): string {
  return new Intl.DateTimeFormat(undefined, {
    year: "numeric",
    month: "long",
    day: "numeric",
  }).format(timestamp);
}

// Helper: Format date short
export function formatDateShort(timestamp: number): string {
  return new Intl.DateTimeFormat(undefined, {
    year: "numeric",
    month: "short",
    day: "numeric",
  }).format(timestamp);
}

// Helper: Format time
export function formatTime(timestamp: number): string {
  return new Intl.DateTimeFormat(undefined, {
    hour: "2-digit",
    minute: "2-digit",
  }).format(timestamp);
}
