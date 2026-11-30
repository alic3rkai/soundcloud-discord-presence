<div align="center">

<img src="assets/icon.svg" width="112" alt="">

# SoundCloud Discord Presence

**Show what you're listening to on SoundCloud on your Discord profile, like Spotify.**

[![Latest release](https://img.shields.io/github/v/release/syentio/soundcloud-discord-presence?color=ff5500&label=download)](https://github.com/syentio/soundcloud-discord-presence/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/syentio/soundcloud-discord-presence/total?color=ff5500)](https://github.com/syentio/soundcloud-discord-presence/releases)
[![License: MIT](https://img.shields.io/github/license/syentio/soundcloud-discord-presence?color=ff5500)](LICENSE)
![Windows](https://img.shields.io/badge/Windows-10%20%7C%2011-0078d4)
![Browsers](https://img.shields.io/badge/Chrome%20%7C%20Edge%20%7C%20Brave-supported-4285f4)

<!-- TODO: add a screenshot of the Discord card as assets/screenshot.png and show it here:
<img src="assets/screenshot.png" width="340" alt="Discord profile showing Listening to SoundCloud with cover art, title, artist and a progress bar">
-->
</div>

## Features

- **Listening to SoundCloud** status with cover art, title, artist and a live progress bar
- **Listen on SoundCloud** button so friends can open the track
- Clears itself when you pause, close the tab or quit the browser
- Starts by itself in the background: nothing to keep open
- Popup that shows the current track and whether everything is connected
- Tiny and private: nothing leaves your PC except to the Discord app

## Install

1. Download **`SoundCloudRPC.exe`** and **`extension.zip`** from the
   [latest release](https://github.com/syentio/soundcloud-discord-presence/releases/latest).
2. **Run `SoundCloudRPC.exe` once.** It installs itself (no admin needed). You can delete the
   download afterwards.
3. **Add the extension:** unzip `extension.zip`, open `chrome://extensions` (or `edge://extensions`),
   turn on **Developer mode**, click **Load unpacked** and pick the unzipped folder.
4. Open [soundcloud.com](https://soundcloud.com) and press play. 🎧

> [!NOTE]
> Windows SmartScreen may warn about the exe because it is not code-signed.
> Click **More info → Run anyway**, or [build it yourself](#build-from-source).

You need the **Discord desktop app** running on the same PC; the web version of Discord can't
show Rich Presence.

## Troubleshooting

Click the extension icon in your browser toolbar. The popup tells you what's wrong:

| Popup says | Fix |
| --- | --- |
| Helper app: **Not installed** | Run `SoundCloudRPC.exe` once. |
| Discord: **Discord desktop app is not running** | Start Discord, then play a track. |
| Nothing at all | Reload the soundcloud.com tab after installing the extension. |

Discord doesn't show you your own buttons; your friends see them.

## Uninstall

Remove the extension, then run in a terminal:

```powershell
.\SoundCloudRPC.exe --uninstall
```

## How it works

A browser extension can't talk to Discord directly, so there are two small parts:

```
soundcloud.com ──▶ extension ──(native messaging)──▶ SoundCloudRPC.exe ──(IPC pipe)──▶ Discord
```

- **[`extension/`](extension)** reads the SoundCloud player bar once a second and sends it to the
  helper through [Chrome native messaging](https://developer.chrome.com/docs/extensions/develop/concepts/native-messaging).
  The browser starts and stops the helper by itself.
- **[`host/`](host)** is the helper, written in Rust with one dependency (`serde_json`). It sets
  your status through Discord's local IPC pipe and reports back to the popup.

## Build from source

Needs [Rust](https://rustup.rs) on Windows.

```powershell
cd host
cargo build --release
```

The exe is `host\target\release\SoundCloudRPC.exe`. If linking fails with `LNK1104`, the folder
path is too long: set `CARGO_TARGET_DIR` to a short folder such as `C:\t`.

To test the helper without a browser, install it and run `python tools/simulate_browser.py`.
Icons are generated from `assets/icon.svg` with `python tools/render_icons.py`.

## Releasing

1. Bump `version` in `extension/manifest.json` and `host/Cargo.toml` (they must match).
2. Push a tag: `git tag v1.2.0 && git push --tags`.
3. GitHub Actions builds the exe and `extension.zip` and attaches them to the release.

<details>
<summary><b>Publishing to the Chrome Web Store</b></summary>

`extension/manifest.json` has a `key`, which fixes the extension ID to
`jiedhbajhfcpfdmimbhibecchmnfbkif` so the helper accepts it. The Web Store gives the extension a
different ID: remove `key` before uploading, then add `chrome-extension://<store id>/` to
`ALLOWED_ORIGINS` in `host/src/main.rs` and release a new exe.

</details>

<details>
<summary><b>Using your own Discord application</b></summary>

The status shows the name of the Discord application whose ID is `CLIENT_ID` in
`host/src/main.rs`. To use your own:

1. Create an application named **SoundCloud** at <https://discord.com/developers/applications>.
2. Set `assets/icon-512.png` as its **App Icon**.
3. Under **Rich Presence → Art Assets**, upload `assets/icon-512.png` with the name
   `soundcloud`. It's shown when a track has no cover.
4. Put its Application ID in `CLIENT_ID`.

</details>

## Disclaimer

This is an unofficial fan project. It is not affiliated with, endorsed by or sponsored by
SoundCloud or Discord. SoundCloud and the SoundCloud logo are trademarks of SoundCloud Global
Limited & Co. KG. Discord is a trademark of Discord Inc.

## License

[MIT](LICENSE)
