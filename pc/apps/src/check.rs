//! Check an app in one click (plan 9.8): requests that change nothing, and what passed
//! and failed, in plain words. Anyone who has the app can confirm it works with ours.

use serde_json::json;

use crate::http::request;
use crate::streamlabs::{request as call, result, scene_id};
use crate::ws::Session;
use crate::Connection;

/// One thing a check tried: whether it passed, and what it found in words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub ok: bool,
    pub words: String,
}

impl Step {
    pub fn passed(words: impl Into<String>) -> Step {
        Step {
            ok: true,
            words: words.into(),
        }
    }

    pub fn failed(words: impl Into<String>) -> Step {
        Step {
            ok: false,
            words: words.into(),
        }
    }
}

/// "isn't open" and the like are about the app: name it first.
fn reach(name: &str, error: String) -> Step {
    Step::failed(format!("{name} {error}"))
}

/// vMix: its state (read only), whether it's live, and Panic's safe input if one is set.
pub async fn vmix(at: &Connection, safe: Option<&str>) -> Vec<Step> {
    let answer = match request(at, "GET", "/api", &[], None).await {
        Ok(answer) => answer,
        Err(error) => return vec![reach("vMix", error)],
    };
    if answer.status != 200 || !answer.body.contains("<vmix>") {
        return vec![Step::failed(format!(
            "Something answered that isn't vMix's web controller ({})",
            answer.status
        ))];
    }
    let mut steps = vec![Step::passed(match tag(&answer.body, "version") {
        Some(version) => format!("vMix {version} answered"),
        None => "vMix answered".into(),
    })];
    steps.push(match crate::vmix::live(&answer.body) {
        Some(true) => Step::passed("It's live"),
        Some(false) => Step::passed("It's not live"),
        None => Step::failed("It didn't say whether it's live"),
    });
    if let Some(safe) = safe {
        steps.push(if vmix_inputs(&answer.body).iter().any(|i| i == safe) {
            Step::passed(format!("Panic's safe input {safe} is there"))
        } else {
            Step::failed(format!("vMix has no input named {safe} for Panic"))
        });
    }
    steps
}

/// Streamlabs Desktop: signs in with the token, then reads whether it's live and its
/// scenes. Nothing is switched or started.
pub async fn streamlabs(at: &Connection, safe: Option<&str>) -> Vec<Step> {
    let name = "Streamlabs Desktop";
    let mut session = match Session::open(at, crate::streamlabs::PATH).await {
        Ok(session) => session,
        Err(error) => return vec![reach(name, error)],
    };
    let signed_in = match session
        .call(call(1, "TcpServerService", "auth", json!([at.token])))
        .await
    {
        Ok(answer) => result(&answer),
        Err(error) => return vec![reach(name, error)],
    };
    if signed_in.is_err() {
        return vec![Step::failed(
            "Streamlabs didn't take the token: copy it again from its Remote Control settings",
        )];
    }
    let mut steps = vec![Step::passed("Streamlabs answered and took the token")];
    let model = session
        .call(call(2, "StreamingService", "getModel", json!([])))
        .await
        .and_then(|answer| result(&answer));
    steps.push(match model {
        Ok(model) => match model["streamingStatus"].as_str() {
            Some("live" | "reconnecting") => Step::passed("It's live"),
            Some(_) => Step::passed("It's not live"),
            None => Step::failed("It didn't say whether it's live"),
        },
        Err(error) => Step::failed(error),
    });
    let scenes = session
        .call(call(3, "ScenesService", "getScenes", json!([])))
        .await
        .and_then(|answer| result(&answer));
    match scenes {
        Ok(scenes) => {
            let count = scenes.as_array().map_or(0, Vec::len);
            steps.push(Step::passed(plural(count, "scene")));
            if let Some(safe) = safe {
                steps.push(if scene_id(&scenes, safe).is_some() {
                    Step::passed(format!("Panic's safe scene {safe} is there"))
                } else {
                    Step::failed(format!("Streamlabs has no scene named {safe} for Panic"))
                });
            }
        }
        Err(error) => steps.push(Step::failed(error)),
    }
    steps
}

