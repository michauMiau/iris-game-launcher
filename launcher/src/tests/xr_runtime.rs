use crate::xr_runtime;

#[test]
fn custom_preset_returns_existing_path_only() {
    let dir = std::env::temp_dir().join("xr-custom-test");
    std::fs::create_dir_all(&dir).unwrap();
    let manifest = dir.join("my-runtime.json");
    std::fs::write(&manifest, r#"{"library_path": "x"}"#).unwrap();
    assert_eq!(
        xr_runtime::manifest_for(xr_runtime::CUSTOM, manifest.to_str().unwrap(), ""),
        Some(manifest)
    );
    assert_eq!(
        xr_runtime::manifest_for(
            xr_runtime::CUSTOM,
            &dir.join("missing.json").to_string_lossy(),
            ""
        ),
        None
    );
}

#[test]
fn wivrn_manifest_is_found_under_flatpak_root() {
    let home = std::env::temp_dir().join("xr-wivrn-home");
    let root = home.join(".local/share/flatpak/app/org.vivrn.desktop/current/active");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(
        root.join("openxr_wivrn.json"),
        r#"{"library_path": "libwivrn.so"}"#,
    )
    .unwrap();
    assert_eq!(
        xr_runtime::manifest_for(xr_runtime::WIVRN, "", &home.to_string_lossy()),
        Some(root.join("openxr_wivrn.json"))
    );
}

#[test]
fn system_default_preset_needs_no_manifest() {
    assert_eq!(xr_runtime::manifest_for(xr_runtime::SYSTEM, "", ""), None);
    assert!(xr_runtime::presets().contains(&(xr_runtime::SYSTEM, "System default")));
}

#[test]
fn missing_preset_manifest_returns_none() {
    let home = std::env::temp_dir().join("xr-empty-home");
    std::fs::create_dir_all(&home).unwrap();
    assert_eq!(
        xr_runtime::manifest_for(xr_runtime::MONADO, "", &home.to_string_lossy()),
        None
    );
    assert_eq!(
        xr_runtime::manifest_for(xr_runtime::STEAMVR, "", &home.to_string_lossy()),
        None
    );
}
