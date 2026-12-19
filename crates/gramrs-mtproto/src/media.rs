use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use gramrs_tl::{enums, functions, types};
use rand::RngExt;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

use crate::connection::{Connection, RpcErrorInfo};

/// Maximum Telegram upload part size (512 KB; divisible by 1024 and divides 1 MB evenly).
pub const UPLOAD_PART_SIZE: usize = 512 * 1024;

/// Telegram threshold above which `upload.saveBigFilePart` and `InputFileBig` are required (10 MB).
pub const BIG_FILE_THRESHOLD: u64 = 10 * 1024 * 1024;

/// Maximum Telegram `upload.getFile` chunk size (512 KB; divisible by 4096 and divides 1 MB evenly).
pub const DOWNLOAD_CHUNK_SIZE: i32 = 512 * 1024;

/// Default parallel worker count for chunked media transfers (2 pipelined chunks per TCP connection).
pub const DEFAULT_WORKERS: usize = 8;

/// Upper bound on parallel transfer workers to avoid excessive memory or flood waits.
pub const MAX_WORKERS: usize = 16;

/// Default number of parallel TCP connections in a per-DC media pool.
pub const DEFAULT_MEDIA_CONNS: usize = 4;

/// Upper bound on parallel TCP connections per DC in the media pool.
pub const MAX_MEDIA_CONNS: usize = 8;

/// Callback invoked after each transferred chunk with `(current_bytes, total_bytes)`.
/// Internal sentinel returned by `upload_file` when a progress callback requests abort.
pub const STOP_TRANSMISSION_SENTINEL: &str = "__GRAMRS_STOP_TRANSMISSION__";

/// Callback invoked after each transferred chunk with `(current_bytes, total_bytes)`.
/// Return `false` to abort the upload/download immediately (`StopTransmission`).
pub type ProgressCallback = Arc<dyn Fn(u64, u64) -> bool + Send + Sync>;

/// Media attachment metadata extracted from an incoming Telegram message.
#[derive(Clone, Debug, PartialEq)]
pub struct MediaInfo {
    /// Media category: `"photo"`, `"document"`, `"video"`, `"audio"`, `"voice"`, `"animation"`, or `"sticker"`.
    pub kind: String,
    pub id: i64,
    pub access_hash: i64,
    pub file_reference: Vec<u8>,
    pub dc_id: i32,
    pub file_name: Option<String>,
    pub mime_type: Option<String>,
    pub size: i64,
    /// Selected photo size type (e.g. `"y"`, `"x"`, `"w"`) for photos; empty for documents.
    pub thumb_size: String,
    pub width: Option<i32>,
    pub height: Option<i32>,
    pub duration: Option<f64>,
    pub title: Option<String>,
    pub performer: Option<String>,
    pub origin_chat_id: Option<i64>,
    pub origin_message_id: Option<i32>,
}

impl MediaInfo {
    /// Converts this media descriptor into a TL `InputFileLocation` for `upload.getFile`.
    pub fn to_input_location(&self) -> enums::InputFileLocation {
        if self.kind == "photo" {
            enums::InputFileLocation::InputPhotoFileLocation(Box::new(
                types::InputPhotoFileLocation {
                    id: self.id,
                    access_hash: self.access_hash,
                    file_reference: self.file_reference.clone(),
                    thumb_size: self.thumb_size.clone(),
                },
            ))
        } else {
            enums::InputFileLocation::InputDocumentFileLocation(Box::new(
                types::InputDocumentFileLocation {
                    id: self.id,
                    access_hash: self.access_hash,
                    file_reference: self.file_reference.clone(),
                    thumb_size: String::new(),
                },
            ))
        }
    }

    /// Generates a safe default filename when the caller does not provide one.
    pub fn default_filename(&self, fallback_ext: &str) -> String {
        if let Some(name) = &self.file_name {
            let trimmed = Path::new(name)
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .trim();
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }
        let ext = if !fallback_ext.is_empty() && fallback_ext != "bin" {
            fallback_ext
        } else if self.kind == "photo" {
            "jpg"
        } else if let Some(mime) = &self.mime_type {
            ext_from_mime_type(mime)
        } else {
            "bin"
        };
        format!("{}_{}.{}", self.kind, self.id, ext)
    }

