//! Clipboard operations module

use crate::utils::AppResult;
use std::process::Command;

/// Copy an image file to the system clipboard using native APIs
/// Linux: Uses xclip or xsel
/// macOS: Uses AppleScript (osascript)
#[cfg(target_os = "linux")]
pub fn copy_image_to_clipboard(image_path: &str) -> AppResult<()> {
    // Try xclip first, then xsel
    if Command::new("which").arg("xclip").output().map(|o| o.status.success()).unwrap_or(false) {
        let output = Command::new("xclip")
            .arg("-selection")
            .arg("clipboard")
            .arg("-t")
            .arg("image/png")
            .arg(image_path)
            .output()
            .map_err(|e| format!("Failed to execute xclip: {}", e))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("Failed to copy image to clipboard: {}", stderr));
        }
    } else if Command::new("which").arg("xsel").output().map(|o| o.status.success()).unwrap_or(false) {
        let output = Command::new("xsel")
            .arg("-i")
            .arg("-b")
            .arg(image_path)
            .output()
            .map_err(|e| format!("Failed to execute xsel: {}", e))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("Failed to copy image to clipboard: {}", stderr));
        }
    } else {
        return Err("Neither xclip nor xsel is installed. Please install one of them.".to_string());
    }

    Ok(())
}

/// Copy text to the system clipboard using native APIs
/// Linux: Uses xclip or xsel
/// macOS: Uses AppleScript (osascript)
#[cfg(target_os = "linux")]
pub fn copy_text_to_clipboard(text: &str) -> AppResult<()> {
    use std::io::Write;
    use std::process::Stdio;

    // Try xclip first, then xsel
    if Command::new("which").arg("xclip").output().map(|o| o.status.success()).unwrap_or(false) {
        let mut child = Command::new("xclip")
            .arg("-selection")
            .arg("clipboard")
            .arg("-f")
            .arg("-i")
            .arg("-t")
            .arg("UTF8_STRING")
            .stdin(Stdio::piped())
            .spawn()
            .map_err(|e| format!("Failed to execute xclip: {}", e))?;

        child
            .stdin
            .as_mut()
            .unwrap()
            .write_all(text.as_bytes())
            .map_err(|e| format!("Failed to write to xclip: {}", e))?;

        let output = child.wait_with_output().map_err(|e| format!("Failed to execute xclip: {}", e))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("Failed to copy text to clipboard: {}", stderr));
        }
    } else if Command::new("which").arg("xsel").output().map(|o| o.status.success()).unwrap_or(false) {
        let mut child = Command::new("xsel")
            .arg("-i")
            .arg("-b")
            .stdin(Stdio::piped())
            .spawn()
            .map_err(|e| format!("Failed to execute xsel: {}", e))?;

        child
            .stdin
            .as_mut()
            .unwrap()
            .write_all(text.as_bytes())
            .map_err(|e| format!("Failed to write to xsel: {}", e))?;

        let output = child.wait_with_output().map_err(|e| format!("Failed to execute xsel: {}", e))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("Failed to copy text to clipboard: {}", stderr));
        }
    } else {
        return Err("Neither xclip nor xsel is installed. Please install one of them.".to_string());
    }

    Ok(())
}

/// Copy an image file to the system clipboard using macOS native APIs
/// This approach works with clipboard managers like Raycast
#[cfg(target_os = "macos")]
pub fn copy_image_to_clipboard(image_path: &str) -> AppResult<()> {
    let script = format!(
        r#"set the clipboard to (read (POSIX file "{}") as «class PNGf»)"#,
        image_path
    );

    let output = Command::new("osascript")
        .arg("-e")
        .arg(&script)
        .output()
        .map_err(|e| format!("Failed to execute osascript: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Failed to copy image to clipboard: {}", stderr));
    }

    Ok(())
}

/// Copy text to the system clipboard using macOS native APIs
#[cfg(target_os = "macos")]
pub fn copy_text_to_clipboard(text: &str) -> AppResult<()> {
    let escaped_text = text.replace('"', "\\\"");
    let script = format!(r#"set the clipboard to "{}""#, escaped_text);

    let output = Command::new("osascript")
        .arg("-e")
        .arg(&script)
        .output()
        .map_err(|e| format!("Failed to execute osascript: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Failed to copy text to clipboard: {}", stderr));
    }

    Ok(())
}