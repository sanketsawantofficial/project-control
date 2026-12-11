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

/// What Home Assistant's answer says about the thing: "light.desk is on".
pub fn words(answer: &str, entity: &str, service: &str) -> String {
    let states: Value = serde_json::from_str(answer).unwrap_or(Value::Null);
    let state = states
        .as_array()
        .and_then(|all| all.iter().find(|s| s["entity_id"] == entity))
        .and_then(|s| s["state"].as_str());
    match state {
        Some(state) => format!("{entity} is {}", state.chars().take(40).collect::<String>()),
        None => format!("Home Assistant ran {}", service.trim()),
    }
}

pub async fn run(at: &Connection, service: &str, thing: &str) -> Result<String, String> {
    let path = path(service)?;
    let thing = entity(thing)?;
    let body = json!({"entity_id": thing}).to_string();
    let sign = [format!("Authorization: Bearer {}", at.token)];
    let answer = request(at, "POST", &path, &sign, Some(&body)).await?;
    match answer.status {
        200 | 201 => Ok(words(&answer.body, &thing, service)),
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
            words(answer, "light.desk", "light.toggle"),
            "light.desk is on"
        );
        assert_eq!(
            words("[]", "light.desk", "light.toggle"),
            "Home Assistant ran light.toggle"
        );
    }
}
