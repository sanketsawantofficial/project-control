//! The sound board: the library on disk (the current app's format) and playing into the
//! stand-in OBS.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use deck_core::sounds::{clean_volume, play_in_obs, source_name, stop_in_obs, Library};
use deck_obs::{Client, Events, FakeObs};

fn folder() -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "deck-sounds-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn a_broken_list_is_moved_aside_and_never_written_over() {
    let dir = folder();
    let mut library = Library::open(&dir);
    library.add("Horn", "horn.mp3", b"ID3").unwrap();
    // Half a file, as a power cut or a bad copy can leave it
    std::fs::write(dir.join("sounds.json"), "{\"sounds\": [{\"id\": ").unwrap();
    let mut fresh = Library::open(&dir);
    assert_eq!(fresh.info(), serde_json::json!([]));
    let aside: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| n.starts_with("sounds.broken-"))
        .collect();
    assert_eq!(aside.len(), 1, "{aside:?}");
    let kept = std::fs::read_to_string(dir.join(&aside[0])).unwrap();
    assert!(kept.starts_with("{\"sounds\""), "{kept}");
    // Adding a sound now starts a new list and leaves the old one as it was
    fresh.add("Bell", "bell.mp3", b"ID3").unwrap();
    assert_eq!(std::fs::read_to_string(dir.join(&aside[0])).unwrap(), kept);
}

#[test]
fn sounds_are_added_changed_kept_and_removed() {
    let dir = folder();
    let mut library = Library::open(&dir);
    let horn = library
        .add("  Air   horn ", "horn.MP3", b"ID3 fake")
        .unwrap();
    assert_eq!(horn.name, "Air horn");
    assert!(horn.file.ends_with(".mp3"));
    library.set_volume(&horn.id, 52.0).unwrap();
    library.set_master(81.0).unwrap();
    library.rename(&horn.id, "Horn").unwrap();

    let again = Library::open(&dir);
    let kept = again.get(&horn.id).unwrap();
    assert_eq!(
        (kept.name.as_str(), kept.volume, again.master),
        ("Horn", 50, 80)
    );
    assert!((again.loudness(kept) - 0.4).abs() < 1e-9);
    assert_eq!(
        again.info(),
        serde_json::json!([{"id": horn.id, "name": "Horn", "group": ""}]),
        "phones never see a file"
    );

    let mut library = again;
    library.remove(&horn.id).unwrap();
    assert!(Library::open(&dir).sounds.is_empty());
    assert!(!dir.join(&horn.file).exists());
}

#[test]
fn a_sound_moves_to_a_new_place_and_stays_there() {
    // Plan 7.1: drag a pad, or up and down in the list
    let dir = folder();
    let mut library = Library::open(&dir);
    let ids: Vec<String> = ["Horn", "Drum", "Bell"]
        .iter()
        .map(|name| library.add(name, "a.mp3", b"ID3 fake").unwrap().id)
        .collect();
    library.move_to(&ids[0], 2).unwrap();
    let names = |l: &Library| l.sounds.iter().map(|s| s.name.clone()).collect::<Vec<_>>();
    assert_eq!(
        names(&Library::open(&dir)),
        ["Drum", "Bell", "Horn"],
        "kept on disk"
    );
    library.move_to(&ids[0], 9).unwrap();
    assert_eq!(
        names(&library),
        ["Drum", "Bell", "Horn"],
        "past the end moves nothing"
    );
    assert!(library.move_to("gone", 0).is_err());
}

#[test]
fn only_sound_files_of_a_sane_size() {
    let mut library = Library::open(&folder());
    assert!(library.add("x", "virus.exe", b"MZ").is_err());
    // Said by name (final design, Sounds: nothing added yet)
    assert_eq!(
        library.add("", "Intro.aac", b"x").unwrap_err(),
        "Can't play Intro.aac: sounds can be MP3, WAV, OGG, M4A or FLAC files"
    );
    assert!(library.add("x", "empty.wav", b"").is_err());
    assert!(library.add("", "Drum roll.wav", b"RIFF").unwrap().name == "Drum roll");
    assert_eq!(clean_volume(f64::NAN), None);
    assert_eq!(clean_volume(130.0), Some(100));
}

