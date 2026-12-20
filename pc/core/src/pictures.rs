//! Your own pictures on keys (module 71): a picture you pick, or a program's own icon,
//! made key-sized and kept in the app's own folder, so moving or deleting the original
//! never breaks the key. A key names its picture as `picture:<id>`, the id being the
//! first 16 hex digits of the small PNG's SHA-256: never a path, so a deck (or a phone)
//! can only point at pictures this PC already made.
//!
//! A moving picture (plan 9.16) is a GIF made into a strip: its frames, each key-sized,
//! one under another in one PNG, and beside it `<id>.json` saying how many frames there
//! are and how long each one shows. Phones and the window play the strip; anything that
//! shows a picture still (Profile, the icon picker) takes its first frame.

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
/// A moving picture keeps at most this many frames: a longer GIF keeps every second one.
pub const MAX_FRAMES: usize = 48;
/// A moving picture's strip stays this small, so it reaches a phone in one message.
pub const MAX_STRIP: usize = 140_000;

/// How a moving picture plays: its strip holds `frames` frames, each shown `ms`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Motion {
    pub frames: u32,
    pub ms: u32,
}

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

/// Read a picture the person picked (PNG, JPEG or GIF), make it key-sized and keep it.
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
    let format = reader.format();
    if !matches!(
        format,
        Some(ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::Gif)
    ) {
        return Err("Pick a PNG, JPEG or GIF picture".into());
    }
    if format == Some(ImageFormat::Gif) {
        let bytes = std::fs::read(file).map_err(|_| "That picture can't be read".to_string())?;
        return add_gif(folder, &bytes);
    }
    reader.limits(limits());
    let picture = reader
        .decode()
        .map_err(|_| "That picture can't be read".to_string())?
        .into_rgba8();
    keep(folder, &picture)
}

fn limits() -> Limits {
    let mut limits = Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(256 * 1024 * 1024);
    limits
}

/// A GIF: one frame is kept as a still picture, more as a moving one.
pub fn add_gif(folder: &Path, bytes: &[u8]) -> Result<String, String> {
    use image::codecs::gif::GifDecoder;
    use image::{AnimationDecoder, ImageDecoder};
    let unreadable = || "That GIF can't be read".to_string();
    let mut decoder = GifDecoder::new(std::io::Cursor::new(bytes)).map_err(|_| unreadable())?;
    decoder.set_limits(limits()).map_err(|_| unreadable())?;
    // Frames past a few hundred are never shown: a long GIF stops being read there
    let mut frames: Vec<(RgbaImage, u32)> = Vec::new();
    for frame in decoder.into_frames().take(MAX_FRAMES * 8) {
        let frame = frame.map_err(|_| unreadable())?;
        let (top, bottom) = frame.delay().numer_denom_ms();
        let ms = top.checked_div(bottom).unwrap_or(100);
        // Made key-sized at once: a long, big GIF never sits whole in memory
        let full = frame.into_buffer();
        let (w, h) = fitted(full.width().max(1), full.height().max(1));
        frames.push((image::imageops::thumbnail(&full, w, h), ms));
    }
    match frames.len() {
        0 => Err(unreadable()),
        1 => keep(folder, &frames[0].0),
        _ => keep_moving(folder, &frames),
    }
}

/// A moving picture: frames made key-sized, one under another, with how long each shows.
fn keep_moving(folder: &Path, frames: &[(RgbaImage, u32)]) -> Result<String, String> {
    let mut step = frames.len().div_ceil(MAX_FRAMES).max(1);
    loop {
        let kept: Vec<&(RgbaImage, u32)> = frames.iter().step_by(step).collect();
        let (png, motion) = strip(&kept, step)?;
        if png.len() <= MAX_STRIP || kept.len() <= 2 {
            if png.len() > MAX_STRIP {
                return Err("That GIF is too big to move on a key. Pick a shorter one".into());
            }
            let id = id_for(&png);
            let path = path(folder, &id);
            if !path.exists() {
                std::fs::create_dir_all(folder.join(FOLDER))
                    .and_then(|()| std::fs::write(&path, &png))
                    .and_then(|()| {
                        std::fs::write(
                            motion_path(folder, &id),
                            format!("{{\"frames\":{},\"ms\":{}}}", motion.frames, motion.ms),
                        )
                    })
                    .map_err(|_| "The picture couldn't be saved".to_string())?;
            }
            return Ok(format!("{PREFIX}{id}"));
        }
        step *= 2;
    }
}

/// The frames, key-sized, in one PNG: and how they play when every `step`th one is kept.
fn strip(frames: &[&(RgbaImage, u32)], step: usize) -> Result<(Vec<u8>, Motion), String> {
    let (width, height) = frames[0].0.dimensions();
    if width == 0 || height == 0 {
        return Err("That picture is empty".into());
    }
    let (w, h) = fitted(width, height);
    let mut strip = RgbaImage::new(w, h * frames.len() as u32);
    for (at, (frame, _)) in frames.iter().enumerate() {
        let small = image::imageops::thumbnail(frame, w, h);
        image::imageops::replace(&mut strip, &small, 0, i64::from(h) * at as i64);
    }
    // As browsers do: a delay under 20 ms plays at 100 ms
    let each = |ms: u32| if ms < 20 { 100 } else { ms };
    let total: u32 = frames.iter().map(|(_, ms)| each(*ms)).sum();
    let ms = (total / frames.len() as u32 * step as u32).clamp(20, 5000);
    let mut png = Vec::new();
    strip
        .write_to(&mut std::io::Cursor::new(&mut png), ImageFormat::Png)
        .map_err(|_| "The picture couldn't be saved".to_string())?;
    Ok((
        png,
        Motion {
            frames: frames.len() as u32,
            ms,
        },
    ))
}

