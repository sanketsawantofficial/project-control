//! Your own theme (module 73): looks and accents for the PC window. Each look sets the
//! surfaces, lines and text; each accent sets the buttons and links. None of them touch
//! red, green or yellow, which keep their meaning: live and muted, on, a warning.
//! tests/looks.rs checks every pair for contrast (the contrast guard).

/// A colour as 0xRRGGBB, or 0xRRGGBBAA where it says so.
pub type Rgb = u32;

/// The surfaces, lines and text of a look.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub id: &'static str,
    pub name: &'static str,
    pub bg: Rgb,
    pub surface_1: Rgb,
    pub surface_2: Rgb,
    pub surface_3: Rgb,
    pub sunken: Rgb,
    pub line: Rgb,
    pub line_2: Rgb,
    pub line_strong: Rgb,
    pub text: Rgb,
    pub text_2: Rgb,
    pub text_3: Rgb,
    pub glow_top: Rgb,
    /// Top and bottom of each soft fall
    pub card: (Rgb, Rgb),
    pub card_raised: (Rgb, Rgb),
    /// A thin line round cards. Off for AMOLED Black, where cards stand apart by their
    /// lighter tone alone (Material 3's tonal surfaces); inputs and controls keep theirs.
    pub card_outline: bool,
    pub button: (Rgb, Rgb),
    pub button_hover: (Rgb, Rgb),
    pub sidebar: (Rgb, Rgb),
    pub nav_on: (Rgb, Rgb),
    /// A light look: dark words on light surfaces, so links and status words go darker
    pub day: bool,
    /// Red, green and amber words (live, on, a warning): the same meaning, darker on a
    /// light look so they still read
    pub live_text: Rgb,
    pub ok_text: Rgb,
    pub warn_text: Rgb,
    /// The accent picked with this look, for a look made as a set (Neon Coast)
    pub accent: Option<&'static str>,
}

const DARK_STATUS: (Rgb, Rgb, Rgb) = (0xFF9B96, 0x74E3B2, 0xFFD27A);

/// The colour of buttons, links and focus rings.
#[derive(Clone, Copy, Debug)]
pub struct Accent {
    pub id: &'static str,
    pub name: &'static str,
    pub accent: Rgb,
    pub hi: Rgb,
    pub lo: Rgb,
    /// 0xRRGGBBAA: the accent, see-through
    pub soft: u32,
    pub line: Rgb,
    pub link: Rgb,
    pub primary_hover: (Rgb, Rgb),
}

