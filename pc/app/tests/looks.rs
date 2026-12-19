//! The contrast guard: every look with every accent stays readable, and red and green
//! keep their meaning.
use deck_app::looks::{
    accent, accent_id, contrast, hue, link_for, look, look_id, on_accent, resolve, ACCENTS, LOOKS,
    SHOWN_LOOKS,
};

#[test]
fn every_look_keeps_its_text_readable() {
    for look in LOOKS {
        // Main words AAA everywhere; labels AAA on dark looks, AA on light ones (final design)
        let labels = if look.day { 4.5 } else { 7.0 };
        for (surface, name) in [
            (look.bg, "bg"),
            (look.surface_1, "surface-1"),
            (look.card.0, "card"),
        ] {
            assert!(
                contrast(look.text, surface) >= 7.0,
                "{} text on {name}",
                look.id
            );
            assert!(
                contrast(look.text_2, surface) >= labels,
                "{} text-2 on {name}",
                look.id
            );
            assert!(
                contrast(look.text_3, surface) >= 4.5,
                "{} text-3 on {name}",
                look.id
            );
        }
        assert!(
            contrast(look.text, look.surface_3) >= 7.0,
            "{} text on a raised part",
            look.id
        );
        assert!(
            contrast(look.text, look.button.1) >= 7.0,
            "{} text on buttons",
            look.id
        );
    }
}

#[test]
fn every_accent_keeps_its_words_and_links_readable_and_is_never_red_or_green() {
    for accent in ACCENTS {
        // White, or near-black on a bright accent like Orange (plan 6.72)
        let words = on_accent(accent.accent);
        for fill in [accent.accent, accent.hi, accent.lo] {
            assert!(
                contrast(words, fill) >= 4.5,
                "words on {} {fill:06X}",
                accent.id
            );
        }
        for look in LOOKS {
            assert!(
                contrast(link_for(look, accent), look.bg) >= 7.0,
                "{} links on {}",
                accent.id,
                look.id
            );
        }
        // Mono's white accent has no hue at all
        if accent.id == "white" {
            continue;
        }
        let h = hue(accent.accent);
        // Studio's ember (hue 17, final design) is the warmest accent allowed
        assert!((15.0..=340.0).contains(&h), "{} looks red", accent.id);
        assert!(!(90.0..=170.0).contains(&h), "{} looks green", accent.id);
        // Warnings are amber (hue 40) and always carry a word; the fresh orange (hue 32,
        // owner, 12 Dec) sits just below them
        assert!(
            !(36.0..=60.0).contains(&h),
            "{} looks like a warning",
            accent.id
        );
    }
}

#[test]
fn unknown_choices_fall_back_to_midnight_and_orange() {
    assert_eq!(look("pink").id, "midnight");
    assert_eq!(accent("red").id, "orange");
    assert_eq!(look_id("Studio"), "studio");
    assert_eq!(accent_id("Blue"), "blue");
    assert_eq!(look_id("Nope"), "midnight");
    assert_eq!(look("midnight").name, "Midnight");
}

#[test]
fn looks_from_before_the_final_design_open_as_the_look_that_replaced_them() {
    for old in ["amoled", "graphite", "deep-sea", "neon-coast"] {
        assert_eq!(look(old).id, "midnight", "{old}");
    }
    assert_eq!(look("daylight").id, "daylight");
    assert_eq!(resolve("system", true).id, "daylight");
    assert_eq!(resolve("system", false).id, "midnight");
    assert_eq!(SHOWN_LOOKS, ["midnight", "daylight", "studio", "mono"]);
}

#[test]
fn every_contrast_level_passes_the_same_guard() {
    use deck_app::looks::with_contrast;
    for base in LOOKS {
        for level in ["soft", "normal", "high"] {
            let look = with_contrast(base, level);
            // Main words reach AAA (7 to 1) on every look; labels reach AAA on the dark
            // looks and AA on the light ones, as the final design measured
            let labels = if base.day { 4.5 } else { 7.0 };
            for surface in [look.bg, look.surface_1, look.card.0] {
                assert!(contrast(look.text, surface) >= 7.0, "{} {level}", base.id);
                assert!(
                    contrast(look.text_2, surface) >= labels,
                    "{} {level}",
                    base.id
                );
                assert!(contrast(look.text_3, surface) >= 4.5, "{} {level}", base.id);
            }
        }
        let (normal, high) = (with_contrast(base, "normal"), with_contrast(base, "high"));
        assert!(contrast(high.text_2, high.bg) > contrast(normal.text_2, normal.bg));
    }
}

#[test]
fn your_own_accent_is_darkened_until_white_reads_and_never_red_or_green() {
    use deck_app::looks::{accent_for, own_accent, OWN_HUES};
    let mut darkened = 0;
    let mut hue = OWN_HUES.0;
    while hue <= OWN_HUES.1 {
        let (accent, guard) = own_accent(hue);
        for fill in [accent.accent, accent.hi, accent.lo, accent.primary_hover.0] {
            assert!(contrast(0xFFFFFF, fill) >= 4.5, "white on hue {hue}");
        }
        for look in LOOKS {
            assert!(
                contrast(link_for(look, &accent), look.bg) >= 7.0,
                "link at hue {hue} on {}",
                look.id
            );
        }
        let h = hue_of(accent.accent);
        assert!(
            !(90.0..=170.0).contains(&h) && (20.0..=340.0).contains(&h),
            "{hue}"
        );
        darkened += usize::from(guard);
        hue += 5.0;
    }
    assert!(darkened > 0, "a light hue like cyan needs the guard");
    // Out of range is pulled back in; the three named ones stay as they are
    assert_eq!(own_accent(10.0).0.accent, own_accent(OWN_HUES.0).0.accent);
    assert_eq!(accent_for("blue", 200, 0).0.id, "blue");
    assert_eq!(accent_for("custom", 200, 0).0.name, "Your own");
    assert_eq!(accent_id("Your own"), "custom");
}

