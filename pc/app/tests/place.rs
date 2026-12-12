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
