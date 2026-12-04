use super::*;
use crate::commands::sidecar_location;
use crate::commands::xmp::parse_xmp;
use crate::commands::EditValues;

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("visto-{name}-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn an_image_too_large_for_memory_is_refused() {
    let dir = temp_dir("huge");
    let source = dir.join("huge.ppm");
    // A header only: 30000 x 30000 RGB would need 2.7 GB.
    std::fs::write(&source, b"P6\n30000 30000\n255\n").unwrap();

    let result = open_oriented(&source).map(|_| ());

    assert!(
        matches!(result, Err(image::ImageError::Limits(_))),
        "{result:?}"
    );
    std::fs::remove_dir_all(dir).ok();
}

#[test]
fn writing_a_new_file_never_replaces_one() {
    let dir = temp_dir("new-file");
    let path = dir.join("out.xmp");
    std::fs::write(&path, "from another app").unwrap();

    assert!(write_new_file(&path, b"ours").is_err());

    assert_eq!(std::fs::read_to_string(&path).unwrap(), "from another app");
    std::fs::remove_dir_all(dir).ok();
}

fn export(
    source: &Path,
    kind: MediaKind,
    format: &str,
    exposure: i32,
) -> Result<PathBuf, CommandError> {
    export_with(source, kind, format, exposure, false)
}

fn export_with(
    source: &Path,
    kind: MediaKind,
    format: &str,
    exposure: i32,
    strip_metadata: bool,
) -> Result<PathBuf, CommandError> {
    let request = BatchExportRequest {
        strip_metadata,
        look: Some(EditValues {
            exposure,
            ..Default::default()
        }),
        ..plain_request(format)
    };
    export_request(source, kind, request)
}

fn plain_request(format: &str) -> BatchExportRequest {
    BatchExportRequest {
        pattern: "out".to_string(),
        format: format.to_string(),
        quality: 0.9,
        ..Default::default()
    }
}

fn without_location(format: &str) -> BatchExportRequest {
    BatchExportRequest {
        remove_location: true,
        ..plain_request(format)
    }
}

fn export_request(
    source: &Path,
    kind: MediaKind,
    request: BatchExportRequest,
) -> Result<PathBuf, CommandError> {
    let item = BatchExportItem {
        id: "1".to_string(),
        source_path: source.to_string_lossy().to_string(),
        index: 0,
        kind: Some(kind),
        date: None,
    };
    let folder = source.parent().unwrap();
    export_batch_item(&item, &request, folder, 90, &mut used_stems(folder))
}

fn gray_png(folder: &Path) -> PathBuf {
    let path = folder.join("gray.png");
    image::RgbImage::from_pixel(16, 8, image::Rgb([80, 80, 80]))
        .save(&path)
        .unwrap();
    path
}

fn brightness(path: &Path) -> u8 {
    image::open(path).unwrap().to_rgb8().get_pixel(2, 2)[0]
}

#[test]
fn look_is_applied_even_when_keeping_the_source_format() {
    let folder = temp_dir("look");
    let source = gray_png(&folder);
    let output = export(&source, MediaKind::Photo, "source", 50).unwrap();
    assert!(brightness(&output) > 110);
    assert_eq!(brightness(&source), 80, "the original is untouched");
    std::fs::remove_dir_all(&folder).ok();
}

#[test]
fn empty_look_still_copies_and_videos_refuse_a_real_one() {
    let folder = temp_dir("look-copy");
    let source = gray_png(&folder);
    let output = export(&source, MediaKind::Photo, "source", 0).unwrap();
    assert_eq!(
        std::fs::read(&output).unwrap(),
        std::fs::read(&source).unwrap()
    );
    export(&source, MediaKind::Video, "source", 50).expect_err("videos cannot be adjusted");
    std::fs::remove_dir_all(&folder).ok();
}

#[cfg(target_os = "macos")]
#[test]
fn look_is_applied_to_heic_decoded_by_sips() {
    let folder = temp_dir("look-heic");
    let source = folder.join("gray.heic");
    let made = std::process::Command::new("/usr/bin/sips")
        .args(["-s", "format", "heic"])
        .arg(gray_png(&folder))
        .arg("--out")
        .arg(&source)
        .output()
        .unwrap();
    assert!(made.status.success());
    for format in ["jpeg", "png"] {
        let output = export(&source, MediaKind::Photo, format, 50).unwrap();
        assert!(brightness(&output) > 110, "{format} ignored the look");
    }
    std::fs::remove_dir_all(&folder).ok();
}