pub static LOOKS: &[Look] = &[
    // AMOLED Black, the default (owner, 10 December 2026): a pure black background that
    // turns OLED pixels off, neutral grey cards that step up without borders, soft white
    // words (pure white glares on black), and no glow.
    Look {
        id: "amoled",
        name: "AMOLED Black",
        bg: 0x000000,
        surface_1: 0x0F0F10,
        surface_2: 0x161618,
        surface_3: 0x1F1F22,
        sunken: 0x050506,
        line: 0x1C1C1F,
        line_2: 0x2A2A2E,
        line_strong: 0x6E6E76,
        text: 0xF5F5F7,
        text_2: 0xA1A1A8,
        text_3: 0x8E8E96,
        glow_top: 0x000000,
        card: (0x161618, 0x121214),
        card_raised: (0x1C1C1F, 0x18181B),
        card_outline: false,
        button: (0x1F1F22, 0x1A1A1D),
        button_hover: (0x28282C, 0x222226),
        sidebar: (0x0C0C0E, 0x0C0C0E),
        nav_on: (0x1F1F22, 0x1C1C1F),
        day: false,
        live_text: DARK_STATUS.0,
        ok_text: DARK_STATUS.1,
        warn_text: DARK_STATUS.2,
        accent: None,
    },
    Look {
        id: "midnight",
        name: "Midnight",
        bg: 0x0A0912,
        surface_1: 0x15131F,
        surface_2: 0x1D1A2A,
        surface_3: 0x28243A,
        sunken: 0x0E0C17,
        line: 0x262233,
        line_2: 0x332F45,
        line_strong: 0x6B6681,
        text: 0xF0EEF8,
        text_2: 0xACA7C0,
        text_3: 0x918BA8,
        glow_top: 0x1A1530,
        card: (0x181523, 0x13111D),
        card_raised: (0x1F1B2C, 0x191624),
        card_outline: true,
        button: (0x28243A, 0x201C2E),
        button_hover: (0x2E2A42, 0x252136),
        sidebar: (0x15131F, 0x13111C),
        nav_on: (0x292539, 0x252136),
        day: false,
        live_text: DARK_STATUS.0,
        ok_text: DARK_STATUS.1,
        warn_text: DARK_STATUS.2,
        accent: None,
    },
    Look {
        id: "graphite",
        name: "Dark",
        bg: 0x0E0F11,
        surface_1: 0x17181B,
        surface_2: 0x1F2024,
        surface_3: 0x2A2C31,
        sunken: 0x0B0C0E,
        line: 0x26282D,
        line_2: 0x33363C,
        line_strong: 0x6A6E76,
        text: 0xF2F3F5,
        text_2: 0xB0B3BA,
        text_3: 0x9396A0,
        glow_top: 0x16181C,
        card: (0x191A1D, 0x141518),
        card_raised: (0x212226, 0x1B1C20),
        card_outline: true,
        button: (0x2A2C31, 0x222428),
        button_hover: (0x313339, 0x292B30),
        sidebar: (0x17181B, 0x141518),
        nav_on: (0x2B2D33, 0x25272C),
        day: false,
        live_text: DARK_STATUS.0,
        ok_text: DARK_STATUS.1,
        warn_text: DARK_STATUS.2,
        accent: None,
    },
    Look {
        id: "deep-sea",
        name: "Deep sea",
        bg: 0x08101A,
        surface_1: 0x101A26,
        surface_2: 0x172230,
        surface_3: 0x212E3F,
        sunken: 0x0A121C,
        line: 0x1F2B3A,
        line_2: 0x2B394B,
        line_strong: 0x617185,
        text: 0xEEF3F8,
        text_2: 0xA9B5C4,
        text_3: 0x8C9AAC,
        glow_top: 0x122033,
        card: (0x121C29, 0x0E1721),
        card_raised: (0x192534, 0x152030),
        card_outline: true,
        button: (0x212E3F, 0x1A2534),
        button_hover: (0x283648, 0x202C3C),
        sidebar: (0x101A26, 0x0E1721),
        nav_on: (0x223043, 0x1D293A),
        day: false,
        live_text: DARK_STATUS.0,
        ok_text: DARK_STATUS.1,
        warn_text: DARK_STATUS.2,
        accent: None,
    },
    // A light look for daytime and bright rooms: the same layout, dark words on white
    Look {
        id: "daylight",
        name: "Light",
        bg: 0xF2F2F7,
        surface_1: 0xFFFFFF,
        surface_2: 0xF0F0F5,
        surface_3: 0xE5E5EA,
        sunken: 0xEBEBF0,
        line: 0xE0E0E6,
        line_2: 0xD4D4DC,
        line_strong: 0x85858D,
        text: 0x1C1C1E,
        text_2: 0x48484E,
        text_3: 0x66666C,
        glow_top: 0xE6E1FA,
        card: (0xFFFFFF, 0xFCFCFE),
        card_raised: (0xFFFFFF, 0xF8F8FB),
        card_outline: true,
        button: (0xFFFFFF, 0xECECF1),
        button_hover: (0xF6F6F9, 0xE6E6EC),
        sidebar: (0xEBEBF0, 0xE6E6EC),
        nav_on: (0xFFFFFF, 0xF7F7FA),
        day: true,
        live_text: 0xB42A30,
        ok_text: 0x1F7A4D,
        warn_text: 0x8A5A00,
        accent: None,
    },
    // Neon Coast, the special look: a beach-city night, a pink glow over deep teal,
    // with its own pink accent
    Look {
        id: "neon-coast",
        name: "Neon Coast",
        bg: 0x071A22,
        surface_1: 0x0D2833,
        surface_2: 0x123440,
        surface_3: 0x18414F,
        sunken: 0x06161D,
        line: 0x1B3B47,
        line_2: 0x24505E,
        line_strong: 0x4F8796,
        text: 0xF0F7F9,
        text_2: 0xA9DDE6,
        text_3: 0x86BCC6,
        glow_top: 0x3A1032,
        card: (0x0F2C38, 0x0B232D),
        card_raised: (0x14343F, 0x102C37),
        card_outline: true,
        button: (0x18414F, 0x133743),
        button_hover: (0x1D4B5B, 0x17404E),
        sidebar: (0x0A2029, 0x081B23),
        nav_on: (0x1A4655, 0x153B48),
        day: false,
        live_text: DARK_STATUS.0,
        ok_text: DARK_STATUS.1,
        warn_text: DARK_STATUS.2,
        accent: Some("coast-pink"),
    },
];

