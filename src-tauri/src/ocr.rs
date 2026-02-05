//! OCR module - Disabled for Linux platform
//!
//! This module provides text recognition from images.
//! Currently disabled as it requires platform-specific OCR libraries.

use crate::utils::AppResult;

/// Recognize text from an image
/// This function is disabled for Linux platform
pub fn recognize_text_from_image(_image_path: &str) -> AppResult<String> {
    Err("OCR is not supported on this platform".to_string())
}