//! Reading capture metadata out of a file.

use super::*;

/// Extract EXIF metadata from a file. Reusable by the scan path and the
/// `read_exif` command. Returns an `ExifData` with `metadata_error` set on
/// failure instead of propagating the error.
pub(crate) fn extract_exif(path: &std::path::Path) -> ExifData {
    let mut data = ExifData {
        captured_at: None,
        camera: None,
        lens: None,
        exposure: None,
        iso: None,
        aperture: None,
        focal_length: None,
        latitude: None,
        longitude: None,
        width: None,
        height: None,
        metadata_error: None,
    };

    let file = match std::fs::File::open(path) {
        Ok(f) => f,
        Err(e) => {
            data.metadata_error = Some(e.to_string());
            if let Some(filename) = path.file_name().and_then(|n| n.to_str()) {
                data.captured_at = parse_filename_timestamp(filename);
            }
            return data;
        }
    };
    let mut buf = std::io::BufReader::new(file);
    let exif_reader = exif::Reader::new();
    let exif = match exif_reader.read_from_container(&mut buf) {
        Ok(e) => e,
        Err(e) => {
            data.metadata_error = Some(e.to_string());
            if let Some(filename) = path.file_name().and_then(|n| n.to_str()) {
                data.captured_at = parse_filename_timestamp(filename);
            }
            return data;
        }
    };

    // Text fields are read as raw ASCII: `display_value()` wraps strings in
    // quotes and reformats dates, which broke both the stored names and the
    // capture-date parse.
    data.captured_at = [
        exif::Tag::DateTimeOriginal,
        exif::Tag::DateTimeDigitized,
        exif::Tag::DateTime,
    ]
    .into_iter()
    .find_map(|tag| exif_ascii(&exif, tag).and_then(|s| parse_exif_datetime(&s)))
    .or_else(|| {
        path.file_name()
            .and_then(|n| n.to_str())
            .and_then(parse_filename_timestamp)
    });
    data.camera = camera_name(
        exif_ascii(&exif, exif::Tag::Make),
        exif_ascii(&exif, exif::Tag::Model),
    );
    data.lens = exif_ascii(&exif, exif::Tag::LensModel);
    if let Some(f) = exif.get_field(exif::Tag::ExposureTime, exif::In::PRIMARY) {
        data.exposure = Some(f.display_value().to_string());
    }
    let with_unit = |tag| {
        exif.get_field(tag, exif::In::PRIMARY)
            .map(|f| f.display_value().with_unit(&exif).to_string())
    };
    data.aperture = with_unit(exif::Tag::FNumber);
    data.focal_length = with_unit(exif::Tag::FocalLength);
    if let Some(f) = exif.get_field(exif::Tag::PhotographicSensitivity, exif::In::PRIMARY) {
        if let exif::Value::Short(ref v) = f.value {
            if let Some(&x) = v.first() {
                data.iso = Some(x as i32);
            }
        }
    }
    if let Some(f) = exif.get_field(exif::Tag::PixelXDimension, exif::In::PRIMARY) {
        if let exif::Value::Long(ref v) = f.value {
            data.width = v.first().map(|&x| x as i32);
        }
    }
    if let Some(f) = exif.get_field(exif::Tag::PixelYDimension, exif::In::PRIMARY) {
        if let exif::Value::Long(ref v) = f.value {
            data.height = v.first().map(|&x| x as i32);
        }
    }

    // GPS: convert DMS rationals to decimal degrees.
    if let (Some(lat), Some(lon)) = (
        exif.get_field(exif::Tag::GPSLatitude, exif::In::PRIMARY),
        exif.get_field(exif::Tag::GPSLongitude, exif::In::PRIMARY),
    ) {
        let lat_ref =
            exif_ascii(&exif, exif::Tag::GPSLatitudeRef).unwrap_or_else(|| "N".to_string());
        let lon_ref =
            exif_ascii(&exif, exif::Tag::GPSLongitudeRef).unwrap_or_else(|| "E".to_string());

        // Some cameras (DJI action cams, for one) write 0,0 when they have
        // no fix; that is "no location", not a point in the Gulf of Guinea.
        let has_fix = |la: f64, lo: f64| la.abs() > 1e-9 || lo.abs() > 1e-9;
        let coords = match (dms_to_decimal(lat), dms_to_decimal(lon)) {
            (Some(la), Some(lo)) if has_fix(la, lo) => Some((la, lo)),
            _ => None,
        };
        if let Some((la, lo)) = coords {
            data.latitude = Some(if lat_ref.trim().eq_ignore_ascii_case("S") {
                -la
            } else {
                la
            });
            data.longitude = Some(if lon_ref.trim().eq_ignore_ascii_case("W") {
                -lo
            } else {
                lo
            });
        }
    }

    data
}