pub static ACCENTS: &[Accent] = &[
    Accent {
        id: "orange",
        name: "Orange",
        // The fresh orange (owner, 12 Dec), the same as its bright buttons (plan 6.72)
        accent: 0xF7931E,
        hi: 0xFFA338,
        lo: 0xE8820F,
        soft: 0xF7931E2E,
        line: 0x7A4A12,
        link: 0xFFB870,
        primary_hover: (0xF7931E, 0xE8820F),
    },
    Accent {
        id: "violet",
        name: "Violet",
        accent: 0x6B4EF6,
        hi: 0x7458FF,
        lo: 0x5B3FE8,
        soft: 0x6B4EF62E,
        line: 0x3E3180,
        link: 0xB3A4FF,
        primary_hover: (0x6B4EF6, 0x5037CC),
    },
    Accent {
        id: "blue",
        name: "Blue",
        accent: 0x2F62E0,
        hi: 0x3A6EEE,
        lo: 0x2756CC,
        soft: 0x2F62E02E,
        line: 0x24407F,
        link: 0x9DB8FF,
        primary_hover: (0x2F62E0, 0x224CB4),
    },
    Accent {
        id: "orchid",
        name: "Orchid",
        accent: 0x8E3FCC,
        hi: 0x9A48DA,
        lo: 0x7E33B8,
        soft: 0x8E3FCC2E,
        line: 0x562C78,
        link: 0xD6A8FF,
        primary_hover: (0x8E3FCC, 0x6F2DA2),
    },
    Accent {
        id: "coast-pink",
        name: "Coast pink",
        accent: 0xCF2269,
        hi: 0xD6246F,
        lo: 0xC41D62,
        soft: 0xCF22692E,
        line: 0x7A2350,
        link: 0xFF9CC8,
        primary_hover: (0xC81E66, 0xA81854),
    },
    Accent {
        id: "indigo",
        name: "Indigo",
        accent: 0x4F46E5,
        hi: 0x5D55E7,
        lo: 0x4940D3,
        soft: 0x4F46E52E,
        line: 0x2B277E,
        link: 0xB0ACF3,
        primary_hover: (0x4F46E5, 0x3F38B7),
    },
    Accent {
        id: "teal",
        name: "Teal",
        accent: 0x0B6B74,
        hi: 0x1F777F,
        lo: 0x0A626B,
        soft: 0x0B6B742E,
        line: 0x063B40,
        link: 0x91BCC0,
        primary_hover: (0x0B6B74, 0x09565D),
    },
    Accent {
        id: "magenta",
        name: "Magenta",
        accent: 0xA21CAF,
        hi: 0xA92EB5,
        lo: 0x951AA1,
        soft: 0xA21CAF2E,
        line: 0x590F60,
        link: 0xD599DB,
        primary_hover: (0xA21CAF, 0x82168C),
    },
    Accent {
        id: "slate",
        name: "Slate",
        accent: 0x4B5563,
        hi: 0x59636F,
        lo: 0x454E5B,
        soft: 0x4B55632E,
        line: 0x292F36,
        link: 0xAEB3B9,
        primary_hover: (0x4B5563, 0x3C444F),
    },
    Accent {
        id: "sky",
        name: "Sky",
        accent: 0x17629F,
        hi: 0x2A6FA7,
        lo: 0x155A92,
        soft: 0x17629F2E,
        line: 0x0D3657,
        link: 0x97B8D4,
        primary_hover: (0x17629F, 0x124E7F),
    },
];

