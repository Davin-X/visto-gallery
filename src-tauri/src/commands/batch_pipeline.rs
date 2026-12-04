//! Batch export helpers (filename rendering, image conversion/copy).

use std::collections::HashSet;
use std::io::Write;
use std::path::{Path, PathBuf};

use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::codecs::webp::WebPEncoder;
use image::metadata::Orientation;
use image::{DynamicImage, GenericImageView, ImageDecoder, ImageEncoder};
use time::OffsetDateTime;

use crate::errors::{CommandError, ErrorCode};
use uuid::Uuid;

use crate::commands::media::{apply_color_adjustments, has_color_adjustments};
use crate::commands::xmp::{
    read_xmp_sidecar, render_xmp, sidecar_location, sidecar_path, XmpMetadata,
};
use crate::commands::{exif_location, BatchExportItem, BatchExportRequest};
use crate::media_kind::MediaKind;

pub(crate) fn sanitize_batch_name(value: &str) -> String {
    let cleaned: String = value
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' => '-',
            c if c.is_control() => '-',
            c => c,
        })
        .collect();
    let trimmed = cleaned.trim().trim_matches('.').trim().to_string();
    if trimmed.is_empty() {
        "export".to_string()
    } else {
        trimmed
    }
}

pub(crate) fn batch_output_extension(format: &str, source: &Path) -> String {
    match format {
        "jpeg" => "jpg".to_string(),
        "png" => "png".to_string(),
        "webp" => "webp".to_string(),
        _ => source
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| ext.to_ascii_lowercase())
            .filter(|ext| !ext.is_empty())
            .unwrap_or_else(|| "jpg".to_string()),
    }
}

pub(crate) fn batch_date_label(ms: i64) -> String {
    OffsetDateTime::from_unix_timestamp(ms / 1000)
        .map(|dt| {
            format!(
                "{:04}-{:02}-{:02}",
                dt.year(),
                u8::from(dt.month()),
                dt.day()
            )
        })
        .unwrap_or_else(|_| "unknown".to_string())
}

/// Render the filename pattern exactly the way the Batch screen previews it.
pub(crate) fn render_batch_filename(
    item: &BatchExportItem,
    pattern: &str,
    date_ms: Option<i64>,
    extension: &str,
) -> String {
    let source = Path::new(&item.source_path);
    let stem = source
        .file_stem()
        .and_then(|name| name.to_str())
        .unwrap_or("export");
    let number = format!("{:03}", item.index + 1);
    let date = date_ms
        .map(batch_date_label)
        .unwrap_or_else(|| "unknown".to_string());
    let template = if pattern.trim().is_empty() {
        "{name}_{number}"
    } else {
        pattern
    };

    let rendered = template
        .replace("{name}", &sanitize_batch_name(stem))
        .replace("{number}", &number)
        .replace("{date}", &date)
        .replace("{ext}", extension);
    let rendered = sanitize_batch_name(&rendered);

    // The pattern may include an extension; always finish with the extension
    // that matches the bytes we are about to write.
    let path = Path::new(&rendered);
    let existing_ext = path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if existing_ext.is_empty() {
        format!("{}.{}", rendered, extension)
    } else if existing_ext == extension || (extension == "jpg" && existing_ext == "jpeg") {
        rendered
    } else {
        let base = path
            .file_stem()
            .and_then(|name| name.to_str())
            .unwrap_or(&rendered);
        format!("{}.{}", sanitize_batch_name(base), extension)
    }
}

/// The lowercased name, the key for a sidecar written in this batch, and the key
/// for a stem that already has a file.
fn name_keys(file_name: &str) -> (String, String, String) {
    let name = file_name.to_ascii_lowercase();
    let xmp = sidecar_path(Path::new(&name))
        .to_string_lossy()
        .into_owned();
    let stem_used = format!("{xmp}/");
    (name, xmp, stem_used)
}

/// The stems `folder` already holds, so a new sidecar never describes an older file.
pub(crate) fn used_stems(folder: &Path) -> HashSet<String> {
    std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| {
            entry
                .metadata()
                .is_ok_and(|meta| meta.is_file() && meta.len() > 0)
        })
        .map(|entry| name_keys(&entry.file_name().to_string_lossy()).2)
        .collect()
}

