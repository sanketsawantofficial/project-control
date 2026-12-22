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

/// The home page's wall: one small key for each action, with the app's own icon, and the
/// share that works without OBS (site/src/lib/actions.ts).
#[test]
fn the_websites_wall_of_keys_matches_the_code() {
    let actions: Vec<Value> = deck_core::actions::ACTIONS
        .iter()
        .map(|action| {
            serde_json::json!({
                "name": action.label,
                "pack": action.pack,
                "icon": action.icon,
                "needsObs": action.needs_obs,
            })
        })
        .collect();
    let icons: serde_json::Map<String, Value> = deck_app::icons::ICONS
        .iter()
        .map(|(name, path)| (name.to_string(), Value::from(*path)))
        .collect();
    for (file, counted) in [
        ("actions.json", Value::from(actions)),
        ("icons.json", Value::Object(icons)),
    ] {
        let path = format!("{ROOT}/tests/vectors/{file}");
        let said: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        if said != counted {
            let lines = serde_json::to_string_pretty(&counted).unwrap() + "\n";
            std::fs::write(format!("{path}.new"), lines).unwrap();
        }
        assert_eq!(said, counted, "see tests/vectors/{file}.new");
    }
}

#[test]
fn the_websites_ready_decks_match_the_code() {
    let path = format!("{ROOT}/tests/vectors/templates.json");
    let said: Value = std::fs::read_to_string(&path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or(Value::Null);
    let uses: Vec<Value> = deck_core::deck::USES
        .iter()
        .map(|id| serde_json::json!({"id": id, "name": deck_core::deck::use_name(id)}))
        .collect();
    let decks: Vec<Value> = deck_app::templates::TEMPLATES
        .iter()
        .filter(|template| !template.uses.is_empty())
        .map(|template| {
            let found = deck_app::templates::Found {
                scenes: vec!["Your scenes".into()],
                mic: Some("Mic".into()),
                ..Default::default()
            };
            serde_json::json!({
                "id": template.id,
                "name": template.name,
                "line": template.line,
                "uses": template.uses,
                "keys": template.preview(&found).into_iter().take(8).collect::<Vec<_>>(),
                "icons": template.icons(&found).into_iter().take(8).collect::<Vec<_>>(),
            })
        })
        .collect();
    let counted = serde_json::json!({"uses": uses, "decks": decks});
    if said != counted {
        std::fs::write(
            format!("{path}.new"),
            serde_json::to_string_pretty(&counted).unwrap() + "\n",
        )
        .unwrap();
    }
    assert_eq!(said, counted, "see tests/vectors/templates.json.new");
}
