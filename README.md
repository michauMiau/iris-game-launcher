<div align="center">
  <img src="assets/iris-logo.png" alt="Iris Game Launcher logo" width="170">
  <h1>Iris Game Launcher</h1>
  <h5>20 MiB file, 20 MiB VRAM, 90 MiB RAM, for the whole app.</h5>
</div>

<div align="center">
A lightweight replacement for the Meta Quest Link App.
  
Play all your bought games on Linux and Windows.

<h5>Use your system resources for your games, not the launcher.</h5>
</div>

<div align="center">
  <img src="assets/screenshot.png" alt="Iris Game Launcher Screenshot with library games" width="760">
</div>

## Is this project SLOP?

While this project has been *vibecoded* (and I'm not proud of it), I still check it for bugs and regressions.
I tested it myself and mostly trust the result.

This project was made entirely with local, open-weight models on my own hardware.
No Claude or ChatGPT here.


## Install

- Linux: grab the AppImage from the [releases](https://github.com/michauMiau/iris-game-launcher/releases) page, `chmod +x IrisLauncher-x86_64.AppImage`, run it. Needs FUSE (or `--appimage-extract-and-run` if you don't have FUSE).
- Windows: grab `IrisLauncher-win-x86_64.exe` from the [releases](https://github.com/michauMiau/iris-game-launcher/releases) page and run it.

## Command line

`iris-launcher --help` lists the options; the full list with notes lives in
[docs/cli.md](docs/cli.md). Headless ones include `--launch <game>`, `rescan`,
`--download <id>`, `--reset-prefix` and the login handlers.

## Game Compatibility

| Game    | Status |
| :--------: | ------- |
| BONELAB  | ✅ Achievements from the store work. Leaderboards not implemented. Fusion (Steamworks) initialises under SteamVR's app id (250820); enable the per-game "Fusion networking" quirk in the game menu and start Steam before launching |
| BONEWORKS | ⚠️ Launches with a VR session on Windows via the vendored ReviveXR layer; Linux test pending. The headset view now appears on SteamVR, but hand tracking and long-session stability are unverified. |
| [See More](docs/game-compatibility.md) |

## License

GPL-3.0. The OpenXR translation layer (Revive derivative) is MIT.
