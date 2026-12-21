//! Philips Hue lights, through the Hue Bridge on the home network (plan 9.17), with the
//! bridge's own local API (developers.meethue.com, "CLIP API v1"): never Philips' cloud
//! or an account.
//!
//! - Pairing: press the round button on the bridge, then POST /api {"devicetype": …}
//!   within 30 seconds; the bridge answers with a user name, kept as the token.
//! - A room or zone is a "group": GET /api/<user>/groups lists them, and
//!   PUT /api/<user>/groups/<id>/action changes all its lights at once. Group 0 is every
//!   light the bridge has.
//! - A scene is set on its group: {"scene": <its id>}, from GET /api/<user>/scenes.
//!
//! The bridge answers 200 even when it says no: its no is an `error` in the JSON.

use serde_json::{json, Map, Value};

use crate::http::request;
use crate::Connection;

/// How this PC names itself to the bridge when pairing (shown in the Hue app).
pub const DEVICE: &str = "control_deck#pc";
/// One step of brighter or dimmer, out of 254.
pub const STEP: i64 = 40;

/// What a key asks of the lights.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Job {
    On,
    Off,
    Toggle,
    Brighter,
    Dimmer,
    Scene(String),
}

/// The bridge's no, in words: an `error` anywhere in its answer.
pub fn refusal(answer: &Value) -> Option<String> {
    let errors: Vec<&Value> = match answer {
        Value::Array(items) => items.iter().filter_map(|item| item.get("error")).collect(),
        Value::Object(_) => answer.get("error").into_iter().collect(),
        _ => Vec::new(),
    };
    let error = errors.first()?;
    Some(match error["type"].as_u64() {
        Some(1) => "The Hue Bridge doesn't know this PC: pair it again in Settings".into(),
        Some(101) => "Press the round button on the Hue Bridge first, then Pair".into(),
        Some(201) => "Those lights are off, so they can't change brightness".into(),
        _ => format!(
            "The Hue Bridge said no: {}",
            error["description"]
                .as_str()
                .unwrap_or("no reason")
                .chars()
                .take(80)
                .collect::<String>()
        ),
    })
}

fn parse(body: &str) -> Result<Value, String> {
    serde_json::from_str(body).map_err(|_| "The Hue Bridge gave an answer we can't read".into())
}

/// The user name from pairing's answer.
pub fn paired(body: &str) -> Result<String, String> {
    let answer = parse(body)?;
    if let Some(no) = refusal(&answer) {
        return Err(no);
    }
    answer[0]["success"]["username"]
        .as_str()
        .filter(|name| !name.is_empty() && name.len() <= 100)
        .map(str::to_string)
        .ok_or_else(|| "The Hue Bridge gave an answer we can't read".into())
}

/// The group a room's name means: "" (or "all") is every light, group 0; otherwise the
/// room or zone of that name, any case.
pub fn group(groups: &Map<String, Value>, room: &str) -> Result<(String, String), String> {
    let room = room.trim();
    if room.is_empty()
        || room.eq_ignore_ascii_case("all")
        || room.eq_ignore_ascii_case("all lights")
    {
        return Ok(("0".into(), "All lights".into()));
    }
    groups
        .iter()
        .find(|(_, group)| {
            group["name"]
                .as_str()
                .is_some_and(|name| name.trim().eq_ignore_ascii_case(room))
        })
        .map(|(id, group)| {
            (
                id.clone(),
                group["name"].as_str().unwrap_or(room).to_string(),
            )
        })
        .ok_or_else(|| format!("The Hue Bridge has no room called {room}"))
}

/// A scene's id by its name, in that group when the room was named.
pub fn scene(scenes: &Map<String, Value>, name: &str, group: &str) -> Result<String, String> {
    let name = name.trim();
    let named: Vec<(&String, &Value)> = scenes
        .iter()
        .filter(|(_, scene)| {
            scene["name"]
                .as_str()
                .is_some_and(|each| each.trim().eq_ignore_ascii_case(name))
        })
        .collect();
    named
        .iter()
        .find(|(_, scene)| group == "0" || scene["group"].as_str() == Some(group))
        .or(named.first())
        .map(|(id, _)| (*id).clone())
        .ok_or_else(|| format!("The Hue Bridge has no scene called {name}"))
}

/// What to send the group: the job, from whether any of its lights is on now.
pub fn action(job: &Job, any_on: bool, scene_id: Option<&str>) -> Value {
    match job {
        Job::On => json!({"on": true}),
        Job::Off => json!({"on": false}),
        Job::Toggle => json!({"on": !any_on}),
        Job::Brighter => json!({"on": true, "bri_inc": STEP}),
        Job::Dimmer => json!({"bri_inc": -STEP}),
        Job::Scene(_) => json!({"scene": scene_id.unwrap_or_default()}),
    }
}

