//! Files the app reads may be damaged, edited by hand or made to do harm: a saved deck, a
//! deck from someone else, the last streams, a calendar. Broken copies of each, by
//! the hundred: reading one says what's wrong or gives something the app can keep, and never
//! stops the app.

use deck_core::deck::{self, Settings};
use deck_core::recap::Recap;
use deck_core::{calendar, share, store};
use serde_json::{json, Value};

const DECK: &str = include_str!("../../../tests/vectors/decks/current-app.json");
const COPIES: usize = 600;

/// The same throws every run, so a failure comes back.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % sides.max(1) as u64) as usize
    }

    fn value(&mut self) -> Value {
        match self.roll(12) {
            0 => Value::Null,
            1 => json!(true),
            2 => json!(-1),
            3 => json!(i64::MIN),
            4 => json!(u64::MAX),
            5 => json!(f64::MAX),
            6 => json!(""),
            7 => json!("é".repeat(5000)),
            8 => json!("\u{0}{date} ../../x"),
            9 => json!([[], {}, "a", 3]),
            10 => json!({"id": "x", "name": 3, "keys": {}, "steps": "none"}),
            _ => json!(0.5),
        }
    }

    /// Change one thing somewhere inside: a value swapped, a field gone, a list doubled.
    fn damage(&mut self, value: &mut Value) {
        let deeper = self.roll(8) != 0;
        match value {
            Value::Object(fields) if deeper && !fields.is_empty() => {
                let at = self.roll(fields.len());
                let name = fields.keys().nth(at).cloned().expect("a field");
                if self.roll(12) == 0 {
                    fields.remove(&name);
                } else {
                    self.damage(&mut fields[&name]);
                }
            }
            Value::Array(items) if deeper && !items.is_empty() => {
                let at = self.roll(items.len());
                if self.roll(12) == 0 {
                    let again = items.clone();
                    items.extend(again);
                } else {
                    self.damage(&mut items[at]);
                }
            }
            _ => *value = self.value(),
        }
    }

    /// Change letters anywhere, or cut the file short, as a full disk does.
    fn scratch(&mut self, bytes: &mut Vec<u8>) {
        for _ in 0..=self.roll(4) {
            if bytes.is_empty() {
                return;
            }
            let at = self.roll(bytes.len());
            match self.roll(4) {
                0 => bytes.truncate(at),
                1 => bytes[at] = b"{}[]\",:0-\n\0\xff"[self.roll(12)],
                2 => bytes.insert(at, b"\"{[9"[self.roll(4)]),
                _ => drop(bytes.remove(at)),
            }
        }
    }
}

/// What was read can be kept and read again as the same thing.
fn keeps(settings: &Settings) {
    let kept = settings.to_json();
    let again = deck::parse(&kept).expect("what the app saves, it reads");
    assert_eq!(again.settings.to_json(), kept);
}

#[test]
fn a_damaged_deck_file_never_stops_the_app() {
    let whole: Value = serde_json::from_str(DECK).unwrap();
    let here = store::read(DECK.as_bytes()).unwrap().0.settings;
    let mut dice = Dice(0x5eed_2412);
    let mut read = 0;
    for _ in 0..COPIES {
        let mut data = whole.clone();
        for _ in 0..=dice.roll(3) {
            dice.damage(&mut data);
        }
        let bytes = serde_json::to_vec(&data).unwrap();
        if let Ok((parsed, _)) = store::read(&bytes) {
            keeps(&parsed.settings);
            read += 1;
        }
        if let Ok(incoming) = share::read(&bytes, &here) {
            let mut settings = here.clone();
            share::add(&mut settings, incoming, true);
            keeps(&settings);
        }
        let mut bytes = DECK.as_bytes().to_vec();
        dice.scratch(&mut bytes);
        let _ = (store::read(&bytes), share::read(&bytes, &here));
    }
    assert!(read > COPIES / 10, "only {read} could still be read");
}

#[test]
fn damaged_streams_and_calendars_never_stop_the_app() {
    let mut dice = Dice(0x5eed_2512);
    let stream = json!({
        "started": 1_790_000_000, "ended": 1_790_005_000,
        "marks": [{"at": 60, "name": "Won"}], "clips": [{"at": 90}], "catches": [{"at": 5}],
        "scenes": [{"at": 0, "name": "Gameplay"}, {"at": 300, "name": "BRB"}],
        "vertical": [{"at": 0, "name": "V"}], "verticalStarted": 10, "verticalEnded": 99,
        "leftOutScenes": [1], "leftOutVertical": [],
    });
    let meetings = "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:a\r\nDTSTART:20261222T150000Z\r\n\
        DTEND:20261222T153000Z\r\nSUMMARY:Design review\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:b\r\n\
        DTSTART;TZID=Asia/Kolkata:20261201T093000\r\nDURATION:P1DT2H\r\n\
        RRULE:FREQ=WEEKLY;BYDAY=TU,TH;INTERVAL=2;COUNT=40\r\nEXDATE:20261208T040000Z\r\n\
        SUMMARY:Standup\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    for _ in 0..COPIES * 20 {
        let mut data = stream.clone();
        dice.damage(&mut data);
        if let Some(recap) = Recap::from_json(&data) {
            let now = 1_790_006_000;
            let _ = (recap.length(), recap.offset(now), recap.last_seen());
            let _ = (recap.stretches(now), recap.vertical_stretches(now));
            let _ = (recap.chapters().text(), recap.vertical_chapters().text());
            let _ = (recap.scene_list(false), recap.scene_list(true));
        }
        let mut bytes = meetings.as_bytes().to_vec();
        dice.scratch(&mut bytes);
        let text = String::from_utf8_lossy(&bytes);
        let _ = calendar::read(&text, 1_780_000_000, 1_800_000_000);
    }
}
