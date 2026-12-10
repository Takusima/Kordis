use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::io::Cursor;
use futures_util::StreamExt;
use tokio::io::AsyncWriteExt;
use log::warn;
use slint::Model;

#[derive(Clone)]
struct DecodedImage {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

pub struct AttachmentCache {
    preview_cache: Mutex<HashMap<String, DecodedImage>>,
    full_cache: Mutex<HashMap<String, DecodedImage>>,
    temp_dir: PathBuf,
}

static ATTACHMENT_CACHE: OnceLock<Arc<AttachmentCache>> = OnceLock::new();

const MAX_PREVIEW_RESPONSE_BYTES: usize = 4 * 1024 * 1024;
const MAX_VIEWER_IMAGE_BYTES: usize = 32 * 1024 * 1024;
const MAX_PREVIEW_CACHE_ENTRIES: usize = 24;
const MAX_FULL_CACHE_ENTRIES: usize = 12;
const MAX_IMAGE_SIDE: u32 = 8192;
const MAX_IMAGE_PIXELS: u64 = 16_777_216;
const MAX_IMAGE_DECODE_ALLOC: u64 = 96 * 1024 * 1024;

/// Read a response incrementally. Content-Length is only an early hint: streamed
/// chunks are checked too, so missing or incorrect headers cannot bypass the limit.
async fn response_bytes_limited(response: reqwest::Response, max_bytes: usize) -> Option<Vec<u8>> {
    if response.content_length().is_some_and(|length| length > max_bytes as u64) {
        return None;
    }

    let capacity = response
        .content_length()
        .unwrap_or(0)
        .min(max_bytes as u64) as usize;
    let mut body = Vec::with_capacity(capacity);
    let mut stream = response.bytes_stream();

    while let Some(chunk) = stream.next().await {
        let chunk = chunk.ok()?;
        if chunk.len() > max_bytes || body.len() > max_bytes - chunk.len() {
            return None;
        }
        body.extend_from_slice(&chunk);
    }

    Some(body)
}

fn insert_bounded_image(
    cache: &Mutex<HashMap<String, DecodedImage>>,
    key: String,
    image: DecodedImage,
    max_entries: usize,
) {
    if let Ok(mut entries) = cache.lock() {
        if !entries.contains_key(&key) && entries.len() >= max_entries {
            // Keep the memory ceiling deterministic instead of letting the decoded
            // image map grow with every channel visited.
            entries.clear();
        }
        entries.insert(key, image);
    }
}

fn pending_attachment_updates() -> &'static Mutex<HashSet<String>> {
    static PENDING: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
    PENDING.get_or_init(|| Mutex::new(HashSet::new()))
}

static ATTACHMENT_REFRESH_SCHEDULED: AtomicBool = AtomicBool::new(false);

fn downloads_in_flight() -> &'static Mutex<HashSet<String>> {
    static IN_FLIGHT: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
    IN_FLIGHT.get_or_init(|| Mutex::new(HashSet::new()))
}

fn memory_fetches_in_flight() -> &'static Mutex<HashSet<String>> {
    static IN_FLIGHT: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
    IN_FLIGHT.get_or_init(|| Mutex::new(HashSet::new()))
}

fn previews_in_flight() -> &'static Mutex<HashSet<String>> {
    static IN_FLIGHT: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
    IN_FLIGHT.get_or_init(|| Mutex::new(HashSet::new()))
}

/// One UI refresh per batch of finished downloads. Rebuilding the whole chat model
/// for every single image made image-heavy channels stutter and jump to the top.
fn queue_attachment_update(att_id: &str, app_weak: slint::Weak<crate::AppWindow>) {
    if att_id.is_empty() {
        return;
    }
    if let Ok(mut pending) = pending_attachment_updates().lock() {
        pending.insert(att_id.to_string());
    }
    if ATTACHMENT_REFRESH_SCHEDULED.swap(true, Ordering::SeqCst) {
        return;
    }
    let _ = slint::invoke_from_event_loop(move || {
        slint::Timer::single_shot(std::time::Duration::from_millis(120), move || {
            ATTACHMENT_REFRESH_SCHEDULED.store(false, Ordering::SeqCst);
            flush_attachment_updates(app_weak);
        });
    });
}