/// Links and focus rings on this look: the accent's own light link on a dark look; on a
/// light one, the accent darkened until it reads 7 to 1 on the background.
pub fn link_for(look: &Look, accent: &Accent) -> Rgb {
    if !look.day {
        return accent.link;
    }
    let mut t = 0.0;
    let mut link = accent.lo;
    while contrast(link, look.bg) < 7.0 && t < 1.0 {
        t += 0.05;
        link = mix(accent.lo, 0x000000, t);
    }
    link
}

/// The look a new install starts with: System, light or dark as Windows is (plan 4.20).
pub const DEFAULT_LOOK: &str = "system";

/// The looks Settings shows as tiles (plan 6.27), after System; older looks still work.
pub const SHOWN_LOOKS: [&str; 3] = ["amoled", "daylight", "graphite"];

/// The look for this id, with System following Windows: Daylight when Windows is light,
/// AMOLED Black when it is dark.
pub fn resolve(id: &str, system_light: bool) -> &'static Look {
    if id == "system" {
        return look(if system_light { "daylight" } else { "amoled" });
    }
    look(id)
}

pub fn look(id: &str) -> &'static Look {
    LOOKS.iter().find(|look| look.id == id).unwrap_or(&LOOKS[0])
}

/// The accent with this id, or Orange.
pub fn accent(id: &str) -> &'static Accent {
    ACCENTS
        .iter()
        .find(|accent| accent.id == id)
        .unwrap_or(&ACCENTS[0])
}

/// The look's id for its shown name, for Settings' list.
pub fn look_id(name: &str) -> &'static str {
    if name == "System" {
        return "system";
    }
    LOOKS
        .iter()
        .find(|look| look.name == name)
        .map_or(LOOKS[0].id, |look| look.id)
}

pub fn accent_id(name: &str) -> &'static str {
    if name == "Your own" {
        return "custom";
    }
    ACCENTS
        .iter()
        .find(|accent| accent.name == name)
        .map_or(ACCENTS[0].id, |accent| accent.id)
}

/// How light a colour looks (WCAG relative luminance), 0 to 1.
pub fn luminance(rgb: Rgb) -> f64 {
    let channel = |shift: u32| {
        let c = f64::from((rgb >> shift) & 0xFF) / 255.0;
        if c <= 0.039_28 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0)
}

/// The contrast between two colours, 1 to 21 (WCAG).
/// Marks and words on a solid accent (plan 6.72): white where it reads 4.5 to 1, else
/// near-black, so a ticked box or a switch's knob shows on a bright accent like Orange.
pub fn on_accent(accent: Rgb) -> Rgb {
    if contrast(0xFFFFFF, accent) >= 4.5 {
        0xFFFFFF
    } else {
        0x17110A
    }
}

