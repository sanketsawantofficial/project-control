//! The website's row of counts (plan 6.35): modules, key actions, icons and deck
//! templates, read from tests/vectors/counts.json at the site's build. This keeps them true.

use serde_json::Value;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

#[test]
fn the_websites_counts_match_the_code() {
    let text = std::fs::read_to_string(format!("{ROOT}/tests/vectors/counts.json")).unwrap();
    let said: Value = serde_json::from_str(&text).unwrap();
    let templates = deck_app::templates::TEMPLATES
        .iter()
        .filter(|template| !template.uses.is_empty())
        .count()
        + deck_app::gallery::all().len();
    let counted = serde_json::json!({
        "modules": deck_core::modules::MODULES.len(),
        "actions": deck_core::actions::ACTIONS.len(),
        "icons": deck_app::icons::ICONS.len(),
        "templates": templates,
    });
    assert_eq!(
        said, counted,
        "update tests/vectors/counts.json to {counted}"
    );
}

#[test]
fn the_websites_modules_grid_matches_the_code() {
    let text = std::fs::read_to_string(format!("{ROOT}/tests/vectors/modules.json")).unwrap();
    let said: Value = serde_json::from_str(&text).unwrap();
    let modules: Vec<Value> = deck_core::modules::MODULES
        .iter()
        .map(|module| {
            serde_json::json!({
                "id": module.id,
                "name": module.name,
                "line": module.line,
                "adds": module.adds,
                "alwaysOn": module.always_on,
            })
        })
        .collect();
    let counted = Value::from(modules);
    if said != counted {
        std::fs::write(
            format!("{ROOT}/tests/vectors/modules.json.new"),
            serde_json::to_string_pretty(&counted).unwrap() + "\n",
        )
        .unwrap();
    }
    assert_eq!(said, counted, "see tests/vectors/modules.json.new");
}