fn flush_attachment_updates(app_weak: slint::Weak<crate::AppWindow>) {
    let ids = match pending_attachment_updates().lock() {
        Ok(mut pending) => std::mem::take(&mut *pending),
        Err(_) => return,
    };
    if ids.is_empty() {
        return;
    }
    let Some(ui) = app_weak.upgrade() else {
        return;
    };
    let cache = get_attachment_cache();
    let keep_bottom = ui.get_chat_is_at_bottom();
    let previous_scroll_y = ui.get_chat_scroll_y();
    let viewer_open = ui.get_image_viewer_open();
    let viewer_attachment_id = ui.get_image_viewer_attachment_id().to_string();

    let messages = ui.get_messages();
    let Some(model) = messages.as_any().downcast_ref::<slint::VecModel<crate::ChatMessage>>() else {
        warn!("Attachment refresh skipped: chat model is not a VecModel");
        return;
    };

    let mut any_changed = false;
    for index in 0..model.row_count() {
        let Some(mut message) = model.row_data(index) else { continue };
        let attachments: Vec<crate::MessageAttachment> = message.attachments.iter().collect();
        let mut rewritten = Vec::with_capacity(attachments.len());
        let mut changed = false;

        for mut attachment in attachments {
            if ids.contains(attachment.id.as_str()) {
                if let Some(image) = cache.get_full_for_ui(&attachment.id, &attachment.filename) {
                    let size = image.size();
                    if viewer_open && viewer_attachment_id == attachment.id.as_str() {
                        ui.set_image_viewer_image(image.clone());
                    }
                    attachment.full_img = image;
                    attachment.is_downloaded = true;
                    attachment.is_loading = false;
                    if attachment.width <= 0 {
                        attachment.width = size.width as i32;
                    }
                    if attachment.height <= 0 {
                        attachment.height = size.height as i32;
                    }
                    changed = true;
                } else if let Some(preview) = cache.get_preview(&attachment.id) {
                    if viewer_open && viewer_attachment_id == attachment.id.as_str() {
                        ui.set_image_viewer_image(preview.clone());
                    }
                    attachment.preview_img = preview;
                    attachment.is_loading = false;
                    changed = true;
                } else {
                    attachment.is_loading = false;
                    changed = true;
                }
            }
            rewritten.push(attachment);
        }

        if changed {
            message.attachments = slint::ModelRc::from(std::rc::Rc::new(slint::VecModel::from(rewritten)));
            model.set_row_data(index, message);
            any_changed = true;
        }
    }

    if any_changed && keep_bottom && !viewer_open {
        let weak = app_weak.clone();
        slint::Timer::single_shot(std::time::Duration::from_millis(80), move || {
            if let Some(ui) = weak.upgrade() {
                // Scroll only if the reader has not moved away from the previous
                // position. An intentional scroll during image layout must win.
                if ui.get_chat_scroll_y() == previous_scroll_y || ui.get_chat_is_at_bottom() {
                    ui.invoke_scroll_chat_to_bottom();
                }
            }
        });
    }
}

const UI_IMAGE_CACHE_BYTES: usize = 28 * 1024 * 1024;

#[derive(Default)]
struct UiImageCache {
    entries: std::collections::HashMap<String, (slint::Image, usize, u64)>,
    clock: u64,
    bytes: usize,
}

thread_local! {
    // Only touched from the Slint event loop: `slint::Image` is not Send.
    static UI_IMAGES: std::cell::RefCell<UiImageCache> =
        std::cell::RefCell::new(UiImageCache::default());
}

fn ui_image_get(att_id: &str) -> Option<slint::Image> {
    UI_IMAGES.with(|cell| {
        let mut cache = cell.borrow_mut();
        cache.clock = cache.clock.wrapping_add(1);
        let clock = cache.clock;
        cache.entries.get_mut(att_id).map(|(image, _, last)| {
            *last = clock;
            image.clone()
        })
    })
}

fn ui_image_put(att_id: &str, image: slint::Image) {
    let size = image.size();
    let bytes = (size.width as usize) * (size.height as usize) * 4;
    UI_IMAGES.with(|cell| {
        let mut cache = cell.borrow_mut();
        cache.clock = cache.clock.wrapping_add(1);
        let clock = cache.clock;
        if let Some((_, old_bytes, _)) = cache.entries.insert(att_id.to_string(), (image, bytes, clock)) {
            cache.bytes = cache.bytes.saturating_sub(old_bytes);
        }
        cache.bytes += bytes;
        while cache.bytes > UI_IMAGE_CACHE_BYTES && cache.entries.len() > 1 {
            let Some(oldest) = cache
                .entries
                .iter()
                .min_by_key(|(_, (_, _, last))| *last)
                .map(|(key, _)| key.clone())
            else {
                break;
            };
            if let Some((_, removed_bytes, _)) = cache.entries.remove(&oldest) {
                cache.bytes = cache.bytes.saturating_sub(removed_bytes);
            }
        }
    });
}

