// Per-game quirks: small launch-time overrides for games whose runtime
// behaves differently from the generic path (like Proton's quirks).
// Off by default; each quirk is opt-in per game.

/// Fusion's SteamVR networking layer initialises Steamworks under
/// SteamVR's app id (250820), not the game's own id
/// (LabFusion SteamVRNetworkLayer).
#[allow(dead_code)]
pub const FUSION_STEAM_APP_ID: &str = "250820";

/// The SteamAppId a Proton launch should carry: the store id when
/// numeric, a synthetic id otherwise, and SteamVR's id when the
/// fusion quirk is on.
#[allow(dead_code)]
pub fn steam_app_id_for(name: &str, app_id: &str, fusion_quirk: bool) -> String {
    if fusion_quirk {
        return FUSION_STEAM_APP_ID.to_string();
    }
    let digits: String = app_id.chars().filter(|c| c.is_ascii_digit()).collect();
    if !digits.is_empty() {
        return digits;
    }
    let mut h: u64 = 0xcbf29ce4842223b6;
    for b in name.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    (h % 9_000_000_000 + 1_000_000_000).to_string()
}

/// Recommended quirks for a newly added game, by name: BONELAB wants
/// Fusion networking and MelonLoader; Boneworks wants the UnityPlayer
/// patch. Off for everything else. The quirks menu lets the user
/// change any of them afterwards.
pub fn recommended_flags(name: &str) -> (bool, bool, bool) {
    let n = name.to_ascii_lowercase();
    (
        n.contains("bonelab"),
        n.contains("bonelab"),
        n.contains("boneworks"),
    )
}
