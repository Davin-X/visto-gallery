//! Hand files, folders and links to the desktop: Finder on macOS, Explorer on Windows.

use crate::errors::CommandError;

/// Open a file, folder or link with its default app.
#[cfg(not(windows))]
pub(crate) fn open(target: &str) -> Result<(), CommandError> {
    run_open(target, std::process::Command::new("open").arg(target))
}

/// Select a file in its folder.
#[cfg(not(windows))]
pub(crate) fn reveal(path: &str) -> Result<(), CommandError> {
    run_open(path, std::process::Command::new("open").arg("-R").arg(path))
}

#[cfg(not(windows))]
fn run_open(target: &str, command: &mut std::process::Command) -> Result<(), CommandError> {
    let status = command
        .status()
        .map_err(|e| CommandError::io(format!("Could not open {target}: {e}")))?;
    // `open` exits non-zero when the file is gone or no app can open it.
    if !status.success() {
        return Err(CommandError::io(format!("Could not open {target}.")));
    }
    Ok(())
}

/// Open a file, folder or link with its default app.
#[cfg(windows)]
pub(crate) fn open(target: &str) -> Result<(), CommandError> {
    use windows::core::{w, HSTRING, PCWSTR};
    use windows::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};

    let result = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &HSTRING::from(target),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    // Documented contract: a value above 32 means success.
    if result.0 as isize <= 32 {
        return Err(CommandError::io(format!("Could not open {target}.")));
    }
    Ok(())
}

/// Select a file in its folder.
#[cfg(windows)]
pub(crate) fn reveal(path: &str) -> Result<(), CommandError> {
    use std::os::windows::process::CommandExt;

    // Explorer opens an unrelated folder for a missing path, and its exit code
    // is not zero even when it worked, so check the path instead.
    if !std::path::Path::new(path).exists() {
        return Err(CommandError::io(format!("Could not open {path}.")));
    }
    // Quoted by hand: Explorer splits on commas, which `arg` leaves unquoted.
    std::process::Command::new("explorer")
        .raw_arg(format!("/select,\"{path}\""))
        .spawn()
        .map(|_| ())
        .map_err(|e| CommandError::io(format!("Could not open {path}: {e}")))
}
