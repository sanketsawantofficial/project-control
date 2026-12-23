//! Giveaways from chat (plan 7.8). Viewers enter by typing a keyword in chat; the PC
//! draws a winner at random from the computer's own random source. The PC never reads
//! chat sites itself: a phone that reads the deck's chat passes its lines on while a
//! giveaway is open, as it does for Chat on your screen. Names stay on this PC and the
//! phone; the app never writes in chat, and never handles prizes or payments.

use serde_json::{json, Value};

use crate::chat::Line;

/// The keyword a new giveaway starts with.
pub const KEYWORD: &str = "!join";
/// The time limits on offer, in minutes; 0 is none.
pub const MINUTES: [u32; 5] = [0, 1, 2, 5, 10];
/// How many past giveaways this PC keeps.
pub const KEEP: usize = 20;
/// Entries one giveaway takes at most: a busy chat can't fill the PC's memory.
pub const MAX_ENTRIES: usize = 50_000;
/// The winner's lines after the draw that the page shows.
const ANSWERS: usize = 3;
/// Common chat bots, never picked (the Never pick list starts with them).
pub const BOTS: [&str; 5] = [
    "Nightbot",
    "StreamElements",
    "Streamlabs",
    "Moobot",
    "Fossabot",
];
/// The folder in the app's data folder where giveaways are kept.
pub const FOLDER: &str = "giveaways";
/// A keyword's longest length.
pub const KEYWORD_MAX: usize = 30;
/// How a winner is decided: "first", the first name the wheel lands on wins; "last",
/// each spin knocks the name it lands on out, and the last one left wins.
pub const MODES: [&str; 2] = ["first", "last"];
/// How long the wheel spins on offer, in seconds.
pub const SPINS: [u32; 3] = [3, 6, 10];
/// The most names the wheel shows at once. With more entries the wheel shows the name
/// it lands on and others picked at random: the pick itself is always over everyone.
pub const WHEEL_MAX: usize = 24;
/// How long the stream page keeps showing a giveaway after it ended or last spun.
pub const SHOWN_AFTER: i64 = 5 * 60;

/// A win mode as kept: "first" or "last"; anything else is "first".
pub fn clean_mode(mode: &str) -> &'static str {
    if mode == "last" {
        "last"
    } else {
        "first"
    }
}

/// A spin length as kept: one of [`SPINS`], else the middle one.
pub fn clean_spin(seconds: u32) -> u32 {
    if SPINS.contains(&seconds) {
        seconds
    } else {
        SPINS[1]
    }
}

/// Someone who entered: their name as chat showed it, and where.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    /// "twitch", "youtube" or "kick".
    pub platform: String,
}

impl Entry {
    fn same(&self, name: &str, platform: &str) -> bool {
        self.platform == platform && self.name.to_lowercase() == name.to_lowercase()
    }

    fn to_json(&self) -> Value {
        json!({"name": self.name, "platform": self.platform})
    }

    fn from_json(value: &Value) -> Option<Entry> {
        let name = value["name"].as_str()?.chars().take(40).collect::<String>();
        let platform = platform(value["platform"].as_str().unwrap_or_default())?;
        (!name.trim().is_empty()).then_some(Entry { name, platform })
    }
}

/// A winner, and what they said in chat after the draw (seconds after it, words).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Winner {
    pub entry: Entry,
    /// Seconds since 1970 on this PC.
    pub drawn: i64,
    pub answers: Vec<(i64, String)>,
}

/// One turn of the wheel: the names on it, the one it lands on, and when.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spin {
    /// Counts up from 1 in each giveaway: the stream page spins each number once.
    pub number: u32,
    /// The names on the wheel, in order round it (at most [`WHEEL_MAX`]).
    pub names: Vec<String>,
    /// Where on `names` it lands.
    pub target: usize,
    /// Seconds since 1970 on this PC.
    pub at: i64,
    /// True when the name it lands on is knocked out (Last one left).
    pub out: bool,
    /// Who won with this spin: the name it lands on, or the last one left.
    pub winner: Option<Entry>,
    /// Names still in after this spin (Last one left), else 0.
    pub left: usize,
}

/// What one spin did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Turn {
    /// This name won.
    Won(Entry),
    /// This name is out, and this many are still in.
    Out(Entry, usize),
    /// This name is out, and the one left won.
    OutAndWon(Entry, Entry),
}

