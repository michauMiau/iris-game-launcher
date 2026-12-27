use crate::quirks;

#[test]
fn recommended_flags_for_bonelab() {
    assert_eq!(quirks::recommended_flags("BONELAB"), (true, true, false));
    assert_eq!(quirks::recommended_flags("Bonelab VR"), (true, true, false));
}

#[test]
fn recommended_flags_for_boneworks() {
    assert_eq!(quirks::recommended_flags("Boneworks"), (false, false, true));
}

#[test]
fn recommended_flags_off_for_other_games() {
    assert_eq!(
        quirks::recommended_flags("Lone Echo"),
        (false, false, false)
    );
    assert_eq!(quirks::recommended_flags(""), (false, false, false));
}

#[test]
fn patch_unityplayer_patches_and_backs_up() {
    let dir = std::env::temp_dir().join("quirks-patch-test");
    std::fs::create_dir_all(&dir).unwrap();
    let target = dir.join("UnityPlayer.dll");
    let mut bytes = vec![0u8; 0x4D2300];
    bytes[0x4D22FE] = 0x75;
    bytes[0x4D22FF] = 0x54;
    std::fs::write(&target, &bytes).unwrap();
    assert!(crate::patch_unityplayer_step(&dir, false).is_some());
    let patched = std::fs::read(&target).unwrap();
    assert_eq!(patched[0x4D22FE], 0xeb);
    assert_eq!(patched[0x4D22FF], 0x54);
    assert!(dir.join("UnityPlayer.dll.orig").is_file());
    // Second call: already patched, no rewrite needed.
    assert!(crate::patch_unityplayer_step(&dir, false).is_some());
}

#[test]
fn patch_unityplayer_refuses_bad_checksum_without_force() {
    let dir = std::env::temp_dir().join("quirks-patch-bad");
    std::fs::create_dir_all(&dir).unwrap();
    let target = dir.join("UnityPlayer.dll");
    let mut bytes = vec![0u8; 0x4D2300];
    bytes[0x4D22FE] = 0x90;
    bytes[0x4D22FF] = 0x90;
    std::fs::write(&target, &bytes).unwrap();
    assert!(crate::patch_unityplayer_step(&dir, false).is_none());
    let unchanged = std::fs::read(&target).unwrap();
    assert_eq!(unchanged[0x4D22FE], 0x90);
    // Force patches anyway, still backing up first.
    assert!(crate::patch_unityplayer_step(&dir, true).is_some());
    let patched = std::fs::read(&target).unwrap();
    assert_eq!(patched[0x4D22FE], 0xeb);
    assert!(dir.join("UnityPlayer.dll.orig").is_file());
}
