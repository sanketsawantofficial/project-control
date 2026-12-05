//! Scene pictures on keys (module 74): OBS gives a small picture as a PPM ("P6"), a
//! short text header and then the colours, so the app needs no image library.

use base64::engine::general_purpose::STANDARD;
use base64::Engine;

/// A picture: its size and its colours, three bytes a pixel, row by row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub rgb: Vec<u8>,
}

/// The largest picture taken: OBS is asked for this width.
pub const KEY_PICTURE_WIDTH: u32 = 160;

/// OBS's `imageData` ("data:…;base64,…" or bare base64) as a picture; None if it isn't
/// a PPM of a sensible size.
pub fn from_obs(image_data: &str) -> Option<Picture> {
    let text = image_data
        .split_once("base64,")
        .map_or(image_data, |(_, data)| data);
    decode(&STANDARD.decode(text.trim()).ok()?)
}

/// A P6 PPM with 255 as its largest value; comments in the header are allowed.
pub fn decode(bytes: &[u8]) -> Option<Picture> {
    let mut fields = Vec::new();
    let mut at = 0;
    while fields.len() < 4 {
        while at < bytes.len() && bytes[at].is_ascii_whitespace() {
            at += 1;
        }
        if bytes.get(at) == Some(&b'#') {
            while at < bytes.len() && bytes[at] != b'\n' {
                at += 1;
            }
            continue;
        }
        let start = at;
        while at < bytes.len() && !bytes[at].is_ascii_whitespace() {
            at += 1;
        }
        if start == at {
            return None;
        }
        fields.push(std::str::from_utf8(&bytes[start..at]).ok()?);
    }
    at += 1; // the one whitespace after the largest value
    let width: u32 = fields[1].parse().ok()?;
    let height: u32 = fields[2].parse().ok()?;
    if fields[0] != "P6" || fields[3] != "255" || width == 0 || height == 0 {
        return None;
    }
    if width > 4 * KEY_PICTURE_WIDTH || height > 4 * KEY_PICTURE_WIDTH {
        return None;
    }
    let size = (width * height * 3) as usize;
    let rgb = bytes.get(at..at + size)?.to_vec();
    Some(Picture { width, height, rgb })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ppm_reads_and_anything_else_does_not() {
        let mut ppm = b"P6\n# OBS\n2 1\n255\n".to_vec();
        ppm.extend([255, 0, 0, 0, 0, 255]);
        let picture = decode(&ppm).unwrap();
        assert_eq!((picture.width, picture.height), (2, 1));
        assert_eq!(picture.rgb, [255, 0, 0, 0, 0, 255]);
        let wrapped = format!(
            "data:image/x-portable-pixmap;base64,{}",
            STANDARD.encode(&ppm)
        );
        assert_eq!(from_obs(&wrapped), Some(picture));
        assert_eq!(decode(b"P6\n2 1\n255\n\x00"), None, "too short");
        assert_eq!(decode(b"\x89PNG"), None);
        assert_eq!(from_obs("data:image/png;base64,iVBORw0KGgo="), None);
    }
}
