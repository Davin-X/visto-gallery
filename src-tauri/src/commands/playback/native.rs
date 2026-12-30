//! Which containers go straight to `<video>` when no probe is available.

/// Mirrors `IN_APP_VIDEO_EXTENSIONS` on the frontend, plus Matroska on Windows:
/// WebView2 opens it, and one it cannot decode still ends in the fallback.
pub(super) fn plays_unprobed(extension: &str) -> bool {
    matches!(extension, "mp4" | "m4v" | "mov" | "webm" | "ogv")
        || (cfg!(windows) && extension == "mkv")
}

#[test]
fn matroska_is_tried_without_a_probe_only_on_windows() {
    assert!(plays_unprobed("mp4"));
    assert_eq!(plays_unprobed("mkv"), cfg!(windows));
    assert!(!plays_unprobed("wmv"));
}