#[test]
fn converting_applies_exif_orientation() {
    let folder = temp_dir("orientation");
    let source = folder.join("sideways.jpg");
    let mut jpeg = Vec::new();
    image::RgbImage::from_pixel(16, 8, image::Rgb([80, 80, 80]))
        .write_to(
            &mut std::io::Cursor::new(&mut jpeg),
            image::ImageFormat::Jpeg,
        )
        .unwrap();
    // APP1 Exif segment holding only Orientation = 6 (rotate 90 degrees).
    let mut app1 = vec![0xFF, 0xE1, 0x00, 0x22];
    app1.extend_from_slice(b"Exif\0\0MM\0\x2A\0\0\0\x08\0\x01");
    app1.extend_from_slice(&[0x01, 0x12, 0, 3, 0, 0, 0, 1, 0, 6, 0, 0, 0, 0, 0, 0]);
    jpeg.splice(2..2, app1);
    std::fs::write(&source, jpeg).unwrap();

    for format in ["png", "jpeg"] {
        let output = export(&source, MediaKind::Photo, format, 0).unwrap();
        let turned = open_oriented(&output).unwrap().0;
        assert_eq!(turned.dimensions(), (8, 16), "{format}");
    }
    // sips builds the HEIC from the tagged JPEG, then decodes it again for the look.
    #[cfg(target_os = "macos")]
    {
        let heic = folder.join("sideways.heic");
        let made = std::process::Command::new("/usr/bin/sips")
            .args(["-s", "format", "heic"])
            .arg(&source)
            .arg("--out")
            .arg(&heic)
            .output()
            .unwrap();
        assert!(made.status.success());
        for format in ["png", "jpeg"] {
            let output = export(&heic, MediaKind::Photo, format, 50).unwrap();
            let turned = open_oriented(&output).unwrap().0;
            assert_eq!(turned.dimensions(), (8, 16), "HEIC to {format}");
        }
    }
    std::fs::remove_dir_all(&folder).ok();
}

/// Only the colour space signature matters to the pipeline.
fn test_profile() -> Vec<u8> {
    let mut profile = vec![0; 128];
    profile[16..20].copy_from_slice(b"RGB ");
    profile
}

const OLD_LONGITUDE: u32 = 0x1234_5678 % 180;

/// The longitude of `tagged_jpeg` as its EXIF stores it, in either byte order.
fn holds_old_gps_bytes(path: &Path) -> bool {
    let bytes = std::fs::read(path).unwrap();
    [u32::to_be_bytes, u32::to_le_bytes].iter().any(|order| {
        let rationals: Vec<u8> = [OLD_LONGITUDE, 1, 0, 1, 0, 1]
            .into_iter()
            .flat_map(order)
            .collect();
        contains(&bytes, &rationals)
    })
}

/// Writes the sidecar Edit metadata would, with `location` as the item's location.
fn edit_location(source: &Path, location: Option<(f64, f64)>) {
    let meta = XmpMetadata {
        title: Some("Edited".to_string()),
        latitude: location.map(|at| at.0),
        longitude: location.map(|at| at.1),
        location_cleared: location.is_none(),
        ..Default::default()
    };
    std::fs::write(sidecar_path(source), render_xmp(&meta)).unwrap();
}

fn assert_old_location_gone(output: &Path, label: &str) {
    assert!(
        !holds_old_gps_bytes(output),
        "{label}: old GPS bytes remain"
    );
    let exif = read_exif(output).unwrap_or_else(|| panic!("{label}: no EXIF"));
    assert_eq!(exif_location(&exif), None, "{label}");
    for tag in [exif::Tag::DateTimeOriginal, exif::Tag::Model] {
        assert!(
            exif.get_field(tag, exif::In::PRIMARY).is_some(),
            "{label}: {tag}"
        );
    }
}

