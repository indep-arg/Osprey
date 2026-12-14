<div align="center">

<img src="ui/src/assets/logo.svg" alt="Osprey logo" height="120"/>

# Osprey

A window for [yt-dlp](https://github.com/yt-dlp/yt-dlp): paste a link, choose video or audio, press Download. Osprey gets yt-dlp, FFmpeg and Deno for you and keeps them up to date, so there is nothing to set up and no terminal to open.

[![Latest release](https://img.shields.io/github/v/release/indep-arg/Osprey?label=release&color=2456d6)](https://github.com/indep-arg/Osprey/releases/latest)
[![winget](https://img.shields.io/winget/v/indep-arg.Osprey?label=winget&color=2456d6)](https://github.com/microsoft/winget-pkgs/tree/master/manifests/i/indep-arg/Osprey)
![Platform: Windows | Linux](https://img.shields.io/badge/platform-Windows%20%7C%20Linux-2456d6)
![License: AGPL-3.0](https://img.shields.io/badge/license-AGPL--3.0-2456d6)

<img src="screenshots/download.png" alt="Osprey downloading a video" width="100%"/>

</div>

- **Portable, or one winget command.** Extract it and run it, or install it with winget on Windows. Either way there is no installer that changes your system.
- **Checked tools.** yt-dlp, FFmpeg and Deno are verified against their published checksums, and yt-dlp's signature is checked too. Updating them is one button.
- **Playlists and live streams.** Download a whole playlist at once, or record a live stream and stop whenever you want, keeping what was recorded.
- **Windows and Linux,** in English and Spanish.

## Install

On Windows, install it with [winget](https://learn.microsoft.com/windows/package-manager/winget/):

```
winget install indep-arg.Osprey
```

Use the full ID: `winget search osprey` also lists unrelated apps with similar names. Update it with `winget upgrade indep-arg.Osprey`. Installed this way, Osprey keeps its tools, settings and history in `%LOCALAPPDATA%\Osprey` and saves to your Downloads folder, since winget replaces its own folder on every upgrade.

Or get the file for your system from the [latest release](https://github.com/indep-arg/Osprey/releases/latest), extract it wherever you like and run `osprey`.

| System  | File      | Needs |
|---------|-----------|-------|
| Windows | `.zip`    | Windows 10 or later (WebView2, which Windows 11 and an up-to-date Windows 10 already have) |
| Linux   | `.tar.gz` | glibc 2.39 or newer and WebKitGTK 4.1: Ubuntu 24.04, Mint 22, Fedora 40, Debian 13, Arch, openSUSE Tumbleweed |

Not sure about your Linux? `ldd --version` prints the glibc version on its first line. WebKitGTK comes with GNOME; elsewhere it is the package `libwebkit2gtk-4.1-0` (Debian, Ubuntu), `webkit2gtk4.1` (Fedora) or `webkit2gtk-4.1` (Arch).

The first time it opens, Osprey downloads yt-dlp, FFmpeg and Deno into its own folder. They take a few hundred MB, depending on your system. If that folder can't be written to (`Program Files`, for example), it uses your user folder instead.

If you run the `.zip` you downloaded yourself, Windows may warn that the app is unknown, because it isn't code signed yet: choose **More info**, then **Run anyway**.

## Use

1. Copy a link and switch to Osprey: it appears in gray in the link box. Press **Add** (or Ctrl+V to paste it as text).
2. In the link's row, choose video or audio, and the quality.
3. Press **Download**.

It works on every site yt-dlp supports. Subtitles, SponsorBlock, playlists and signed-in downloads are under **Settings**, in the ☰ menu.

## When a site stops working

It is nearly always an old yt-dlp. Open ☰, **Setup and updates**, and press **Check for updates**.

The [guide](docs/GUIDE.md) covers every option, common problems and building from source.

## Languages

English and Spanish so far. Osprey follows your system's language, and the ☰ menu lets you pick another. Each language is one file in [`crates/core/translations/`](crates/core/translations/); [translating](docs/TRANSLATING.md) says how to improve one or add yours.

## Privacy

No telemetry and no account. Everything Osprey reads, keeps and connects to is in [PRIVACY.md](PRIVACY.md).

## License

[AGPL-3.0-or-later](LICENSE). yt-dlp, FFmpeg and Deno have their own licenses. What you download is your responsibility: respect the law and each site's terms.