/// One giveaway, open or ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Giveaway {
    /// When it started, in seconds since 1970 on this PC: its id too.
    pub started: i64,
    pub keyword: String,
    /// When entries close by themselves; None for no time limit.
    pub ends: Option<i64>,
    /// The sites it takes entries from: "twitch", "youtube", "kick".
    pub platforms: Vec<String>,
    pub entries: Vec<Entry>,
    /// Winners in the order drawn: Draw again never picks one of them twice.
    pub winners: Vec<Winner>,
    /// When it ended; None while it's open.
    pub ended: Option<i64>,
    /// Knocked out this round (Last one left): cleared once someone wins.
    pub out: Vec<Entry>,
    /// The wheel's last turn, for the stream page; not kept on disk.
    pub spin: Option<Spin>,
}

/// A site's id, or None for one the app doesn't read.
fn platform(site: &str) -> Option<String> {
    matches!(site, "twitch" | "youtube" | "kick").then(|| site.to_string())
}

/// A keyword as typed: trimmed, one word, at most [`KEYWORD_MAX`] letters. Empty gives
/// the default.
pub fn clean_keyword(typed: &str) -> String {
    let word: String = typed
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .chars()
        .take(KEYWORD_MAX)
        .collect();
    if word.is_empty() {
        KEYWORD.to_string()
    } else {
        word
    }
}

/// Whether a chat line is an entry: its first word is the keyword, in any letter case.
pub fn is_entry(keyword: &str, text: &str) -> bool {
    text.split_whitespace()
        .next()
        .is_some_and(|first| first.to_lowercase() == keyword.to_lowercase())
}

/// A name on a Never pick list: the same name in any letter case.
pub fn never_picks(never: &[String], name: &str) -> bool {
    let name = name.trim().trim_start_matches('@').to_lowercase();
    never
        .iter()
        .any(|kept| kept.trim().trim_start_matches('@').to_lowercase() == name)
}

/// The Never pick list a person starts with: their own channel names and common bots.
pub fn first_never(settings: &crate::deck::Settings) -> Vec<String> {
    let mut never: Vec<String> = [
        &settings.chat_twitch,
        &settings.chat_youtube,
        &settings.chat_kick,
    ]
    .into_iter()
    .map(|name| name.trim().trim_start_matches('@').to_string())
    .filter(|name| !name.is_empty())
    .collect();
    never.extend(BOTS.iter().map(|bot| bot.to_string()));
    never
}

impl Giveaway {
    /// A new giveaway, open now. `minutes` 0 is no time limit.
    pub fn start(keyword: &str, minutes: u32, platforms: &[String], now: i64) -> Giveaway {
        let mut platforms: Vec<String> =
            platforms.iter().filter_map(|site| platform(site)).collect();
        platforms.dedup();
        if platforms.is_empty() {
            platforms = vec!["twitch".into(), "youtube".into(), "kick".into()];
        }
        Giveaway {
            started: now,
            keyword: clean_keyword(keyword),
            ends: (minutes > 0).then(|| now + i64::from(minutes.min(600)) * 60),
            platforms,
            entries: Vec::new(),
            winners: Vec::new(),
            ended: None,
            out: Vec::new(),
            spin: None,
        }
    }

    /// Whether it still takes entries at `now`.
    pub fn taking(&self, now: i64) -> bool {
        self.ended.is_none() && self.ends.is_none_or(|ends| now < ends)
    }

    /// Whether it's open: not ended (its time limit may have passed; it waits for End).
    pub fn open(&self) -> bool {
        self.ended.is_none()
    }

    /// Seconds left before entries close; None with no time limit or once ended.
    pub fn left(&self, now: i64) -> Option<i64> {
        if self.ended.is_some() {
            return None;
        }
        self.ends.map(|ends| (ends - now).max(0))
    }

    /// A chat line: an entry when it starts with the keyword, from a site it takes, by a
    /// name not on the Never pick list and not in already. A winner's lines after the
    /// draw are kept to show they're there. True when something changed.
    pub fn hear(&mut self, line: &Line, never: &[String], now: i64) -> bool {
        let mut changed = false;
        if let Some(winner) = self.winners.last_mut() {
            if winner.entry.same(&line.name, &line.platform)
                && now >= winner.drawn
                && winner.answers.len() < ANSWERS
            {
                winner.answers.push((now - winner.drawn, line.text.clone()));
                changed = true;
            }
        }
        let name = line.name.trim();
        if !self.taking(now)
            || name.is_empty()
            || !self.platforms.contains(&line.platform)
            || !is_entry(&self.keyword, &line.text)
            || never_picks(never, name)
            || self.entries.len() >= MAX_ENTRIES
            || self
                .entries
                .iter()
                .any(|entry| entry.same(name, &line.platform))
        {
            return changed;
        }
        self.entries.push(Entry {
            name: name.to_string(),
            platform: line.platform.clone(),
        });
        true
    }

