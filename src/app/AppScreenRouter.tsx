import { lazy, Suspense, useRef, useState } from "react";
import type { MutableRefObject, RefObject } from "react";
import { tauri } from "../engine/commands/tauri";
import { clearEditDraft } from "../engine/stores";
import { useLibraryStore } from "../engine/stores/useLibraryStore";
import { errorCode } from "../engine/types/errors";
import { invalidateThumbnailCache } from "../design/components/CachedThumbnail";
import HiddenScreen from "../screens/HiddenScreen";
import LibraryScreen from "../screens/LibraryScreen";
import EditScreen from "../screens/EditScreen";
import { InspectorLayout } from "../screens/library/InspectorLayout";
import { LibraryInspector } from "../screens/library/LibraryInspector";
import ViewerScreen from "../screens/ViewerScreen";
import VideoPlayerScreen from "../screens/VideoPlayerScreen";
import BatchScreen from "../screens/BatchScreen";
import AlbumsScreen from "../screens/AlbumsScreen";
import DuplicatesScreen, { type ScanMode } from "../screens/DuplicatesScreen";
import { RecentlyTrashed } from "../screens/duplicates/RecentlyTrashed";
import { SettingsScreen } from "../design/components/SettingsScreen";
import type { LibraryFolder, LibraryStats, SmartAlbum } from "../engine/types/commands";
import type { LibraryState } from "../engine/stores/useLibraryStore";
import type { ViewerState } from "../engine/stores/useViewerStore";
import type { EditState } from "../engine/stores/useEditStore";
import type { BatchState } from "../engine/stores/useBatchStore";
import type { AlbumTarget, OpenContextMenu, ShowNotice } from "./types";
import type { LayoutMode, MediaItem } from "../engine/types/media";
import type { DeleteRequest } from "../engine/types/deleteRequest";
import { formatBytesSimple } from "../engine/utils/mediaTypes";
import type { Screen } from "./screen";
import { useItemsByIds } from "../screens/useItemsByIds";
import { buildItemContextMenu, type ItemMenuActions } from "../engine/utils/itemContextMenu";

const MapScreen = lazy(() => import("../screens/MapScreen"));

interface AppScreenRouterProps {
  importFolderPath: (path: string) => Promise<void>;
  screen: Screen;
  library: LibraryState;
  viewer: ViewerState;
  edit: EditState;
  batch: BatchState;
  assetUrl: (path: string) => string;
  setScreen: (screen: Screen) => void;
  openViewer: (id?: string, origin?: Screen, scope?: "library" | "hidden" | "map") => void;
  openScreen: (screen: Screen) => void;
  openAlbumDialog: (seedIds?: string[]) => void;
  changeLibraryLayout: (layout: LayoutMode) => void;
  openAlbumPicker: (itemIds?: string[]) => void;
  openContextMenu: OpenContextMenu;
  searchInputRef: RefObject<HTMLInputElement | null>;
  stepZoomRef: RefObject<((direction: 1 | -1) => void) | null>;
  itemPendingDeleteRef: MutableRefObject<DeleteRequest | null>;
  setItemPendingDeleteCount: (count: number) => void;
  setItemPendingDeleteSummary: (summary: string | null) => void;
  restoreTrashedItems: (items: { path: string; name: string; size: number }[]) => Promise<void>;
  requestLooseDelete: (item: MediaItem) => void;
  setFolderPendingRemove: (folder: LibraryFolder | null) => void;
  setRemoveAllSourcesDialogOpen: (open: boolean) => void;
  rescanSources: () => Promise<void>;
  rescanSource: (folder: LibraryFolder) => Promise<void>;
  importFiles: () => Promise<void>;
  importFolder: () => Promise<void>;
  importCameraCard: () => Promise<void>;
  showNotice: ShowNotice;
  showErrorNotice: (error: unknown, prefix?: string) => void;
  exportToBatch: () => void;
  addItemsToAlbum: (albumId: string) => Promise<void>;
  albumDragOver: boolean;
  libraryStats: LibraryStats;
  photoViewerItems: MediaItem[];
  /** The playing video session holds uncataloged Finder files. */
  looseVideo: boolean;
  photoViewerHasMore: boolean;
  photoTotal: number | undefined;
  photoViewerLoadingMore: boolean;
  onLoadMorePhotos: () => unknown;
  playbackItem: MediaItem | null;
  videoQueue: MediaItem[];
  queueAutoPlayId: string | null;
  viewerOrigin: Screen;
  navigateViewer: (delta: number) => Promise<void>;
  selectViewerItem: (id: string) => void;
  selectVideoItem: (id: string) => void;
  playPreviousVideo: () => boolean;
  playNextVideo: () => Promise<boolean>;
  queueHasMore: boolean;
  onLoadMoreQueue: () => unknown;
  playSlideshow: (ids?: string[]) => void;
  playAlbumSlideshow: (albumId: string) => void;
  openAlbumMenu: (album: AlbumTarget, e: React.MouseEvent) => void;
  openRenameAlbumDialog: (album: AlbumTarget) => void;
  setAlbumPendingDelete: (album: AlbumTarget | null) => void;
  openSmartAlbum: (albumId: string) => Promise<void>;
  openSmartAlbumMenu: (album: SmartAlbum, e: React.MouseEvent) => void;
  openSmartAlbumCreate: () => void;
  openSmartAlbumEdit: (album: SmartAlbum) => void;
  deleteSmartAlbum: (album: SmartAlbum) => void;
  setAlbumRemovePending: (pending: { albumId: string; itemIds: string[] } | null) => void;
  copyTagsToFinderForIds: (ids: string[]) => Promise<void>;
  playVideoInBackground: (id?: string, scope?: "library" | "hidden") => void;
}

