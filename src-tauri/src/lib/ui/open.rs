// Path: src-tauri/src/lib/ui/open.rs
// Description: Open paths in the native file manager.

use std::path::Path;
use std::process::Command;

pub fn open_in_file_manager(path: &Path) -> Result<(), String> {
    if cfg!(target_os = "windows") {
        // explorer.exe commonly returns exit code 1 even when it opens the
        // folder. Treat successful spawn as success.
        match Command::new("explorer").arg(path).status() {
            Ok(_) => Ok(()),
            Err(err) => Err(format!(
                "open folder failed: explorer \"{}\" spawn error: {err}",
                path.display()
            )),
        }
    } else if cfg!(target_os = "macos") {
        match Command::new("open").arg(path).status() {
            Ok(status) if status.success() => Ok(()),
            Ok(status) => Err(format!(
                "open folder failed: open \"{}\" exited with {status}",
                path.display()
            )),
            Err(err) => Err(format!(
                "open folder failed: open \"{}\" spawn error: {err}",
                path.display()
            )),
        }
    } else {
        match Command::new("xdg-open").arg(path).status() {
            Ok(status) if status.success() => Ok(()),
            Ok(status) => Err(format!(
                "open folder failed: xdg-open \"{}\" exited with {status}",
                path.display()
            )),
            Err(err) => Err(format!(
                "open folder failed: xdg-open \"{}\" spawn error: {err}",
                path.display()
            )),
        }
    }
}