    /// Take a name out by hand. True when it was in.
    pub fn remove(&mut self, name: &str, platform: &str) -> bool {
        let before = self.entries.len();
        self.entries.retain(|entry| !entry.same(name, platform));
        before != self.entries.len()
    }

    /// Who can still be drawn: entered, not on the Never pick list, not drawn before.
    pub fn drawable<'a>(&'a self, never: &'a [String]) -> impl Iterator<Item = &'a Entry> {
        self.entries.iter().filter(move |entry| {
            !never_picks(never, &entry.name)
                && !self
                    .winners
                    .iter()
                    .any(|winner| winner.entry.same(&entry.name, &entry.platform))
        })
    }

    /// Draw a winner, evenly among who can still be drawn, with `random` a number from
    /// the computer's random source. None when nobody can be.
    pub fn draw_with(&mut self, never: &[String], random: u64, now: i64) -> Option<Entry> {
        let pool: Vec<Entry> = self.drawable(never).cloned().collect();
        if pool.is_empty() {
            return None;
        }
        let picked = pool[pick(random, pool.len())].clone();
        self.winners.push(Winner {
            entry: picked.clone(),
            drawn: now,
            answers: Vec::new(),
        });
        Some(picked)
    }

    /// Draw a winner from the computer's own random source.
    pub fn draw(&mut self, never: &[String], now: i64) -> Option<Entry> {
        let mut bytes = [0u8; 8];
        getrandom::fill(&mut bytes).ok()?;
        self.draw_with(never, u64::from_le_bytes(bytes), now)
    }

    /// Who is still in this round: drawable and not knocked out.
    pub fn still_in<'a>(&'a self, never: &'a [String]) -> impl Iterator<Item = &'a Entry> {
        self.drawable(never).filter(move |entry| {
            !self
                .out
                .iter()
                .any(|gone| gone.same(&entry.name, &entry.platform))
        })
    }

    /// Whether the wheel is still turning at `now`, for a spin of `seconds`.
    pub fn spinning(&self, seconds: u32, now: i64) -> bool {
        self.spin
            .as_ref()
            .is_some_and(|spin| now < spin.at + i64::from(seconds))
    }

    /// Turn the wheel (plan 7.8). `mode` "first": the name it lands on wins, as Draw.
    /// "last": that name is out; when one is left, they win, and the next spin starts a
    /// new round with everyone not yet a winner. The first knock-out closes entries.
    /// `random` picks, evenly; `shuffle` only places the names round the wheel.
    pub fn spin_with(
        &mut self,
        never: &[String],
        mode: &str,
        random: u64,
        shuffle: u64,
        now: i64,
    ) -> Option<Turn> {
        let pool: Vec<Entry> = if clean_mode(mode) == "last" {
            self.still_in(never).cloned().collect()
        } else {
            self.drawable(never).cloned().collect()
        };
        if pool.is_empty() {
            return None;
        }
        let landed = pool[pick(random, pool.len())].clone();
        let (names, target) = wheel_of(&pool, &landed, shuffle);
        let number = self.spin.as_ref().map_or(1, |spin| spin.number + 1);
        let win = |giveaway: &mut Giveaway, entry: &Entry| {
            giveaway.winners.push(Winner {
                entry: entry.clone(),
                drawn: now,
                answers: Vec::new(),
            });
        };
        let (turn, out, winner, left) = if clean_mode(mode) == "first" || pool.len() == 1 {
            win(self, &landed);
            self.out.clear();
            (Turn::Won(landed.clone()), false, Some(landed.clone()), 0)
        } else {
            self.end(now);
            self.out.push(landed.clone());
            let rest: Vec<Entry> = pool
                .iter()
                .filter(|entry| !entry.same(&landed.name, &landed.platform))
                .cloned()
                .collect();
            if rest.len() == 1 {
                win(self, &rest[0]);
                self.out.clear();
                (
                    Turn::OutAndWon(landed.clone(), rest[0].clone()),
                    true,
                    Some(rest[0].clone()),
                    1,
                )
            } else {
                (
                    Turn::Out(landed.clone(), rest.len()),
                    true,
                    None,
                    rest.len(),
                )
            }
        };
        self.spin = Some(Spin {
            number,
            names,
            target,
            at: now,
            out,
            winner,
            left,
        });
        Some(turn)
    }