/// The text of an ASCII EXIF field, without quotes, NUL padding or empty
/// components. Some cameras pad Make/Model with dozens of empty strings.
fn exif_ascii(exif: &exif::Exif, tag: exif::Tag) -> Option<String> {
    let field = exif.get_field(tag, exif::In::PRIMARY)?;
    let exif::Value::Ascii(ref parts) = field.value else {
        return None;
    };
    clean_ascii_parts(parts)
}

pub(crate) fn clean_ascii_parts(parts: &[Vec<u8>]) -> Option<String> {
    let text = parts
        .iter()
        .map(|part| {
            String::from_utf8_lossy(part)
                .trim_matches(|c: char| c == '\0' || c.is_whitespace())
                .to_string()
        })
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    (!text.is_empty()).then_some(text)
}

/// "Make Model", without repeating the make when the model already starts
/// with it ("Canon" + "Canon EOS R5" is "Canon EOS R5").
pub(crate) fn camera_name(make: Option<String>, model: Option<String>) -> Option<String> {
    match (make, model) {
        (Some(make), Some(model)) => {
            if model.to_lowercase().starts_with(&make.to_lowercase()) {
                Some(model)
            } else {
                Some(format!("{make} {model}"))
            }
        }
        (Some(only), None) | (None, Some(only)) => Some(only),
        (None, None) => None,
    }
}

/// Parse an EXIF date ("2024:05:17 14:03:09"). Like the rest of the catalog,
/// the wall-clock time is stored as if it were UTC.
pub(crate) fn parse_exif_datetime(text: &str) -> Option<i64> {
    let head = text.trim().get(..19)?;
    let colons = time::macros::format_description!("[year]:[month]:[day] [hour]:[minute]:[second]");
    let dashes = time::macros::format_description!("[year]-[month]-[day] [hour]:[minute]:[second]");
    time::PrimitiveDateTime::parse(head, colons)
        .or_else(|_| time::PrimitiveDateTime::parse(head, dashes))
        .ok()
        .map(|dt| dt.assume_utc())
        .filter(|dt| dt.unix_timestamp() > 0)
        .map(|dt| dt.unix_timestamp() * 1000)
}

