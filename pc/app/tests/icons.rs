use deck_app::icon_groups::{group_of, in_group, GROUPS};
use deck_app::icons::ICONS;

#[test]
fn every_icon_is_in_exactly_one_group() {
    for (name, _) in ICONS {
        let count = GROUPS
            .iter()
            .filter(|(_, names)| names.contains(name))
            .count();
        assert_eq!(count, 1, "{name} is in {count} groups");
    }
    let grouped: usize = GROUPS.iter().map(|(_, names)| names.len()).sum();
    assert_eq!(
        grouped,
        ICONS.len(),
        "a group names an icon that isn't drawn"
    );
}

#[test]
fn the_picker_opens_on_the_keys_own_group() {
    assert_eq!(group_of("micOff"), "Sound");
    assert_eq!(group_of("grid"), "Layout");
    assert_eq!(group_of("gamepad"), "Gaming");
    assert_eq!(group_of(""), "Stream");
    let sound: Vec<&str> = in_group("Sound").iter().map(|(name, _)| *name).collect();
    assert_eq!(sound[..2], ["mic", "micOff"]);
    assert!(in_group("Sound").iter().all(|(_, path)| !path.is_empty()));
}

#[test]
fn about_158_icons_in_10_groups() {
    // Plan 7.3, and 4.34's festive group
    assert_eq!(ICONS.len(), 158);
    assert_eq!(GROUPS.len(), 10);
}
