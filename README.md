# End

[![CI](https://github.com/enesdurmus/End/actions/workflows/ci.yml/badge.svg)](https://github.com/enesdurmus/End/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

A keyboard launcher for macOS, Linux and Windows. It doesn't talk to any server
of mine, because there isn't one.

![Searching for apps](docs/images/search.png)

I used a well-known macOS launcher for years, until my company's IT department
blocked it for sending telemetry home. I couldn't find a replacement I liked, so
I wrote one. End is built with Tauri, React and TypeScript, and keeps everything
(preferences, clipboard history, snippets) in plain files on your disk.

## What it does

Press the hotkey, type, hit Enter. Beyond launching apps, it handles:

- **Clipboard history**, text and images, with its own hotkey.
- **File search** by name.
- **Snippets** you can search and paste.
- **Translate**, without switching to a browser tab.
- **GIF search** that pastes straight into the app you came from.
- **Region screenshots** (Alt+Shift+S), copied to the clipboard.
- **Window snapping**. Off by default; turn it on in Preferences.

Translate and GIF search are the only features that go online. They call
Google Translate and [KLIPY](https://klipy.com) directly from your machine, and
only when you use them.

<p>
  <img src="docs/images/gifs.png" width="49%" alt="GIF search">
  <img src="docs/images/preferences.png" width="49%" alt="Preferences">
</p>

## Install

Grab a build from [Releases](https://github.com/enesdurmus/End/releases).

**macOS**

```sh
brew install --cask enesdurmus/tap/end
```

Or open the `.dmg` and drag End to Applications. The build isn't notarized, so
macOS will refuse to open it the first time. Either right-click the app and
choose Open, or run:

```sh
xattr -cr /Applications/End.app
```

**Linux**

Use the `.AppImage` or the `.deb`:

```sh
chmod +x End_*.AppImage && ./End_*.AppImage
```

Paste and file clipboard rely on a few small helper tools, and Wayland has its
own quirks. Both are covered in [docs/linux.md](docs/linux.md).

**Windows**

Run the `-setup.exe` or the `.msi`. The installer isn't code-signed, so
SmartScreen will warn you once: click "More info", then "Run anyway".

Windows reserves Win+Space, so the default shortcuts there are Ctrl+Alt+Space
to open End and Alt+Shift+V for clipboard history. Windows also won't let End
paste into, or snap, a window that's running as administrator.

### Updates

The macOS, Windows and AppImage builds update themselves. The `.deb` updates
through apt.

## Default shortcuts

| | macOS / Linux | Windows |
|---|---|---|
| Open End | Super+Space | Ctrl+Alt+Space |
| Clipboard history | Super+Shift+V | Alt+Shift+V |
| Screenshot | Alt+Shift+S | Alt+Shift+S |

All three can be changed in Preferences.

## Building from source

```sh
npm install
npm run tauri dev
```

You'll need Rust and the Tauri prerequisites for your platform. More detail,
including how to run the tests, is in [CONTRIBUTING.md](CONTRIBUTING.md).

## License

[MIT](LICENSE)
