use std::path::PathBuf;

/// Zip writer round-trip: two synthetic log files end up as two entries with
/// their exact contents, so a quick-logs zip is verifiable without a dialog.
#[test]
fn quick_logs_zip_roundtrip() {
    let dir = std::env::temp_dir().join("iris-logs-test");
    std::fs::create_dir_all(&dir).unwrap();
    let a = dir.join("a.log");
    let b = dir.join("b.log");
    std::fs::write(&a, "iris launcher log line").unwrap();
    std::fs::write(&b, "shim trace line").unwrap();
    let files: Vec<(String, PathBuf)> = vec![
        ("iris-launcher.log".into(), a.clone()),
        ("game/iris-shim-trace.log".into(), b.clone()),
    ];
    let zip_path = dir.join("quick.zip");
    crate::logs::write_zip_to(&zip_path, &files).unwrap();
    let file = std::fs::File::open(&zip_path).unwrap();
    let mut zip = zip::ZipArchive::new(file).unwrap();
    let mut names: Vec<String> = Vec::new();
    let mut contents: Vec<String> = Vec::new();
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).unwrap();
        names.push(entry.name().unwrap().into_owned());
        let mut s = String::new();
        std::io::Read::read_to_string(&mut entry, &mut s).unwrap();
        contents.push(s);
    }
    assert_eq!(names, vec!["iris-launcher.log", "game/iris-shim-trace.log"]);
    assert_eq!(contents, vec!["iris launcher log line", "shim trace line"]);
    std::fs::remove_dir_all(&dir).ok();
}

/// Bounded recursive search finds Player.log under a deep AppData tree and
/// ignores unrelated files.
#[test]
fn find_named_player_log() {
    let dir = std::env::temp_dir().join("iris-find-test");
    let deep = dir.join("users").join("user").join("AppData").join("LocalLow").join("Unity").join("Player");
    std::fs::create_dir_all(&deep).unwrap();
    std::fs::write(deep.join("Player.log"), "unity player log").unwrap();
    std::fs::write(dir.join("users").join("other.txt"), "x").unwrap();
    let mut found = Vec::new();
    crate::logs::find_named(&dir.join("users"), 8, "Player.log", &mut found);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].file_name().unwrap(), "Player.log");
    std::fs::remove_dir_all(&dir).ok();
}
