//! Clipboard operations module

use crate::utils::AppResult;
use std::process::Command;
use std::path::Path;
use arboard::Clipboard;
use std::fs;
use image::GenericImageView;

/// Copy an image file to the system clipboard
pub fn copy_image_to_clipboard(image_path: &str) -> AppResult<()> {
    #[cfg(target_os = "macos")] {
        let script = format!(
            r#"set the clipboard to (read (POSIX file "{}") as «class PNGf»"#, 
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
    
    #[cfg(target_os = "windows")] {
        if !Path::new(image_path).exists() {
            return Err(format!("Image file not found: {}", image_path));
        }
        // // Use PowerShell to copy image to clipboard
        // // This is a simpler approach that works on Windows
        // let script = format!(
        //     r#"Add-Type -AssemblyName System.Windows.Forms; $img = [System.Drawing.Image]::FromFile('{}'); [System.Windows.Forms.Clipboard]::SetImage($img)"#, 
        //     image_path
        // );
        
        // let output = Command::new("powershell")
        //     .arg("-Command")
        //     .arg(&script)
        //     .output()
        //     .map_err(|e| format!("Failed to execute PowerShell: {}", e))?;
        
        // if !output.status.success() {
        //     let stderr = String::from_utf8_lossy(&output.stderr);
        //     return Err(format!("Failed to copy image to clipboard: {}", stderr));
        // }
        
        // Ok(())
    
        let mut clipboard = Clipboard::new().unwrap();
        let img = image::open(image_path).unwrap();
        // 读取图片文件
        let rgba_img = img.to_rgba8();
        let bytes = rgba_img.into_raw();
    
    // 获取图片尺寸
        let (width, height) = img.dimensions();
        
        // 根据文件扩展名确定图片格式
        let path = std::path::Path::new(image_path);
        let extension = path.extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("")
            .to_lowercase();
        // 创建 ImageData
        let image_data = arboard::ImageData {
            bytes: bytes.into(),
            // 根据文件类型设置格式
            width: width as usize,  // 需要实际获取图片尺寸
            height: height as usize, // 需要实际获取图片尺寸
        };
        
        // 尝试设置图片到剪贴板
        clipboard.set_image(image_data).unwrap();
    Ok(())
    }
    
    #[cfg(not(any(target_os = "macos", target_os = "windows")))] {
        Err("Clipboard operations not supported on this platform".to_string())
    }
}

/// Copy text to the system clipboard
pub fn copy_text_to_clipboard(text: &str) -> AppResult<()> {
    #[cfg(target_os = "macos")] {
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
    
    #[cfg(target_os = "windows")] {
        // Use PowerShell to copy text to clipboard
        // This is a simpler approach that works on Windows
        let escaped_text = text.replace('"', "\\\"");
        let script = format!(r#"Set-Clipboard -Value "{}""#, escaped_text);
        
        let output = Command::new("powershell")
            .arg("-Command")
            .arg(&script)
            .output()
            .map_err(|e| format!("Failed to execute PowerShell: {}", e))?;
        
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("Failed to copy text to clipboard: {}", stderr));
        }
        
        Ok(())
    }
    
    #[cfg(not(any(target_os = "macos", target_os = "windows")))] {
        Err("Clipboard operations not supported on this platform".to_string())
    }
}