/// Never overwrite an existing export (or a name used earlier in this batch).
/// A zero-byte file is treated as reclaimable: it is the leftover of an
/// interrupted run, not a finished export.
/// `sidecar` also reserves the `.xmp` name, which every file with that stem would read.
pub(crate) fn unique_batch_path(
    folder: &Path,
    file_name: &str,
    sidecar: bool,
    used: &mut HashSet<String>,
) -> PathBuf {
    let path = Path::new(file_name);
    let stem = path
        .file_stem()
        .and_then(|name| name.to_str())
        .unwrap_or("export");
    let extension = path.extension().and_then(|ext| ext.to_str()).unwrap_or("");

    let mut candidate = file_name.to_string();
    let mut suffix = 2;
    loop {
        let (name, xmp, stem_used) = name_keys(&candidate);
        // An existing `.xmp` would describe this export too, even a stripped one.
        let sidecar_taken = (sidecar && used.contains(&stem_used))
            || sidecar_path(&folder.join(&candidate))
                .symlink_metadata()
                .is_ok();
        if !used.contains(&name)
            && !used.contains(&xmp)
            && !sidecar_taken
            && !export_name_taken(folder, &candidate)
        {
            used.extend([name, stem_used]);
            if sidecar {
                used.insert(xmp);
            }
            break;
        }
        candidate = if extension.is_empty() {
            format!("{}-{}", stem, suffix)
        } else {
            format!("{}-{}.{}", stem, suffix, extension)
        };
        suffix += 1;
    }
    folder.join(candidate)
}

/// True when `candidate` already holds a finished file (or a directory) in
/// `folder`. Empty files do not count, so a failed earlier export can be
/// retried under the same name.
fn export_name_taken(folder: &Path, candidate: &str) -> bool {
    match std::fs::metadata(folder.join(candidate)) {
        Ok(meta) => meta.is_dir() || meta.len() > 0,
        Err(_) => false,
    }
}

pub(crate) fn resize_batch_image(image: DynamicImage, max_dimension: u32) -> DynamicImage {
    let (width, height) = image.dimensions();
    let longest = width.max(height);
    if longest == 0 || longest <= max_dimension {
        return image;
    }
    let scale = max_dimension as f64 / longest as f64;
    let next_width = ((width as f64) * scale).round().max(1.0) as u32;
    let next_height = ((height as f64) * scale).round().max(1.0) as u32;
    image.resize_exact(
        next_width,
        next_height,
        image::imageops::FilterType::Lanczos3,
    )
}

/// What a re-encode carries over from the source file.
#[derive(Default)]
pub(crate) struct Embedded {
    exif: Option<Vec<u8>>,
    icc: Option<Vec<u8>>,
}

fn embed(encoder: &mut impl ImageEncoder, embedded: Embedded) -> Result<(), CommandError> {
    let unsupported = |e: image::error::UnsupportedError| CommandError::internal(e.to_string());
    if let Some(exif) = embedded.exif {
        encoder.set_exif_metadata(exif).map_err(unsupported)?;
    }
    if let Some(icc) = embedded.icc {
        encoder.set_icc_profile(icc).map_err(unsupported)?;
    }
    Ok(())
}

/// The pixels are already upright, and the embedded thumbnail still shows the
/// unedited original, so reset the orientation tag and remove the thumbnail.
fn upright_exif(mut exif: Vec<u8>) -> Vec<u8> {
    if exif.starts_with(b"Exif\0\0") {
        exif.drain(..6);
    }
    if is_tiff(&exif) {
        let _ = Orientation::remove_from_exif_chunk(&mut exif);
        remove_thumbnail(&mut exif);
    }
    exif
}

/// Only a bare TIFF block has the offsets patched below.
fn is_tiff(bytes: &[u8]) -> bool {
    bytes.starts_with(b"II*\0") || bytes.starts_with(b"MM\0*")
}

fn tiff_uint(tiff: &[u8], at: usize, len: usize) -> Option<usize> {
    let bytes = tiff.get(at..at.checked_add(len)?)?;
    let fold = |value, byte: &u8| value << 8 | usize::from(*byte);
    Some(if tiff.starts_with(b"II") {
        bytes.iter().rev().fold(0, fold)
    } else {
        bytes.iter().fold(0, fold)
    })
}