#[test]
fn a_cleared_or_changed_location_leaves_no_old_gps_in_the_export() {
    for location in [None, Some((37.5, -122.25))] {
        let folder = temp_dir("old-gps");
        let source = tagged_jpeg(&folder);
        assert!(holds_old_gps_bytes(&source), "the fixture holds GPS");
        let original = std::fs::read(&source).unwrap();
        edit_location(&source, location);
        // Exposure 0 keeps the source as a rewritten copy, the rest re-encode.
        for (format, exposure) in [("source", 0), ("jpeg", 20), ("png", 0), ("webp", 0)] {
            let output = export(&source, MediaKind::Photo, format, exposure).unwrap();
            assert_old_location_gone(&output, &format!("{format} {location:?}"));
            let bytes = std::fs::read(&output).unwrap();
            assert!(!contains(&bytes, b"thumbnail"), "{format} kept a thumbnail");
            let sidecar = std::fs::read_to_string(sidecar_path(&output)).unwrap();
            assert!(!sidecar.contains("LocationCleared"), "{format}");
            assert_eq!(parse_xmp(&sidecar).latitude.is_some(), location.is_some());
        }
        assert_eq!(std::fs::read(&source).unwrap(), original);
        std::fs::remove_dir_all(&folder).ok();
    }
}

#[test]
fn an_unchanged_location_still_copies_byte_for_byte() {
    let folder = temp_dir("same-gps");
    let source = tagged_jpeg(&folder);
    let held = exif_location(&read_exif(&source).unwrap()).unwrap();
    edit_location(&source, Some(held));
    let output = export(&source, MediaKind::Photo, "source", 0).unwrap();
    assert_eq!(
        std::fs::read(&output).unwrap(),
        std::fs::read(&source).unwrap()
    );
    let encoded = export(&source, MediaKind::Photo, "png", 0).unwrap();
    assert!(holds_old_gps_bytes(&encoded));
    std::fs::remove_dir_all(&folder).ok();
}

#[test]
fn an_unstated_location_stays_unstated_in_the_export() {
    let folder = temp_dir("unstated-gps");
    let source = tagged_jpeg(&folder);
    // What a title edit on the file's RAW or video partner writes.
    let meta = XmpMetadata {
        title: Some("Edited".to_string()),
        location_unstated: true,
        ..Default::default()
    };
    std::fs::write(sidecar_path(&source), render_xmp(&meta)).unwrap();
    let output = export(&source, MediaKind::Photo, "source", 0).unwrap();
    assert!(holds_old_gps_bytes(&output));
    assert!(sidecar_location(&output).is_none());
    std::fs::remove_dir_all(&folder).ok();
}

#[test]
fn another_apps_sidecar_without_gps_does_not_clear_the_location() {
    let folder = temp_dir("foreign-gps");
    let source = tagged_jpeg(&folder);
    std::fs::write(sidecar_path(&source), "<x:xmpmeta xmp:Rating=\"3\"/>").unwrap();
    let output = export(&source, MediaKind::Photo, "source", 0).unwrap();
    assert!(holds_old_gps_bytes(&output));
    std::fs::remove_dir_all(&folder).ok();
}

#[test]
fn a_copy_that_cannot_be_cleaned_is_refused() {
    let folder = temp_dir("old-gps-refused");
    let jpeg = tagged_jpeg(&folder);
    let tagged = std::fs::read(&jpeg).unwrap();
    let png = export(&jpeg, MediaKind::Photo, "png", 0).unwrap();
    let with_tail = |name: &str, tail: &[u8]| {
        let path = folder.join(name);
        std::fs::write(&path, [&tagged[..], tail].concat()).unwrap();
        path
    };
    let xmp = with_tail("xmp.jpg", b"exif:GPSLatitude=\"48,0N\"");
    let motion = with_tail("motion.jpg", b"\0\0\0\x18ftypmp42");
    let video = folder.join("clip.mov");
    let atom = |kind: &[u8], body: &[u8]| {
        [&(body.len() as u32 + 8).to_be_bytes()[..], kind, body].concat()
    };
    let xyz = atom(b"\xa9xyz", b"\0\x12\x15\xc7+37.7749-122.4194/");
    std::fs::write(&video, atom(b"moov", &atom(b"udta", &xyz))).unwrap();

    for (source, kind) in [
        (png, MediaKind::Photo),
        (xmp, MediaKind::Photo),
        (motion, MediaKind::Photo),
        (video, MediaKind::Video),
    ] {
        edit_location(&source, None);
        let before = std::fs::read_dir(&folder).unwrap().count();
        let error = export(&source, kind, "source", 0).expect_err("the location would leak");
        assert!(error.message.contains("location"), "{}", error.message);
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), before);
    }
    // A title edit on a video, which never claimed to clear anything.
    let titled = XmpMetadata {
        title: Some("Edited".to_string()),
        ..Default::default()
    };
    let clip = folder.join("clip.mov");
    std::fs::write(sidecar_path(&clip), render_xmp(&titled)).unwrap();
    export(&clip, MediaKind::Video, "source", 0).unwrap();
    std::fs::remove_dir_all(&folder).ok();
}