pub fn get_attachment_cache() -> Arc<AttachmentCache> {
    ATTACHMENT_CACHE.get_or_init(|| {
        let mut temp_dir = std::env::temp_dir();
        temp_dir.push("Litecord");
        temp_dir.push("temp_images");

        if let Err(e) = std::fs::create_dir_all(&temp_dir) {
            warn!("Não foi possível criar diretório temporário de imagens: {}", e);
        }

        Arc::new(AttachmentCache {
            preview_cache: Mutex::new(HashMap::with_capacity(64)),
            full_cache: Mutex::new(HashMap::with_capacity(32)),
            temp_dir,
        })
    }).clone()
}

pub fn cleanup_temp_attachments() {
    let mut temp_dir = std::env::temp_dir();
    temp_dir.push("Litecord");
    temp_dir.push("temp_images");
    if temp_dir.exists() {
        let _ = std::fs::remove_dir_all(&temp_dir);
        let _ = std::fs::create_dir_all(&temp_dir);
    }
}

pub fn sanitize_filename(filename: &str) -> String {
    let clean = std::path::Path::new(filename)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("attachment.bin")
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '.' || *c == '_' || *c == '-')
        .collect::<String>();
    if clean.is_empty() { "attachment.bin".to_string() } else { clean }
}

impl AttachmentCache {
    /// Check if preview is in memory or disk
    pub fn get_preview(&self, att_id: &str) -> Option<slint::Image> {
        if att_id.is_empty() {
            return None;
        }

        if let Ok(guard) = self.preview_cache.lock() {
            if let Some(dec) = guard.get(att_id) {
                let pixel_buffer = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
                    &dec.rgba,
                    dec.width,
                    dec.height,
                );
                return Some(slint::Image::from_rgba8(pixel_buffer));
            }
        }
        None
    }

    /// Check if full image is in memory or saved on disk
    pub fn get_full(&self, att_id: &str, filename: &str) -> Option<slint::Image> {
        if att_id.is_empty() {
            return None;
        }

        // 1. In memory
        if let Ok(guard) = self.full_cache.lock() {
            if let Some(dec) = guard.get(att_id) {
                return Some(slint::Image::from_rgba8(
                    slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
                        &dec.rgba,
                        dec.width,
                        dec.height,
                    ),
                ));
            }
        }

        // 2. On disk in %TEMP%
        let safe_name = sanitize_filename(filename);
        let file_path = self.temp_dir.join(format!("{}_{}", att_id, safe_name));
        if file_path.metadata().map(|metadata| metadata.len() <= MAX_VIEWER_IMAGE_BYTES as u64).unwrap_or(false) {
            if let Ok(bytes) = std::fs::read(&file_path) {
                if let Some(dec) = decode_bytes_to_rgba(&bytes) {
                    let image = slint::Image::from_rgba8(
                        slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
                            &dec.rgba,
                            dec.width,
                            dec.height,
                        ),
                    );
                    insert_bounded_image(&self.full_cache, att_id.to_string(), dec, MAX_FULL_CACHE_ENTRIES);
                    return Some(image);
                }
            }
        }

        None
    }

    /// `get_full` that reuses the Slint handle on the UI thread.
    ///
    /// The model is rebuilt every time a batch of downloads finishes; creating a
    /// new texture for each attachment on every rebuild made image-heavy channels
    /// allocate hundreds of MB of throwaway textures.
    pub fn get_full_for_ui(&self, att_id: &str, filename: &str) -> Option<slint::Image> {
        if let Some(image) = ui_image_get(att_id) {
            return Some(image);
        }
        let image = self.get_full(att_id, filename)?;
        ui_image_put(att_id, image.clone());
        Some(image)
    }

    /// Clear all cached in-memory decoded textures to reclaim RAM
    pub fn clear_memory(&self) {
        if let Ok(mut guard) = self.preview_cache.lock() {
            guard.clear();
        }
        if let Ok(mut guard) = self.full_cache.lock() {
            guard.clear();
        }
    }
    /// Fetch a bounded inline thumbnail in the background. The original file is not
    /// written to disk; full resolution is fetched only when the viewer is opened.
    pub fn fetch_preview_async(&self, att_id: &str, url: &str, app_weak: slint::Weak<crate::AppWindow>) {
        if att_id.is_empty() || url.is_empty() {
            return;
        }

        if self.preview_cache.lock().map(|cache| cache.contains_key(att_id)).unwrap_or(true) {
            return;
        }
        match previews_in_flight().lock() {
            Ok(mut in_flight) => {
                if !in_flight.insert(att_id.to_string()) {
                    return;
                }
            }
            Err(_) => return,
        }

        let cache_arc = get_attachment_cache();
        let id_str = att_id.to_string();
        let thumb_url = if url.contains('?') {
            format!("{}&width=480&height=480", url)
        } else {
            format!("{}?width=480&height=480", url)
        };

        tokio::spawn(async move {
            let builder = reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(8));
            if let Ok(client) = crate::utils::apply_proxy_to_builder(builder).build() {
                if let Ok(resp) = client.get(&thumb_url).send().await {
                    if resp.status().is_success() {
                        if let Some(bytes) = response_bytes_limited(resp, MAX_PREVIEW_RESPONSE_BYTES).await {
                            if let Some(dec) = decode_bytes_to_preview(&bytes) {
                                insert_bounded_image(&cache_arc.preview_cache, id_str.clone(), dec, MAX_PREVIEW_CACHE_ENTRIES);
                                queue_attachment_update(&id_str, app_weak.clone());
                            }
                        }
                    }
                }
            }
            if let Ok(mut in_flight) = previews_in_flight().lock() {
                in_flight.remove(&id_str);
            }
        });
    }

    /// Fetch the original image into the bounded in-memory cache for the viewer.
    /// Unlike the explicit attachment download action, this does not create a temp file.
    pub fn fetch_full_in_memory_async(&self, att_id: &str, url: &str, app_weak: slint::Weak<crate::AppWindow>) {
        if att_id.is_empty() || url.is_empty() {
            return;
        }
        if self.full_cache.lock().map(|cache| cache.contains_key(att_id)).unwrap_or(true) {
            return;
        }
        match memory_fetches_in_flight().lock() {
            Ok(mut in_flight) => {
                if !in_flight.insert(att_id.to_string()) {
                    return;
                }
            }
            Err(_) => return,
        }

        let cache_arc = get_attachment_cache();
        let id_str = att_id.to_string();
        let url_str = url.to_string();
        tokio::spawn(async move {
            let builder = reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(30));
            if let Ok(client) = crate::utils::apply_proxy_to_builder(builder).build() {
                if let Ok(resp) = client.get(&url_str).send().await {
                    if resp.status().is_success() {
                        if let Some(bytes) = response_bytes_limited(resp, MAX_VIEWER_IMAGE_BYTES).await {
                            if let Some(dec) = decode_bytes_to_rgba(&bytes) {
                                insert_bounded_image(&cache_arc.full_cache, id_str.clone(), dec, MAX_FULL_CACHE_ENTRIES);
                                queue_attachment_update(&id_str, app_weak.clone());
                            }
                        }
                    }
                }
            }
            if let Ok(mut in_flight) = memory_fetches_in_flight().lock() {
                in_flight.remove(&id_str);
            }
        });
    }

    /// On-demand downloader: downloads full crisp image to %TEMP%/Litecord/temp_images
    pub fn download_full_async(&self, att_id: &str, filename: &str, url: &str, app_weak: slint::Weak<crate::AppWindow>) {
        if att_id.is_empty() || url.is_empty() {
            return;
        }

        // The chat model is rebuilt while downloads run; without this guard the same
        // picture would be requested again on every rebuild.
        match downloads_in_flight().lock() {
            Ok(mut in_flight) => {
                if !in_flight.insert(att_id.to_string()) {
                    return;
                }
            }
            Err(_) => return,
        }

        let cache_arc = get_attachment_cache();
        let id_str = att_id.to_string();
        let safe_name = sanitize_filename(filename);
        let file_path = self.temp_dir.join(format!("{}_{}", att_id, safe_name));
        let url_str = url.to_string();

        tokio::spawn(async move {
            let download_result = async {
                let builder = reqwest::Client::builder()
                    .timeout(std::time::Duration::from_secs(30));
                let client = crate::utils::apply_proxy_to_builder(builder)
                    .build()
                    .map_err(|error| error.to_string())?;
                let response = client.get(&url_str).send().await.map_err(|error| error.to_string())?;
                let status = response.status();
                if !status.is_success() {
                    return Err(format!("Attachment download returned HTTP {}", status));
                }
                if response.content_length().is_some_and(|length| length > MAX_VIEWER_IMAGE_BYTES as u64) {
                    return Err(format!("Attachment exceeds the {} MiB image limit", MAX_VIEWER_IMAGE_BYTES / (1024 * 1024)));
                }

                let mut stream = response.bytes_stream();
                let mut file = tokio::fs::File::create(&file_path)
                    .await
                    .map_err(|error| error.to_string())?;
                let mut total_bytes = 0u64;

                while let Some(chunk) = stream.next().await {
                    let chunk = chunk.map_err(|error| error.to_string())?;
                    let chunk_len = chunk.len() as u64;
                    if chunk_len > MAX_VIEWER_IMAGE_BYTES as u64
                        || total_bytes > MAX_VIEWER_IMAGE_BYTES as u64 - chunk_len
                    {
                        return Err(format!("Attachment exceeds the {} MiB image limit", MAX_VIEWER_IMAGE_BYTES / (1024 * 1024)));
                    }
                    total_bytes += chunk_len;
                    file.write_all(&chunk).await.map_err(|error| error.to_string())?;
                }
                file.flush().await.map_err(|error| error.to_string())?;
                Ok::<u64, String>(total_bytes)
            }.await;

            match download_result {
                Ok(total_bytes) if total_bytes <= MAX_VIEWER_IMAGE_BYTES as u64 => {
                    if let Ok(bytes) = tokio::fs::read(&file_path).await {
                        if let Some(dec) = decode_bytes_to_rgba(&bytes) {
                            insert_bounded_image(&cache_arc.full_cache, id_str.clone(), dec, MAX_FULL_CACHE_ENTRIES);
                            queue_attachment_update(&id_str, app_weak.clone());
                        }
                    }
                }
                Ok(_) => {
                    // Defensive fallback: the stream limit should reject this before
                    // the file reaches disk.
                    warn!("Attachment {} exceeded the image download limit", id_str);
                    let _ = tokio::fs::remove_file(&file_path).await;
                    queue_attachment_update(&id_str, app_weak.clone());
                }
                Err(error) => {
                    warn!("Attachment download failed for {}: {}", id_str, error);
                    let _ = tokio::fs::remove_file(&file_path).await;
                    queue_attachment_update(&id_str, app_weak.clone());
                }
            }
            if let Ok(mut in_flight) = downloads_in_flight().lock() {
                in_flight.remove(&id_str);
            }
        });
    }
}