fn blank(bytes: &mut [u8], from: usize, len: usize) {
    let end = from.saturating_add(len).min(bytes.len());
    if let Some(range) = bytes.get_mut(from..end) {
        range.fill(0);
    }
}

/// Blanks the directory at `first` with every value, image and directory it points to, so the
/// bytes are gone rather than only unlinked. Nothing moves. `None` when it cannot be followed.
fn blank_ifds(tiff: &mut [u8], first: usize, follow_next: bool) -> Option<()> {
    let mut pending = vec![first];
    while let Some(ifd) = pending.pop() {
        if ifd < 8 {
            if ifd == 0 {
                continue;
            }
            return None;
        }
        let count = tiff_uint(tiff, ifd, 2)?;
        if count == 0 {
            continue;
        }
        let end = ifd + 2 + count * 12;
        if follow_next {
            pending.push(tiff_uint(tiff, end, 4).unwrap_or(0));
        }
        let mut data = Vec::new();
        let (mut starts, mut lengths) = (Vec::new(), Vec::new());
        for entry in (ifd + 2..end).step_by(12) {
            let tag = tiff_uint(tiff, entry, 2)?;
            let unit = match tiff_uint(tiff, entry + 2, 2)? {
                1 | 2 | 6 | 7 => 1,
                3 | 8 => 2,
                4 | 9 | 11 | 13 => 4,
                5 | 10 | 12 => 8,
                _ => return None,
            };
            let values = tiff_uint(tiff, entry + 4, 4)?;
            let size = values.checked_mul(unit)?;
            let at = if size > 4 {
                let at = tiff_uint(tiff, entry + 8, 4)?;
                data.push((at, size));
                at
            } else {
                entry + 8
            };
            let numbers = || {
                (0..values.min(tiff.len() / unit))
                    .filter_map(|n| tiff_uint(tiff, at + n * unit, unit.min(4)))
                    .collect::<Vec<_>>()
            };
            match tag {
                // JPEG thumbnail, or the strips of an uncompressed one.
                0x0201 | 0x0111 => starts.extend(numbers()),
                0x0202 | 0x0117 => lengths.extend(numbers()),
                // Exif, GPS and interoperability directories.
                0x8769 | 0x8825 | 0xA005 => pending.extend(numbers()),
                _ => {}
            }
        }
        data.extend(starts.into_iter().zip(lengths));
        data.push((ifd, end - ifd));
        for (at, len) in data {
            blank(tiff, at, len);
        }
    }
    Some(())
}

/// IFD0 ends with the offset of the thumbnail directory; zero means there is none.
fn remove_thumbnail(tiff: &mut [u8]) {
    let slot =
        tiff_uint(tiff, 4, 4).and_then(|ifd| Some((ifd, ifd + 2 + tiff_uint(tiff, ifd, 2)? * 12)));
    let Some((ifd0, slot)) = slot else { return };
    if let Some(thumbnail) = tiff_uint(tiff, slot, 4).filter(|at| *at != ifd0) {
        // A thumbnail too broken to follow is still unlinked.
        let _ = blank_ifds(tiff, thumbnail, true);
    }
    blank(tiff, slot, 4);
}

/// Blanks the GPS directory of a TIFF block. `None` when its removal cannot be promised.
fn remove_gps(tiff: &mut [u8]) -> Option<()> {
    if !is_tiff(tiff) {
        return None;
    }
    let ifd0 = tiff_uint(tiff, 4, 4)?;
    for n in 0..tiff_uint(tiff, ifd0, 2)? {
        let entry = ifd0 + 2 + n * 12;
        if tiff_uint(tiff, entry, 2)? == 0x8825 {
            let gps = tiff_uint(tiff, entry + 8, 4)?;
            blank_ifds(tiff, gps, false)?;
        }
    }
    Some(())
}

fn contains(bytes: &[u8], needle: &[u8]) -> bool {
    bytes.windows(needle.len()).any(|window| window == needle)
}