#[test]
fn an_unreadable_raw_is_refused_only_for_a_new_location() {
    let folder = temp_dir("unreadable-raw");
    let raw = folder.join("unreadable.cr3");
    std::fs::write(&raw, b"\0\0\0\x18ftypcrx ").unwrap();
    // A title edit: there was never a location the app could show or clear.
    edit_location(&raw, None);
    export(&raw, MediaKind::Raw, "source", 0).unwrap();
    edit_location(&raw, Some((37.5, -122.25)));
    export(&raw, MediaKind::Raw, "source", 0).expect_err("it may hold an old location");
    std::fs::remove_dir_all(&folder).ok();
}

#[test]
fn remove_location_drops_gps_and_keeps_everything_else() {
    let folder = temp_dir("remove-location");
    let source = tagged_jpeg(&folder);
    let original = std::fs::read(&source).unwrap();
    for format in ["source", "jpeg", "png"] {
        let output = export_request(&source, MediaKind::Photo, without_location(format)).unwrap();
        assert_old_location_gone(&output, format);
        assert!(!sidecar_path(&output).exists());
    }

    // A location set with Edit metadata stays out of the export's sidecar too.
    edit_location(&source, Some((37.5, -122.25)));
    let output = export_request(&source, MediaKind::Photo, without_location("source")).unwrap();
    assert_old_location_gone(&output, "edited");
    let sidecar = read_xmp_sidecar(&output).unwrap();
    assert_eq!(sidecar.title.as_deref(), Some("Edited"));
    assert_eq!((sidecar.latitude, sidecar.longitude), (None, None));

    let stripped = BatchExportRequest {
        strip_metadata: true,
        ..without_location("source")
    };
    let output = export_request(&source, MediaKind::Photo, stripped).unwrap();
    assert!(read_exif(&output).is_none() && !sidecar_path(&output).exists());

    assert_eq!(std::fs::read(&source).unwrap(), original);
    std::fs::remove_dir_all(&folder).ok();
}

#[test]
fn remove_location_refuses_what_it_cannot_clean() {
    let folder = temp_dir("remove-location-refused");
    let png = gray_png(&folder);
    let video = folder.join("clip.mkv");
    std::fs::write(&video, b"a container that is not inspected").unwrap();
    let before = std::fs::read_dir(&folder).unwrap().count();
    for (source, kind) in [(&png, MediaKind::Photo), (&video, MediaKind::Video)] {
        export_request(source, kind, without_location("source")).expect_err("not promised");
    }
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), before);
    std::fs::remove_dir_all(&folder).ok();
}

#[test]
fn clearing_the_location_as_the_only_edit_removes_it() {
    let folder = temp_dir("only-cleared");
    let source = tagged_jpeg(&folder);
    std::fs::write(
        sidecar_path(&source),
        render_xmp(&XmpMetadata {
            location_cleared: true,
            ..Default::default()
        }),
    )
    .unwrap();
    for format in ["source", "png"] {
        let output = export(&source, MediaKind::Photo, format, 0).unwrap();
        assert_old_location_gone(&output, format);
        assert!(!sidecar_path(&output).exists());
    }
    std::fs::remove_dir_all(&folder).ok();
}

#[cfg(target_os = "macos")]
#[test]
fn sips_fallback_drops_an_old_location() {
    let folder = temp_dir("old-gps-heic");
    let source = folder.join("tagged.heic");
    let made = std::process::Command::new("/usr/bin/sips")
        .args(["-s", "format", "heic"])
        .arg(tagged_jpeg(&folder))
        .arg("--out")
        .arg(&source)
        .output()
        .unwrap();
    assert!(made.status.success());
    edit_location(&source, None);
    // Exposure 0 would otherwise take the direct sips path, which copies the metadata.
    for exposure in [0, 20] {
        for format in ["jpeg", "png", "webp"] {
            let label = format!("HEIC to {format}, exposure {exposure}");
            let output = export(&source, MediaKind::Photo, format, exposure).unwrap();
            assert_old_location_gone(&output, &label);
        }
    }
    export(&source, MediaKind::Photo, "source", 0).expect_err("HEIC copies are not rewritten");
    std::fs::remove_file(sidecar_path(&source)).unwrap();
    let output = export_request(&source, MediaKind::Photo, without_location("jpeg")).unwrap();
    assert_old_location_gone(&output, "HEIC, Remove location");
    std::fs::remove_dir_all(&folder).ok();
}