/// Extract a timestamp from a filename when EXIF metadata is missing (e.g. batch-exported
/// or edited photos like `2026-08-16_13-01-51_Devansh_Closeup_edited.jpg` or `IMG_20260712_141840.jpg`).
pub(crate) fn parse_filename_timestamp(name: &str) -> Option<i64> {
    use time::{Date, Month, PrimitiveDateTime, Time};

    let bytes = name.as_bytes();
    for i in 0..bytes.len().saturating_sub(9) {
        // Pattern 1: YYYY-MM-DD[_ -]HH-MM-SS
        if i + 19 <= bytes.len()
            && bytes[i..i + 4].iter().all(u8::is_ascii_digit)
            && (bytes[i + 4] == b'-' || bytes[i + 4] == b'_')
            && bytes[i + 5..i + 7].iter().all(u8::is_ascii_digit)
            && (bytes[i + 7] == b'-' || bytes[i + 7] == b'_')
            && bytes[i + 8..i + 10].iter().all(u8::is_ascii_digit)
        {
            let sep = bytes[i + 10];
            if (sep == b'_' || sep == b'-' || sep == b' ' || sep == b'T')
                && bytes[i + 11..i + 13].iter().all(u8::is_ascii_digit)
                && (bytes[i + 13] == b'-' || bytes[i + 13] == b':' || bytes[i + 13] == b'_')
                && bytes[i + 14..i + 16].iter().all(u8::is_ascii_digit)
                && (bytes[i + 16] == b'-' || bytes[i + 16] == b':' || bytes[i + 16] == b'_')
                && bytes[i + 17..i + 19].iter().all(u8::is_ascii_digit)
            {
                let y: i32 = std::str::from_utf8(&bytes[i..i + 4]).ok()?.parse().ok()?;
                let m: u8 = std::str::from_utf8(&bytes[i + 5..i + 7])
                    .ok()?
                    .parse()
                    .ok()?;
                let d: u8 = std::str::from_utf8(&bytes[i + 8..i + 10])
                    .ok()?
                    .parse()
                    .ok()?;
                let hh: u8 = std::str::from_utf8(&bytes[i + 11..i + 13])
                    .ok()?
                    .parse()
                    .ok()?;
                let mm: u8 = std::str::from_utf8(&bytes[i + 14..i + 16])
                    .ok()?
                    .parse()
                    .ok()?;
                let ss: u8 = std::str::from_utf8(&bytes[i + 17..i + 19])
                    .ok()?
                    .parse()
                    .ok()?;

                let month = Month::try_from(m).ok()?;
                let date = Date::from_calendar_date(y, month, d).ok()?;
                let time = Time::from_hms(hh, mm, ss).ok()?;
                let dt = PrimitiveDateTime::new(date, time);
                return Some(dt.assume_utc().unix_timestamp() * 1000);
            }
        }
        // Pattern 2: YYYYMMDD_HHMMSS
        if i + 15 <= bytes.len()
            && bytes[i..i + 8].iter().all(u8::is_ascii_digit)
            && (bytes[i + 8] == b'_' || bytes[i + 8] == b'-')
            && bytes[i + 9..i + 15].iter().all(u8::is_ascii_digit)
        {
            let y: i32 = std::str::from_utf8(&bytes[i..i + 4]).ok()?.parse().ok()?;
            let m: u8 = std::str::from_utf8(&bytes[i + 4..i + 6])
                .ok()?
                .parse()
                .ok()?;
            let d: u8 = std::str::from_utf8(&bytes[i + 6..i + 8])
                .ok()?
                .parse()
                .ok()?;
            let hh: u8 = std::str::from_utf8(&bytes[i + 9..i + 11])
                .ok()?
                .parse()
                .ok()?;
            let mm: u8 = std::str::from_utf8(&bytes[i + 11..i + 13])
                .ok()?
                .parse()
                .ok()?;
            let ss: u8 = std::str::from_utf8(&bytes[i + 13..i + 15])
                .ok()?
                .parse()
                .ok()?;

            let month = Month::try_from(m).ok()?;
            let date = Date::from_calendar_date(y, month, d).ok()?;
            let time = Time::from_hms(hh, mm, ss).ok()?;
            let dt = PrimitiveDateTime::new(date, time);
            return Some(dt.assume_utc().unix_timestamp() * 1000);
        }
        // Pattern 3: YYYY-MM-DD (date only, e.g. dji_2026-07-26_photo_0003_enhanced.jpg)
        if i + 10 <= bytes.len()
            && bytes[i..i + 4].iter().all(u8::is_ascii_digit)
            && (bytes[i + 4] == b'-' || bytes[i + 4] == b'_')
            && bytes[i + 5..i + 7].iter().all(u8::is_ascii_digit)
            && (bytes[i + 7] == b'-' || bytes[i + 7] == b'_')
            && bytes[i + 8..i + 10].iter().all(u8::is_ascii_digit)
        {
            let prev_not_digit = i == 0 || !bytes[i - 1].is_ascii_digit();
            let next_not_digit = i + 10 == bytes.len() || !bytes[i + 10].is_ascii_digit();
            if prev_not_digit && next_not_digit {
                let y: i32 = std::str::from_utf8(&bytes[i..i + 4]).ok()?.parse().ok()?;
                let m: u8 = std::str::from_utf8(&bytes[i + 5..i + 7])
                    .ok()?
                    .parse()
                    .ok()?;
                let d: u8 = std::str::from_utf8(&bytes[i + 8..i + 10])
                    .ok()?
                    .parse()
                    .ok()?;

                if (1970..=2100).contains(&y) {
                    if let Ok(month) = Month::try_from(m) {
                        if let Ok(date) = Date::from_calendar_date(y, month, d) {
                            if let Ok(time) = Time::from_hms(0, 0, 0) {
                                let dt = PrimitiveDateTime::new(date, time);
                                return Some(dt.assume_utc().unix_timestamp() * 1000);
                            }
                        }
                    }
                }
            }
        }
    }
    None
}

/// Convert an EXIF GPS DMS field (three rationals) to decimal degrees.
fn dms_to_decimal(field: &exif::Field) -> Option<f64> {
    let exif::Value::Rational(ref vals) = field.value else {
        return None;
    };
    if vals.len() < 3 {
        return None;
    }
    let deg = vals[0].to_f64();
    let min = vals[1].to_f64();
    let sec = vals[2].to_f64();
    Some(deg + min / 60.0 + sec / 3600.0)
}
