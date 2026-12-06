pub const DEFAULT_SIZE_PX: u32 = 320;

/// Returns the CDN URL for cover art using the default dimensions.
///
/// `image_id` is the image UUID returned by TIDAL.
pub fn uuid_to_url(image_id: &str) -> String {
    uuid_to_url_with_size(image_id, DEFAULT_SIZE_PX)
}

/// Returns the CDN URL for cover art at the requested square size.
///
/// `image_id` is the image UUID returned by TIDAL; `size_px` is the width and
/// height of the requested image in pixels.
pub fn uuid_to_url_with_size(image_id: &str, size_px: u32) -> String {
    format!(
        "https://resources.tidal.com/images/{}/{size_px}x{size_px}.jpg",
        image_id.replace('-', "/")
    )
}
