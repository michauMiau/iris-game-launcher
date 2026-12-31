#[cfg(not(target_os = "windows"))]
mod proton_tests {
    /// A fresh GE-Proton unpack is renamed to the stable proton-ge folder and
    /// old versioned folders are dropped, so no manual cleanup or per-game
    /// re-pick is needed when a new release lands.
    #[test]
    fn stabilize_proton_folder() {
        let dir = std::env::temp_dir().join("iris-proton-test");
        let old = dir.join("proton").join("GE-Proton10-33");
        let new = dir.join("proton").join("GE-Proton10-34");
        std::fs::create_dir_all(&old).unwrap();
        std::fs::create_dir_all(&new).unwrap();
        std::fs::write(old.join("proton.exe"), "old").unwrap();
        std::fs::write(new.join("proton.exe"), "new").unwrap();
        let msg = crate::proton::stabilize(&dir.join("proton"));
        let stable = dir.join("proton").join("proton-ge");
        assert!(stable.is_dir());
        assert_eq!(std::fs::read_to_string(stable.join("proton.exe")).unwrap(), "new");
        assert!(!old.exists());
        assert!(!new.exists());
        assert!(msg.contains("proton-ge"));
        std::fs::remove_dir_all(&dir).ok();
    }

    /// Selection only returns explicitly picked folder kinds; unrelated
    /// folders are never offered for removal.
    #[test]
    fn select_proton_targets_respects_dialog_choices() {
        let dir = std::env::temp_dir().join("iris-proton-select");
        for name in ["proton-ge", "GE-Proton10-33", "keep-me"] {
            std::fs::create_dir_all(dir.join(name)).unwrap();
        }
        let stable_only = crate::proton::select_proton_targets(&dir, true, false);
        assert_eq!(stable_only.len(), 1);
        assert_eq!(stable_only[0].file_name().unwrap(), "proton-ge");
        let versioned_only = crate::proton::select_proton_targets(&dir, false, true);
        assert_eq!(versioned_only.len(), 1);
        assert_eq!(versioned_only[0].file_name().unwrap(), "GE-Proton10-33");
        let none = crate::proton::select_proton_targets(&dir, false, false);
        assert!(none.is_empty());
        std::fs::remove_dir_all(&dir).ok();
    }

    /// A stored per-game Proton path that no longer exists falls back to the
    /// stable proton-ge sibling instead of forcing a manual re-pick.
    #[test]
    fn resolve_proton_path_fallback() {
        let dir = std::env::temp_dir().join("iris-proton-resolve");
        let stable = dir.join("proton-ge");
        std::fs::create_dir_all(&stable).unwrap();
        let stored = dir.join("GE-Proton10-33");
        assert!(!stored.exists());
        assert_eq!(crate::resolve_proton_path(&stored.to_string_lossy()), stable);
        // Existing paths are returned untouched.
        assert_eq!(crate::resolve_proton_path(&stable.to_string_lossy()), stable);
        let missing = dir.join("no-such-parent").join("GE-Proton1");
        assert_eq!(crate::resolve_proton_path(&missing.to_string_lossy()), missing);
        std::fs::remove_dir_all(&dir).ok();
    }
}