/// An Elgato light: reads whether it's on and how bright. The light doesn't change.
pub async fn elgato(at: &Connection) -> Vec<Step> {
    let answer = match request(at, "GET", crate::elgato::PATH, &[], None).await {
        Ok(answer) => answer,
        Err(error) => return vec![reach("The light", error)],
    };
    if answer.status != 200 {
        return vec![Step::failed(format!(
            "Something answered that isn't an Elgato light ({})",
            answer.status
        ))];
    }
    match crate::elgato::read(&answer.body) {
        Ok(state) => vec![
            Step::passed("The light answered"),
            Step::passed(crate::elgato::words(state)),
        ],
        Err(error) => vec![Step::failed(error)],
    }
}

/// Home Assistant: asks whether its API runs, with the token. Nothing is switched.
pub async fn homeassistant(at: &Connection) -> Vec<Step> {
    let sign = [format!("Authorization: Bearer {}", at.token)];
    let answer = match request(at, "GET", "/api/", &sign, None).await {
        Ok(answer) => answer,
        Err(error) => return vec![reach("Home Assistant", error)],
    };
    match answer.status {
        200 if answer.body.contains("API running") => vec![
            Step::passed("Home Assistant answered"),
            Step::passed("It took the token"),
        ],
        401 | 403 => vec![
            Step::passed("Home Assistant answered"),
            Step::failed("It didn't take the token: make a new one on its Profile page"),
        ],
        code => vec![Step::failed(format!(
            "Something answered that isn't Home Assistant ({code})"
        ))],
    }
}

/// The Hue Bridge: lists its rooms with the user name pairing gave. Nothing is switched.
pub async fn hue(at: &Connection) -> Vec<Step> {
    match crate::hue::groups(at).await {
        Ok(groups) => {
            let rooms: Vec<&str> = groups
                .values()
                .filter_map(|group| group["name"].as_str())
                .take(4)
                .collect();
            let said = if rooms.is_empty() {
                "No rooms yet: keys can still switch every light".to_string()
            } else {
                format!("{}: {}", plural(groups.len(), "room"), rooms.join(", "))
            };
            vec![
                Step::passed("The Hue Bridge answered and knows this PC"),
                Step::passed(said),
            ]
        }
        // "isn't open", "didn't answer": about reaching it, so it's named first
        Err(error) if error.starts_with(|c: char| c.is_lowercase()) => {
            vec![reach("The Hue Bridge", error)]
        }
        Err(error) => vec![Step::passed("The Hue Bridge answered"), Step::failed(error)],
    }
}

/// "1 scene", "3 scenes".
fn plural(count: usize, word: &str) -> String {
    if count == 1 {
        format!("1 {word}")
    } else {
        format!("{count} {word}s")
    }
}

/// The text inside the first `<name>…</name>`.
fn tag(xml: &str, name: &str) -> Option<String> {
    let open = format!("<{name}>");
    let start = xml.find(&open)? + open.len();
    let end = start + xml[start..].find(&format!("</{name}>"))?;
    let text = xml[start..end].trim();
    (!text.is_empty()).then(|| text.chars().take(40).collect())
}

/// vMix's inputs as Panic can name them: each one's title and its number.
fn vmix_inputs(xml: &str) -> Vec<String> {
    let mut names = Vec::new();
    for input in xml.split("<input ").skip(1) {
        let head = input.split('>').next().unwrap_or("");
        for attribute in ["title", "number"] {
            let open = format!("{attribute}=\"");
            if let Some(start) = head.find(&open).map(|at| at + open.len()) {
                if let Some(length) = head[start..].find('"') {
                    names.push(unescape(&head[start..start + length]));
                }
            }
        }
    }
    names
}

