//! A small PNG for GetSourceScreenshot: a gradient in a colour made from the
//! source's name, so every scene's picture looks different. Stored, not compressed:
//! it is a few kilobytes and needs no compression library.

use base64::engine::general_purpose::STANDARD;
use base64::Engine;

const WIDTH: u32 = 48;
const HEIGHT: u32 = 27;

/// The picture as a PPM (P6: a short header, then the colours), base64 encoded: what
/// OBS gives for `imageFormat` "ppm".
pub fn picture_ppm(name: &str) -> String {
    let mut ppm = format!("P6\n{WIDTH} {HEIGHT}\n255\n").into_bytes();
    for y in 0..HEIGHT {
        ppm.extend(row(name, y));
    }
    STANDARD.encode(ppm)
}

/// One row of the picture's colours.
fn row(name: &str, y: u32) -> Vec<u8> {
    let seed: u64 = name.bytes().map(u64::from).sum::<u64>() * 37;
    let base = [
        ((seed * 3) % 200 + 30) as f64,
        ((seed * 7) % 200 + 30) as f64,
        ((seed * 11) % 200 + 30) as f64,
    ];
    let mut out = Vec::with_capacity((WIDTH * 3) as usize);
    for x in 0..WIDTH {
        let shade = 0.55
            + 0.45
                * (f64::from(x) / f64::from(WIDTH))
                * (1.0 - f64::from(y) / (f64::from(HEIGHT) * 1.6));
        out.extend(base.iter().map(|colour| (colour * shade).min(255.0) as u8));
    }
    out
}

/// The picture, base64 encoded.
pub fn picture(name: &str) -> String {
    let seed: u64 = name.bytes().map(u64::from).sum::<u64>() * 37;
    let base = [
        ((seed * 3) % 200 + 30) as f64,
        ((seed * 7) % 200 + 30) as f64,
        ((seed * 11) % 200 + 30) as f64,
    ];
    let mut rows = Vec::with_capacity(((WIDTH * 3 + 1) * HEIGHT) as usize);
    for y in 0..HEIGHT {
        rows.push(0); // no filter on this row
        for x in 0..WIDTH {
            let shade = 0.55
                + 0.45
                    * (f64::from(x) / f64::from(WIDTH))
                    * (1.0 - f64::from(y) / (f64::from(HEIGHT) * 1.6));
            rows.extend(base.iter().map(|colour| (colour * shade).min(255.0) as u8));
        }
    }
    let mut header = Vec::with_capacity(13);
    header.extend(WIDTH.to_be_bytes());
    header.extend(HEIGHT.to_be_bytes());
    header.extend([8, 2, 0, 0, 0]); // 8 bits, RGB, no interlace
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    chunk(&mut png, b"IHDR", &header);
    chunk(&mut png, b"IDAT", &zlib_stored(&rows));
    chunk(&mut png, b"IEND", &[]);
    STANDARD.encode(png)
}

fn chunk(png: &mut Vec<u8>, kind: &[u8; 4], body: &[u8]) {
    png.extend((body.len() as u32).to_be_bytes());
    png.extend(kind);
    png.extend(body);
    let mut checked = kind.to_vec();
    checked.extend(body);
    png.extend(crc32(&checked).to_be_bytes());
}

/// zlib data made of stored (uncompressed) deflate blocks.
fn zlib_stored(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x78, 0x01];
    let blocks: Vec<&[u8]> = data.chunks(65_535).collect();
    for (index, block) in blocks.iter().enumerate() {
        let last = u8::from(index + 1 == blocks.len());
        let length = block.len() as u16;
        out.push(last);
        out.extend(length.to_le_bytes());
        out.extend((!length).to_le_bytes());
        out.extend(*block);
    }
    out.extend(adler32(data).to_be_bytes());
    out
}

fn adler32(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for byte in data {
        a = (a + u32::from(*byte)) % 65_521;
        b = (b + a) % 65_521;
    }
    (b << 16) | a
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for byte in data {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            let low_bit = crc & 1;
            crc = (crc >> 1) ^ (0xEDB8_8320 & 0u32.wrapping_sub(low_bit));
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checksums_match_their_known_values() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(adler32(b"Wikipedia"), 0x11E6_0398);
    }

    #[test]
    fn every_name_gets_a_png_of_its_own() {
        let one = STANDARD.decode(picture("Gameplay")).unwrap();
        let two = STANDARD.decode(picture("BRB")).unwrap();
        assert!(one.starts_with(b"\x89PNG\r\n\x1a\n"));
        assert_ne!(one, two);
    }
}