    /// Encodes this media into a portable URL-safe Base64 `file_id`.
    pub fn file_id(&self) -> String {
        crate::file_id::encode_file_id(self)
    }

    /// Encodes a stable cross-bot `file_unique_id`.
    pub fn file_unique_id(&self) -> String {
        crate::file_id::encode_file_unique_id(self)
    }

    /// Converts this `MediaInfo` into a cached TL `InputMedia` (re-send without re-uploading).
    pub fn to_input_media(&self, spoiler: bool) -> enums::InputMedia {
        if self.kind == "photo" {
            enums::InputMedia::InputMediaPhoto(Box::new(types::InputMediaPhoto {
                spoiler,
                live_photo: false,
                id: enums::InputPhoto::InputPhoto(Box::new(types::InputPhoto {
                    id: self.id,
                    access_hash: self.access_hash,
                    file_reference: self.file_reference.clone(),
                })),
                ttl_seconds: None,
                video: None,
            }))
        } else {
            enums::InputMedia::InputMediaDocument(Box::new(types::InputMediaDocument {
                spoiler,
                id: enums::InputDocument::InputDocument(Box::new(types::InputDocument {
                    id: self.id,
                    access_hash: self.access_hash,
                    file_reference: self.file_reference.clone(),
                })),
                video_cover: None,
                video_timestamp: None,
                ttl_seconds: None,
                query: None,
            }))
        }
    }
}

/// Result of uploading a local file to Telegram servers via parallel chunks.
#[derive(Clone, Debug)]
pub struct UploadedFile {
    pub input_file: enums::InputFile,
    pub file_name: String,
    pub size: u64,
    pub parts: i32,
    pub is_big: bool,
}

/// Download failure distinguishing cross-DC `FILE_MIGRATE_X` redirects from fatal errors.
#[derive(Debug)]
pub enum DownloadFailure {
    MigrateDc(i32),
    FileReferenceExpired,
    Stopped,
    Err(String),
}

impl From<String> for DownloadFailure {
    fn from(s: String) -> Self {
        Self::Err(s)
    }
}

/// Extracts downloadable `MediaInfo` from a TL `MessageMedia` attachment if supported.
pub fn extract_media_info(media: &enums::MessageMedia) -> Option<MediaInfo> {
    match media {
        enums::MessageMedia::MessageMediaPhoto(mp) => {
            let enums::Photo::Photo(photo) = mp.photo.as_ref()? else {
                return None;
            };
            let (thumb_size, width, height, size) = pick_largest_photo_size(&photo.sizes)?;
            Some(MediaInfo {
                kind: "photo".to_string(),
                id: photo.id,
                access_hash: photo.access_hash,
                file_reference: photo.file_reference.clone(),
                dc_id: photo.dc_id,
                file_name: None,
                mime_type: Some("image/jpeg".to_string()),
                size,
                thumb_size,
                width: Some(width),
                height: Some(height),
                duration: None,
                title: None,
                performer: None,
                origin_chat_id: None,
                origin_message_id: None,
            })
        }
        enums::MessageMedia::MessageMediaDocument(md) => {
            let enums::Document::Document(doc) = md.document.as_ref()? else {
                return None;
            };

            let mut file_name = None;
            let mut width = None;
            let mut height = None;
            let mut duration = None;
            let mut title = None;
            let mut performer = None;
            let mut kind = if md.video || md.round {
                "video"
            } else if md.voice {
                "voice"
            } else {
                "document"
            };

            for attr in &doc.attributes {
                match attr {
                    enums::DocumentAttribute::DocumentAttributeFilename(a) => {
                        file_name = Some(a.file_name.clone());
                    }
                    enums::DocumentAttribute::DocumentAttributeImageSize(a) => {
                        width = Some(a.w);
                        height = Some(a.h);
                    }
                    enums::DocumentAttribute::DocumentAttributeVideo(a) => {
                        width = Some(a.w);
                        height = Some(a.h);
                        duration = Some(a.duration);
                        if kind == "document" {
                            kind = "video";
                        }
                    }
                    enums::DocumentAttribute::DocumentAttributeAudio(a) => {
                        kind = if a.voice { "voice" } else { "audio" };
                        duration = Some(f64::from(a.duration));
                        title = a.title.clone();
                        performer = a.performer.clone();
                    }
                    enums::DocumentAttribute::DocumentAttributeAnimated => {
                        kind = "animation";
                    }
                    enums::DocumentAttribute::DocumentAttributeSticker(_) => {
                        kind = "sticker";
                    }
                    _ => {}
                }
            }

            Some(MediaInfo {
                kind: kind.to_string(),
                id: doc.id,
                access_hash: doc.access_hash,
                file_reference: doc.file_reference.clone(),
                dc_id: doc.dc_id,
                file_name,
                mime_type: Some(doc.mime_type.clone()),
                size: doc.size,
                thumb_size: String::new(),
                width,
                height,
                duration,
                title,
                performer,
                origin_chat_id: None,
                origin_message_id: None,
            })
        }
        _ => None,
    }
}

