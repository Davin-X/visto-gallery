use super::*;

#[test]
fn xmp_roundtrip_preserves_fields_and_escapes_xml() {
    let meta = XmpMetadata {
        captured_at: Some(1_732_540_133_000), // 2024-11-25T13:08:53Z
        title: Some("Sunrise & <Sea>".to_string()),
        keywords: vec!["travel".to_string(), "coast & cliff".to_string()],
        latitude: Some(37.7749),
        longitude: Some(-122.4194),
        location_cleared: false,
        location_unstated: false,
    };
    let xml = render_xmp(&meta);
    let parsed = parse_xmp(&xml);
    assert_eq!(parsed.captured_at, meta.captured_at);
    assert_eq!(parsed.title, meta.title);
    assert_eq!(parsed.keywords, meta.keywords);
    assert!((parsed.latitude.unwrap() - 37.7749).abs() < 1e-4);
    assert!((parsed.longitude.unwrap() - (-122.4194)).abs() < 1e-4);
}

#[tokio::test]
async fn batch_edit_writes_sidecars_without_touching_originals() {
    let dir = std::env::temp_dir().join(format!("visto-xmp-test-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let photo_path = dir.join("DSC_0001.NEF");
    let original_bytes = b"RAW_BYTES_MUST_NOT_CHANGE";
    std::fs::write(&photo_path, original_bytes).unwrap();

    let db = SqlitePool::connect("sqlite::memory:").await.unwrap();
    sqlx::migrate!("./migrations").run(&db).await.unwrap();
    sqlx::query(
        "INSERT INTO media_items (id, path, name, extension, kind, size, modified_at, created_at, updated_at) VALUES ('item-1', ?, 'DSC_0001.NEF', 'nef', 'raw', 25, 100, 100, 100)",
    )
    .bind(photo_path.to_string_lossy().to_string())
    .execute(&db)
    .await
    .unwrap();

    let req = BatchMetadataRequest {
        item_ids: vec!["item-1".to_string()],
        captured_at: Some(1_700_000_000_000),
        title: Some("Golden Hour".to_string()),
        keywords: vec!["landscape".to_string(), "sunset".to_string()],
        keywords_mode: Some("add".to_string()),
        latitude: Some(35.6762),
        longitude: Some(139.6503),
        clear_location: false,
    };
    let res = run_batch_edit_metadata(&db, &req).await.unwrap();
    assert_eq!(res.updated, 1);
    assert_eq!(res.sidecars_written, 1);
    assert!(res.failed.is_empty());

    // Original file is untouched.
    assert_eq!(std::fs::read(&photo_path).unwrap(), original_bytes);

    // XMP sidecar exists and parses cleanly.
    let parsed = read_xmp_sidecar(&photo_path).unwrap();
    assert_eq!(parsed.title.as_deref(), Some("Golden Hour"));
    assert_eq!(parsed.keywords, vec!["landscape", "sunset"]);
    assert_eq!(parsed.captured_at, Some(1_700_000_000_000));
    assert!((parsed.latitude.unwrap() - 35.6762).abs() < 1e-4);

    // SQLite catalog is updated too.
    let (title, lat): (Option<String>, Option<f64>) =
        sqlx::query_as("SELECT title, latitude FROM media_items WHERE id = 'item-1'")
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(title.as_deref(), Some("Golden Hour"));
    assert_eq!(lat, Some(35.6762));

    let _ = std::fs::remove_dir_all(&dir);
}

async fn catalog_with(dir: &Path, names: &[&str]) -> SqlitePool {
    std::fs::create_dir_all(dir).unwrap();
    let db = SqlitePool::connect("sqlite::memory:").await.unwrap();
    sqlx::migrate!("./migrations").run(&db).await.unwrap();
    for name in names {
        sqlx::query(
            "INSERT INTO media_items (id, path, name, extension, kind, size, modified_at, created_at, updated_at) VALUES (?, ?, ?, 'x', 'photo', 1, 100, 100, 100)",
        )
        .bind(name)
        .bind(dir.join(name).to_string_lossy().to_string())
        .bind(name)
        .execute(&db)
        .await
        .unwrap();
    }
    db
}

fn edit(id: &str) -> BatchMetadataRequest {
    BatchMetadataRequest {
        item_ids: vec![id.to_string()],
        captured_at: None,
        title: None,
        keywords: vec![],
        keywords_mode: None,
        latitude: None,
        longitude: None,
        clear_location: false,
    }
}

#[tokio::test]
async fn batch_edit_leaves_other_apps_sidecars_untouched() {
    let dir = std::env::temp_dir().join(format!("visto-xmp-test-{}", uuid::Uuid::new_v4()));
    let db = catalog_with(&dir, &["a.NEF", "b.NEF"]).await;
    let ours = render_xmp(&XmpMetadata {
        title: Some("Old".to_string()),
        ..Default::default()
    });
    let foreign: [Vec<u8>; 4] = [
        ours.replace(
            "rdf:about=\"\"",
            "rdf:about=\"\" crs:Exposure2012=\"+0.50\"",
        )
        .into_bytes(),
        ours.replace(
            "</rdf:Description>",
            "<dc:rights>Me</dc:rights></rdf:Description>",
        )
        .into_bytes(),
        vec![0xff, 0xfe, 0x00],
        vec![b' '; MAX_XMP_BYTES as usize + 1],
    ];
    for original in foreign {
        std::fs::write(dir.join("a.xmp"), &original).unwrap();
        let req = BatchMetadataRequest {
            item_ids: vec!["a.NEF".to_string(), "b.NEF".to_string()],
            title: Some("New".to_string()),
            ..edit("")
        };
        let res = run_batch_edit_metadata(&db, &req).await.unwrap();

        assert_eq!(std::fs::read(dir.join("a.xmp")).unwrap(), original);
        assert_eq!(res.failed.len(), 1);
        assert_eq!(res.failed[0].item_id, "a.NEF");
        assert_eq!(res.updated, 1, "other items in the batch still update");
        let title: Option<String> =
            sqlx::query_scalar("SELECT title FROM media_items WHERE id = 'a.NEF'")
                .fetch_one(&db)
                .await
                .unwrap();
        assert_eq!(title, None, "a refused item keeps its catalog values");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn raw_and_jpeg_sharing_a_sidecar_keep_each_others_fields() {
    let dir = std::env::temp_dir().join(format!("visto-xmp-test-{}", uuid::Uuid::new_v4()));
    let db = catalog_with(&dir, &["a.NEF", "a.JPG"]).await;
    let raw = BatchMetadataRequest {
        title: Some("Dunes".to_string()),
        keywords: vec!["desert".to_string()],
        latitude: Some(35.5),
        longitude: Some(139.5),
        ..edit("a.NEF")
    };
    run_batch_edit_metadata(&db, &raw).await.unwrap();
    let jpeg = BatchMetadataRequest {
        keywords: vec!["print".to_string()],
        ..edit("a.JPG")
    };
    let res = run_batch_edit_metadata(&db, &jpeg).await.unwrap();

    assert!(res.failed.is_empty());
    let meta = read_xmp_sidecar(&dir.join("a.NEF")).unwrap();
    assert_eq!(meta.title.as_deref(), Some("Dunes"));
    assert_eq!(meta.keywords, vec!["desert", "print"]);
    assert_eq!(meta.latitude, Some(35.5));
    let tags: Vec<String> = sqlx::query_scalar(
        "SELECT t.name FROM tags t JOIN media_tags mt ON mt.tag_id = t.id WHERE mt.media_id = 'a.JPG'",
    )
    .fetch_all(&db)
    .await
    .unwrap();
    assert_eq!(
        tags,
        vec!["print"],
        "the RAW's keywords do not become JPEG tags"
    );

    // Explicit clears still win over what the sidecar holds.
    let clear = BatchMetadataRequest {
        title: Some(String::new()),
        keywords_mode: Some("replace".to_string()),
        clear_location: true,
        ..edit("a.JPG")
    };
    run_batch_edit_metadata(&db, &clear).await.unwrap();
    let meta = read_xmp_sidecar(&dir.join("a.NEF")).unwrap();
    let cleared = XmpMetadata {
        location_cleared: true,
        ..Default::default()
    };
    assert_eq!(meta, cleared);
    // A later edit that leaves the location alone keeps the mark.
    run_batch_edit_metadata(&db, &edit("a.JPG")).await.unwrap();
    assert!(sidecar_location(&dir.join("a.NEF")) == Some(None));
    assert!(
        read_xmp_sidecar(&dir.join("a.NEF"))
            .unwrap()
            .location_cleared
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn batch_edit_can_re_edit_its_own_sidecars() {
    let dir = std::env::temp_dir().join(format!("visto-xmp-test-{}", uuid::Uuid::new_v4()));
    let db = catalog_with(&dir, &["a.JPG"]).await;
    let full = BatchMetadataRequest {
        captured_at: Some(-300_000_000_000), // a scanned print from 1960
        title: Some("Tom & \"Jo\" <3".to_string()),
        keywords: vec!["a&b".to_string(), "it's".to_string()],
        latitude: Some(-33.856_784),
        longitude: Some(151.215_297),
        ..edit("a.JPG")
    };
    for req in [full, edit("a.JPG"), edit("a.JPG")] {
        let res = run_batch_edit_metadata(&db, &req).await.unwrap();
        assert!(res.failed.is_empty(), "{:?}", res.failed);
    }
    let meta = read_xmp_sidecar(&dir.join("a.JPG")).unwrap();
    assert_eq!(meta.captured_at, Some(-300_000_000_000));
    assert_eq!(meta.keywords, vec!["a&b", "it's"]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn shared_sidecar_does_not_change_the_other_files_catalog_row() {
    let dir = std::env::temp_dir().join(format!("visto-xmp-test-{}", uuid::Uuid::new_v4()));
    let db = catalog_with(&dir, &["a.JPG", "a.MP4"]).await;
    sqlx::query("UPDATE media_items SET captured_at = 1600000000000, title = 'Wedding', latitude = 10.0, longitude = 20.0 WHERE id = 'a.JPG'")
        .execute(&db)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE media_items SET captured_at = 1700000000000, title = 'Dog' WHERE id = 'a.MP4'",
    )
    .execute(&db)
    .await
    .unwrap();
    let req = BatchMetadataRequest {
        item_ids: vec!["a.JPG".to_string(), "a.MP4".to_string()],
        keywords: vec!["k".to_string()],
        ..edit("")
    };
    let res = run_batch_edit_metadata(&db, &req).await.unwrap();
    assert_eq!(res.updated, 2);

    let row: (Option<i64>, Option<String>, Option<f64>) =
        sqlx::query_as("SELECT captured_at, title, latitude FROM media_items WHERE id = 'a.MP4'")
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(
        row,
        (Some(1_700_000_000_000), Some("Dog".to_string()), None)
    );
    let meta = read_xmp_sidecar(&dir.join("a.JPG")).unwrap();
    assert_eq!(meta.title.as_deref(), Some("Wedding"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn a_title_edit_does_not_clear_the_paired_files_location() {
    for (located, titled) in [("a.JPG", "a.NEF"), ("a.HEIC", "a.MOV")] {
        let dir = std::env::temp_dir().join(format!("visto-xmp-test-{}", uuid::Uuid::new_v4()));
        let db = catalog_with(&dir, &[located, titled]).await;
        sqlx::query("UPDATE media_items SET latitude = 10.0, longitude = 20.0 WHERE id = ?")
            .bind(located)
            .execute(&db)
            .await
            .unwrap();
        let req = BatchMetadataRequest {
            title: Some("Dunes".to_string()),
            ..edit(titled)
        };
        for req in [req, edit(titled)] {
            run_batch_edit_metadata(&db, &req).await.unwrap();
            assert!(sidecar_location(&dir.join(located)).is_none(), "{located}");
        }
        // A clear the user asks for is still recorded, and later edits keep it.
        let clear = BatchMetadataRequest {
            clear_location: true,
            ..edit(titled)
        };
        for req in [clear, edit(titled)] {
            run_batch_edit_metadata(&db, &req).await.unwrap();
            assert!(sidecar_location(&dir.join(titled)) == Some(None));
        }
        // An older sidecar with neither mark may be a real clear, so an edit keeps it one.
        std::fs::write(dir.join("a.xmp"), render_xmp(&XmpMetadata::default())).unwrap();
        run_batch_edit_metadata(&db, &edit(titled)).await.unwrap();
        assert!(sidecar_location(&dir.join(located)) == Some(None));
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[test]
fn non_ascii_date_is_ignored_not_a_crash() {
    let xml = "<x xmp:CreateDate=\"2024-11-25T13:08:5年年\"/>";
    assert_eq!(parse_xmp(xml).captured_at, None);
}

#[test]
fn rendered_sidecars_read_back_to_the_same_text() {
    let meta = |captured_at, coords: Option<(f64, f64)>| XmpMetadata {
        captured_at,
        latitude: coords.map(|c| c.0),
        longitude: coords.map(|c| c.1),
        ..Default::default()
    };
    for case in [
        meta(Some(0), None),
        meta(Some(500), None),
        XmpMetadata {
            location_cleared: true,
            ..meta(Some(500), None)
        },
        XmpMetadata {
            location_unstated: true,
            ..meta(Some(500), None)
        },
        meta(None, Some((35.999999999, 139.999999999))),
        meta(None, Some((-0.000000001, 10.0))),
        meta(None, Some((0.000000001, -0.000000001))),
        meta(None, Some((90.0, -180.0))),
    ] {
        let xml = render_xmp(&case);
        assert_eq!(render_xmp(&parse_xmp(&xml)), xml, "{case:?}");
    }
}