/// Location written as XMP text, by the standard names or DJI's.
fn has_xmp_location(bytes: &[u8]) -> bool {
    [
        &b"GPSLatitude"[..],
        b"GPSLongitude",
        b"GpsLatitude",
        b"GpsLong",
    ]
    .iter()
    .any(|name| contains(bytes, name))
}

/// True when the user's metadata cleared or changed a location that `source` still holds, or
/// may hold in a form that cannot be read.
fn holds_old_location(source: &Path, kind: MediaKind) -> Result<bool, CommandError> {
    let Some(wanted) = sidecar_location(source) else {
        return Ok(false);
    };
    // The sidecar rounds to a millionth of a minute, far inside this.
    let differs = |held: (f64, f64)| {
        wanted.is_none_or(|new| (new.0 - held.0).abs() > 1e-6 || (new.1 - held.1).abs() > 1e-6)
    };
    if kind == MediaKind::Video {
        // shortcut: sees only the MP4/MOV location atoms, not other containers or GPS tracks; parse those when a camera's videos need it.
        let extension = source.extension().and_then(|ext| ext.to_str());
        return Ok(
            crate::media_dimensions::video_location(source, extension.unwrap_or(""))
                .is_some_and(differs),
        );
    }
    // shortcut: loads the whole file, as the EXIF reader already does for TIFF; scan in chunks if huge edited files exhaust memory.
    let bytes = std::fs::read(source)
        .map_err(|e| CommandError::io(format!("Could not read the file: {e}")))?;
    // Where the catalog's reader finds no location, the user cannot have cleared one.
    let sets_new = wanted.is_some();
    let mut reader = std::io::Cursor::new(&bytes);
    Ok(match exif::Reader::new().read_from_container(&mut reader) {
        Ok(exif) => match exif_location(&exif) {
            Some(held) => differs(held),
            None => sets_new && has_xmp_location(&bytes),
        },
        Err(exif::Error::NotFound(_)) => sets_new && has_xmp_location(&bytes),
        // Some RAW formats and damaged EXIF cannot be read, so nothing says an old location
        // is not in there.
        Err(_) => {
            sets_new
                && (kind == MediaKind::Raw
                    || is_tiff(&bytes)
                    || contains(&bytes, b"Exif\0\0")
                    || has_xmp_location(&bytes))
        }
    })
}

/// A copy of a JPEG with its GPS blanked in place. `None` when location could remain.
fn jpeg_without_gps(mut jpeg: Vec<u8>) -> Option<Vec<u8>> {
    if !jpeg.starts_with(&[0xFF, 0xD8]) {
        return None;
    }
    // Every EXIF block: the photo's own, and those of depth or gain-map images appended to it.
    let mut from = 0;
    while let Some(found) = jpeg[from..].windows(6).position(|w| w == b"Exif\0\0") {
        let at = from + found;
        from = at + 6;
        if !is_tiff(&jpeg[from..]) {
            continue;
        }
        let header = jpeg.get(at.checked_sub(4)?..at)?;
        if header[..2] != [0xFF, 0xE1] {
            return None;
        }
        let length = usize::from(u16::from_be_bytes([header[2], header[3]]));
        let tiff = jpeg.get_mut(from..at - 2 + length)?;
        remove_gps(tiff)?;
        // A thumbnail can carry EXIF of its own.
        remove_thumbnail(tiff);
    }
    // XMP is not rewritten, and an `ftyp` box is a motion photo's video, with its own location.
    (!has_xmp_location(&jpeg) && !contains(&jpeg, b"ftyp")).then_some(jpeg)
}

fn location_error(advice: &str) -> CommandError {
    CommandError::io(format!(
        "This file may hold a location that should not be exported, and VistoGallery can’t remove it from a copy. {advice}"
    ))
}

/// A JPEG APP1 segment holds 65535 bytes, including its length and "Exif\0\0".
const MAX_JPEG_EXIF: usize = 65_535 - 8;

