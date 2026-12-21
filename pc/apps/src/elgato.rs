//! An Elgato Key Light (or Key Light Air, Ring Light) on the home network: it answers
//! plain HTTP on port 9123 at /elgato/lights with no sign-in. GET gives its state; PUT
//! changes it and answers with the new state, which is what the key then says.

use serde_json::{json, Value};

use crate::http::request;
use crate::Connection;

pub const PATH: &str = "/elgato/lights";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Job {
    Toggle,
    Brighter,
    Dimmer,
}

/// On, and brightness (0 to 100), of the first light in an answer.
pub fn read(body: &str) -> Result<(bool, u8), String> {
    let data: Value =
        serde_json::from_str(body).map_err(|_| "The light gave an answer we can't read")?;
    let light = &data["lights"][0];
    let on = light["on"]
        .as_u64()
        .ok_or("The light gave an answer we can't read")?
        == 1;
    let brightness = light["brightness"].as_u64().unwrap_or(0).min(100) as u8;
    Ok((on, brightness))
}

/// The body that sets the light, from its state now.
pub fn change(job: Job, (on, brightness): (bool, u8)) -> Value {
    let (on, brightness) = match job {
        Job::Toggle => (!on, brightness),
        Job::Brighter => (true, brightness.saturating_add(10).min(100)),
        Job::Dimmer => (on, brightness.saturating_sub(10).max(3)),
    };
    json!({"numberOfLights": 1, "lights": [{"on": u8::from(on), "brightness": brightness}]})
}

pub fn words((on, brightness): (bool, u8)) -> String {
    if on {
        format!("Light on, {brightness}%")
    } else {
        "Light off".into()
    }
}

/// The light's state now, for Home's Lights card: on, and brightness out of 100.
pub async fn state(at: &Connection) -> Result<(bool, u8), String> {
    Ok(full(at).await?.0)
}

/// Its colour temperature as a warmth out of 100 (0 the warmest the light has, 2900 K;
/// 100 the coolest, 7000 K), from the light's own 143 to 344.
pub fn warmth_of(temperature: u64) -> u8 {
    let t = temperature.clamp(143, 344);
    (((344 - t) * 100 + (344 - 143) / 2) / (344 - 143)) as u8
}

fn temperature_of(warmth: u8) -> u64 {
    344 - u64::from(warmth.min(100)) * (344 - 143) / 100
}

/// On, brightness and warmth, as the light says.
pub async fn full(at: &Connection) -> Result<((bool, u8), Option<u8>), String> {
    let now = request(at, "GET", PATH, &[], None).await?;
    if now.status != 200 {
        return Err(format!("The light said no ({})", now.status));
    }
    let data: Value =
        serde_json::from_str(&now.body).map_err(|_| "The light gave an answer we can't read")?;
    let warmth = data["lights"][0]["temperature"].as_u64().map(warmth_of);
    Ok((read(&now.body)?, warmth))
}

/// A bar key (final design): set its brightness (with on for above 0) or its warmth, and
/// say what the light answers.
pub async fn set(
    at: &Connection,
    which: &str,
    value: Option<u8>,
    on: Option<bool>,
) -> Result<String, String> {
    let mut light = serde_json::Map::new();
    if let Some(on) = on {
        light.insert("on".into(), json!(u8::from(on)));
    }
    match (which, value) {
        ("level", Some(level)) => {
            light.insert("on".into(), json!(u8::from(level > 0)));
            if level > 0 {
                light.insert("brightness".into(), json!(level.clamp(3, 100)));
            }
        }
        ("warmth", Some(warmth)) => {
            light.insert("temperature".into(), json!(temperature_of(warmth)));
        }
        _ => {}
    }
    let body = json!({"numberOfLights": 1, "lights": [Value::Object(light)]}).to_string();
    let after = request(at, "PUT", PATH, &[], Some(&body)).await?;
    if after.status != 200 {
        return Err(format!("The light said no ({})", after.status));
    }
    Ok(words(read(&after.body)?))
}

pub async fn run(at: &Connection, job: Job) -> Result<String, String> {
    let now = request(at, "GET", PATH, &[], None).await?;
    let now = read(&now.body)?;
    let body = change(job, now).to_string();
    let after = request(at, "PUT", PATH, &[], Some(&body)).await?;
    if after.status != 200 {
        return Err(format!("The light said no ({})", after.status));
    }
    Ok(words(read(&after.body)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn warmth_runs_from_warm_to_cool() {
        assert_eq!(warmth_of(344), 0);
        assert_eq!(warmth_of(143), 100);
        assert_eq!(warmth_of(500), 0, "past the warmest reads as the warmest");
        assert_eq!(temperature_of(0), 344);
        assert_eq!(temperature_of(100), 143);
        assert_eq!(warmth_of(temperature_of(50)), 50);
    }

    #[test]
    fn its_state_and_changes() {
        let body = r#"{"numberOfLights":1,"lights":[{"on":1,"brightness":40,"temperature":213}]}"#;
        assert_eq!(read(body), Ok((true, 40)));
        assert_eq!(change(Job::Toggle, (true, 40))["lights"][0]["on"], 0);
        assert_eq!(
            change(Job::Brighter, (false, 95))["lights"][0],
            json!({"on": 1, "brightness": 100})
        );
        assert_eq!(change(Job::Dimmer, (true, 8))["lights"][0]["brightness"], 3);
        assert_eq!(words((false, 40)), "Light off");
        assert!(read("nope").is_err());
    }
}
