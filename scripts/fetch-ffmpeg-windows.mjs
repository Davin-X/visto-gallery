// Fetch the Windows `ffmpeg` and `ffprobe` the installer ships, into src-tauri/binaries/.
// An LGPL build (no GPL or nonfree parts), matching the licensing of the macOS sidecars.
// Its DLLs and licence go to binaries/windows-lib/, which tauri.windows.conf.json bundles.
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { copyFileSync, mkdirSync, mkdtempSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

// BtbN keeps month-end builds for two years: move to a newer one before this is pruned.
const TAG = "autobuild-2026-11-30-12-45";
const NAME = "ffmpeg-n8.1.3-1018-g945159fc5b-win64-lgpl-shared-8.1";
const SHA256 = "ee25bbe9f737686b2184ff119cada3f3db3371e73d9a5839c63feaee84537d4e";
const URL_BASE = "https://github.com/BtbN/FFmpeg-Builds/releases";

const out = fileURLToPath(new URL("../src-tauri/binaries/", import.meta.url));
const lib = join(out, "windows-lib");
const work = mkdtempSync(join(tmpdir(), "visto-ffmpeg-"));

try {
  const response = await fetch(`${URL_BASE}/download/${TAG}/${NAME}.zip`);
  if (!response.ok) throw new Error(`download failed: HTTP ${response.status}`);
  const zip = Buffer.from(await response.arrayBuffer());
  const actual = createHash("sha256").update(zip).digest("hex");
  if (actual !== SHA256) throw new Error(`checksum mismatch: expected ${SHA256}, got ${actual}`);
  writeFileSync(join(work, "ffmpeg.zip"), zip);
  // Windows' own tar reads zip files; Git's GNU tar, which may come first on PATH, does not.
  const tar = join(process.env.SystemRoot ?? "C:\\Windows", "System32", "tar.exe");
  execFileSync(tar, ["-xf", "ffmpeg.zip"], { cwd: work, stdio: "inherit" });

  rmSync(lib, { recursive: true, force: true });
  mkdirSync(lib, { recursive: true });
  const bin = join(work, NAME, "bin");
  // shortcut: x64 only, add the winarm64 build when the app ships for ARM.
  for (const tool of ["ffmpeg", "ffprobe"]) {
    copyFileSync(join(bin, `${tool}.exe`), join(out, `${tool}-x86_64-pc-windows-msvc.exe`));
  }
  for (const dll of readdirSync(bin).filter((file) => file.endsWith(".dll"))) {
    copyFileSync(join(bin, dll), join(lib, dll));
  }
  copyFileSync(join(work, NAME, "LICENSE.txt"), join(lib, "FFMPEG-LICENSE.txt"));
  writeFileSync(
    join(lib, "FFMPEG-SOURCE.txt"),
    `ffmpeg.exe, ffprobe.exe and the DLLs beside them are an unmodified LGPL build of FFmpeg\n` +
      `(https://ffmpeg.org): ${NAME}\n` +
      `Build and build scripts: ${URL_BASE}/tag/${TAG}\n` +
      `Source: https://github.com/FFmpeg/FFmpeg/commit/945159fc5b\n`,
  );
  console.log(`ffmpeg ready in ${out}`);
} finally {
  rmSync(work, { recursive: true, force: true });
}