fn unescape(text: &str) -> String {
    text.replace("&quot;", "\"")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::{FakeElgato, FakeHomeAssistant, FakeStreamlabs, FakeVmix};

    fn all_passed(steps: &[Step]) -> bool {
        steps.iter().all(|step| step.ok)
    }

    #[test]
    fn vmix_inputs_by_title_and_number() {
        let xml = r#"<vmix><inputs><input key="a" number="1" title="Camera 1">Camera 1</input><input number="2" title="Tom &amp; Jo">x</input></inputs></vmix>"#;
        assert_eq!(vmix_inputs(xml), ["Camera 1", "1", "Tom & Jo", "2"]);
        assert_eq!(
            tag("<vmix><version>27.0.0.49</version></vmix>", "version").as_deref(),
            Some("27.0.0.49")
        );
        assert_eq!(plural(1, "scene"), "1 scene");
        assert_eq!(plural(0, "scene"), "0 scenes");
    }

    #[tokio::test]
    async fn vmix_is_read_and_never_told_to_do_anything() {
        let app = FakeVmix::start(&["Camera 1", "BRB"]).await;
        app.set_live(true);
        let steps = vmix(&app.at, Some("BRB")).await;
        assert!(all_passed(&steps), "{steps:?}");
        assert_eq!(steps[0].words, "vMix 27 answered");
        assert_eq!(steps[1].words, "It's live");
        let steps = vmix(&app.at, Some("Nope")).await;
        assert_eq!(
            steps[2],
            Step::failed("vMix has no input named Nope for Panic")
        );
        assert!(
            app.asked().iter().all(|path| path == "/api"),
            "{:?}",
            app.asked()
        );
    }

    #[tokio::test]
    async fn streamlabs_is_signed_in_to_and_read_only() {
        let fake = FakeStreamlabs::start("secret", &["Game", "BRB"]).await;
        let mut at = fake.at.clone();
        at.token = "secret".into();
        let steps = streamlabs(&at, Some("BRB")).await;
        assert!(all_passed(&steps), "{steps:?}");
        assert_eq!(steps[1].words, "It's not live");
        assert_eq!(steps[2].words, "2 scenes");
        assert_eq!(
            fake.calls(),
            [
                "TcpServerService.auth [\"secret\"]",
                "StreamingService.getModel []",
                "ScenesService.getScenes []"
            ]
        );
        at.token = "wrong".into();
        let steps = streamlabs(&at, None).await;
        assert!(
            !steps[0].ok && steps[0].words.contains("token"),
            "{steps:?}"
        );
    }

    #[tokio::test]
    async fn an_elgato_light_is_read_and_left_as_it_was() {
        let light = FakeElgato::start(true, 40).await;
        let steps = elgato(&light.at).await;
        assert!(all_passed(&steps), "{steps:?}");
        assert_eq!(steps[1].words, "Light on, 40%");
        assert_eq!(*light.state.lock().unwrap(), (true, 40));
    }

    #[tokio::test]
    async fn home_assistant_is_asked_whether_it_runs() {
        let home = FakeHomeAssistant::start("t0k").await;
        let mut at = home.at.clone();
        at.token = "t0k".into();
        assert!(all_passed(&homeassistant(&at).await));
        at.token = "bad".into();
        let steps = homeassistant(&at).await;
        assert!(steps[0].ok && !steps[1].ok, "{steps:?}");
        assert!(home.asked().iter().all(|asked| asked.method == "GET"));
    }

    #[tokio::test]
    async fn the_hue_bridge_lists_its_rooms_and_knows_this_pc() {
        let bridge = crate::fake::FakeHue::start().await;
        let steps = hue(&bridge.paired()).await;
        assert!(all_passed(&steps), "{steps:?}");
        assert_eq!(steps[1].words, "2 rooms: Desk, Living room");
        let mut stranger = bridge.at.clone();
        stranger.token = "someone".into();
        let steps = hue(&stranger).await;
        assert!(
            steps[0].ok && !steps[1].ok && steps[1].words.contains("pair"),
            "{steps:?}"
        );
        assert!(bridge.asked().iter().all(|asked| asked.method == "GET"));
    }

    #[tokio::test]
    async fn an_app_that_isnt_open_says_so() {
        let at = Connection {
            host: "127.0.0.1".into(),
            port: 9,
            token: "t".into(),
        };
        for steps in [
            vmix(&at, None).await,
            streamlabs(&at, None).await,
            elgato(&at).await,
            homeassistant(&at).await,
            hue(&at).await,
        ] {
            assert_eq!(steps.len(), 1);
            assert!(
                !steps[0].ok && steps[0].words.contains("isn't open"),
                "{steps:?}"
            );
        }
    }
}