pub(crate) fn write_batch_jpeg(
    image: DynamicImage,
    path: &Path,
    quality: u8,
    embedded: Embedded,
) -> Result<(), CommandError> {
    // The encoder would truncate the segment length and write a corrupt file.
    if embedded
        .exif
        .as_ref()
        .is_some_and(|exif| exif.len() > MAX_JPEG_EXIF)
    {
        return Err(CommandError::io(
            "This photo’s metadata is too large for JPEG. Choose PNG or WebP, or turn on Strip metadata."
                .to_string(),
        ));
    }
    let rgb = image.to_rgb8();
    let file = std::fs::File::create(path)
        .map_err(|e| CommandError::io(format!("Could not create the export file: {}", e)))?;
    let mut writer = std::io::BufWriter::new(file);
    let mut encoder = JpegEncoder::new_with_quality(&mut writer, quality);
    embed(&mut encoder, embedded)?;
    encoder
        .encode(
            &rgb,
            rgb.width(),
            rgb.height(),
            image::ExtendedColorType::Rgb8,
        )
        .map_err(|e| CommandError::io(format!("JPEG encoding failed: {}", e)))
}

pub(crate) fn write_batch_png(
    image: DynamicImage,
    path: &Path,
    embedded: Embedded,
) -> Result<(), CommandError> {
    let file = std::fs::File::create(path)
        .map_err(|e| CommandError::io(format!("Could not create the export file: {}", e)))?;
    let writer = std::io::BufWriter::new(file);
    let mut encoder =
        PngEncoder::new_with_quality(writer, CompressionType::Default, FilterType::Adaptive);
    embed(&mut encoder, embedded)?;
    encoder
        .write_image(
            image.as_bytes(),
            image.width(),
            image.height(),
            image.color().into(),
        )
        .map_err(|e| CommandError::io(format!("PNG encoding failed: {}", e)))
}

pub(crate) fn write_batch_webp(
    image: DynamicImage,
    path: &Path,
    embedded: Embedded,
) -> Result<(), CommandError> {
    let file = std::fs::File::create(path)
        .map_err(|e| CommandError::io(format!("Could not create the export file: {}", e)))?;
    let mut writer = std::io::BufWriter::new(file);
    let mut encoder = WebPEncoder::new_lossless(&mut writer);
    embed(&mut encoder, embedded)?;
    encoder
        .write_image(
            image.as_bytes(),
            image.width(),
            image.height(),
            image.color().into(),
        )
        .map_err(|e| CommandError::io(format!("WebP encoding failed: {}", e)))
}

/// macOS ImageIO can decode HEIC/HEIF and other formats the Rust `image`
/// crate cannot. `sips` exposes that pipeline on every Mac, so use it as a
/// fallback for JPEG/PNG targets.
pub(crate) fn write_batch_with_sips(
    source: &Path,
    output: &Path,
    extension: &str,
    quality: u8,
    max_dimension: Option<u32>,
) -> Result<(), CommandError> {
    let format = match extension {
        "jpg" | "jpeg" => "jpeg",
        "png" => "png",
        other => {
            return Err(CommandError::new(
                ErrorCode::UnsupportedFormat,
                format!("Unsupported fallback format: {}", other),
            ))
        }
    };

    let mut command = std::process::Command::new("/usr/bin/sips");
    if let Some(max) = max_dimension.filter(|dim| *dim > 0) {
        command.arg("-Z").arg(max.to_string());
    }
    command.arg("-s").arg("format").arg(format);
    if format == "jpeg" {
        command
            .arg("-s")
            .arg("formatOptions")
            .arg(quality.to_string());
    }
    let result = command
        .arg(source)
        .arg("--out")
        .arg(output)
        .output()
        .map_err(|e| CommandError::io(format!("Could not run the macOS image converter: {}", e)))?;

    if !result.status.success() || !output.exists() {
        let stderr = String::from_utf8_lossy(&result.stderr);
        let detail = stderr.trim();
        return Err(CommandError::new(
            ErrorCode::UnsupportedFormat,
            if detail.is_empty() {
                "macOS could not decode this image.".to_string()
            } else {
                detail.to_string()
            },
        ));
    }
    Ok(())
}