fn hue_of(rgb: u32) -> f64 {
    hue(rgb)
}

#[test]
fn edges_the_selected_row_and_hovered_buttons_stay_readable() {
    for look in LOOKS {
        // A switch's outline and a drop box's edge sit on cards: 3 to 1 (build guide, 10)
        for (surface, name) in [
            (look.bg, "bg"),
            (look.surface_1, "surface-1"),
            (look.surface_2, "surface-2"),
            (look.card.0, "card"),
            (look.card.1, "card"),
            (look.card_raised.0, "raised card"),
        ] {
            let ratio = contrast(look.line_strong, surface);
            assert!(
                ratio >= 3.0,
                "{} strong line on {name}: {ratio:.2}",
                look.id
            );
        }
        // The sidebar's selected row holds its hint words
        for fill in [look.nav_on.0, look.nav_on.1] {
            let ratio = contrast(look.text_3, fill);
            assert!(
                ratio >= 4.5,
                "{} text-3 on the selected row: {ratio:.2}",
                look.id
            );
        }
    }
    for accent in ACCENTS {
        for fill in [accent.primary_hover.0, accent.primary_hover.1] {
            let ratio = contrast(on_accent(accent.accent), fill);
            assert!(ratio >= 4.5, "white on {} hovered: {ratio:.2}", accent.id);
        }
    }
}

#[test]
fn status_words_read_on_every_look_and_keep_their_colour() {
    for look in LOOKS {
        for surface in [look.bg, look.surface_1, look.card.0] {
            for (words, name) in [
                (look.live_text, "live"),
                (look.ok_text, "ok"),
                (look.warn_text, "warn"),
            ] {
                assert!(
                    contrast(words, surface) >= 4.5,
                    "{name} words on {}",
                    look.id
                );
            }
        }
        let red = hue(look.live_text);
        assert!(!(20.0..=340.0).contains(&red), "{} live words red", look.id);
        assert!(
            (90.0..=170.0).contains(&hue(look.ok_text)),
            "{} ok green",
            look.id
        );
        assert!(
            (30.0..=60.0).contains(&hue(look.warn_text)),
            "{} warn amber",
            look.id
        );
        assert!(
            contrast(look.line_strong, look.surface_1) >= 3.0,
            "{} strong edges",
            look.id
        );
    }
}

#[test]
fn a_look_made_as_a_set_names_a_real_accent() {
    for look in LOOKS {
        if let Some(id) = look.accent {
            assert_eq!(accent(id).id, id, "{}", look.id);
        }
    }
    assert!(LOOKS.iter().any(|look| look.day), "a light look");
}

#[test]
fn cards_without_an_outline_still_stand_apart_from_the_background() {
    // Midnight drops the line round cards, so the card's own tone must show. The final
    // design's #0F0F11 on black is 1.09 to 1: check it on the owner's laptop screen
    for look in LOOKS.iter().filter(|look| !look.card_outline) {
        assert!(
            contrast(look.card.0, look.bg) >= 1.09,
            "{} cards vanish into the background",
            look.id
        );
        assert!(
            contrast(look.card_raised.0, look.bg) >= 1.15,
            "{} raised cards vanish into the background",
            look.id
        );
    }
}

#[test]
fn a_typed_colour_takes_the_nearest_own_hue() {
    use deck_app::looks::hue_from_hex;
    assert_eq!(
        hue_from_hex("#3B82F6"),
        Some((217, false)),
        "a blue is inside"
    );
    assert_eq!(
        hue_from_hex("3b82f6"),
        Some((217, false)),
        "no # and small letters"
    );
    let (hue, moved) = hue_from_hex("#FF0000").unwrap();
    assert!(moved && hue == 335, "red moves to the nearest end, pink");
    let (hue, moved) = hue_from_hex("#00C000").unwrap();
    assert!(moved && hue == 175, "green moves to teal");
    assert_eq!(hue_from_hex("blue"), None);
    assert_eq!(hue_from_hex("#12345"), None);
}

#[test]
fn every_shade_in_the_grid_is_readable_and_different() {
    use deck_app::looks::{contrast, own_accent_at, own_shades};
    for column in 0..9 {
        let hue = 175.0 + f64::from(column) * 20.0;
        let shades = own_shades(hue);
        let colours: Vec<u32> = shades
            .iter()
            .map(|&light| {
                let (accent, darkened) = own_accent_at(hue, light);
                assert!(!darkened, "hue {hue} shade {light} is readable as offered");
                assert!(contrast(0xFFFFFF, accent.accent) >= 4.5);
                accent.accent
            })
            .collect();
        for pair in colours.windows(2) {
            assert_ne!(
                pair[0], pair[1],
                "hue {hue}: each shade darker than the one above"
            );
        }
    }
}