/// A 16x8 JPEG tagged Orientation = 6, with a capture date, camera and GPS.
fn tagged_jpeg(folder: &Path) -> PathBuf {
    use exif::{experimental::Writer, Field, In, Rational, Tag, Value};
    let field = |tag, value| Field {
        tag,
        ifd_num: In::PRIMARY,
        value,
    };
    let text = |value: &str| Value::Ascii(vec![value.as_bytes().to_vec()]);
    let degrees = |value| {
        Value::Rational(vec![
            Rational {
                num: value,
                denom: 1,
            },
            Rational { num: 0, denom: 1 },
            Rational { num: 0, denom: 1 },
        ])
    };
    let fields = [
        field(Tag::Orientation, Value::Short(vec![6])),
        field(Tag::Model, text("VistoCam")),
        field(Tag::DateTimeOriginal, text("2020:05:17 10:20:30")),
        field(Tag::GPSLatitudeRef, text("N")),
        field(Tag::GPSLatitude, degrees(48)),
        field(Tag::GPSLongitudeRef, text("E")),
        field(Tag::GPSLongitude, degrees(OLD_LONGITUDE)),
    ];
    let mut writer = Writer::new();
    fields.iter().for_each(|field| writer.push_field(field));
    writer.set_jpeg(b"thumbnail", In::THUMBNAIL);
    let mut tiff = std::io::Cursor::new(Vec::new());
    writer.write(&mut tiff, false).unwrap();

    let path = folder.join("tagged.jpg");
    let file = std::fs::File::create(&path).unwrap();
    let mut encoder = JpegEncoder::new(file);
    encoder.set_exif_metadata(tiff.into_inner()).unwrap();
    encoder.set_icc_profile(test_profile()).unwrap();
    encoder
        .encode_image(&image::RgbImage::from_pixel(
            16,
            8,
            image::Rgb([80, 80, 80]),
        ))
        .unwrap();
    path
}

fn read_exif(path: &Path) -> Option<exif::Exif> {
    let mut reader = std::io::BufReader::new(std::fs::File::open(path).unwrap());
    exif::Reader::new().read_from_container(&mut reader).ok()
}

fn assert_metadata_kept(path: &Path, label: &str) {
    use exif::{In, Tag};
    let exif = read_exif(path).unwrap_or_else(|| panic!("{label}: no EXIF"));
    for tag in [Tag::DateTimeOriginal, Tag::Model, Tag::GPSLatitude] {
        assert!(exif.get_field(tag, In::PRIMARY).is_some(), "{label}: {tag}");
    }
    // Upright once: a stale tag on rotated pixels would turn it a second time.
    let turned = open_oriented(path).unwrap().0;
    assert_eq!(turned.dimensions(), (8, 16), "{label}");
}

fn profile_of(path: &Path) -> Option<Vec<u8>> {
    open_oriented(path).unwrap().1.icc
}

#[test]
fn exif_too_large_for_jpeg_fails_instead_of_corrupting() {
    let folder = temp_dir("metadata-large");
    let embedded = Embedded {
        exif: Some(vec![0; MAX_JPEG_EXIF + 1]),
        icc: None,
    };
    let image = DynamicImage::new_rgb8(2, 2);
    write_batch_jpeg(image, &folder.join("large.jpg"), 90, embedded)
        .expect_err("the segment length would overflow");
    std::fs::remove_dir_all(&folder).ok();
}

#[test]
fn re_encoding_keeps_metadata_unless_stripping() {
    let folder = temp_dir("metadata");
    let source = tagged_jpeg(&folder);
    for format in ["jpeg", "png", "webp"] {
        let kept = export_with(&source, MediaKind::Photo, format, 20, false).unwrap();
        assert_metadata_kept(&kept, format);
        let exif = read_exif(&kept).unwrap();
        assert!(
            exif.fields()
                .all(|field| field.ifd_num != exif::In::THUMBNAIL),
            "{format} kept the unedited thumbnail"
        );
        assert_eq!(profile_of(&kept), Some(test_profile()), "{format}");
        let stripped = export_with(&source, MediaKind::Photo, format, 20, true).unwrap();
        assert!(read_exif(&stripped).is_none(), "{format} kept EXIF");
        assert_eq!(profile_of(&stripped), Some(test_profile()), "{format}");
    }
    std::fs::remove_dir_all(&folder).ok();
}