fn pick_largest_photo_size(sizes: &[enums::PhotoSize]) -> Option<(String, i32, i32, i64)> {
    let mut best: Option<(String, i32, i32, i64)> = None;

    for s in sizes {
        let candidate = match s {
            enums::PhotoSize::PhotoSize(p) => (p.r#type.clone(), p.w, p.h, i64::from(p.size)),
            enums::PhotoSize::PhotoSizeProgressive(p) => {
                let sz = p.sizes.last().copied().unwrap_or(0);
                (p.r#type.clone(), p.w, p.h, i64::from(sz))
            }
            enums::PhotoSize::PhotoCachedSize(p) => {
                (p.r#type.clone(), p.w, p.h, p.bytes.len() as i64)
            }
            _ => continue,
        };

        let replace = match &best {
            None => true,
            Some((_, bw, bh, bsz)) => {
                candidate.3 > *bsz
                    || (candidate.3 == *bsz
                        && i64::from(candidate.1) * i64::from(candidate.2)
                            > i64::from(*bw) * i64::from(*bh))
            }
        };
        if replace {
            best = Some(candidate);
        }
    }

    best
}

/// Guesses a standard MIME type from a filename extension.
pub fn guess_mime_type(file_name: &str) -> &'static str {
    let ext = Path::new(file_name)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    match ext.as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "bmp" => "image/bmp",
        "svg" => "image/svg+xml",
        "mp4" | "m4v" => "video/mp4",
        "mkv" => "video/x-matroska",
        "mov" => "video/quicktime",
        "webm" => "video/webm",
        "mp3" => "audio/mpeg",
        "ogg" | "oga" | "opus" => "audio/ogg",
        "wav" => "audio/wav",
        "flac" => "audio/flac",
        "m4a" => "audio/mp4",
        "pdf" => "application/pdf",
        "zip" => "application/zip",
        "tar" => "application/x-tar",
        "gz" | "tgz" => "application/gzip",
        "7z" => "application/x-7z-compressed",
        "json" => "application/json",
        "xml" => "application/xml",
        "csv" => "text/csv",
        "txt" | "log" | "md" => "text/plain",
        "html" | "htm" => "text/html",
        "py" => "text/x-python",
        "rs" => "text/x-rust",
        _ => "application/octet-stream",
    }
}

/// Maps a Telegram `storage.FileType` to a file extension.
pub fn ext_from_file_type(ft: &enums::storage::FileType) -> &'static str {
    match ft {
        enums::storage::FileType::FileJpeg => "jpg",
        enums::storage::FileType::FileGif => "gif",
        enums::storage::FileType::FilePng => "png",
        enums::storage::FileType::FilePdf => "pdf",
        enums::storage::FileType::FileMp3 => "mp3",
        enums::storage::FileType::FileMov => "mov",
        enums::storage::FileType::FileMp4 => "mp4",
        enums::storage::FileType::FileWebp => "webp",
        enums::storage::FileType::FileUnknown | enums::storage::FileType::FilePartial => "bin",
    }
}