fn decode_bounded_image(bytes: &[u8], max_bytes: usize, max_side: u32) -> Option<DecodedImage> {
    if bytes.is_empty() || bytes.len() > max_bytes {
        return None;
    }

    let dimensions_reader = image::ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let (width, height) = dimensions_reader.into_dimensions().ok()?;
    if width == 0
        || height == 0
        || width > MAX_IMAGE_SIDE
        || height > MAX_IMAGE_SIDE
        || (width as u64 * height as u64) > MAX_IMAGE_PIXELS
    {
        warn!("Image rejected because its dimensions exceed the preview safety limits: {}x{}", width, height);
        return None;
    }

    let mut reader = image::ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_IMAGE_SIDE);
    limits.max_image_height = Some(MAX_IMAGE_SIDE);
    limits.max_alloc = Some(MAX_IMAGE_DECODE_ALLOC);
    reader.limits(limits);

    let decoded = reader.decode().ok()?;
    let fitted = decoded.thumbnail(max_side, max_side).to_rgba8();
    let (width, height) = fitted.dimensions();
    Some(DecodedImage {
        width,
        height,
        rgba: fitted.into_raw(),
    })
}

fn decode_bytes_to_rgba(bytes: &[u8]) -> Option<DecodedImage> {
    decode_bounded_image(bytes, MAX_VIEWER_IMAGE_BYTES, 1024)
}

fn decode_bytes_to_preview(bytes: &[u8]) -> Option<DecodedImage> {
    decode_bounded_image(bytes, MAX_PREVIEW_RESPONSE_BYTES, 480)
}