#[cfg(target_os = "macos")]
#[test]
fn sips_fallback_keeps_metadata_unless_stripping() {
    let folder = temp_dir("metadata-heic");
    let source = folder.join("tagged.heic");
    let made = std::process::Command::new("/usr/bin/sips")
        .args(["-s", "format", "heic"])
        .arg(tagged_jpeg(&folder))
        .arg("--out")
        .arg(&source)
        .output()
        .unwrap();
    assert!(made.status.success());
    // Exposure 0 takes the direct sips path for JPEG and PNG.
    for exposure in [0, 20] {
        for format in ["jpeg", "png", "webp"] {
            let label = format!("HEIC to {format}, exposure {exposure}");
            let kept = export_with(&source, MediaKind::Photo, format, exposure, false).unwrap();
            assert_metadata_kept(&kept, &label);
            let stripped = export_with(&source, MediaKind::Photo, format, exposure, true).unwrap();
            let leaked = read_exif(&stripped).is_some_and(|exif| {
                [
                    exif::Tag::DateTimeOriginal,
                    exif::Tag::Model,
                    exif::Tag::GPSLatitude,
                ]
                .into_iter()
                .any(|tag| exif.get_field(tag, exif::In::PRIMARY).is_some())
            });
            assert!(!leaked, "{label}: stripped export still has metadata");
        }
    }
    std::fs::remove_dir_all(&folder).ok();
}

#[test]
fn export_carries_metadata_edits_from_the_sidecar() {
    let folder = temp_dir("sidecar");
    let source = tagged_jpeg(&folder);
    let meta = XmpMetadata {
        captured_at: Some(1_700_000_000_000),
        title: Some("Edited title".to_string()),
        keywords: vec!["coast".to_string()],
        latitude: Some(37.5),
        longitude: Some(-122.25),
        location_cleared: false,
        location_unstated: false,
    };
    std::fs::write(sidecar_path(&source), render_xmp(&meta)).unwrap();
    std::fs::write(folder.join("out.xmp"), "from another app").unwrap();

    let mut stripped = Vec::new();
    // Exposure 0 copies byte-for-byte, 20 re-encodes.
    for exposure in [0, 20] {
        let output = export(&source, MediaKind::Photo, "source", exposure).unwrap();
        assert_eq!(read_xmp_sidecar(&output), Some(meta.clone()), "{exposure}");
        assert_ne!(output.file_name().unwrap(), "out.jpg");
        stripped.push(export_with(&source, MediaKind::Photo, "png", exposure, true).unwrap());
    }
    assert_eq!(
        std::fs::read_to_string(folder.join("out.xmp")).unwrap(),
        "from another app"
    );
    // Checked last, so later sidecars must not attach to earlier stripped files.
    for path in stripped {
        assert!(
            !sidecar_path(&path).exists(),
            "stripped {path:?} has a sidecar"
        );
    }
    std::fs::remove_dir_all(&folder).ok();
}

#[test]
fn a_batch_never_shares_a_sidecar_between_exports() {
    let folder = temp_dir("sidecar-names");
    let mut used = HashSet::new();
    let mut name = |file: &str, sidecar| {
        let path = unique_batch_path(&folder, file, sidecar, &mut used);
        path.file_name().unwrap().to_string_lossy().into_owned()
    };
    assert_eq!(name("a.jpg", true), "a.jpg");
    assert_eq!(name("A.png", true), "A-2.png");
    assert_eq!(name("a.webp", false), "a-3.webp");
    assert_eq!(name("b.jpg", false), "b.jpg");
    assert_eq!(name("b.png", false), "b.png");
    assert_eq!(name("b.webp", true), "b-2.webp");
    std::fs::remove_dir_all(&folder).ok();
}

#[test]
fn zero_byte_export_is_reclaimed_but_finished_files_are_not() {
    let folder = temp_dir("zero-byte");
    let destination = folder.join("photo_001.png");
    std::fs::write(&destination, b"").expect("write empty placeholder");

    let mut used = HashSet::new();
    let path = unique_batch_path(&folder, "photo_001.png", false, &mut used);
    assert_eq!(path.file_name().unwrap(), "photo_001.png");

    std::fs::write(&destination, b"finished").expect("write finished export");
    let mut used = HashSet::new();
    let path = unique_batch_path(&folder, "photo_001.png", false, &mut used);
    assert_eq!(path.file_name().unwrap(), "photo_001-2.png");

    std::fs::remove_dir_all(&folder).ok();
}
