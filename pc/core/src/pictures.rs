//! Your own pictures on keys (module 71): a picture you pick, or a program's own icon,
//! made key-sized and kept in the app's own folder, so moving or deleting the original
//! never breaks the key. A key names its picture as `picture:<id>`, the id being the
//! first 16 hex digits of the small PNG's SHA-256: never a path, so a deck (or a phone)
//! can only point at pictures this PC already made.

use std::path::{Path, PathBuf};

use image::{ImageFormat, ImageReader, Limits, RgbaImage};
use sha2::{Digest, Sha256};

/// A key's picture, at most this many pixels a side.
pub const PICTURE_SIZE: u32 = 96;
/// The folder, inside the app's own, that holds them.
pub const FOLDER: &str = "pictures";
/// How a key's icon names a picture.
pub const PREFIX: &str = "picture:";
/// A picture file bigger than this isn't read (a photo straight off a camera is fine).
pub const MAX_FILE: u64 = 20 * 1024 * 1024;

/// The picture's id, when this icon names one.
pub fn id_of(icon: &str) -> Option<&str> {
    let id = icon.strip_prefix(PREFIX)?;
    is_id(id).then_some(id)
}

/// 16 lowercase hex digits.
pub fn is_id(id: &str) -> bool {
    id.len() == 16
        && id
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Where a picture lives.
pub fn path(folder: &Path, id: &str) -> PathBuf {
    folder.join(FOLDER).join(format!("{id}.png"))
}

/// Read a picture the person picked (PNG or JPEG), make it key-sized and keep it.
/// Gives the icon for the key, like "picture:0123456789abcdef".
pub fn add_file(folder: &Path, file: &Path) -> Result<String, String> {
    let size = std::fs::metadata(file)
        .map_err(|_| "That picture can't be read".to_string())?
        .len();
    if size > MAX_FILE {
        return Err("That picture is too big. Pick one under 20 MB".into());
    }
    let mut reader = ImageReader::open(file)
        .map_err(|_| "That picture can't be read".to_string())?
        .with_guessed_format()
        .map_err(|_| "That picture can't be read".to_string())?;
    if !matches!(reader.format(), Some(ImageFormat::Png | ImageFormat::Jpeg)) {
        return Err("Pick a PNG or JPEG picture".into());
    }
    let mut limits = Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(256 * 1024 * 1024);
    reader.limits(limits);
    let picture = reader
        .decode()
        .map_err(|_| "That picture can't be read".to_string())?
        .into_rgba8();
    keep(folder, &picture)
}

/// Keep a picture given as RGBA pixels (a program's icon): key-sized, as a PNG.
pub fn add_pixels(folder: &Path, width: u32, height: u32, rgba: Vec<u8>) -> Result<String, String> {
    let picture = RgbaImage::from_raw(width, height, rgba)
        .ok_or_else(|| "The program's icon can't be read".to_string())?;
    keep(folder, &picture)
}

fn keep(folder: &Path, picture: &RgbaImage) -> Result<String, String> {
    let png = small_png(picture)?;
    let id = id_for(&png);
    let path = path(folder, &id);
    if !path.exists() {
        std::fs::create_dir_all(folder.join(FOLDER))
            .and_then(|()| std::fs::write(&path, &png))
            .map_err(|_| "The picture couldn't be saved".to_string())?;
    }
    Ok(format!("{PREFIX}{id}"))
}

/// The picture shrunk to fit [`PICTURE_SIZE`] (never made bigger), as a PNG.
pub fn small_png(picture: &RgbaImage) -> Result<Vec<u8>, String> {
    let (width, height) = picture.dimensions();
    if width == 0 || height == 0 {
        return Err("That picture is empty".into());
    }
    let scale = (PICTURE_SIZE as f64 / width.max(height) as f64).min(1.0);
    let (w, h) = (
        ((width as f64 * scale).round() as u32).max(1),
        ((height as f64 * scale).round() as u32).max(1),
    );
    let small = image::imageops::thumbnail(picture, w, h);
    let mut png = Vec::new();
    small
        .write_to(&mut std::io::Cursor::new(&mut png), ImageFormat::Png)
        .map_err(|_| "The picture couldn't be saved".to_string())?;
    Ok(png)
}

fn id_for(png: &[u8]) -> String {
    Sha256::digest(png)
        .iter()
        .take(8)
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// A kept picture's PNG, for phones.
pub fn png(folder: &Path, id: &str) -> Option<Vec<u8>> {
    if !is_id(id) {
        return None;
    }
    std::fs::read(path(folder, id)).ok()
}

/// A kept picture's pixels, for the PC's own window: width, height, RGBA.
pub fn pixels(folder: &Path, id: &str) -> Option<(u32, u32, Vec<u8>)> {
    let png = png(folder, id)?;
    let picture = image::load_from_memory_with_format(&png, ImageFormat::Png)
        .ok()?
        .into_rgba8();
    let (width, height) = picture.dimensions();
    Some((width, height, picture.into_raw()))
}

/// Ready-made pictures for Profile (plan 6.26): small pixel drawings, in the person's colour,
/// like the logo. Each is 8 by 8; `#` is a lit pixel.
pub const READY_MADE: [(&str, &str, [&str; 8]); 6] = [
    (
        "heart",
        "Heart",
        [
            "........", ".##..##.", "########", "########", ".######.", "..####..", "...##...",
            "........",
        ],
    ),
    (
        "star",
        "Star",
        [
            "...##...", "...##...", "########", ".######.", "..####..", ".##..##.", ".#....#.",
            "........",
        ],
    ),
    (
        "bolt",
        "Bolt",
        [
            "....###.", "...###..", "..###...", ".######.", "...###..", "..###...", ".##.....",
            "#.......",
        ],
    ),
    (
        "pad",
        "Game pad",
        [
            "........", ".######.", "########", "#.####.#", "##.##.##", "########", "##....##",
            "........",
        ],
    ),
    (
        "crown",
        "Crown",
        [
            "........", "#..##..#", "##.##.##", "########", "########", "########", "########",
            "........",
        ],
    ),
    (
        "ghost",
        "Ghost",
        [
            "..####..", ".######.", "##.##.##", "########", "########", "########", "#.##.#.#",
            "........",
        ],
    ),
];

/// A ready-made picture's lit pixels as path commands on a 64-unit square (for the PC's
/// own preview), centred with a margin.
pub fn ready_made_path(id: &str) -> Option<String> {
    let (_, _, rows) = READY_MADE.iter().find(|(each, _, _)| *each == id)?;
    let mut path = String::new();
    for (y, row) in rows.iter().enumerate() {
        for (x, cell) in row.chars().enumerate() {
            if cell == '#' {
                path.push_str(&format!("M{} {}h4v4h-4z ", 16 + x * 4, 16 + y * 4));
            }
        }
    }
    Some(path.trim_end().to_string())
}

/// A ready-made picture drawn at 256 by 256: white pixels on `colour` (0xRRGGBB).
pub fn ready_made_pixels(id: &str, colour: u32) -> Option<(u32, u32, Vec<u8>)> {
    let (_, _, rows) = READY_MADE.iter().find(|(each, _, _)| *each == id)?;
    let size = 256u32;
    let cell = 18u32;
    let start = (size - cell * 8) / 2;
    let back = [(colour >> 16) as u8, (colour >> 8) as u8, colour as u8, 255];
    let mut rgba = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let lit = x >= start && y >= start && x < start + cell * 8 && y < start + cell * 8 && {
                let row = rows[((y - start) / cell) as usize].as_bytes();
                row[((x - start) / cell) as usize] == b'#'
            };
            rgba.extend_from_slice(if lit { &[255, 255, 255, 255] } else { &back });
        }
    }
    Some((size, size, rgba))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_picture_id_names_a_picture() {
        assert_eq!(id_of("picture:0123456789abcdef"), Some("0123456789abcdef"));
        assert_eq!(id_of("picture:../../secret.png"), None);
        assert_eq!(id_of("picture:0123456789ABCDEF"), None);
        assert_eq!(id_of("mic"), None);
    }
}