    /// Turn the wheel with the computer's own random source.
    pub fn spin(&mut self, never: &[String], mode: &str, now: i64) -> Option<Turn> {
        let mut bytes = [0u8; 16];
        getrandom::fill(&mut bytes).ok()?;
        let random = u64::from_le_bytes(bytes[..8].try_into().ok()?);
        let shuffle = u64::from_le_bytes(bytes[8..].try_into().ok()?);
        self.spin_with(never, mode, random, shuffle, now)
    }

    /// What the stream page shows: the wheel, the count and time left while open, the
    /// latest spin and winner. Only names that are on the wheel or won.
    pub fn stream_json(&self, never: &[String], mode: &str, spin_seconds: u32, now: i64) -> Value {
        let mode = clean_mode(mode);
        let pool: Vec<&Entry> = if mode == "last" {
            self.still_in(never).collect()
        } else {
            self.drawable(never).collect()
        };
        let last = [
            self.ended,
            self.spin.as_ref().map(|spin| spin.at),
            self.winners.last().map(|winner| winner.drawn),
        ]
        .into_iter()
        .flatten()
        .max()
        .unwrap_or(self.started);
        json!({
            "show": self.open() || now - last < SHOWN_AFTER,
            // Seconds until the page hides by itself once the giveaway is over
            "hideIn": (!self.open()).then(|| (SHOWN_AFTER - (now - last)).max(0)),
            "open": self.open(),
            "taking": self.taking(now),
            "keyword": self.keyword,
            "count": self.entries.len(),
            "left": self.left(now),
            "mode": mode,
            "pool": pool.len(),
            "names": pool.iter().take(WHEEL_MAX).map(|entry| entry.name.clone()).collect::<Vec<_>>(),
            "seconds": clean_spin(spin_seconds),
            "spin": self.spin.as_ref().map(|spin| json!({
                "number": spin.number,
                "names": spin.names,
                "target": spin.target,
                "ago": (now - spin.at).max(0),
                "out": spin.out,
                "left": spin.left,
                "winner": spin.winner.as_ref().map(|winner| winner.name.clone()),
            })),
            "winner": self.winners.last().map(|winner| winner.entry.name.clone()),
        })
    }

    /// Close entries. Winners can still be drawn afterwards.
    pub fn end(&mut self, now: i64) {
        if self.ended.is_none() {
            self.ended = Some(now);
        }
    }

    /// "Type !join to enter. Ends in 2 minutes." with Twitch's line when it takes Twitch
    /// entries. `me` is the streamer's name, or empty.
    pub fn announcement(keyword: &str, minutes: u32, twitch: bool, me: &str) -> String {
        let keyword = clean_keyword(keyword);
        let mut words = match minutes {
            0 => format!("Type {keyword} to enter."),
            1 => format!("Type {keyword} to enter. Ends in 1 minute."),
            n => format!("Type {keyword} to enter. Ends in {n} minutes."),
        };
        if twitch {
            let by = if me.trim().is_empty() {
                "me".to_string()
            } else {
                me.trim().to_string()
            };
            words.push_str(&format!(
                " This is a promotion by {by}. Twitch does not sponsor or endorse this promotion and is not responsible for it."
            ));
        }
        words
    }

    pub fn to_json(&self) -> Value {
        json!({
            "started": self.started,
            "keyword": self.keyword,
            "ends": self.ends,
            "platforms": self.platforms,
            "entries": self.entries.iter().map(Entry::to_json).collect::<Vec<_>>(),
            "winners": self.winners.iter().map(|winner| json!({
                "name": winner.entry.name,
                "platform": winner.entry.platform,
                "drawn": winner.drawn,
                "answers": winner.answers.iter().map(|(after, text)| json!([after, text])).collect::<Vec<_>>(),
            })).collect::<Vec<_>>(),
            "ended": self.ended,
            "out": self.out.iter().map(Entry::to_json).collect::<Vec<_>>(),
        })
    }