/// A picture's size fitted into [`PICTURE_SIZE`], never made bigger.
fn fitted(width: u32, height: u32) -> (u32, u32) {
    let scale = (PICTURE_SIZE as f64 / width.max(height) as f64).min(1.0);
    (
        ((width as f64 * scale).round() as u32).max(1),
        ((height as f64 * scale).round() as u32).max(1),
    )
}

fn motion_path(folder: &Path, id: &str) -> PathBuf {
    folder.join(FOLDER).join(format!("{id}.json"))
}

/// How a kept picture moves: `None` for a still one.
pub fn motion(folder: &Path, id: &str) -> Option<Motion> {
    if !is_id(id) {
        return None;
    }
    let text = std::fs::read_to_string(motion_path(folder, id)).ok()?;
    let data: serde_json::Value = serde_json::from_str(&text).ok()?;
    let frames = u32::try_from(data["frames"].as_u64()?).ok()?;
    let ms = u32::try_from(data["ms"].as_u64()?).ok()?;
    ((2..=MAX_FRAMES as u32).contains(&frames) && (20..=5000).contains(&ms))
        .then_some(Motion { frames, ms })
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
    let (w, h) = fitted(width, height);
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

/// A kept picture's pixels, for the PC's own window: width, height, RGBA. A moving
/// picture gives its whole strip; [`motion`] says how to play it.
pub fn pixels(folder: &Path, id: &str) -> Option<(u32, u32, Vec<u8>)> {
    let png = png(folder, id)?;
    let picture = image::load_from_memory_with_format(&png, ImageFormat::Png)
        .ok()?
        .into_rgba8();
    let (width, height) = picture.dimensions();
    Some((width, height, picture.into_raw()))
}

/// A kept picture's first frame (the whole picture when it doesn't move): for what
/// shows a picture still.
pub fn still_pixels(folder: &Path, id: &str) -> Option<(u32, u32, Vec<u8>)> {
    let (width, height, rgba) = pixels(folder, id)?;
    match motion(folder, id) {
        Some(motion) if height % motion.frames == 0 => {
            let frame = height / motion.frames;
            let bytes = (width * frame * 4) as usize;
            Some((width, frame, rgba[..bytes].to_vec()))
        }
        _ => Some((width, height, rgba)),
    }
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
    fn a_part_of_the_window_becomes_a_png() {
        // 4 by 2: the right half red
        let mut rgba = Vec::new();
        for _ in 0..2 {
            for x in 0..4 {
                rgba.extend_from_slice(if x >= 2 {
                    &[255, 0, 0, 255]
                } else {
                    &[0, 0, 0, 255]
                });
            }
        }
        let png = cut_png(&rgba, 4, 2, (2, 0, 2, 2)).unwrap();
        let back = image::load_from_memory_with_format(&png, ImageFormat::Png)
            .unwrap()
            .to_rgba8();
        assert_eq!((back.width(), back.height()), (2, 2));
        assert!(back.pixels().all(|p| p.0 == [255, 0, 0, 255]));
        // Asked past the edge: kept inside
        let png = cut_png(&rgba, 4, 2, (3, 1, 10, 10)).unwrap();
        let back = image::load_from_memory(&png).unwrap();
        assert_eq!((back.width(), back.height()), (1, 1));
    }

    #[test]
    fn only_a_picture_id_names_a_picture() {
        assert_eq!(id_of("picture:0123456789abcdef"), Some("0123456789abcdef"));
        assert_eq!(id_of("picture:../../secret.png"), None);
        assert_eq!(id_of("picture:0123456789ABCDEF"), None);
        assert_eq!(id_of("mic"), None);
    }
}

/// Share and add decks' picture for posting (final design): a part of the window's
/// pixels (RGBA, `width` wide), from `(x, y)` for `w` by `h`, as a PNG file's bytes. The
/// part is kept inside the picture it is cut from.
pub fn cut_png(
    rgba: &[u8],
    width: u32,
    height: u32,
    (x, y, w, h): (u32, u32, u32, u32),
) -> Result<Vec<u8>, String> {
    let whole = RgbaImage::from_raw(width, height, rgba.to_vec())
        .ok_or_else(|| "The picture couldn't be made.".to_string())?;
    let x = x.min(width.saturating_sub(1));
    let y = y.min(height.saturating_sub(1));
    let w = w.min(width - x).max(1);
    let h = h.min(height - y).max(1);
    let part = image::imageops::crop_imm(&whole, x, y, w, h).to_image();
    let mut png = Vec::new();
    part.write_to(&mut std::io::Cursor::new(&mut png), ImageFormat::Png)
        .map_err(|error| format!("The picture couldn't be made: {error}"))?;
    Ok(png)
}