#[test]
fn the_current_apps_list_is_read_and_a_planted_path_stays_in_the_folder() {
    let dir = folder();
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a.mp3"), b"x").unwrap();
    std::fs::write(
        dir.join("sounds.json"),
        r#"{"version":1,"master":70,"sounds":[
            {"id":"a1","name":"Clap","file":"a.mp3","volume":90},
            {"id":"b2","name":"Gone","file":"missing.mp3"},
            {"id":"c3","name":"Escape","file":"../../secret.mp3"}]}"#,
    )
    .unwrap();
    let library = Library::open(&dir);
    assert_eq!(library.master, 70);
    let ids: Vec<&str> = library.sounds.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(
        ids,
        ["a1"],
        "a missing file and a path out of the folder are left out"
    );
}

#[tokio::test]
async fn a_sound_plays_into_obs_through_one_source() {
    let fake = FakeObs::start().await.unwrap();
    let obs = Client::connect(&fake.url(), None, Events::ALL)
        .await
        .unwrap();
    let path = PathBuf::from("/sounds/horn.mp3");
    play_in_obs(&obs, &path, 0.5, false, &source_name(), 0)
        .await
        .unwrap();
    play_in_obs(
        &obs,
        &PathBuf::from("/sounds/clap.mp3"),
        1.0,
        false,
        &source_name(),
        0,
    )
    .await
    .unwrap();
    stop_in_obs(&obs).await.unwrap();
    let world = fake.world();
    let made = world
        .inputs
        .iter()
        .filter(|(name, _)| *name == source_name())
        .count();
    assert_eq!(made, 1, "one media source, made once");
    let actions: Vec<(String, String)> = world
        .media_actions
        .iter()
        .map(|(_, file, action)| {
            (
                file.clone(),
                action.rsplit('_').next().unwrap_or_default().to_string(),
            )
        })
        .collect();
    assert_eq!(
        actions,
        [
            ("/sounds/horn.mp3".to_string(), "RESTART".to_string()),
            ("/sounds/clap.mp3".to_string(), "RESTART".to_string()),
            ("/sounds/clap.mp3".to_string(), "STOP".to_string()),
        ]
    );
}

#[tokio::test]
async fn test_mode_plays_to_the_streamer_only_and_off_puts_viewers_back() {
    let fake = FakeObs::start().await.unwrap();
    let obs = Client::connect(&fake.url(), None, Events::ALL)
        .await
        .unwrap();
    let path = PathBuf::from("/sounds/horn.mp3");
    play_in_obs(&obs, &path, 1.0, true, &source_name(), 0)
        .await
        .unwrap();
    assert_eq!(
        fake.world()
            .monitor_types
            .get(&source_name())
            .map(String::as_str),
        Some("OBS_MONITORING_TYPE_MONITOR_ONLY"),
        "Test mode: headphones only, never the stream"
    );
    play_in_obs(&obs, &path, 1.0, false, &source_name(), 0)
        .await
        .unwrap();
    assert_eq!(
        fake.world()
            .monitor_types
            .get(&source_name())
            .map(String::as_str),
        Some("OBS_MONITORING_TYPE_MONITOR_AND_OUTPUT"),
        "off again: viewers hear the next sound"
    );
}

