use crate::errors::{GramError, GramResult};
use crate::media::MediaInfo;
use crate::session::{b64url_decode, b64url_encode};

const FILE_ID_VERSION: u8 = 1;
const FILE_ID_MAGIC: [u8; 2] = [0x47, 0x46]; // "GF" (GramRs FileId)

/// Encodes a `MediaInfo` into a compact, portable URL-safe Base64 `file_id` string
/// (with zero-byte RLE compression) that can be passed directly to `send_photo`/`send_document`/`send_cached_media`.
pub fn encode_file_id(media: &MediaInfo) -> String {
    let type_tag: u8 = match media.kind.as_str() {
        "photo" => 1,
        "video" => 2,
        "document" => 3,
        "audio" => 4,
        "voice" => 5,
        "animation" => 6,
        "sticker" => 7,
        "video_note" => 8,
        _ => 3,
    };

    let mut raw = Vec::with_capacity(64 + media.file_reference.len());
    raw.extend_from_slice(&FILE_ID_MAGIC);
    raw.push(FILE_ID_VERSION);
    raw.push(type_tag);
    raw.extend_from_slice(&media.dc_id.to_le_bytes());
    raw.extend_from_slice(&media.id.to_le_bytes());
    raw.extend_from_slice(&media.access_hash.to_le_bytes());
    raw.extend_from_slice(&(media.file_reference.len() as u16).to_le_bytes());
    raw.extend_from_slice(&media.file_reference);
    let ts = media.thumb_size.as_bytes();
    raw.push(ts.len().min(255) as u8);
    raw.extend_from_slice(&ts[..ts.len().min(255)]);

    b64url_encode(&rle_encode(&raw))
}

/// Encodes a stable, cross-bot `file_unique_id` from `(kind, id)`.
pub fn encode_file_unique_id(media: &MediaInfo) -> String {
    let type_tag: u8 = if media.kind == "photo" { 1 } else { 2 };
    let mut raw = Vec::with_capacity(9);
    raw.push(type_tag);
    raw.extend_from_slice(&media.id.to_le_bytes());
    b64url_encode(&rle_encode(&raw))
}

/// Decodes a `file_id` produced by `encode_file_id` back into a `MediaInfo` ready for sending or downloading.
pub fn decode_file_id(file_id: &str) -> GramResult<MediaInfo> {
    let compressed = b64url_decode(file_id)
        .map_err(|e| GramError::InvalidArgument(format!("invalid file_id encoding: {e}")))?;
    let raw = rle_decode(&compressed)?;

    if raw.len() < 27 || raw[0..2] != FILE_ID_MAGIC || raw[2] != FILE_ID_VERSION {
        return Err(GramError::InvalidArgument(
            "unrecognized or unsupported file_id format".to_string(),
        ));
    }

    let kind = match raw[3] {
        1 => "photo",
        2 => "video",
        3 => "document",
        4 => "audio",
        5 => "voice",
        6 => "animation",
        7 => "sticker",
        8 => "video_note",
        _ => "document",
    };

    let dc_id = i32::from_le_bytes(raw[4..8].try_into().unwrap());
    let id = i64::from_le_bytes(raw[8..16].try_into().unwrap());
    let access_hash = i64::from_le_bytes(raw[16..24].try_into().unwrap());
    let ref_len = u16::from_le_bytes(raw[24..26].try_into().unwrap()) as usize;
    if raw.len() < 26 + ref_len + 1 {
        return Err(GramError::InvalidArgument("truncated file_id payload".to_string()));
    }
    let file_reference = raw[26..26 + ref_len].to_vec();
    let ts_pos = 26 + ref_len;
    let ts_len = raw[ts_pos] as usize;
    if raw.len() < ts_pos + 1 + ts_len {
        return Err(GramError::InvalidArgument(
            "truncated file_id thumb_size".to_string(),
        ));
    }
    let thumb_size = String::from_utf8_lossy(&raw[ts_pos + 1..ts_pos + 1 + ts_len]).into_owned();

    Ok(MediaInfo {
        kind: kind.to_string(),
        id,
        access_hash,
        file_reference,
        dc_id,
        file_name: None,
        mime_type: None,
        size: 0,
        thumb_size,
        width: None,
        height: None,
        duration: None,
        title: None,
        performer: None,
        origin_chat_id: None,
        origin_message_id: None,
    })
}

/// Telegram-style zero-byte run-length encoding.
fn rle_encode(input: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(input.len());
    let mut zero_run: u8 = 0;

    for &b in input {
        if b == 0 {
            if zero_run == 255 {
                out.push(0);
                out.push(255);
                zero_run = 0;
            }
            zero_run += 1;
        } else {
            if zero_run > 0 {
                out.push(0);
                out.push(zero_run);
                zero_run = 0;
            }
            out.push(b);
        }
    }
    if zero_run > 0 {
        out.push(0);
        out.push(zero_run);
    }
    out
}

fn rle_decode(input: &[u8]) -> GramResult<Vec<u8>> {
    let mut out = Vec::with_capacity(input.len());
    let mut i = 0;
    while i < input.len() {
        if input[i] == 0 {
            if i + 1 >= input.len() {
                return Err(GramError::InvalidArgument("truncated RLE zero run".to_string()));
            }
            let count = input[i + 1] as usize;
            out.resize(out.len() + count, 0);
            i += 2;
        } else {
            out.push(input[i]);
            i += 1;
        }
    }
    Ok(out)
}
