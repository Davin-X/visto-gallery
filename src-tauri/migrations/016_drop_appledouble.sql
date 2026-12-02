-- Remove macOS AppleDouble files (`._name.jpg`) that older scans cataloged as
-- media. Finder writes them beside every file on exFAT/FAT/SMB volumes.
DELETE FROM media_items WHERE substr(name, 1, 2) = '._';