#[test]
fn groups_hiding_trim_and_play_both_are_kept() {
    let dir = folder();
    let mut library = Library::open(&dir);
    let horn = library.add("Horn", "horn.mp3", b"ID3").unwrap();
    let song = library.add("Song", "song.mp3", b"ID3").unwrap();
    let clap = library.add("Clap", "clap.mp3", b"ID3").unwrap();
    library.set_group(&horn.id, "  Memes  ").unwrap();
    library.set_group(&song.id, "Music").unwrap();
    library.set_group(&clap.id, "Memes").unwrap();
    library.set_hidden(&clap.id, true).unwrap();
    library.set_trim(&song.id, 1_234, Some(5_678)).unwrap();
    assert!(
        library.set_trim(&song.id, 3_000, Some(3_000)).is_err(),
        "the end comes after the start"
    );
    library.set_both(true).unwrap();
    library.set_pads(false).unwrap();
    library.set_fade(&song.id, true).unwrap();
    library.set_duck(true).unwrap();

    let again = Library::open(&dir);
    assert_eq!(again.groups(), ["Memes", "Music"]);
    let kept = again.get(&song.id).unwrap();
    assert_eq!(
        (kept.start_ms, kept.end_ms),
        (1_200, Some(5_600)),
        "steps of 0.1 s"
    );
    assert_eq!(kept.plays_for_ms(), Some(4_400));
    assert!(again.both && !again.pads && again.duck);
    assert!(kept.fade && !again.get(&horn.id).unwrap().fade);
    let shown: Vec<String> = again
        .info()
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["name"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(
        shown,
        ["Horn", "Song"],
        "a hidden sound stays off the phones"
    );
    assert_eq!(again.info()[0]["group"], "Memes");
}

#[tokio::test]
async fn a_trimmed_sound_jumps_past_its_start() {
    let fake = FakeObs::start().await.unwrap();
    let obs = Client::connect(&fake.url(), None, Events::ALL)
        .await
        .unwrap();
    play_in_obs(
        &obs,
        &PathBuf::from("/sounds/song.mp3"),
        1.0,
        false,
        &source_name(),
        1_500,
    )
    .await
    .unwrap();
    let last = fake.world().media_actions.last().cloned().unwrap();
    assert_eq!(last.2, "CURSOR 1500");
}

#[test]
fn removed_sounds_come_back_in_their_places_until_the_moment_has_passed() {
    let dir = folder();
    let mut library = Library::open(&dir);
    let ids: Vec<String> = ["Horn", "Drum", "Bell"]
        .iter()
        .map(|name| library.add(name, "a.mp3", b"ID3 fake").unwrap().id)
        .collect();
    let names = |l: &Library| l.sounds.iter().map(|s| s.name.clone()).collect::<Vec<_>>();
    let taken = library.take(&[ids[0].clone(), ids[2].clone()]).unwrap();
    assert_eq!(names(&library), ["Drum"]);
    library.put_back(taken).unwrap();
    assert_eq!(names(&library), ["Horn", "Drum", "Bell"]);
    // Kept on disk with their files, so the same keys play them again
    let mut again = Library::open(&dir);
    assert_eq!(names(&again), ["Horn", "Drum", "Bell"]);
    assert_eq!(again.sounds[0].id, ids[0]);
    // The moment gone, so are the files, and nothing comes back
    let taken = again.take(&[ids[1].clone()]).unwrap();
    again.clear_taken();
    assert!(again.put_back(taken).is_err());
    assert_eq!(names(&Library::open(&dir)), ["Horn", "Bell"]);
    assert!(again.take(&["gone".into()]).is_err());
}

/// A name that had to be cut says so, at a word.
#[test]
fn a_long_file_name_ends_in_dots() {
    let mut library = Library::open(&folder());
    let mut named = |file: &str| library.add("", file, b"ID3").unwrap().name;
    assert_eq!(named("horn.mp3"), "horn");
    assert_eq!(
        named("Crowd cheering in a big stadium at night.mp3"),
        "Crowd cheering in a big…"
    );
    assert_eq!(
        named("abcdefghijklmnopqrstuvwxyzabcdefgh.mp3"),
        "abcdefghijklmnopqrstuvwxyzabc…"
    );
}

/// Told apart by what's inside, not by the name.
#[test]
fn a_broken_file_is_not_a_sound() {
    use deck_core::sounds::is_sound;
    let dir = folder();
    std::fs::create_dir_all(&dir).unwrap();
    let file = |name: &str, data: &[u8]| {
        let path = dir.join(name);
        std::fs::write(&path, data).unwrap();
        path
    };
    // MPEG 1 layer 3, 128 kbps, 44.1 kHz: frames of 417 bytes
    let mut frame = vec![0u8; 417];
    frame[..4].copy_from_slice(&[0xFF, 0xFB, 0x90, 0x00]);
    let mp3 = [frame.clone(), frame.clone(), frame].concat();
    assert!(is_sound(&file("good.mp3", &mp3)));
    // The same behind a tag with a picture larger than what is read at once
    let size = 300_000usize;
    let mut tagged = b"ID3\x04\0\0".to_vec();
    tagged.extend([21, 14, 7, 0].map(|shift| (size >> shift & 0x7F) as u8));
    tagged.extend(vec![0u8; size]);
    tagged.extend(&mp3);
    assert!(is_sound(&file("tagged.mp3", &tagged)));
    assert!(is_sound(&file("good.wav", b"RIFF\0\0\0\0WAVEfmt data")));
    assert!(is_sound(&file("good.ogg", b"OggS\0")));
    assert!(is_sound(&file("good.flac", b"fLaC\0")));
    assert!(is_sound(&file("good.m4a", b"\0\0\0\x20ftypM4A ")));
    assert!(!is_sound(&file(
        "page.mp3",
        b"<!doctype html><title>404</title>"
    )));
    assert!(!is_sound(&file("empty.wav", b"")));
    assert!(!is_sound(&file("noise.mp3", &[0xFF; 4000])));
    assert!(!is_sound(&dir.join("missing.mp3")));
    let _ = std::fs::remove_dir_all(&dir);
}
