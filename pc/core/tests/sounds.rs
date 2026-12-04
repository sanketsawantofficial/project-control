//! The sound board: the library on disk (the current app's format) and playing into the
//! stand-in OBS.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use deck_core::sounds::{bring_over, clean_volume, play_in_obs, source_name, stop_in_obs, Library};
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
        serde_json::json!([{"id": horn.id, "name": "Horn"}]),
        "phones never see a file"
    );

    let mut library = again;
    library.remove(&horn.id).unwrap();
    assert!(Library::open(&dir).sounds.is_empty());
    assert!(!dir.join(&horn.file).exists());
}

#[test]
fn only_sound_files_of_a_sane_size() {
    let mut library = Library::open(&folder());
    assert!(library.add("x", "virus.exe", b"MZ").is_err());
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
    play_in_obs(&obs, &path, 0.5, false).await.unwrap();
    play_in_obs(&obs, &PathBuf::from("/sounds/clap.mp3"), 1.0, false)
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

#[test]
fn the_current_apps_sounds_come_over_once_and_stay_where_they_were() {
    let (old, new) = (folder(), folder());
    let mut current = Library::open(&old);
    let clap = current.add("Clap", "clap.wav", b"RIFF").unwrap();
    assert_eq!(bring_over(&old, &new), 1);
    assert_eq!(Library::open(&new).get(&clap.id).unwrap().name, "Clap");
    assert!(
        old.join(&clap.file).exists(),
        "the current app's file stays"
    );
    current.add("Horn", "horn.wav", b"RIFF").unwrap();
    assert_eq!(bring_over(&old, &new), 0, "only once");
}

#[tokio::test]
async fn test_mode_plays_to_the_streamer_only_and_off_puts_viewers_back() {
    let fake = FakeObs::start().await.unwrap();
    let obs = Client::connect(&fake.url(), None, Events::ALL)
        .await
        .unwrap();
    let path = PathBuf::from("/sounds/horn.mp3");
    play_in_obs(&obs, &path, 1.0, true).await.unwrap();
    assert_eq!(
        fake.world()
            .monitor_types
            .get(&source_name())
            .map(String::as_str),
        Some("OBS_MONITORING_TYPE_MONITOR_ONLY"),
        "Test mode: headphones only, never the stream"
    );
    play_in_obs(&obs, &path, 1.0, false).await.unwrap();
    assert_eq!(
        fake.world()
            .monitor_types
            .get(&source_name())
            .map(String::as_str),
        Some("OBS_MONITORING_TYPE_MONITOR_AND_OUTPUT"),
        "off again: viewers hear the next sound"
    );
}
