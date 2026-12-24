//! Home Assistant on the home network, through its REST API (developers.home-assistant.io,
//! "REST API"): POST /api/services/<domain>/<service> with {"entity_id": …}, signed in by
//! a long-lived access token (its Profile page) as "Authorization: Bearer". Port 8123 at
//! first. It answers with the states that changed, which is what the key then says.

use serde_json::{json, Value};

use crate::http::request;
use crate::Connection;

/// "light.toggle" as its path; each part is lower-case letters, digits and _.
pub fn path(service: &str) -> Result<String, String> {
    let (domain, name) = split(service).ok_or("A service is like light.toggle")?;
    Ok(format!("/api/services/{domain}/{name}"))
}

/// "light.desk": a domain and a name.
pub fn entity(text: &str) -> Result<String, String> {
    split(text).ok_or("A thing in Home Assistant is like light.desk")?;
    Ok(text.trim().to_string())
}

fn split(text: &str) -> Option<(&str, &str)> {
    let (a, b) = text.trim().split_once('.')?;
    let fine = |part: &str| {
        !part.is_empty()
            && part.len() <= 100
            && part
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
    };
    (fine(a) && fine(b)).then_some((a, b))
}

/// What Home Assistant's answer says about the thing: "light.desk is on". None when it says
/// nothing of it: nothing changed, or there's no such thing.
pub fn words(answer: &str, entity: &str) -> Option<String> {
    let states: Value = serde_json::from_str(answer).ok()?;
    let state = states
        .as_array()?
        .iter()
        .find(|s| s["entity_id"] == entity)?;
    says(state, entity)
}

fn says(state: &Value, entity: &str) -> Option<String> {
    let words = state["state"].as_str()?.chars().take(40);
    // A scene's state is only when it last ran
    (!entity.starts_with("scene.")).then(|| format!("{entity} is {}", words.collect::<String>()))
}

pub async fn run(at: &Connection, service: &str, thing: &str) -> Result<String, String> {
    let path = path(service)?;
    let thing = entity(thing)?;
    let body = json!({"entity_id": thing}).to_string();
    let sign = [format!("Authorization: Bearer {}", at.token)];
    let answer = request(at, "POST", &path, &sign, Some(&body)).await?;
    match answer.status {
        200 | 201 => match words(&answer.body, &thing) {
            Some(words) => Ok(words),
            None => unchanged(at, service, &thing, &sign).await,
        },
        401 | 403 => {
            Err("Home Assistant didn't take the token: make a new one on its Profile page".into())
        }
        400 | 404 => Err(format!(
            "Home Assistant has no {} for {thing}",
            service.trim()
        )),
        code => Err(format!("Home Assistant said no ({code})")),
    }
}

/// Home Assistant says yes to a service for a thing it doesn't have, so a mistyped name
/// would look as if it worked. Asked about the thing itself, it tells.
async fn unchanged(
    at: &Connection,
    service: &str,
    thing: &str,
    sign: &[String],
) -> Result<String, String> {
    let ran = format!("Home Assistant ran {}", service.trim());
    let path = format!("/api/states/{thing}");
    match request(at, "GET", &path, sign, None).await {
        Ok(answer) if answer.status == 404 => Err(format!("Home Assistant has no {thing}")),
        Ok(answer) if answer.status == 200 => {
            let state = serde_json::from_str(&answer.body).unwrap_or(Value::Null);
            Ok(says(&state, thing).unwrap_or(ran))
        }
        _ => Ok(ran),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn services_things_and_words() {
        assert_eq!(path("light.toggle").unwrap(), "/api/services/light/toggle");
        assert!(path("light/../x.y").is_err());
        assert!(path("light").is_err());
        assert!(entity("Light.Desk").is_err());
        let answer = r#"[{"entity_id":"light.desk","state":"on"}]"#;
        assert_eq!(
            words(answer, "light.desk").as_deref(),
            Some("light.desk is on")
        );
        assert_eq!(words("[]", "light.desk"), None);
        let ran = r#"[{"entity_id":"scene.film","state":"2026-12-23T23:15:00+00:00"}]"#;
        assert_eq!(words(ran, "scene.film"), None, "a time is no answer");
    }
}