    pub fn from_json(value: &Value) -> Option<Giveaway> {
        let started = value["started"].as_i64()?;
        let entries = value["entries"]
            .as_array()?
            .iter()
            .take(MAX_ENTRIES)
            .filter_map(Entry::from_json)
            .collect();
        let winners = value["winners"]
            .as_array()
            .map(|winners| {
                winners
                    .iter()
                    .filter_map(|winner| {
                        Some(Winner {
                            entry: Entry::from_json(winner)?,
                            drawn: winner["drawn"].as_i64()?,
                            answers: winner["answers"]
                                .as_array()
                                .map(|answers| {
                                    answers
                                        .iter()
                                        .take(ANSWERS)
                                        .filter_map(|answer| {
                                            Some((
                                                answer[0].as_i64()?,
                                                answer[1].as_str()?.chars().take(500).collect(),
                                            ))
                                        })
                                        .collect()
                                })
                                .unwrap_or_default(),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        Some(Giveaway {
            started,
            keyword: clean_keyword(value["keyword"].as_str().unwrap_or_default()),
            ends: value["ends"].as_i64(),
            platforms: value["platforms"]
                .as_array()
                .map(|sites| {
                    sites
                        .iter()
                        .filter_map(|site| platform(site.as_str()?))
                        .collect()
                })
                .unwrap_or_default(),
            entries,
            winners,
            ended: value["ended"].as_i64(),
            out: value["out"]
                .as_array()
                .map(|out| {
                    out.iter()
                        .take(MAX_ENTRIES)
                        .filter_map(Entry::from_json)
                        .collect()
                })
                .unwrap_or_default(),
            spin: None,
        })
    }

    /// What phones see: the count, time left, the latest winner. No names but the winner's.
    pub fn phone_json(&self, never: &[String], mode: &str, now: i64) -> Value {
        let can = if clean_mode(mode) == "last" {
            self.still_in(never).count() > 0
        } else {
            self.drawable(never).next().is_some()
        };
        json!({
            "open": self.open(),
            "taking": self.taking(now),
            "keyword": self.keyword,
            "count": self.entries.len(),
            "left": self.left(now),
            "winner": self.winners.last().map(|winner| json!({
                "name": winner.entry.name,
                "platform": winner.entry.platform,
            })),
            "canDraw": can,
        })
    }
}

/// The names round the wheel: everyone in the pool when they fit, else the one it lands
/// on and others picked by `shuffle`; then put in an order by `shuffle`.
fn wheel_of(pool: &[Entry], landed: &Entry, shuffle: u64) -> (Vec<String>, usize) {
    let mut seed = shuffle | 1;
    let mut next = move || {
        // xorshift: only places names, never picks who wins
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let mut others: Vec<&Entry> = pool
        .iter()
        .filter(|entry| !entry.same(&landed.name, &landed.platform))
        .collect();
    for i in (1..others.len()).rev() {
        let j = (next() % (i as u64 + 1)) as usize;
        others.swap(i, j);
    }
    others.truncate(WHEEL_MAX - 1);
    let mut names: Vec<String> = others.iter().map(|entry| entry.name.clone()).collect();
    let at = (next() % (names.len() as u64 + 1)) as usize;
    names.insert(at, landed.name.clone());
    (names, at)
}

/// An even pick of 0..len from a random number: the remainder's bias is dropped by
/// using only the numbers below the largest multiple of `len`.
pub(crate) fn pick(random: u64, len: usize) -> usize {
    let len = len as u64;
    let zone = u64::MAX - (u64::MAX % len);
    let mut value = random;
    // A number in the biased top is folded down by mixing; with 64 bits it almost never is
    while value >= zone {
        value = value
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
    }
    (value % len) as usize
}

fn file(folder: &std::path::Path, started: i64) -> std::path::PathBuf {
    folder.join(format!("{started}.json"))
}

/// Keep a giveaway on this PC, replacing the one with the same start.
pub fn save(folder: &std::path::Path, giveaway: &Giveaway) -> std::io::Result<()> {
    std::fs::create_dir_all(folder)?;
    let bytes = serde_json::to_vec_pretty(&giveaway.to_json()).map_err(std::io::Error::other)?;
    crate::store::write_whole_file(&file(folder, giveaway.started), &bytes)
}

/// Every kept giveaway, newest first; only the newest [`KEEP`] are kept.
pub fn load_all(folder: &std::path::Path) -> Vec<Giveaway> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut kept: Vec<Giveaway> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().and_then(|e| e.to_str()) == Some("json"))
        .filter_map(|path| std::fs::read(path).ok())
        .filter_map(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        .filter_map(|value| Giveaway::from_json(&value))
        .collect();
    kept.sort_by_key(|giveaway| std::cmp::Reverse(giveaway.started));
    for old in kept.drain(KEEP.min(kept.len())..) {
        let _ = std::fs::remove_file(file(folder, old.started));
    }
    kept
}