/// What the key says after: "Desk on", "All lights off", "Relax in Desk".
pub fn words(job: &Job, room: &str, any_on: bool) -> String {
    match job {
        Job::On => format!("{room} on"),
        Job::Off => format!("{room} off"),
        Job::Toggle => format!("{room} {}", if any_on { "off" } else { "on" }),
        Job::Brighter => format!("{room} brighter"),
        Job::Dimmer => format!("{room} dimmer"),
        Job::Scene(name) => format!("{} in {room}", name.trim()),
    }
}

async fn get(at: &Connection, path: &str) -> Result<Value, String> {
    let answer = request(at, "GET", &format!("/api/{}{path}", at.token), &[], None).await?;
    let data = parse(&answer.body)?;
    match refusal(&data) {
        Some(no) => Err(no),
        None if answer.status == 200 => Ok(data),
        None => Err(format!("The Hue Bridge said no ({})", answer.status)),
    }
}

/// The rooms and zones the bridge has.
pub async fn groups(at: &Connection) -> Result<Map<String, Value>, String> {
    match get(at, "/groups").await? {
        Value::Object(groups) => Ok(groups),
        _ => Err("The Hue Bridge gave an answer we can't read".into()),
    }
}

/// One room or zone for Home's Lights card: its name, whether any light in it is on, and
/// its brightness out of 100, all as the bridge says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Room {
    pub name: String,
    pub on: bool,
    pub level: u8,
    /// Warmth out of 100 (0 the warmest, 500 mireds; 100 the coolest, 153), for lights
    /// with white tones; None for lights without
    pub warmth: Option<u8>,
}

/// The rooms, then the zones, each by name, from the bridge's groups.
pub fn rooms_from(groups: &Map<String, Value>) -> Vec<Room> {
    let mut rooms: Vec<(u8, Room)> = groups
        .values()
        .filter_map(|group| {
            let order = match group["type"].as_str()? {
                "Room" => 0,
                "Zone" => 1,
                _ => return None,
            };
            let name = group["name"].as_str()?.trim();
            if name.is_empty() {
                return None;
            }
            let bri = group["action"]["bri"].as_u64().unwrap_or(0).min(254);
            Some((
                order,
                Room {
                    name: name.chars().take(40).collect(),
                    on: group["state"]["any_on"].as_bool().unwrap_or(false),
                    level: ((bri * 100 + 127) / 254) as u8,
                    warmth: group["action"]["ct"]
                        .as_u64()
                        .map(|ct| ((500 - ct.clamp(153, 500)) * 100 / (500 - 153)) as u8),
                },
            ))
        })
        .collect();
    rooms.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.name.cmp(&b.1.name)));
    rooms.into_iter().map(|(_, room)| room).collect()
}

/// The bridge's rooms and zones as they are now.
pub async fn rooms(at: &Connection) -> Result<Vec<Room>, String> {
    Ok(rooms_from(&groups(at).await?))
}

/// A bar key (final design): a room's brightness (off at 0) or warmth, set at the bridge.
pub async fn set(
    at: &Connection,
    room: &str,
    which: &str,
    value: Option<u8>,
    on: Option<bool>,
) -> Result<String, String> {
    let groups = groups(at).await?;
    let (id, name) = group(&groups, room)?;
    let mut body = Map::new();
    if let Some(on) = on {
        body.insert("on".into(), json!(on));
    }
    match (which, value) {
        ("level", Some(0)) => {
            body.insert("on".into(), json!(false));
        }
        ("level", Some(level)) => {
            body.insert("on".into(), json!(true));
            body.insert(
                "bri".into(),
                json!((u64::from(level.min(100)) * 254 / 100).max(1)),
            );
        }
        ("warmth", Some(warmth)) => {
            body.insert(
                "ct".into(),
                json!(500 - u64::from(warmth.min(100)) * (500 - 153) / 100),
            );
        }
        _ => {}
    }
    let path = format!("/api/{}/groups/{id}/action", at.token);
    let answer = request(
        at,
        "PUT",
        &path,
        &[],
        Some(&Value::Object(body).to_string()),
    )
    .await?;
    if let Some(no) = refusal(&parse(&answer.body)?) {
        return Err(no);
    }
    Ok(match (which, value, on) {
        (_, _, Some(false)) | ("level", Some(0), _) => format!("{name} off"),
        ("warmth", Some(warmth), _) => format!("{name} warmth {warmth}%"),
        (_, Some(level), _) => format!("{name} {level}%"),
        _ => format!("{name} on"),
    })
}

