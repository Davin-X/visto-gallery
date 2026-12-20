# Catalog, backups and recovery

VistoGallery indexes files in the folders you add. It stores your albums, Smart Albums, tags, ratings, favorites, settings and edit records in a SQLite catalog.

## Where data lives

| Data                               | Location                                                                            |
| ---------------------------------- | ----------------------------------------------------------------------------------- |
| Photos and videos                  | The source folders you added or the destination you chose during camera-card import |
| Catalog                            | `~/Library/Application Support/com.vistogallery.desktop/visto-gallery.db`           |
| Originals kept by Replace original | `edit-originals/` inside the same Application Support folder, when present          |
| Thumbnails and playback cache      | The app's cache, separate from the catalog and source folders                       |

**Replace original** writes the edit into the source file and keeps the saved original in app data. **Restore original** uses that saved copy. Catalog snapshots include edit records, while the saved original files live separately.

## Make a backup

- To back up your organization, use **Settings → Advanced → Save catalog backup…**. Choose a folder on another drive or in your regular backup.
- Before testing a development build or switching versions, quit every VistoGallery copy. In Finder, choose **Go → Go to Folder…** and enter `~/Library/Application Support/`. Copy the whole `com.vistogallery.desktop` folder to a dated backup location. This keeps the SQLite database, any associated SQLite files, and any saved edit originals together.
- Back up your media folders separately. Copy those folders to your destination if you are moving to another Mac. Use the app's root path mapping if the catalog points to different paths on the destination machine.

## Migration mismatch

If the error says **“migration … was previously applied but is missing in the resolved migrations”**, the catalog has already been opened by a build that included a schema change missing from the current build. An installed release and a development build with the same displayed version can contain different migrations because they come from different commits.

1. Quit VistoGallery and make a full app-data backup as described above.
2. Locate the newest compatible build you used with this catalog. If you built from a branch, rebuild from a commit that includes all the applied migrations, then open that app.
3. Confirm that **Library**, **Albums** and **Sources** open, and spot-check tags, ratings and saved edits.
4. If you need to return to an older release, use a backup from before the upgrade. Keep a separate copy of the newer catalog so you can reopen it in the compatible build later.

Keep the live database and its migration history intact during recovery. Reinstalling the same older app does not change which migrations it contains.

## Restore or relink

Use **Settings → Advanced → Restore catalog backup…** to validate and review a saved catalog before replacing the active one. VistoGallery makes a pre-restore snapshot and reports media missing at the saved paths. If an external drive is unplugged, reconnect it and check Sources before restoring. A moved library can be relinked with root path mapping.

[Back to the README](../README.md) · [Get help](../SUPPORT.md)
