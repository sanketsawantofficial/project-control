//! vMix, through its HTTP web API (vMix Help, "HTTP Web API"): it answers on the web
//! controller's address (Settings › Web in vMix; port 8088 at first), runs any function
//! of its own Shortcut Function list from `/api/?Function=Name`, with `Input` and `Value`
//! where the function takes them, and answers 500 when it can't.

/// The path for one function. The function is a name from vMix's list (letters and
/// digits only); the input and value are sent as text.
pub fn path(function: &str, input: &str, value: &str) -> Result<String, String> {
    let function = function.trim();
    if function.is_empty()
        || function.len() > 60
        || !function.chars().all(|c| c.is_ascii_alphanumeric())
    {
        return Err("A vMix function is one word from its list, like Cut or Fade".into());
    }
    let mut path = format!("/api/?Function={function}");
    for (name, text) in [("Input", input.trim()), ("Value", value.trim())] {
        if !text.is_empty() {
            path.push_str(&format!("&{name}={}", crate::encode(text)));
        }
    }
    Ok(path)
}

/// Whether vMix is streaming (plan 6.69), from its state at `/api`: an XML page whose
/// `<streaming>` says True or False. None when the page doesn't say: never guessed.
pub fn live(xml: &str) -> Option<bool> {
    let start = xml.find("<streaming>")? + "<streaming>".len();
    let end = start + xml[start..].find("</streaming>")?;
    match xml[start..end].trim() {
        "True" | "true" => Some(true),
        "False" | "false" => Some(false),
        _ => None,
    }
}

/// What vMix's answer means: done, or why not (the first line of its words).
pub fn answer(answer: &crate::http::Answer) -> Result<(), String> {
    match answer.status {
        200 => Ok(()),
        _ => {
            let why = answer
                .body
                .lines()
                .find(|l| !l.trim().is_empty())
                .unwrap_or("")
                .trim();
            let why: String = why.chars().take(120).collect();
            Err(if why.is_empty() {
                format!("vMix said no ({})", answer.status)
            } else {
                format!("vMix said no: {why}")
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::http::Answer;

    #[test]
    fn streaming_is_read_from_its_state_never_guessed() {
        assert_eq!(live("<vmix><streaming>True</streaming></vmix>"), Some(true));
        assert_eq!(
            live("<vmix><streaming>False</streaming></vmix>"),
            Some(false)
        );
        assert_eq!(live("<vmix><recording>True</recording></vmix>"), None);
    }

    #[test]
    fn a_function_with_its_input_and_value() {
        assert_eq!(path("Cut", "", "").unwrap(), "/api/?Function=Cut");
        assert_eq!(
            path("Fade", "Camera 1", "500").unwrap(),
            "/api/?Function=Fade&Input=Camera%201&Value=500"
        );
        assert!(path("Cut&Input=1", "", "").is_err());
        assert!(path("", "", "").is_err());
    }

    #[test]
    fn its_answers() {
        assert_eq!(
            answer(&Answer {
                status: 200,
                body: "Function completed successfully.".into()
            }),
            Ok(())
        );
        assert_eq!(
            answer(&Answer {
                status: 500,
                body: "Input not found\r\n".into()
            }),
            Err("vMix said no: Input not found".into())
        );
    }
}