/// Pair with the bridge, its button pressed: the user name to keep as the token.
pub async fn pair(at: &Connection) -> Result<String, String> {
    let body = json!({"devicetype": DEVICE}).to_string();
    let answer = request(at, "POST", "/api", &[], Some(&body)).await?;
    paired(&answer.body)
}

/// Run one key's job on a room (or every light).
pub async fn run(at: &Connection, job: &Job, room: &str) -> Result<String, String> {
    let groups = groups(at).await?;
    let (id, name) = group(&groups, room)?;
    // Group 0 isn't in the list: ask it for its state on its own
    let state = if id == "0" {
        get(at, "/groups/0").await?
    } else {
        groups[&id].clone()
    };
    let any_on = state["state"]["any_on"].as_bool().unwrap_or(false);
    let scene_id = match job {
        Job::Scene(wanted) => Some(scene(
            match &get(at, "/scenes").await? {
                Value::Object(scenes) => scenes,
                _ => return Err("The Hue Bridge gave an answer we can't read".into()),
            },
            wanted,
            &id,
        )?),
        _ => None,
    };
    let body = action(job, any_on, scene_id.as_deref()).to_string();
    let path = format!("/api/{}/groups/{id}/action", at.token);
    let answer = request(at, "PUT", &path, &[], Some(&body)).await?;
    if let Some(no) = refusal(&parse(&answer.body)?) {
        return Err(no);
    }
    Ok(words(job, &name, any_on))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rooms() -> Map<String, Value> {
        serde_json::from_str(
            r#"{"1":{"name":"Desk","type":"Room","state":{"any_on":true}},
                "2":{"name":"Living room","type":"Room","state":{"any_on":false}}}"#,
        )
        .unwrap()
    }

    #[test]
    fn rooms_scenes_and_what_is_sent() {
        assert_eq!(group(&rooms(), "desk"), Ok(("1".into(), "Desk".into())));
        assert_eq!(group(&rooms(), ""), Ok(("0".into(), "All lights".into())));
        assert!(group(&rooms(), "Attic")
            .unwrap_err()
            .contains("no room called Attic"));
        let scenes: Map<String, Value> = serde_json::from_str(
            r#"{"a":{"name":"Relax","group":"2"},"b":{"name":"Relax","group":"1"},"c":{"name":"Focus"}}"#,
        )
        .unwrap();
        assert_eq!(scene(&scenes, "relax", "1"), Ok("b".into()));
        assert_eq!(scene(&scenes, "Focus", "1"), Ok("c".into()));
        assert!(scene(&scenes, "Party", "1").is_err());
        assert_eq!(action(&Job::Toggle, true, None), json!({"on": false}));
        assert_eq!(action(&Job::Dimmer, true, None), json!({"bri_inc": -STEP}));
        assert_eq!(
            action(&Job::Scene("Relax".into()), false, Some("b")),
            json!({"scene": "b"})
        );
        assert_eq!(words(&Job::Toggle, "Desk", true), "Desk off");
        assert_eq!(
            words(&Job::Scene("Relax".into()), "Desk", true),
            "Relax in Desk"
        );
    }

    #[test]
    fn rooms_and_zones_for_the_lights_card() {
        let groups: Map<String, Value> = serde_json::from_str(
            r#"{"1":{"name":"Desk","type":"Room","state":{"any_on":true},"action":{"bri":127}},
                "2":{"name":"Bedroom","type":"Room","state":{"any_on":false},"action":{"bri":254}},
                "3":{"name":"Upstairs","type":"Zone","state":{"any_on":false},"action":{}},
                "4":{"name":"Hue Sync","type":"Entertainment","state":{"any_on":true}},
                "5":{"name":" ","type":"Room","state":{"any_on":true}}}"#,
        )
        .unwrap();
        assert_eq!(
            rooms_from(&groups),
            vec![
                Room {
                    name: "Bedroom".into(),
                    on: false,
                    level: 100,
                    warmth: None,
                },
                Room {
                    name: "Desk".into(),
                    on: true,
                    level: 50,
                    warmth: None,
                },
                Room {
                    name: "Upstairs".into(),
                    on: false,
                    level: 0,
                    warmth: None,
                },
            ]
        );
    }

    #[test]
    fn the_bridges_no_is_in_its_answer() {
        assert!(
            paired(r#"[{"error":{"type":101,"description":"link button not pressed"}}]"#)
                .unwrap_err()
                .contains("round button")
        );
        assert_eq!(
            paired(r#"[{"success":{"username":"abc123"}}]"#),
            Ok("abc123".into())
        );
        let unknown = parse(r#"[{"error":{"type":1,"description":"unauthorized user"}}]"#).unwrap();
        assert!(refusal(&unknown).unwrap().contains("pair it again"));
        assert_eq!(
            refusal(&json!([{"success": {"/groups/1/action/on": true}}])),
            None
        );
    }
}