fn ext_from_mime_type(mime: &str) -> &'static str {
    match mime.to_ascii_lowercase().as_str() {
        "image/jpeg" => "jpg",
        "image/png" => "png",
        "image/webp" => "webp",
        "image/gif" => "gif",
        "video/mp4" => "mp4",
        "video/quicktime" => "mov",
        "video/webm" => "webm",
        "audio/mpeg" => "mp3",
        "audio/ogg" => "ogg",
        "audio/wav" => "wav",
        "application/pdf" => "pdf",
        "application/zip" => "zip",
        "text/plain" => "txt",
        _ => "bin",
    }
}

/// Clamps requested worker count to a safe `[1, MAX_WORKERS]` range.
pub fn clamp_workers(workers: usize) -> usize {
    if workers == 0 {
        DEFAULT_WORKERS
    } else {
        workers.min(MAX_WORKERS)
    }
}

/// Computes the optimal TCP connection pool size for a transfer of `workers` tasks and `total_bytes`.
pub fn desired_pool_size(workers: usize, total_bytes: u64) -> usize {
    let w = clamp_workers(workers);
    if w <= 1 || (total_bytes > 0 && total_bytes <= (UPLOAD_PART_SIZE as u64) * 2) {
        return 1;
    }
    let by_workers = w.div_ceil(2).clamp(1, DEFAULT_MEDIA_CONNS);
    if total_bytes > 0 {
        let chunks = total_bytes.div_ceil(UPLOAD_PART_SIZE as u64) as usize;
        by_workers.min(chunks).max(1)
    } else {
        by_workers
    }
}

/// Uploads a local file to Telegram using bounded parallel 512 KB chunks striped across `conns`.
/// Automatically switches to `upload.saveBigFilePart` / `InputFileBig` for files > 10 MB.
pub async fn upload_file(
    conns: &[Arc<Connection>],
    path: &Path,
    custom_name: Option<&str>,
    workers: usize,
    progress: Option<ProgressCallback>,
) -> Result<UploadedFile, String> {
    if conns.is_empty() {
        return Err("upload connection pool is empty".to_string());
    }

    let meta = fs::metadata(path)
        .map_err(|e| format!("failed to stat '{}': {e}", path.display()))?;
    let total_size = meta.len();
    if total_size == 0 {
        return Err(format!("cannot upload empty file '{}'", path.display()));
    }

    let file_name = match custom_name {
        Some(n) if !n.trim().is_empty() => n.trim().to_string(),
        _ => path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("file.bin")
            .to_string(),
    };

    let part_size = UPLOAD_PART_SIZE;
    let total_parts = total_size.div_ceil(part_size as u64) as i32;
    let is_big = total_size > BIG_FILE_THRESHOLD;
    let file_id: i64 = rand::rng().random();
    let workers = clamp_workers(workers);

    let mut file = File::open(path)
        .map_err(|e| format!("failed to open '{}': {e}", path.display()))?;

    let sem = Arc::new(Semaphore::new(workers));
    let uploaded_bytes = Arc::new(AtomicU64::new(0));
    let mut join_set: JoinSet<Result<(), String>> = JoinSet::new();

    for part_idx in 0..total_parts {
        let permit = sem
            .clone()
            .acquire_owned()
            .await
            .map_err(|_| "upload semaphore closed".to_string())?;

        let remaining = (total_size - (part_idx as u64) * (part_size as u64)) as usize;
        let to_read = remaining.min(part_size);
        let mut buf = vec![0u8; to_read];
        file.read_exact(&mut buf)
            .map_err(|e| format!("failed to read part {part_idx} of '{}': {e}", path.display()))?;

        let c = Arc::clone(&conns[(part_idx as usize) % conns.len()]);
        let counter = Arc::clone(&uploaded_bytes);
        let cb = progress.clone();
        let chunk_len = to_read as u64;

        join_set.spawn(async move {
            let _permit = permit;
            upload_part_with_retry(&c, file_id, part_idx, total_parts, is_big, buf).await?;
            let current = counter.fetch_add(chunk_len, Ordering::Relaxed) + chunk_len;
            if let Some(cb) = cb {
                if !cb(current.min(total_size), total_size) {
                    return Err(STOP_TRANSMISSION_SENTINEL.to_string());
                }
            }
            Ok(())
        });
    }

    while let Some(res) = join_set.join_next().await {
        match res {
            Ok(Ok(())) => {}
            Ok(Err(e)) => {
                join_set.abort_all();
                return Err(e);
            }
            Err(e) => {
                join_set.abort_all();
                return Err(format!("upload worker task failed: {e}"));
            }
        }
    }

    let input_file = if is_big {
        enums::InputFile::InputFileBig(Box::new(types::InputFileBig {
            id: file_id,
            parts: total_parts,
            name: file_name.clone(),
        }))
    } else {
        enums::InputFile::InputFile(Box::new(types::InputFile {
            id: file_id,
            parts: total_parts,
            name: file_name.clone(),
            md5_checksum: String::new(),
        }))
    };

    Ok(UploadedFile {
        input_file,
        file_name,
        size: total_size,
        parts: total_parts,
        is_big,
    })
}

