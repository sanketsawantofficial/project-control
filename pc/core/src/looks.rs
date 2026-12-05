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
    pub button: (Rgb, Rgb),
    pub button_hover: (Rgb, Rgb),
    pub sidebar: (Rgb, Rgb),
    pub nav_on: (Rgb, Rgb),
}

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
        line_strong: 0x635E7A,
        text: 0xF0EEF8,
        text_2: 0xACA7C0,
        text_3: 0x918BA8,
        glow_top: 0x1A1530,
        card: (0x181523, 0x13111D),
        card_raised: (0x1F1B2C, 0x191624),
        button: (0x28243A, 0x201C2E),
        button_hover: (0x2E2A42, 0x252136),
        sidebar: (0x15131F, 0x13111C),
        nav_on: (0x2A263A, 0x252136),
    },
    Look {
        id: "graphite",
        name: "Graphite",
        bg: 0x0E0F11,
        surface_1: 0x17181B,
        surface_2: 0x1F2024,
        surface_3: 0x2A2C31,
        sunken: 0x0B0C0E,
        line: 0x26282D,
        line_2: 0x33363C,
        line_strong: 0x5F636C,
        text: 0xF2F3F5,
        text_2: 0xB0B3BA,
        text_3: 0x9396A0,
        glow_top: 0x16181C,
        card: (0x191A1D, 0x141518),
        card_raised: (0x212226, 0x1B1C20),
        button: (0x2A2C31, 0x222428),
        button_hover: (0x313339, 0x292B30),
        sidebar: (0x17181B, 0x141518),
        nav_on: (0x2B2D33, 0x25272C),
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
        line_strong: 0x5A6B80,
        text: 0xEEF3F8,
        text_2: 0xA9B5C4,
        text_3: 0x8C9AAC,
        glow_top: 0x122033,
        card: (0x121C29, 0x0E1721),
        card_raised: (0x192534, 0x152030),
        button: (0x212E3F, 0x1A2534),
        button_hover: (0x283648, 0x202C3C),
        sidebar: (0x101A26, 0x0E1721),
        nav_on: (0x223043, 0x1D293A),
    },
];

pub static ACCENTS: &[Accent] = &[
    Accent {
        id: "violet",
        name: "Violet",
        accent: 0x6B4EF6,
        hi: 0x7458FF,
        lo: 0x5B3FE8,
        soft: 0x6B4EF62E,
        line: 0x3E3180,
        link: 0xB3A4FF,
        primary_hover: (0x8066FF, 0x6649F0),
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
        primary_hover: (0x4A7BF5, 0x2F60D8),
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
        primary_hover: (0xA654E4, 0x8838C4),
    },
];

/// The look with this id, or Midnight.
pub fn look(id: &str) -> &'static Look {
    LOOKS.iter().find(|look| look.id == id).unwrap_or(&LOOKS[0])
}

/// The accent with this id, or Violet.
pub fn accent(id: &str) -> &'static Accent {
    ACCENTS
        .iter()
        .find(|accent| accent.id == id)
        .unwrap_or(&ACCENTS[0])
}

/// The look's id for its shown name, for Settings' list.
pub fn look_id(name: &str) -> &'static str {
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
    let hue = hue.clamp(OWN_HUES.0, OWN_HUES.1);
    let reads = |rgb: Rgb| contrast(0xFFFFFF, rgb) >= 4.5;
    let mut l: f64 = 0.62;
    let mut darkened = false;
    while l > 0.2 && !(reads(hsl(hue, 0.75, l + 0.08)) && reads(hsl(hue, 0.75, l + 0.04))) {
        l -= 0.01;
        darkened = true;
    }
    let lightest_bg = LOOKS.iter().map(|look| look.bg).fold(0xFFFFFF, |a, b| {
        if luminance(b) > luminance(a) {
            b
        } else {
            a
        }
    });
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
pub fn accent_for(id: &str, hue: u16) -> (Accent, bool) {
    if id == "custom" {
        own_accent(f64::from(hue))
    } else {
        (*accent(id), false)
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