const NO_IDS: string[] = [];

export function AppScreenRouter({
  screen,
  library,
  viewer,
  edit,
  batch,
  assetUrl,
  setScreen,
  openViewer,
  openScreen,
  openAlbumDialog,
  changeLibraryLayout,
  openAlbumPicker,
  openContextMenu,
  searchInputRef,
  stepZoomRef,
  itemPendingDeleteRef,
  setItemPendingDeleteCount,
  setItemPendingDeleteSummary,
  requestLooseDelete,
  restoreTrashedItems,
  setFolderPendingRemove,
  setRemoveAllSourcesDialogOpen,
  rescanSources,
  rescanSource,
  importFiles,
  importFolder,
  importCameraCard,
  importFolderPath,
  showNotice,
  showErrorNotice,
  exportToBatch,
  addItemsToAlbum,
  albumDragOver,
  libraryStats,
  photoViewerItems,
  looseVideo,
  photoViewerHasMore,
  photoTotal,
  photoViewerLoadingMore,
  onLoadMorePhotos,
  playbackItem,
  videoQueue,
  queueAutoPlayId,
  viewerOrigin,
  navigateViewer,
  selectViewerItem,
  selectVideoItem,
  playPreviousVideo,
  playNextVideo,
  queueHasMore,
  onLoadMoreQueue,
  playSlideshow,
  playAlbumSlideshow,
  openAlbumMenu,
  openRenameAlbumDialog,
  setAlbumPendingDelete,
  openSmartAlbum,
  openSmartAlbumMenu,
  openSmartAlbumCreate,
  openSmartAlbumEdit,
  deleteSmartAlbum,
  setAlbumRemovePending,
  copyTagsToFinderForIds,
  playVideoInBackground,
}: AppScreenRouterProps) {
  const [duplicatesMode, setDuplicatesMode] = useState<ScanMode>("media");
  // A second Replace while the first is writing would back up half-edited bytes.
  const replacingRef = useRef(false);
  // Only resolve the selection while Batch is open; elsewhere it would refetch on every click.
  const batchItems = useItemsByIds(
    screen === "Batch" ? library.selectedIds : NO_IDS,
    library.items,
  );
  const openViewerEdit = async (item: MediaItem) => {
    await edit.saveDraft();
    await edit.open(item);
    setScreen("Edit");
  };
  // The viewer and the video player share the grid's item menu, so star
  // ratings, colour labels, album membership and delete work without extra
  // buttons on either screen.
  const itemMenuActions: ItemMenuActions = {
    onEdit: (item) => void openViewerEdit(item),
    onCopyTagsToFinder: copyTagsToFinderForIds,
    onOpenAlbumPicker: (ids) => openAlbumPicker(ids),
    onCreateAlbum: (ids) => openAlbumDialog(ids),
    activeAlbum: library.activeAlbum,
    onRequestRemoveFromAlbum: (albumId, ids) => setAlbumRemovePending({ albumId, itemIds: ids }),
    onToggleFavorite: library.toggleFavorite,
    onSetRating: library.setRatingForIds,
    onSetColorLabel: library.setColorLabelForIds,
    onToggleHidden: library.toggleHidden,
    onError: (error) => showErrorNotice(error, "Could not copy the image"),
    onRequestDelete: (ids) => {
      itemPendingDeleteRef.current = { ids };
      setItemPendingDeleteCount(ids.length);
      setItemPendingDeleteSummary(null);
    },
  };
  // Loose files are not catalogued: only actions that work from a path apply.
  const looseMenuActions = (item: MediaItem): ItemMenuActions => ({
    onError: itemMenuActions.onError,
    onRequestDelete: () => requestLooseDelete(item),
  });
  return (
    <main id="main-content" className="main-content" tabIndex={-1} style={{ position: "relative" }}>
      {screen === "Map" && (
        <Suspense
          fallback={
            // Same heading as the loaded screen, so the title doesn't jump when it arrives.
            <section className="feature-page" aria-busy="true">
              <header className="page-heading">
                <h1>Map</h1>
                <p role="status">Loading map…</p>
              </header>
            </section>
          }
        >
          <MapScreen
            showErrorNotice={showErrorNotice}
            onOpenViewer={(id: string) => openViewer(id, "Map", "map")}
          />
        </Suspense>
      )}
      {screen === "Library" && (
        <LibraryScreen
          items={library.visibleItems}
          hasItems={library.items.length > 0}
          inspectedId={library.inspectedId}
          selectedIds={library.selectedIds}
          filter={library.filter}
          query={library.query}
          layout={library.layout}
          showInspector={library.showInspector}
          activeAlbum={library.activeAlbum}
          albums={library.albums}
          onInspectItem={library.inspectItem}
          onToggleSelect={(id: string) => {
            // Ticking an item inspects it, so the panel shows what was just picked.
            if (!library.selectedIds.includes(id)) library.inspectItem(id);
            library.toggleSelection(id);
          }}
          onSelectRange={library.selectRange}
          onSetSelection={library.setSelectedIds}
          onToggleSelectAll={library.toggleSelectAll}
          onClearSelection={library.clearSelection}
          onOpenBatch={() => exportToBatch()}
          onChangeFilter={library.setFilter}
          onChangeQuery={library.setQuery}
          onChangeLayout={changeLibraryLayout}
          onToggleInspector={library.toggleInspector}
          onSetActiveAlbum={library.setActiveAlbum}
          onOpenAlbums={() => openScreen("Albums")}
          onAddItems={(albumId: string) => addItemsToAlbum(albumId)}
          onOpenAlbumPicker={(itemIds?: string[]) => openAlbumPicker(itemIds)}
          onAlbumMenu={(e: React.MouseEvent) => {
            const album = library.albums.find((a) => a.id === library.activeAlbum);
            if (album) openAlbumMenu(album, e);
          }}
          albumDragOver={albumDragOver}
          onToggleFavorite={library.toggleFavorite}
          onToggleHidden={library.toggleHidden}
          onSetFavoriteForIds={library.setFavoriteForIds}
          onSetHiddenForIds={library.setHiddenForIds}
          onSetRatingForIds={library.setRatingForIds}
          onSetColorLabelForIds={library.setColorLabelForIds}
          minRating={library.minRating}
          libraryStats={libraryStats}
          colorLabelFilter={library.colorLabelFilter}
          dateFrom={library.dateFrom}
          dateTo={library.dateTo}
          onSetMinRating={library.setMinRating}
          onSetColorLabelFilter={library.setColorLabelFilter}
          onSetDateRange={library.setDateRange}
          onCreateSmartAlbum={(name: string) => void library.createSmartAlbum(name)}
          onCopyTagsToFinder={copyTagsToFinderForIds}
          onUpdateTags={library.updateItemTags}
          onDeleteItems={library.deleteItems}
          onRequestDeleteItems={(ids: string[]) => {
            itemPendingDeleteRef.current = { ids };
            setItemPendingDeleteCount(ids.length);
            setItemPendingDeleteSummary(null);
          }}
          onRequestRemoveFromAlbum={(albumId: string, itemIds: string[]) =>
            setAlbumRemovePending({ albumId, itemIds })
          }
          onOpenViewer={(id?: string) => openViewer(id, "Library")}
          onPlayBackground={(id: string) => playVideoInBackground(id, "library")}
          onOpenEdit={async (item: MediaItem) => {
            if (item?.kind === "video") {
              openViewer(item.id, "Library");
              return;
            }
            await edit.saveDraft();
            await edit.open(item);
            setScreen("Edit");
          }}
          onImportFolder={() => importFolder()}
          onImportFiles={() => importFiles()}
          onImportCameraCard={() => importCameraCard()}
          onPlaySlideshow={playSlideshow}
          onCreateAlbum={openAlbumDialog}
          searchInputRef={searchInputRef}
          onContextMenu={openContextMenu}
          busy={library.busy}
          progress={library.progress}
          notice={showNotice}
          assetUrl={assetUrl}
          hiddenCount={libraryStats.hidden}
        />
      )}

      {screen === "Albums" && (
        <AlbumsScreen
          albums={library.albums}
          items={library.items}
          smartAlbums={library.smartAlbums}
          assetUrl={assetUrl}
          onCreateAlbum={openAlbumDialog}
          onAlbumContextMenu={openAlbumMenu}
          onPlayAlbum={playAlbumSlideshow}
          onRenameAlbum={openRenameAlbumDialog}
          onAddItemsToAlbum={addItemsToAlbum}
          onDeleteAlbum={setAlbumPendingDelete}
          onSmartAlbumContextMenu={openSmartAlbumMenu}
          onCreateSmartAlbum={openSmartAlbumCreate}
          onEditSmartAlbum={openSmartAlbumEdit}
          onDeleteSmartAlbum={deleteSmartAlbum}
          onOpenSmartAlbum={(albumId: string) => void openSmartAlbum(albumId)}
          onOpenAlbum={async (albumId: string) => {
            library.setActiveAlbum(albumId);
            library.setFilter("All");
            library.setQuery("");
            // Navigate immediately; the album grid loads from the same active
            // album filter. Cover loading must never block opening the album.
            setScreen("Library");
            try {
              await library.loadAlbumItems(albumId);
            } catch (error) {
              showErrorNotice(error, "Could not load album items");
            }
          }}
        />
      )}

      {screen === "Viewer" && (
        <InspectorLayout
          inspector={
            library.showInspector &&
            !viewer.loose.length && (
              <LibraryInspector
                item={library.viewerSelected ?? undefined}
                assetUrl={assetUrl}
                actions={{
                  onSetRatingForIds: library.setRatingForIds,
                  onSetColorLabelForIds: library.setColorLabelForIds,
                  onToggleFavorite: library.toggleFavorite,
                  onToggleHidden: library.toggleHidden,
                  onToggleInspector: library.toggleInspector,
                  onUpdateTags: library.updateItemTags,
                }}
              />
            )
          }
        >
          <ViewerScreen
            active
            items={photoViewerItems}
            selected={
              viewer.loose.length ? viewer.loose[viewer.looseIndex] : library.viewerSelected
            }
            loose={viewer.loose.length > 0}
            zoom={viewer.zoom}
            fitMode={viewer.fitMode}
            rotation={viewer.rotation}
            flipX={viewer.flipX}
            onNavigate={navigateViewer}
            onSetPhoto={selectViewerItem}
            onSetZoom={viewer.setZoom}
            stepZoomRef={stepZoomRef}
            onResetZoom={viewer.resetZoom}
            onToggleFitMode={viewer.toggleFitMode}
            onRotate={viewer.rotate}
            onToggleFlip={viewer.toggleFlip}
            onResetTransform={viewer.resetTransform}
            onToggleFullscreen={viewer.toggleFullscreen}
            onClose={() => {
              viewer.close();
              // Never return to the viewer itself: a close action that leaves
              // `screen === "Viewer"` would be re-opened by the sync effect in App.
              setScreen(viewerOrigin === "Viewer" ? "Library" : viewerOrigin || "Library");
            }}
            onToggleFavorite={library.toggleFavorite}
            onToggleHidden={library.toggleHidden}
            onOpenEdit={openViewerEdit}
            onContextMenu={(items, event) => {
              const target = items[0];
              if (!target) return;
              const actions = viewer.loose.length ? looseMenuActions(target) : itemMenuActions;
              openContextMenu(buildItemContextMenu(target, actions), event);
            }}
            assetUrl={assetUrl}
            hasMore={photoViewerHasMore}
            total={photoTotal}
            loadingMore={photoViewerLoadingMore}
            onLoadMore={onLoadMorePhotos}
          />
        </InspectorLayout>
      )}

      <VideoPlayerScreen
        active={screen === "Video"}
        item={playbackItem}
        queue={videoQueue}
        queueAutoPlayItemId={queueAutoPlayId}
        assetUrl={assetUrl}
        onBack={() => setScreen(viewerOrigin || "Library")}
        onSelect={selectVideoItem}
        onPrevious={playPreviousVideo}
        onNext={playNextVideo}
        queueHasMore={queueHasMore}
        onLoadMoreQueue={onLoadMoreQueue}
        onContextMenu={(target, event) =>
          openContextMenu(
            buildItemContextMenu(target, looseVideo ? looseMenuActions(target) : itemMenuActions),
            event,
          )
        }
        onToggleFavorite={looseVideo ? undefined : library.toggleFavorite}
      />

      {screen === "Edit" && (
        <EditScreen
          item={edit.item}
          values={edit.values}
          crop={edit.crop}
          history={edit.history}
          historyIndex={edit.historyIndex}
          onSetValue={edit.setValue}
          onSetValues={edit.setValues}
          onReset={edit.reset}
          onAuto={edit.auto}
          onRotate={edit.rotate}
          onFlip={edit.flip}
          onSetCrop={edit.setCrop}
          onResetCrop={edit.resetCrop}
          onUndo={edit.undo}
          onRedo={edit.redo}
          canUndo={edit.canUndo}
          canRedo={edit.canRedo}
          onClose={async () => {
            await edit.close();
            setScreen("Library");
          }}
          onSaveDraft={edit.saveDraft}
          onBack={() => setScreen("Library")}
          onExport={async (inPlace = false) => {
            const item = edit.item;
            if (!item) return;
            const sourceExtension = String(
              item.extension || item.name.split(".").pop() || "",
            ).toLowerCase();
            if (inPlace) {
              if (!["jpg", "jpeg", "png", "webp"].includes(sourceExtension)) {
                showNotice("Replace original supports JPEG, PNG, and WebP. Save a copy instead.");
                return;
              }
              if (replacingRef.current) return;
              replacingRef.current = true;
            }
            try {
              const v = edit.values || {};
              const crop = edit.crop || {
                enabled: false,
                x: 0,
                y: 0,
                width: 1,
                height: 1,
              };

              // Build render request for native backend
              const request = {
                sourcePath: item.path,
                mediaId: item.id,
                edits: v,
                outputFormat: (inPlace ? "in_place" : "image/jpeg") as
                  "jpeg" | "png" | "webp" | "heic" | "avif" | "in_place",
                quality: 0.92,
                stripMetadata: false,
                crop: crop.enabled ? crop : undefined,
              };

              const result = await tauri.editing.render(request);

              if (!inPlace) {
                // For save-copy, backend wrote to temp; now show save dialog
                const extension = result.outputPath.split(".").pop() ?? "jpg";
                const suggestedName =
                  String(item.name).replace(/\.[^.]+$/, "") + `_edited.${extension}`;
                // The backend opens the save dialog and moves the staged file,
                // so the webview never names a source or destination path.
                const finalPath = await tauri.editing.saveExportedFile(
                  result.outputPath,
                  suggestedName,
                );
                if (!finalPath) {
                  showNotice("Export cancelled");
                  return;
                }
              }

              if (inPlace) {
                invalidateThumbnailCache(item.id);
                // Replace bakes current edits into the file bytes. Clear the
                // draft and reopen neutral against the refreshed item so the
                // preview shows the newly baked file without double-applying
                // adjustment filters (which can look like the edit reverted).
                await edit.clearDraft();
                await library.loadLibrary();
                const fresh =
                  useLibraryStore.getState().items.find((i) => i.id === item.id) ??
                  ({
                    ...item,
                    modifiedAt: Date.now(),
                  } satisfies MediaItem);
                await edit.open(fresh);
              } else {
                clearEditDraft(item.id);
              }
              showNotice(
                inPlace
                  ? "Replaced original file — preview shows the saved edit"
                  : "Exported edited copy",
              );
            } catch (e) {
              if (errorCode(e) === "cancelled") {
                showNotice("Export cancelled");
              } else {
                showErrorNotice(e, "Export failed");
              }
            } finally {
              if (inPlace) replacingRef.current = false;
            }
          }}
          onClearDraft={edit.clearDraft}
          onNotice={showNotice}
          onReloadLibrary={library.loadLibrary}
          assetUrl={assetUrl}
          onOpenEdit={async (item: MediaItem) => {
            await edit.saveDraft();
            // Prefer freshest library metadata (size/modifiedAt) after file ops.
            const fresh = useLibraryStore.getState().items.find((i) => i.id === item.id) ?? item;
            await edit.open(fresh);
          }}
        />
      )}

      {screen === "Batch" && (
        <BatchScreen
          items={batchItems}
          selectedIds={library.selectedIds}
          state={batch}
          onSetPattern={batch.setPattern}
          onSetFormat={batch.setFormat}
          onSetQuality={batch.setQuality}
          onSetStripMetadata={batch.setStripMetadata}
          onSetRemoveLocation={batch.setRemoveLocation}
          onSetMaxDimension={batch.setMaxDimension}
          onSetPreset={batch.setPreset}
          onChooseFolder={() => {
            void tauri.batch
              .chooseFolder()
              .then((folder) => {
                if (typeof folder === "string") batch.setOutputFolder(folder);
              })
              .catch((error) => {
                // Dismissing the native folder dialog is not an error.
                if (errorCode(error) !== "cancelled") {
                  // eslint-disable-next-line no-console
                  console.error("Could not choose an export folder", error);
                }
              });
          }}
          onOpenFolder={() => {
            if (batch.outputFolder) {
              tauri.items
                .openFolder(batch.outputFolder)
                .catch((error) => showErrorNotice(error, "Could not open folder"));
            }
          }}
          onExportBatch={batch.exportBatch}
          onCancelBatch={batch.cancelBatch}
          onReset={batch.reset}
          onOpenLibrary={() => setScreen("Library")}
          onReloadLibrary={library.loadLibrary}
          onClearSelection={library.clearSelection}
          onSelectAll={library.selectAll}
          onSetSelection={library.setSelectedIds}
          onRemoveItem={library.toggleSelection}
          assetUrl={assetUrl}
        />
      )}

      {screen === "Hidden" && (
        <HiddenScreen
          assetUrl={assetUrl}
          searchInputRef={searchInputRef}
          onContextMenu={openContextMenu}
          onNavigate={openScreen}
          onCreateAlbum={openAlbumDialog}
          onOpenAlbumPicker={(itemIds?: string[]) => openAlbumPicker(itemIds)}
          onRequestDeleteItems={(ids: string[]) => {
            itemPendingDeleteRef.current = { ids };
            setItemPendingDeleteCount(ids.length);
            setItemPendingDeleteSummary(null);
          }}
          onOpenEdit={async (item: MediaItem) => {
            if (item?.kind === "video") {
              openViewer(item.id, "Hidden", "hidden");
              return;
            }
            await edit.saveDraft();
            await edit.open(item);
            setScreen("Edit");
          }}
          onOpenViewer={(id?: string) => openViewer(id, "Hidden", "hidden")}
          onPlayBackground={(id: string) => playVideoInBackground(id, "hidden")}
        />
      )}

      {screen === "Duplicates" && (
        <>
          {duplicatesMode !== "files" && <RecentlyTrashed onRestore={restoreTrashedItems} />}
          <DuplicatesScreen
            groups={library.duplicates}
            scanned={library.duplicatesScanned}
            burstGroups={library.burstGroups}
            burstScanned={library.burstScanned}
            onSetBurstGroups={library.setBurstGroups}
            onSetBurstScanned={library.setBurstScanned}
            onClearBursts={library.clearBurstGroups}
            onScanSimilar={library.scanSimilar}
            mode={duplicatesMode}
            onModeChange={setDuplicatesMode}
            items={library.items}
            onScan={library.scanDuplicates}
            onClear={library.clearDuplicates}
            busy={library.busy}
            progress={library.progress ?? null}
            assetUrl={assetUrl}
            onRequestDeleteItems={(ids: string[]) => {
              // Gather what the confirmation needs to say *what* is going
              // away, and what an undo would need to put the files back.
              const idSet = new Set(ids);
              // Use the scan on screen: burst picks are not in the exact-duplicate groups.
              const groups = (
                duplicatesMode === "bursts" ? library.burstGroups : (library.duplicates ?? [])
              ) as Array<{ items?: MediaItem[] }>;
              const itemById = new Map<string, MediaItem>();
              for (const group of groups) {
                for (const item of group.items ?? []) itemById.set(item.id, item);
              }
              const undoItems = ids
                .map((id) => itemById.get(id))
                .filter((item): item is MediaItem => item != null);
              const movedBytes = undoItems.reduce((total, item) => total + (item.size || 0), 0);
              const affectedGroups = groups.filter((group) =>
                (group.items ?? []).some((item) => idSet.has(item.id)),
              ).length;
              const summary = `${affectedGroups} group${
                affectedGroups === 1 ? "" : "s"
              } · ${ids.length} file${ids.length === 1 ? "" : "s"} · ${formatBytesSimple(
                movedBytes,
              )} to Trash`;
              itemPendingDeleteRef.current = { ids, undoItems, summary };
              setItemPendingDeleteCount(ids.length);
              setItemPendingDeleteSummary(summary);
            }}
            onHideIds={async (ids: string[]) => {
              if (!ids.length) return;
              library.showNotice(`Hiding ${ids.length.toLocaleString()} item(s)…`);
              await library.setHiddenForIds(ids, true);
              library.showNotice(`Hidden ${ids.length.toLocaleString()} item(s).`);
              await library.scanDuplicates();
            }}
            onOpenItem={(id: string) => openViewer(id, "Duplicates")}
            onError={showErrorNotice}
            onFilesTrashed={() => void library.refresh()}
            folders={library.folders}
            scope={library.duplicateScope}
            onChangeScope={library.setDuplicateScope}
          />
        </>
      )}

      {screen === "Settings" && (
        <SettingsScreen
          onAddFolder={() => importFolder()}
          onAddSourcePath={(path) => importFolderPath(path)}
          onRemoveFolder={(folder: LibraryFolder) => setFolderPendingRemove(folder)}
          onRescan={() => {
            void rescanSources();
          }}
          onRescanFolder={(folder) => {
            void rescanSource(folder);
          }}
          onRemoveAllSources={() => setRemoveAllSourcesDialogOpen(true)}
        />
      )}
    </main>
  );
}
