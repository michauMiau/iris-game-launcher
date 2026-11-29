# Game compatibility

Games that use OpenXR (like Bonelab) talk to SteamVR directly and work out of the box.
Games that use the older OVR plugin (like Boneworks) need the vendor runtime, which
the launcher replaces with its own translator — those are the tricky ones.

## Known working (verified)

| Title | Notes |
|---|---|
| **Bonelab** (Unity OpenXR) | Works, requires HandsStuck mod, only the Steam version got the patch, Fusion broken, use FusionHelper or a different networking layer |

## Experimental

| Title | State |
|---|---|
| **Boneworks** | On Windows it launches with a VR session through the vendored ReviveXR layer; SteamVR registers the game as an OpenXR scene. Long-session stability and hand tracking are unverified. Linux test pending. |