/// Decode with the EXIF orientation applied, and return what to carry over.
fn open_oriented(path: &Path) -> image::ImageResult<(DynamicImage, Embedded)> {
    let mut decoder = image::ImageReader::open(path)?
        .with_guessed_format()?
        .into_decoder()?;
    let orientation = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    // Unreadable metadata must not stop the export of readable pixels.
    let embedded = Embedded {
        exif: decoder.exif_metadata().ok().flatten().map(upright_exif),
        icc: decoder.icc_profile().ok().flatten(),
    };
    // `from_decoder` skips the memory limit that `image::open` enforces.
    image::Limits::default().reserve(decoder.total_bytes())?;
    let mut image = DynamicImage::from_decoder(decoder)?;
    image.apply_orientation(orientation);
    Ok((image, embedded))
}

pub(crate) fn export_batch_item(
    item: &BatchExportItem,
    request: &BatchExportRequest,
    folder: &Path,
    quality: u8,
    used: &mut HashSet<String>,
) -> Result<PathBuf, CommandError> {
    let source = Path::new(&item.source_path);
    if !source.is_file() {
        return Err(CommandError::internal(
            "Source file not found on disk.".to_string(),
        ));
    }

    let output_ext = batch_output_extension(&request.format, source);
    let date = item.date.or_else(|| {
        std::fs::metadata(source)
            .ok()
            .and_then(|meta| meta.modified().ok())
            .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|duration| duration.as_millis() as i64)
    });
    let file_name = render_batch_filename(item, &request.pattern, date, &output_ext);
    // Metadata edits live in the source's sidecar, not in its bytes.
    let sidecar = (!request.strip_metadata)
        .then(|| read_xmp_sidecar(source))
        .flatten()
        // The cleared mark describes the source; passed on, it would say a location was removed.
        // The unstated one is passed on, so the export's sidecar does not claim a clear either.
        .map(|meta| XmpMetadata {
            location_cleared: false,
            latitude: meta.latitude.filter(|_| !request.remove_location),
            longitude: meta.longitude.filter(|_| !request.remove_location),
            ..meta
        })
        .filter(|meta| {
            let empty = XmpMetadata {
                location_unstated: meta.location_unstated,
                ..Default::default()
            };
            *meta != empty
        })
        .map(|meta| render_xmp(&meta));
    let output_path = unique_batch_path(folder, &file_name, sidecar.is_some(), used);

    // Encode or copy into a temp sibling, then rename. A failed write leaves no
    // truncated file behind, so the name stays retryable.
    super::write_atomically(&output_path, |temp| {
        write_batch_output(item, request, folder, quality, &output_ext, temp)
    })?;

    if let Some(xml) = sidecar {
        if let Err(error) = write_new_file(&sidecar_path(&output_path), xml.as_bytes()) {
            // An export without its edits would look finished, so take it back.
            std::fs::remove_file(&output_path).ok();
            return Err(CommandError::io(format!(
                "Could not write the XMP sidecar: {error}"
            )));
        }
    }

    Ok(output_path)
}

/// Never replaces a file, and leaves nothing behind when the write fails.
fn write_new_file(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;
    file.write_all(bytes).inspect_err(|_| {
        std::fs::remove_file(path).ok();
    })
}