pub fn contrast(a: Rgb, b: Rgb) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// The hue of a colour in degrees, 0 to 360.
pub fn hue(rgb: Rgb) -> f64 {
    let [r, g, b] = [16, 8, 0].map(|shift| f64::from((rgb >> shift) & 0xFF) / 255.0);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    if max == min {
        return 0.0;
    }
    let d = max - min;
    let h = if max == r {
        ((g - b) / d).rem_euclid(6.0)
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    h * 60.0
}

/// Part way from `a` to `b`, 0 to 1, channel by channel.
pub fn mix(a: Rgb, b: Rgb, t: f64) -> Rgb {
    let channel = |shift: u32| {
        let (x, y) = (
            f64::from((a >> shift) & 0xFF),
            f64::from((b >> shift) & 0xFF),
        );
        ((x + (y - x) * t).round() as u32).min(255) << shift
    };
    channel(16) | channel(8) | channel(0)
}

/// Settings › Look › Contrast: "soft", "normal" or "high". High makes the second and
/// third words brighter and lines clearer; Soft calms the lines and the brightest words.
/// Every level passes the same contrast guard (tests/looks.rs).
pub fn with_contrast(look: &Look, level: &str) -> Look {
    let mut out = *look;
    match level {
        "high" => {
            out.text_2 = mix(look.text_2, look.text, 0.5);
            out.text_3 = mix(look.text_3, look.text, 0.4);
            out.line = mix(look.line, look.line_strong, 0.35);
            out.line_2 = mix(look.line_2, look.line_strong, 0.35);
            out.line_strong = mix(look.line_strong, look.text_2, 0.3);
        }
        "soft" => {
            out.text = mix(look.text, look.text_2, 0.2);
            out.line = mix(look.line, look.surface_1, 0.4);
            out.line_2 = mix(look.line_2, look.surface_1, 0.3);
        }
        _ => {}
    }
    out
}

/// The hues "Your own" accent may take: never red, green or the warning's amber.
pub const OWN_HUES: (f64, f64) = (175.0, 335.0);

/// A colour from hue (degrees), saturation and lightness (0 to 1).
/// A typed or pasted colour ("#3B82F6", "3b82f6") as the nearest hue "Your own" can take,
/// and whether it had to move: red and green are kept for live and on (plan 4.31).
pub fn hue_from_hex(text: &str) -> Option<(u16, bool)> {
    let digits = text.trim().trim_start_matches('#');
    if digits.len() != 6 || !digits.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let rgb = u32::from_str_radix(digits, 16).ok()?;
    let [r, g, b] =
        [(rgb >> 16) & 0xFF, (rgb >> 8) & 0xFF, rgb & 0xFF].map(|c| f64::from(c) / 255.0);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let hue = if (max - min).abs() < f64::EPSILON {
        OWN_HUES.0
    } else if (max - r).abs() < f64::EPSILON {
        60.0 * ((g - b) / (max - min)).rem_euclid(6.0)
    } else if (max - g).abs() < f64::EPSILON {
        60.0 * ((b - r) / (max - min) + 2.0)
    } else {
        60.0 * ((r - g) / (max - min) + 4.0)
    };
    // Outside the range: the nearer end, going round the circle
    let nearest = if (OWN_HUES.0..=OWN_HUES.1).contains(&hue) {
        hue
    } else {
        let to_start = (OWN_HUES.0 - hue).rem_euclid(360.0);
        let to_end = (hue - OWN_HUES.1).rem_euclid(360.0);
        if to_start < to_end {
            OWN_HUES.0
        } else {
            OWN_HUES.1
        }
    };
    Some((nearest.round() as u16, (nearest - hue).abs() > 0.5))
}

pub fn hsl(h: f64, s: f64, l: f64) -> Rgb {
    let a = s * l.min(1.0 - l);
    let channel = |n: f64| {
        let k = (n + h / 30.0) % 12.0;
        let v = l - a * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0);
        (v.clamp(0.0, 1.0) * 255.0).round() as u32
    };
    channel(0.0) << 16 | channel(8.0) << 8 | channel(4.0)
}

/// "Your own" accent from a hue, and whether the guard darkened it: it starts at the
/// design's lightness and steps darker until white words read on every fill (4.5 to 1),
/// and the link lighter until it reads on the darkest background (7 to 1).
pub fn own_accent(hue: f64) -> (Accent, bool) {
    own_accent_at(hue, 0)
}

/// The lightness "Your own" starts from when none is picked, as a percentage.
pub const OWN_LIGHT: u8 = 62;

/// The shades the grid offers for a hue (plan 4.31): from the lightest that white words
/// read on, five steps darker, as percentages. Every one is readable as it is.
pub fn own_shades(hue: f64) -> [u8; 6] {
    let top = own_lightness(hue, OWN_LIGHT);
    // Even steps down, at most 4 apart, so the darkest still has colour
    let step = ((top.max(20) - 15) / 5).clamp(1, 4);
    [0, 1, 2, 3, 4, 5].map(|i| top - i * step)
}

