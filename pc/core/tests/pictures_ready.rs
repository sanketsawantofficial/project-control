use deck_core::pictures::{ready_made_path, ready_made_pixels, READY_MADE};

#[test]
fn every_ready_made_picture_draws_on_its_colour() {
    for (id, _, rows) in READY_MADE {
        assert!(rows.iter().all(|row| row.len() == 8), "{id} is 8 wide");
        assert!(ready_made_path(id).is_some_and(|path| path.starts_with('M')));
        let (width, height, rgba) = ready_made_pixels(id, 0xA4540A).unwrap();
        assert_eq!((width, height, rgba.len()), (256, 256, 256 * 256 * 4));
        // The corner is the colour, so it reads as "your colour" on the phone
        assert_eq!(&rgba[..4], &[0xA4, 0x54, 0x0A, 255]);
        assert!(
            rgba.chunks(4).any(|pixel| pixel == [255, 255, 255, 255]),
            "{id} has lit pixels"
        );
    }
    assert!(ready_made_path("nope").is_none());
}
