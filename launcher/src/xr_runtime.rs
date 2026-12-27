/// XR runtime presets: which OpenXR runtime manifest the loader should use.
///
/// SteamVR keeps the existing bridge (PROTON_VR_RUNTIME + steamxr manifest).
/// WiVRn and Monado are plain OpenXR runtimes: one `XR_RUNTIME_JSON` env var
/// pointing at their manifest is all the loader needs. Custom is a user-given
/// manifest path. Presets are plain ids; display names live here because
/// they are product names, not sentences.
pub const STEAMVR: &str = "steamvr";
pub const WIVRN: &str = "wivrn";
pub const MONADO: &str = "monado";
pub const CUSTOM: &str = "custom";
/// No override at all: the loader picks whatever the system default is
/// (active_runtime.json / Proton's built-in default).
pub const SYSTEM: &str = "system";

pub fn presets() -> Vec<(&'static str, &'static str)> {
    vec![
        (STEAMVR, "SteamVR"),
        (WIVRN, "WiVRn"),
        (MONADO, "Monado"),
        (CUSTOM, "Custom"),
        (SYSTEM, "System default"),
    ]
}

/// Manifest for a preset, searching the usual install roots. Returns None
/// when nothing was found; the caller then leaves the runtime unset.
pub fn manifest_for(preset: &str, custom: &str, home: &str) -> Option<std::path::PathBuf> {
    match preset {
        CUSTOM => {
            let p = std::path::PathBuf::from(custom.trim());
            p.is_file().then_some(p)
        }
        WIVRN => find_manifest(home, "openxr_wivrn"),
        MONADO => find_manifest(home, "openxr_monado"),
        _ => None,
    }
}

fn find_manifest(home: &str, name_prefix: &str) -> Option<std::path::PathBuf> {
    let roots = [
        std::path::PathBuf::from(home).join(".local/share/flatpak"),
        std::path::PathBuf::from("/var/lib/flatpak"),
        std::path::PathBuf::from(home).join(".local/share/openxr"),
        std::path::PathBuf::from("/usr/share/openxr"),
    ];
    for root in roots {
        if let Some(found) = walk(&root, name_prefix, 5) {
            return Some(found);
        }
    }
    None
}

fn walk(dir: &std::path::Path, name_prefix: &str, depth: usize) -> Option<std::path::PathBuf> {
    if depth == 0 {
        return None;
    }
    for entry in std::fs::read_dir(dir).ok()?.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if let Some(found) = walk(&path, name_prefix, depth - 1) {
                return Some(found);
            }
        } else if path.extension().map(|x| x == "json").unwrap_or(false)
            && path
                .file_name()
                .map(|n| n.to_string_lossy().starts_with(name_prefix))
                .unwrap_or(false)
            && std::fs::read_to_string(&path)
                .map(|t| t.contains("library_path"))
                .unwrap_or(false)
        {
            return Some(path);
        }
    }
    None
}

/// Point the launch command at a non-SteamVR runtime. Returns the log line
/// to print, None when the preset needs no override (SteamVR/empty) or no
/// manifest was found.
#[cfg_attr(target_os = "windows", allow(dead_code))]
pub fn apply(
    cmd: &mut std::process::Command,
    preset: &str,
    custom: &str,
    home: &str,
) -> Option<String> {
    let manifest = manifest_for(preset, custom, home)?;
    cmd.env("XR_RUNTIME_JSON", &manifest);
    Some(format!(
        "OpenXR runtime preset {preset} pointed at {}",
        manifest.display()
    ))
}