fn own_lightness(hue: f64, start: u8) -> u8 {
    let reads = |rgb: Rgb| contrast(0xFFFFFF, rgb) >= 4.5;
    let hue = hue.clamp(OWN_HUES.0, OWN_HUES.1);
    let mut l = f64::from(start) / 100.0;
    while l > 0.2 && !(reads(hsl(hue, 0.75, l + 0.08)) && reads(hsl(hue, 0.75, l + 0.04))) {
        l -= 0.01;
    }
    // Down, never up: a rounded-up shade could miss the mark
    (l * 100.0 + 1e-6).floor() as u8
}

/// "Your own" at a picked lightness (a percentage; 0 for the first choice), darkened
/// until white words read on it.
pub fn own_accent_at(hue: f64, light: u8) -> (Accent, bool) {
    let hue = hue.clamp(OWN_HUES.0, OWN_HUES.1);
    let reads = |rgb: Rgb| contrast(0xFFFFFF, rgb) >= 4.5;
    let start = if light == 0 {
        OWN_LIGHT
    } else {
        light.clamp(10, 80)
    };
    let mut l: f64 = f64::from(start) / 100.0;
    let mut darkened = false;
    while l > 0.2 && !(reads(hsl(hue, 0.75, l + 0.08)) && reads(hsl(hue, 0.75, l + 0.04))) {
        l -= 0.01;
        darkened = true;
    }
    // Links on light looks are worked out from the accent there (link_for)
    let lightest_bg = LOOKS
        .iter()
        .filter(|look| !look.day)
        .map(|look| look.bg)
        .fold(
            0x000000,
            |a, b| {
                if luminance(b) > luminance(a) {
                    b
                } else {
                    a
                }
            },
        );
    let mut link_l: f64 = 0.8;
    while link_l < 0.97 && contrast(hsl(hue, 1.0, link_l), lightest_bg) < 7.0 {
        link_l += 0.01;
    }
    let accent = hsl(hue, 0.75, l);
    (
        Accent {
            id: "custom",
            name: "Your own",
            accent,
            hi: hsl(hue, 0.75, l + 0.04),
            lo: hsl(hue, 0.75, l - 0.04),
            soft: accent << 8 | 0x2E,
            line: hsl(hue, 0.45, 0.34),
            link: hsl(hue, 1.0, link_l),
            primary_hover: (hsl(hue, 0.75, l + 0.08), hsl(hue, 0.75, l)),
        },
        darkened,
    )
}

/// The accent the settings ask for: one of the three, or "Your own" from its hue, with
/// whether the guard darkened it.
pub fn accent_for(id: &str, hue: u16, light: u8) -> (Accent, bool) {
    if id == "custom" {
        own_accent_at(f64::from(hue), light)
    } else {
        (*accent(id), false)
    }
}

/// A bright primary button (owner, 11 Dec: "not looking fresh"): for an accent whose
/// solid colour is too dark to feel fresh, its main buttons take a bright tone with dark
/// words instead. (top, bottom, hover top, hover bottom, words)
pub fn bright_primary(id: &str) -> Option<(Rgb, Rgb, Rgb, Rgb, Rgb)> {
    match id {
        "orange" => Some((0xFFA338, 0xF7931E, 0xF7931E, 0xE8820F, 0x17110A)),
        _ => None,
    }
}

/// Key styles in words, for Settings, and back (plan 4.5).
pub const KEY_STYLES: [&str; 3] = ["Soft", "Solid", "Outline"];

pub fn key_style_words(style: &str) -> &'static str {
    match style {
        "solid" => "Solid",
        "outline" => "Outline",
        _ => "Soft",
    }
}

pub fn key_style_level(words: &str) -> &'static str {
    match words {
        "Solid" => "solid",
        "Outline" => "outline",
        _ => "soft",
    }
}

/// Contrast in words, for Settings, and back.
pub fn contrast_words(level: &str) -> &'static str {
    match level {
        "soft" => "Soft",
        "high" => "High",
        _ => "Normal",
    }
}

pub fn contrast_level(words: &str) -> &'static str {
    match words {
        "Soft" => "soft",
        "High" => "high",
        _ => "normal",
    }
}
