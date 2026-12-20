/// "From my channel art" (final design): the picture's main colour, moved off red, green
/// and amber when it has to be; grey pixels say nothing.
#[test]
fn channel_art_gives_the_accent_its_main_colour() {
    let picture = |pixels: &[([u8; 3], usize)]| -> Vec<u8> {
        pixels
            .iter()
            .flat_map(|(rgb, count)| std::iter::repeat_n([rgb[0], rgb[1], rgb[2], 255], *count))
            .flatten()
            .collect()
    };
    // Mostly blue, some grey and white: blue wins and stays
    let (hue, moved) = deck_core::looks::hue_from_picture(&picture(&[
        ([40, 90, 230], 60),
        ([128, 128, 128], 200),
        ([255, 255, 255], 100),
        ([230, 40, 40], 20),
    ]))
    .unwrap();
    assert!((215..=235).contains(&hue), "{hue}");
    assert!(!moved);
    // Mostly red: the nearest hue that stays clear of live's red
    let (hue, moved) =
        deck_core::looks::hue_from_picture(&picture(&[([220, 30, 40], 50)])).unwrap();
    assert_eq!(hue, 335);
    assert!(moved);
    // Only greys: no colour to take
    assert!(deck_core::looks::hue_from_picture(&picture(&[([90, 90, 90], 50)])).is_none());
}

#[test]
fn key_shape_and_spacing_keep_in_the_settings_file() {
    use deck_core::deck::Settings;
    let settings = Settings {
        key_shape: "square".into(),
        key_spacing: "roomy".into(),
        ..Settings::default()
    };
    let read = deck_core::deck::parse(&settings.to_json())
        .unwrap()
        .settings;
    assert_eq!(read.key_shape, "square");
    assert_eq!(read.key_spacing, "roomy");
    let plain = deck_core::deck::parse(&Settings::default().to_json())
        .unwrap()
        .settings;
    assert_eq!(plain.key_shape, "rounded");
    assert_eq!(plain.key_spacing, "normal");
    assert!(deck_core::looks::key_round("square") < deck_core::looks::key_round("round"));
}