fn write_batch_output(
    item: &BatchExportItem,
    request: &BatchExportRequest,
    folder: &Path,
    quality: u8,
    output_ext: &str,
    output_path: &Path,
) -> Result<(), CommandError> {
    let source = Path::new(&item.source_path);
    let converting = request.format != "source";
    let resizing = request.max_dimension.map(|dim| dim > 0).unwrap_or(false);
    let kind = item.kind.unwrap_or(MediaKind::Photo);
    let look = request
        .look
        .as_ref()
        .filter(|look| has_color_adjustments(look));

    // The copy must not carry the source's GPS: all of it on request, else what the user edited away.
    let scrub =
        !request.strip_metadata && (request.remove_location || holds_old_location(source, kind)?);

    // Videos and RAW files cannot be decoded by the built-in image encoder.
    // They can still be renamed and copied without modification.
    if kind == MediaKind::Video || kind == MediaKind::Raw {
        // A video or RAW file cannot be checked well enough to promise it holds no location.
        if converting
            || resizing
            || request.strip_metadata
            || request.remove_location
            || look.is_some()
        {
            let message = if kind == MediaKind::Video {
                "Video conversion is not supported yet. Choose “Keep source format” and turn off the preset, resizing, Remove location and metadata stripping to copy videos."
            } else {
                "RAW conversion needs native macOS image support. Choose “Keep source format” and turn off the preset, resizing, Remove location and metadata stripping to copy RAW files."
            };
            return Err(CommandError::io(message.to_string()));
        }
        if scrub {
            return Err(location_error("It was not exported."));
        }
        std::fs::copy(source, output_path)
            .map_err(|e| CommandError::io(format!("Could not copy the file: {}", e)))?;
        return Ok(());
    }

    // A straight copy preserves the original bytes (and its metadata) exactly.
    if !converting && !resizing && !request.strip_metadata && look.is_none() {
        let copied = if scrub {
            let clean = std::fs::read(source)
                .map(jpeg_without_gps)
                .map_err(|e| CommandError::io(format!("Could not read the file: {e}")))?
                .ok_or_else(|| {
                    location_error("Choose JPEG, PNG, or WebP, or turn on Strip metadata.")
                })?;
            std::fs::write(output_path, clean)
        } else {
            std::fs::copy(source, output_path).map(drop)
        };
        copied.map_err(|e| CommandError::io(format!("Could not copy the file: {}", e)))?;
        return Ok(());
    }

    let (image, mut embedded) = match open_oriented(source) {
        Ok(decoded) => decoded,
        Err(decode_error) => {
            // HEIC/HEIF and some camera formats are only decodable through
            // macOS ImageIO. Fall back to `sips` when writing JPEG or PNG,
            // and use a temporary PNG when the target is WebP.
            // A look has to be applied here, so it also goes through a temporary PNG.
            // So do stripping and removing GPS: `sips` copies the metadata into what it writes.
            let direct = look.is_none()
                && !request.strip_metadata
                && !scrub
                && matches!(output_ext, "jpg" | "jpeg" | "png");
            let fallback_ext = match output_ext {
                "jpg" | "jpeg" | "png" if direct => output_ext,
                "jpg" | "jpeg" | "png" | "webp" => "png",
                _ => {
                    return Err(CommandError::new(
                        ErrorCode::UnsupportedFormat,
                        format!("Could not decode this image: {}", decode_error),
                    ))
                }
            };
            let target = if direct {
                output_path.to_path_buf()
            } else {
                folder.join(format!(".visto-gallery-{}.png", Uuid::new_v4()))
            };

            if let Err(fallback_error) = write_batch_with_sips(
                source,
                &target,
                fallback_ext,
                quality,
                request.max_dimension,
            ) {
                if !direct {
                    std::fs::remove_file(&target).ok();
                }
                return Err(CommandError::new(
                    ErrorCode::UnsupportedFormat,
                    format!(
                        "Could not decode this image: {} ({})",
                        decode_error, fallback_error
                    ),
                ));
            }

            if direct {
                return Ok(());
            }

            let decoded = open_oriented(&target);
            std::fs::remove_file(&target).ok();
            decoded.map_err(|e| {
                CommandError::internal(format!("Could not read the converted image: {}", e))
            })?
        }
    };
    if request.strip_metadata {
        embedded.exif = None;
    } else if scrub {
        // A new location is in the sidecar. EXIF that cannot be cleaned is left out whole.
        embedded.exif = embedded
            .exif
            .and_then(|mut exif| remove_gps(&mut exif).map(|()| exif));
    }
    // Pixels are written as RGB or gray, which only a matching profile describes.
    embedded.icc = embedded
        .icc
        .filter(|icc| image.color().has_color() && icc.get(16..20) == Some(b"RGB "));
    let image = match request.max_dimension.filter(|dim| *dim > 0) {
        Some(max_dimension) => resize_batch_image(image, max_dimension),
        None => image,
    };
    let image = match look {
        Some(look) => apply_color_adjustments(image, look),
        None => image,
    };

    match output_ext {
        "jpg" | "jpeg" => write_batch_jpeg(image, output_path, quality, embedded)?,
        "png" => write_batch_png(image, output_path, embedded)?,
        "webp" => write_batch_webp(image, output_path, embedded)?,
        other => {
            return Err(CommandError::internal(format!(
                "Can’t write .{} files yet. Choose JPEG, PNG, or WebP.",
                other
            )))
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests;
