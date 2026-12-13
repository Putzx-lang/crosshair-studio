//! Kode bagikan setelan crosshair: JSON ringkas dalam base64.

use serde::{Deserialize, Serialize};

const PREFIX: &str = "cs1:";
const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct SharePayload {
    pub svg: String,
    pub size: f32,
    pub opacity: f32,
    pub offset: [f32; 2],
}

pub fn encode(payload: &SharePayload) -> String {
    let json = serde_json::to_string(payload).unwrap_or_default();
    format!("{PREFIX}{}", base64_encode(json.as_bytes()))
}

pub fn decode(text: &str) -> Result<SharePayload, String> {
    let compact: String = text.chars().filter(|ch| !ch.is_whitespace()).collect();
    let encoded = compact
        .strip_prefix(PREFIX)
        .ok_or_else(|| format!("Kode harus diawali \"{PREFIX}\"."))?;
    let bytes = base64_decode(encoded).ok_or("Kode tidak valid.")?;
    let mut payload: SharePayload = serde_json::from_slice(&bytes)
        .map_err(|_| "Kode tidak berisi setelan crosshair.".to_owned())?;

    if payload.svg.trim().is_empty() || payload.svg.len() > 1_000_000 {
        return Err("SVG di dalam kode tidak valid.".to_owned());
    }
    payload.size = payload.size.clamp(32.0, 320.0);
    payload.opacity = payload.opacity.clamp(0.05, 1.0);
    payload.offset[0] = payload.offset[0].clamp(-10_000.0, 10_000.0);
    payload.offset[1] = payload.offset[1].clamp(-10_000.0, 10_000.0);
    Ok(payload)
}

fn base64_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let second = chunk.get(1).copied().unwrap_or(0);
        let third = chunk.get(2).copied().unwrap_or(0);
        let block = ((chunk[0] as u32) << 16) | ((second as u32) << 8) | third as u32;

        out.push(ALPHABET[((block >> 18) & 63) as usize] as char);
        out.push(ALPHABET[((block >> 12) & 63) as usize] as char);
        if chunk.len() > 1 {
            out.push(ALPHABET[((block >> 6) & 63) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(ALPHABET[(block & 63) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

fn base64_decode(text: &str) -> Option<Vec<u8>> {
    if text.is_empty() {
        return None;
    }

    let mut values = Vec::with_capacity(text.len());
    let mut padding = 0usize;
    for byte in text.bytes() {
        if byte == b'=' {
            padding += 1;
            if padding > 2 {
                return None;
            }
            values.push(0);
            continue;
        }
        if padding > 0 {
            return None;
        }
        let value = ALPHABET.iter().position(|candidate| *candidate == byte)?;
        values.push(value as u8);
    }

    if values.len() % 4 != 0 {
        return None;
    }

    let mut out = Vec::with_capacity(values.len() / 4 * 3);
    for chunk in values.chunks(4) {
        let block = ((chunk[0] as u32) << 18)
            | ((chunk[1] as u32) << 12)
            | ((chunk[2] as u32) << 6)
            | chunk[3] as u32;
        out.push((block >> 16) as u8);
        out.push((block >> 8) as u8);
        out.push(block as u8);
    }
    out.truncate(out.len().checked_sub(padding)?);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> SharePayload {
        SharePayload {
            svg: crate::templates::TEMPLATES[3].svg.to_owned(),
            size: 96.0,
            opacity: 0.8,
            offset: [12.0, -6.0],
        }
    }

    #[test]
    fn round_trip() {
        let encoded = encode(&sample());
        assert!(encoded.starts_with("cs1:"));
        assert_eq!(decode(&encoded).unwrap(), sample());
    }

    #[test]
    fn rejects_missing_prefix() {
        let encoded = encode(&sample());
        assert!(decode(encoded.trim_start_matches("cs1:")).is_err());
    }

    #[test]
    fn rejects_garbage() {
        assert!(decode("cs1:!!!!").is_err());
        assert!(decode("cs1:").is_err());
        assert!(decode("").is_err());
    }

    #[test]
    fn encoded_code_is_single_line() {
        let encoded = encode(&sample());
        assert!(!encoded.contains('\n'));
        assert!(!encoded.contains('\r'));
    }
}
