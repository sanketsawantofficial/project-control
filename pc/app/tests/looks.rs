//! The contrast guard: every look with every accent stays readable, and red and green
//! keep their meaning.
use deck_app::looks::{accent, accent_id, contrast, hue, look, look_id, ACCENTS, LOOKS};

#[test]
fn every_look_keeps_its_text_readable() {
    for look in LOOKS {
        for (surface, name) in [
            (look.bg, "bg"),
            (look.surface_1, "surface-1"),
            (look.card.0, "card"),
        ] {
            assert!(
                contrast(look.text, surface) >= 12.0,
                "{} text on {name}",
                look.id
            );
            assert!(
                contrast(look.text_2, surface) >= 7.0,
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
fn every_accent_keeps_white_words_and_links_readable_and_is_never_red_or_green() {
    for accent in ACCENTS {
        for fill in [accent.accent, accent.hi, accent.lo] {
            assert!(
                contrast(0xFFFFFF, fill) >= 4.5,
                "white on {} {fill:06X}",
                accent.id
            );
        }
        for look in LOOKS {
            assert!(
                contrast(accent.link, look.bg) >= 7.0,
                "{} links on {}",
                accent.id,
                look.id
            );
        }
        let h = hue(accent.accent);
        assert!((20.0..=340.0).contains(&h), "{} looks red", accent.id);
        assert!(!(90.0..=170.0).contains(&h), "{} looks green", accent.id);
        assert!(
            !(30.0..=60.0).contains(&h),
            "{} looks like a warning",
            accent.id
        );
    }
}

#[test]
fn unknown_choices_fall_back_to_midnight_and_violet() {
    assert_eq!(look("pink").id, "midnight");
    assert_eq!(accent("red").id, "violet");
    assert_eq!(look_id("Graphite"), "graphite");
    assert_eq!(accent_id("Blue"), "blue");
    assert_eq!(look_id("Nope"), "midnight");
}
