//! What the files are called, and what each store keeps.

use std::fs;

use super::*;

fn temp_folder(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("benskin-store-{}-{name}", std::process::id()))
}

#[test]
fn the_files_of_the_players_keep_their_names() {
    // Players have these files. A new name would lose their choices without a word.
    let folder = Path::new("saved");
    for name in ["look", "quality", "settings", "controls", "savings", "yards", "map", "riders"] {
        let path = FileStore::in_folder(folder, name).path;
        assert_eq!(path, folder.join(format!("{name}.txt")));
    }
}

#[test]
fn a_file_keeps_the_text_between_two_starts_and_makes_its_folder() {
    let folder = temp_folder("two-starts");
    let _ = fs::remove_dir_all(&folder);
    let nested = folder.join("nested");
    let store = FileStore::in_folder(&nested, "quality");
    assert_eq!(store.load(), None);

    store.save("low").unwrap();
    store.save("high").unwrap();

    assert_eq!(FileStore::in_folder(&nested, "quality").load().as_deref(), Some("high"));
    assert_eq!(fs::read_to_string(nested.join("quality.txt")).unwrap(), "high");
    fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn the_memory_shares_what_it_saves() {
    let store = MemoryStore::default();
    let same = store.clone();
    assert_eq!(store.load(), None);
    store.save("0.75 true").unwrap();
    assert_eq!(same.load().as_deref(), Some("0.75 true"));
}
