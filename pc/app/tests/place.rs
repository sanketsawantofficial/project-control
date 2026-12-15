use deck_app::place::Place;

#[test]
fn a_place_reads_back_as_it_was_kept() {
    let place = Place {
        x: -8,
        y: 30,
        width: 1200,
        height: 800,
        maximised: true,
    };
    assert_eq!(Place::read(&place.text()), Some(place));
}

#[test]
fn a_broken_or_tiny_place_is_not_restored() {
    assert_eq!(Place::read(""), None);
    assert_eq!(Place::read("1 2 three 4 0"), None);
    assert_eq!(Place::read("0 0 200 100 0"), None);
    assert_eq!(Place::read("0 0 99999 800 0"), None);
}

#[test]
fn a_place_on_a_screen_that_is_gone_is_not_used() {
    let place = Place {
        x: 2100,
        y: 100,
        width: 1000,
        height: 700,
        maximised: false,
    };
    let one = [(0, 0, 1920, 1080)];
    let two = [(0, 0, 1920, 1080), (1920, 0, 1920, 1080)];
    assert!(!place.on_a_screen(&one));
    assert!(place.on_a_screen(&two));
    // The top bar above the screen can't be grabbed
    let above = Place { y: -300, ..place };
    assert!(!above.on_a_screen(&two));
}

#[test]
fn whats_new_shows_once_after_an_update_and_never_on_a_first_start() {
    use deck_app::place::updated_from;
    let folder = std::env::temp_dir().join(format!("deck-seen-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    assert_eq!(updated_from(&folder, "1.0.0", false), None, "first start");
    assert_eq!(updated_from(&folder, "1.0.0", true), None, "same version");
    assert_eq!(updated_from(&folder, "1.1.0", true), Some("1.0.0".into()));
    assert_eq!(updated_from(&folder, "1.1.0", true), None, "only once");
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    assert!(
        updated_from(&folder, "1.1.0", true).is_some(),
        "an older app kept nothing"
    );
    let _ = std::fs::remove_dir_all(&folder);
}

/// A first start on a small laptop (plan 8.20): the window and its buttons fit the screen.
/// The clean-PC walk at 1024 × 768 opened a 1280 × 800 window with the first steps' Next
/// off the screen.
#[test]
fn a_first_start_fits_the_screen() {
    let want = (1280, 800);
    let least = (960, 600);
    // A big screen: the app's own size, in the middle
    let big = Place::first((0, 0, 1920, 1080), 1.0, want, least);
    assert_eq!((big.width, big.height, big.maximised), (1280, 800, false));
    assert_eq!(big.x, 320);
    assert!(big.y >= 0 && big.y as u32 + 800 + 32 + 48 <= 1080);
    // 1366 × 768 and 1024 × 768: shorter, and narrower, than the app's own size
    for (w, h) in [(1366u32, 768u32), (1024, 768)] {
        let place = Place::first((0, 0, w, h), 1.0, want, least);
        assert!(!place.maximised, "{w} × {h}");
        assert!(
            place.x >= 0 && place.x as u32 + place.width <= w,
            "{w} × {h}: {place:?}"
        );
        assert!(
            place.y >= 0 && place.y as u32 + place.height + 32 + 48 <= h,
            "{w} × {h}: {place:?}"
        );
    }
    // 1920 × 1080 at 125 %: the window is 1600 × 1000 in the screen's pixels, too tall
    let scaled = Place::first((0, 0, 1920, 1080), 1.25, (1600, 1000), (1200, 750));
    assert!(scaled.y as u32 + scaled.height + 100 <= 1080, "{scaled:?}");
    // A screen with less room than the app's least: maximised
    let tiny = Place::first((0, 0, 800, 600), 1.0, want, least);
    assert!(tiny.maximised);
    // A second screen to the left
    let left = Place::first((-1366, 0, 1366, 768), 1.0, want, least);
    assert!(
        left.x >= -1366 && left.x + left.width as i32 <= 0,
        "{left:?}"
    );
}

/// A window kept from a bigger screen is made to fit the one it opens on
#[test]
fn a_kept_window_bigger_than_the_screen_is_fitted() {
    let kept = Place {
        x: 400,
        y: 200,
        width: 1800,
        height: 1000,
        maximised: false,
    };
    let fitted = kept.fitted((0, 0, 1366, 768), 1.0, (960, 600));
    assert!(
        fitted.x >= 0 && fitted.x as u32 + fitted.width <= 1366,
        "{fitted:?}"
    );
    assert!(fitted.y as u32 + fitted.height + 80 <= 768, "{fitted:?}");
    // One that fits stays as it was
    let small = Place {
        x: 100,
        y: 50,
        width: 1100,
        height: 600,
        maximised: false,
    };
    assert_eq!(small.fitted((0, 0, 1920, 1080), 1.0, (960, 600)), small);
}
