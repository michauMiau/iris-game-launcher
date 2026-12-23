# Game compatibility

Games that use OpenXR (like Bonelab) talk to SteamVR directly and work out of the box.
Games that use the older OVR plugin (like Boneworks) need the vendor runtime, which
the launcher replaces with its own translator. Those are the tricky ones.

## Known working (verified)

| Title | Notes |
|---|---|
| **Bonelab** (Unity OpenXR) | Works, requires HandsStuck mod, only the Steam version got the patch. Fusion (Steamworks networking) initialises under SteamVR's app id (250820), not the game's own id — enable the per-game "Fusion networking" quirk in the game menu and start Steam before launching for multiplayer |

## Experimental

| Title | State |
|---|---|
| **Boneworks** | On Windows it launches with a VR session through the vendored ReviveXR layer; SteamVR registers the game as an OpenXR scene. Long-session stability and hand tracking are unverified. Linux test pending. |