async fn upload_part_with_retry(
    conn: &Connection,
    file_id: i64,
    part_idx: i32,
    total_parts: i32,
    is_big: bool,
    bytes: Vec<u8>,
) -> Result<(), String> {
    let mut attempts = 0;
    loop {
        let res = if is_big {
            conn.invoke(&functions::upload::SaveBigFilePart {
                file_id,
                file_part: part_idx,
                file_total_parts: total_parts,
                bytes: bytes.clone(),
            })
            .await
        } else {
            conn.invoke(&functions::upload::SaveFilePart {
                file_id,
                file_part: part_idx,
                bytes: bytes.clone(),
            })
            .await
        };

        match res {
            Ok(true) => return Ok(()),
            Ok(false) => {
                return Err(format!(
                    "Telegram rejected upload part {part_idx}/{total_parts} (returned false)"
                ));
            }
            Err(e) => {
                if let Some(info) = RpcErrorInfo::from_error_str(&e)
                    && let Some(wait_secs) = info.flood_wait_secs
                    && wait_secs <= 15
                    && attempts < 3
                {
                    attempts += 1;
                    tokio::time::sleep(Duration::from_secs(wait_secs + 1)).await;
                    continue;
                }
                return Err(format!("upload part {part_idx}/{total_parts} failed: {e}"));
            }
        }
    }
}

async fn fetch_chunk_with_retry(
    conn: &Connection,
    location: &enums::InputFileLocation,
    offset: i64,
    limit: i32,
) -> Result<(Vec<u8>, &'static str), DownloadFailure> {
    let mut attempts = 0;
    loop {
        let req = functions::upload::GetFile {
            precise: true,
            cdn_supported: false,
            location: location.clone(),
            offset,
            limit,
        };

        match conn.invoke(&req).await {
            Ok(enums::upload::File::File(f)) => {
                let ext = ext_from_file_type(&f.r#type);
                return Ok((f.bytes, ext));
            }
            Ok(enums::upload::File::FileCdnRedirect(_)) => {
                return Err(DownloadFailure::Err(
                    "Telegram returned upload.fileCdnRedirect which is not supported yet"
                        .to_string(),
                ));
            }
            Err(e) => {
                if let Some(info) = RpcErrorInfo::from_error_str(&e) {
                    if let Some(dc) = info.migrate_dc {
                        return Err(DownloadFailure::MigrateDc(dc));
                    }
                    if let Some(wait_secs) = info.flood_wait_secs
                        && wait_secs <= 15
                        && attempts < 3
                    {
                        attempts += 1;
                        tokio::time::sleep(Duration::from_secs(wait_secs + 1)).await;
                        continue;
                    }
                }
                return Err(DownloadFailure::Err(format!(
                    "download chunk at offset {offset} failed: {e}"
                )));
            }
        }
    }
}

/// Downloads a Telegram media attachment completely into memory using parallel 512 KB chunks
/// striped across `conns`.
pub async fn download_file_bytes(
    conns: &[Arc<Connection>],
    media: &MediaInfo,
    workers: usize,
    progress: Option<ProgressCallback>,
) -> Result<(Vec<u8>, &'static str), DownloadFailure> {
    if conns.is_empty() {
        return Err(DownloadFailure::Err(
            "download connection pool is empty".to_string(),
        ));
    }

    let location = media.to_input_location();
    let workers = clamp_workers(workers);
    let chunk_size = i64::from(DOWNLOAD_CHUNK_SIZE);
    let total_size = media.size.max(0) as u64;

    if media.size <= 0 || workers <= 1 {
        let mut out = if media.size > 0 {
            Vec::with_capacity(media.size as usize)
        } else {
            Vec::new()
        };
        let mut offset: i64 = 0;
        let mut detected_ext = "bin";

        loop {
            let (bytes, ext) =
                fetch_chunk_with_retry(&conns[0], &location, offset, DOWNLOAD_CHUNK_SIZE).await?;
            if detected_ext == "bin" && ext != "bin" {
                detected_ext = ext;
            }
            let n = bytes.len();
            out.extend_from_slice(&bytes);
            if let Some(cb) = &progress {
                if !cb(out.len() as u64, total_size) {
                    return Err(DownloadFailure::Stopped);
                }
            }
            if n < DOWNLOAD_CHUNK_SIZE as usize {
                break;
            }
            offset += n as i64;
        }
        return Ok((out, detected_ext));
    }

    let total_chunks = (media.size + chunk_size - 1) / chunk_size;
    let sem = Arc::new(Semaphore::new(workers));
    let downloaded_bytes = Arc::new(AtomicU64::new(0));
    let mut join_set: JoinSet<Result<(i64, Vec<u8>, &'static str), DownloadFailure>> =
        JoinSet::new();

    for idx in 0..total_chunks {
        let offset = idx * chunk_size;
        let permit = sem
            .clone()
            .acquire_owned()
            .await
            .map_err(|_| DownloadFailure::Err("download semaphore closed".to_string()))?;
        let c = Arc::clone(&conns[(idx as usize) % conns.len()]);
        let loc = location.clone();
        let counter = Arc::clone(&downloaded_bytes);
        let cb = progress.clone();
        join_set.spawn(async move {
            let _permit = permit;
            let (bytes, ext) =
                fetch_chunk_with_retry(&c, &loc, offset, DOWNLOAD_CHUNK_SIZE).await?;
            let chunk_len = bytes.len() as u64;
            let current = counter.fetch_add(chunk_len, Ordering::Relaxed) + chunk_len;
            if let Some(cb) = cb {
                if !cb(current.min(total_size), total_size) {
                    return Err(DownloadFailure::Stopped);
                }
            }
            Ok((offset, bytes, ext))
        });
    }

    let mut chunks: BTreeMap<i64, Vec<u8>> = BTreeMap::new();
    let mut detected_ext = "bin";

    while let Some(res) = join_set.join_next().await {
        match res {
            Ok(Ok((offset, bytes, ext))) => {
                if detected_ext == "bin" && ext != "bin" {
                    detected_ext = ext;
                }
                chunks.insert(offset, bytes);
            }
            Ok(Err(e)) => {
                join_set.abort_all();
                return Err(e);
            }
            Err(e) => {
                join_set.abort_all();
                return Err(DownloadFailure::Err(format!(
                    "download worker task failed: {e}"
                )));
            }
        }
    }

    let mut out = Vec::with_capacity(media.size as usize);
    let mut expected_offset: i64 = 0;
    for (offset, bytes) in chunks {
        if offset != expected_offset {
            break;
        }
        let n = bytes.len();
        out.extend_from_slice(&bytes);
        expected_offset += n as i64;
        if n < DOWNLOAD_CHUNK_SIZE as usize {
            break;
        }
    }

    Ok((out, detected_ext))
}

/// Streams a Telegram media attachment directly to disk using a bounded-memory parallel window
/// striped across `conns`. Returns the final written file path.
pub async fn download_file_to_path(
    conns: &[Arc<Connection>],
    media: &MediaInfo,
    target_path: Option<&Path>,
    workers: usize,
    progress: Option<ProgressCallback>,
) -> Result<PathBuf, DownloadFailure> {
    if conns.is_empty() {
        return Err(DownloadFailure::Err(
            "download connection pool is empty".to_string(),
        ));
    }

    let location = media.to_input_location();
    let workers = clamp_workers(workers);
    let chunk_size = i64::from(DOWNLOAD_CHUNK_SIZE);
    let total_size = media.size.max(0) as u64;

    // Fetch first chunk up front so we detect both `FILE_MIGRATE_X` and `storage.FileType`
    // before creating any output file on disk.
    let (first_bytes, detected_ext) =
        fetch_chunk_with_retry(&conns[0], &location, 0, DOWNLOAD_CHUNK_SIZE).await?;

    let final_path = resolve_download_path(media, target_path, detected_ext);
    if let Some(parent) = final_path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|e| {
            DownloadFailure::Err(format!(
                "failed to create directory '{}': {e}",
                parent.display()
            ))
        })?;
    }

    let temp_path = make_temp_part_path(&final_path);
    let out_file = File::create(&temp_path).map_err(|e| {
        DownloadFailure::Err(format!(
            "failed to create temp download file '{}': {e}",
            temp_path.display()
        ))
    })?;
    let mut writer = BufWriter::with_capacity(UPLOAD_PART_SIZE, out_file);

    let write_res: Result<(), DownloadFailure> = async {
        writer
            .write_all(&first_bytes)
            .map_err(|e| DownloadFailure::Err(format!("failed to write chunk 0: {e}")))?;

        let downloaded_bytes = Arc::new(AtomicU64::new(first_bytes.len() as u64));
        if let Some(cb) = &progress {
            let cur = first_bytes.len() as u64;
            if !cb(if total_size > 0 { cur.min(total_size) } else { cur }, total_size) {
                return Err(DownloadFailure::Stopped);
            }
        }

        if first_bytes.len() < DOWNLOAD_CHUNK_SIZE as usize {
            writer
                .flush()
                .map_err(|e| DownloadFailure::Err(format!("failed to flush file: {e}")))?;
            return Ok(());
        }

        let mut next_write_offset = first_bytes.len() as i64;

        if media.size <= next_write_offset || workers <= 1 {
            loop {
                let (bytes, _) = fetch_chunk_with_retry(
                    &conns[0],
                    &location,
                    next_write_offset,
                    DOWNLOAD_CHUNK_SIZE,
                )
                .await?;
                let n = bytes.len();
                writer.write_all(&bytes).map_err(|e| {
                    DownloadFailure::Err(format!(
                        "failed to write chunk at offset {next_write_offset}: {e}"
                    ))
                })?;
                next_write_offset += n as i64;
                if let Some(cb) = &progress {
                    let cur = next_write_offset as u64;
                    if !cb(if total_size > 0 { cur.min(total_size) } else { cur }, total_size) {
                        return Err(DownloadFailure::Stopped);
                    }
                }
                if n < DOWNLOAD_CHUNK_SIZE as usize {
                    break;
                }
            }
        } else {
            let mut offsets = Vec::new();
            let mut off = next_write_offset;
            while off < media.size {
                offsets.push(off);
                off += chunk_size;
            }

            let mut join_set: JoinSet<Result<(i64, Vec<u8>), DownloadFailure>> = JoinSet::new();
            let mut pending: BTreeMap<i64, Vec<u8>> = BTreeMap::new();
            let mut next_idx: usize = 0;
            let mut in_flight: usize = 0;
            let mut reached_eof = false;

            loop {
                while !reached_eof
                    && in_flight < workers
                    && next_idx < offsets.len()
                    && pending.len() < workers * 2
                {
                    let req_offset = offsets[next_idx];
                    let c = Arc::clone(&conns[(next_idx + 1) % conns.len()]);
                    next_idx += 1;
                    in_flight += 1;
                    let loc = location.clone();
                    let counter = Arc::clone(&downloaded_bytes);
                    let cb = progress.clone();
                    join_set.spawn(async move {
                        let (bytes, _) =
                            fetch_chunk_with_retry(&c, &loc, req_offset, DOWNLOAD_CHUNK_SIZE)
                                .await?;
                        let n = bytes.len() as u64;
                        let cur = counter.fetch_add(n, Ordering::Relaxed) + n;
                        if let Some(cb) = cb {
                            if !cb(cur.min(total_size), total_size) {
                                return Err(DownloadFailure::Stopped);
                            }
                        }
                        Ok((req_offset, bytes))
                    });
                }

                if in_flight == 0 {
                    break;
                }

                let res = join_set
                    .join_next()
                    .await
                    .ok_or_else(|| DownloadFailure::Err("download join set empty".to_string()))?;
                in_flight -= 1;

                let (chunk_offset, bytes) = match res {
                    Ok(Ok(pair)) => pair,
                    Ok(Err(e)) => {
                        join_set.abort_all();
                        return Err(e);
                    }
                    Err(e) => {
                        join_set.abort_all();
                        return Err(DownloadFailure::Err(format!(
                            "download worker task failed: {e}"
                        )));
                    }
                };

                pending.insert(chunk_offset, bytes);

                while let Some(chunk) = pending.remove(&next_write_offset) {
                    let n = chunk.len();
                    writer.write_all(&chunk).map_err(|e| {
                        DownloadFailure::Err(format!(
                            "failed to write chunk at offset {next_write_offset}: {e}"
                        ))
                    })?;
                    next_write_offset += n as i64;
                    if n < DOWNLOAD_CHUNK_SIZE as usize {
                        reached_eof = true;
                        pending.clear();
                        join_set.abort_all();
                        in_flight = 0;
                        break;
                    }
                }
            }
        }

        writer
            .flush()
            .map_err(|e| DownloadFailure::Err(format!("failed to flush file: {e}")))?;
        Ok(())
    }
    .await;

    drop(writer);

    if let Err(e) = write_res {
        let _ = fs::remove_file(&temp_path);
        return Err(e);
    }

    fs::rename(&temp_path, &final_path).map_err(|e| {
        let _ = fs::remove_file(&temp_path);
        DownloadFailure::Err(format!(
            "failed to finalize download '{}': {e}",
            final_path.display()
        ))
    })?;

    Ok(final_path)
}

fn resolve_download_path(
    media: &MediaInfo,
    target_path: Option<&Path>,
    detected_ext: &str,
) -> PathBuf {
    let default_name = media.default_filename(detected_ext);
    match target_path {
        None => PathBuf::from("downloads").join(default_name),
        Some(p) => {
            let s = p.to_string_lossy();
            if p.is_dir() || s.ends_with('/') || s.ends_with('\\') {
                p.join(default_name)
            } else {
                p.to_path_buf()
            }
        }
    }
}

fn make_temp_part_path(final_path: &Path) -> PathBuf {
    let mut name = final_path
        .file_name()
        .map(|s| s.to_os_string())
        .unwrap_or_default();
    let nonce: u32 = rand::rng().random();
    name.push(format!(".gramrs.{nonce:08x}.part"));
    final_path.with_file_name(name)
}

/// Downloads a single byte chunk at `offset` (must be divisible by 4096) with `limit`
/// (up to 512 KB, divisible by 4096) using `upload.getFile` for streaming downloads.
pub async fn download_chunk(
    conn: &Arc<Connection>,
    media: &MediaInfo,
    offset: i64,
    limit: i32,
) -> Result<Vec<u8>, DownloadFailure> {
    let clamped_limit = limit.clamp(4096, DOWNLOAD_CHUNK_SIZE);
    let aligned_limit = (clamped_limit / 4096) * 4096;
    let location = media.to_input_location();
    let req = functions::upload::GetFile {
        precise: true,
        cdn_supported: false,
        location,
        offset,
        limit: aligned_limit,
    };

    for _attempt in 0..5 {
        match conn.invoke(&req).await {
            Ok(enums::upload::File::File(f)) => return Ok(f.bytes),
            Ok(enums::upload::File::FileCdnRedirect(_)) => {
                return Err(DownloadFailure::Err(
                    "CDN redirect is not supported in chunk streaming".to_string(),
                ));
            }
            Err(err_str) => {
                if let Some(info) = RpcErrorInfo::from_error_str(&err_str) {
                    if let Some(dc) = info.migrate_dc {
                        return Err(DownloadFailure::MigrateDc(dc));
                    }
                    if info.message == "FILE_REFERENCE_EXPIRED" {
                        return Err(DownloadFailure::FileReferenceExpired);
                    }
                    if let Some(wait) = info.flood_wait_secs {
                        if wait <= 30 {
                            tokio::time::sleep(Duration::from_secs(wait + 1)).await;
                            continue;
                        }
                    }
                }
                return Err(DownloadFailure::Err(err_str));
            }
        }
    }
    Err(DownloadFailure::Err("download_chunk exceeded retry attempts".to_string()))
}
