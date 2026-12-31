# Changelog

All notable changes to Osprey are listed here, newest first. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the version numbers follow [Semantic Versioning](https://semver.org/).

## [0.11.0] - 2026-12-31

### Added

- Pause a single download with the button on its row. The rest of the queue goes on, and Resume continues it from where it was.
- When a site wants you signed in, the link's row lets you pick the browser to take the cookies from. If its cookies can be read, your choice is also saved in Settings; if they can't, you can pick another.
- Settings has an index on the left to jump to each section. In a narrow window it's hidden.

### Changed

- Queue rows are smaller and all the same, however many links there are, with one dropdown for the type and quality. It shows the resolution the video really has when that is lower than the limit you chose.
- A link that couldn't be looked up now says so and has a Retry button.
- Settings starts with the type, the quality and the folder. The file format options are now in Advanced options.
- Large sizes are shown in GB, and numbers follow the language you use Osprey in.

### Fixed

- A video that downloaded fine but couldn't hold its thumbnail was marked as failed. It's now completed, you can open it, and it's added to the download history.
- Failed links no longer count as progress in the queue's bar. They are shown in red.
- Stopping a live recording no longer starts the next link when the recording couldn't be saved.
- Retry on a link that needs a sign-in uses the browser chosen in Settings since it was added.
- Warnings and errors in the activity log have their own colors again on the Download screen.
- Buttons, dropdowns, switches and rows line up exactly on screens scaled to 150%.

### Security

- Updated the libraries Osprey is built on, which fixes a known issue on Linux where a malformed D-Bus message could cut the app off from D-Bus (`zbus`, RUSTSEC-2026-0724).

## [0.10.1] - 2026-12-13

### Added

- A privacy policy, [PRIVACY.md](https://github.com/indep-arg/Osprey/blob/main/PRIVACY.md), with what Osprey reads, what it keeps on your computer and every connection it makes.

### Fixed

- Installed with winget, Osprey kept its settings, queue, history, tools and downloads in winget's own folder, which winget deletes on every upgrade and uninstall. They now go in `%LOCALAPPDATA%\Osprey`, and downloads in your Downloads folder.
- On Windows, the Downloads folder is now the one Windows reports, also if you moved it to another drive.

### Security

- Updated the libraries Osprey is built on, Tauri 2.13 among them, which fixes a known issue in `glib` (GHSA-wrw7-89jp-8q8g).

## [0.10.0] - 2026-11-28

### Added

- When you copy a video link and come back to Osprey, the link appears in the link field as a gray suggestion. It's only added to the queue when you press Add.

### Changed

- A cleaner app icon: the bar under the bird is gone, and the colors run from teal to blue so the bird stands out, also at small sizes.
- A new, calmer look that fits in better on Windows and Linux: a single blue accent, flat buttons, and corners like the system's own instead of rounded pills.
- The queue is now a single list with one row per link. With five or more links the rows get smaller, so more fit on the screen.
- A link that is downloading fills its row from left to right as it progresses.
- Only one button is blue at a time, so the next step is easy to spot: Add while a link is waiting, and Download once something is in the queue.
- Stop is no longer red, since stopping doesn't delete anything.
- When some links in the queue fail, the summary turns amber. Red is kept for when nothing worked.
- A failed link shows its reason once instead of twice.
- The empty Download screen explains how to add a link.
- Each link only offers the qualities its video really has (no "Up to 1080p" for a 720p video), and its size updates when you change the quality or what to download.
- With a speed limit set, the limit now applies to the whole download. Before, it applied to each of the five parts downloaded at once, so a download could go up to five times over the limit.
- Installing and updating yt-dlp, FFmpeg and Deno now works behind antivirus software or company networks that inspect secure connections. If a certificate isn't trusted, Osprey says so instead of blaming your internet connection.
- Easier to read and use: stronger contrast on buttons and fields, clearer status messages and button labels, and progress bars that screen readers can announce.

### Fixed

- The estimated size of most YouTube videos was far too small (for example ~28 MB for a 700 MB 4K video).
- On Linux, the queue stuck out past the buttons below it when it didn't fill the window.
- Stopping a download while it was being converted (to MP3, for example) left a cut-off file that the next attempt treated as finished. It's now removed, and the next attempt converts it again.
- A failed or stopped download no longer leaves its thumbnail behind in the folder.
- A queue where downloads failed said "All done." with a full bar. It now says how many failed.
- When a folder, file or link couldn't be opened, the reason only appeared in the activity log. It now appears next to the buttons, or on the About page.
- Screen readers announced two "Download" controls for each link. The type of download is now called "What to download".

### Security

- Updated an internal library (`cookie` 0.18.3) to fix a known security issue (RUSTSEC-2026-0594).

## [0.9.0] - 2026-11-21

MimirDLP is now Osprey, with a new interface.

### Added

- A new interface, redrawn from scratch: smoother, with animations, a thumbnail that shows the video's length, a LIVE badge on a recording, and dropdowns and switches that look the same on Windows and Linux.
- A new name and a new icon. A portable folder updated in place keeps its settings, its queue and its window size.
- Only one Osprey runs at a time: starting it again brings the open window to the front.
- Each card in the queue can copy its link, and a finished one can open the file itself, not only its folder.
- A build attestation for every release archive, so you can check it was built by this repository (`gh attestation verify`, see `SECURITY.md`).

### Changed

- The window is now drawn by the system's web view (WebView2 on Windows, WebKitGTK 4.1 on Linux) instead of by the graphics card directly. On Linux this adds WebKitGTK 4.1 to what the app needs.
- The license is now AGPL-3.0-or-later instead of MIT.
- Every setting is saved as soon as it changes, typed ones included.
- Translations are kept in this repository (`crates/core/translations/`) and contributed as pull requests; Weblate is no longer used.
- A failed download is easier to read: a short "Failed", the reason in normal text under it, and Retry right there.
- The Download button is greyed out until there is a link waiting, and the buttons next to it are a little smaller so it stands out.
- The queue's progress bar only shows once something has started.
- The empty Download screen has an icon above its text.
- Dependencies updated (zip 9.7, ureq 3.5.2, pgp 0.21.1 and others).
- For developers: the environment variables now start with `OSPREY_` (`OSPREY_APP_DIR`, `OSPREY_DEV_...`).

### Removed

- The "Draw with the graphics card" setting, which no longer applies.
- "Help translate" on the About screen.

### Fixed

- A queued link was lost, or lost some of its settings, when the app was closed and opened again if its link or its file name template contained `[item]`.
- The app's folder and settings are read once at startup instead of twice.
- The window's web view keeps its cache in the app's folder (`webview/`) instead of in your user's local data folder, so a portable copy leaves nothing behind.

## [0.8.0] - 2026-11-01

### Added

- A setting to draw the window with the processor instead of the graphics card, for when the card gives you trouble (glitches, a remote desktop, a virtual machine). Turn off "Draw with the graphics card" in Settings > Advanced options > Network and other. It takes effect on the next launch and uses about 11 MB of memory. The graphics card stays the default.

### Changed

- Much lighter on Windows: the window is now drawn with DirectX 12 instead of Vulkan. On the PC we tested, memory in Task Manager went from about 160 MB to about 60 MB.
- Opens faster on Windows: in about half a second instead of one and a half.

### Fixed

- "Show in folder" works when the path has a space in it. On Windows it used to open Documents instead of the folder with your file selected.
- On Windows the window no longer lingers for a moment after you close it.
- A settings file saved by some Windows editors (with a byte order mark) lost its first setting. It is read correctly now.

## [0.7.0] - 2026-11-01

### Changed

- Redesigned interface: icons throughout, the link field moved up into the header bar, and every screen shares the same width, spacing and text sizes, in both the light and dark themes.
- Clearer download cards: a larger thumbnail, a bold title, and the status at a glance with an icon and color (queued, downloading, recording live, completed or failed).
- The overall progress bar now counts the video in progress too, so it no longer sits at 0% halfway through a download.
- Each card shows only the actions that apply right now: open the folder when it's done, retry when it failed, remove it unless it's running.
- The first launch is now a welcome screen instead of a technical setup screen. It explains what MimirDLP needs and shows one progress bar while it gets yt-dlp, FFmpeg and Deno. "Show details" still opens the full view.
- Tidier Settings: switches sit on the right like every other row, all dropdowns have the same width, and the download folder is shown so you can always read its name.

### Fixed

- Opens faster: MimirDLP no longer starts yt-dlp, FFmpeg and Deno on every launch just to check their versions.
- No more white flash on Windows while the window opens.

## [0.6.0] - 2026-11-01

### Added

- Clear error messages. When a download fails for a common reason, the card says what happened and what to do: sign in with your browser's cookies, update yt-dlp, wait after too many requests, check the link, free some disk space, and so on. yt-dlp's own message is still in the activity log.
- "Stop and save" for live streams. Once yt-dlp says a link is live, the Stop button saves what was recorded so far as a normal video file.
- A field for video passwords (Vimeo and others) in Settings > Advanced options > Signing in. The password is never saved to disk and never put on the command line.
- A choice between nightly and stable yt-dlp in ☰ > Setup and updates. Nightly stays the default, as yt-dlp recommends.
- A setting for how many times a failed part is retried, useful on an unstable connection.
- A notice when a newer version of MimirDLP is out. It checks the releases page once a day and sends nothing else. You can turn it off in Settings > Updates.
- A button in ☰ > Setup and updates that copies your MimirDLP and tool versions for bug reports, without any personal details.

### Changed

- Stopping a regular video still keeps its partial file, so starting again resumes it.
- Updated libraries, including security fixes for the TLS connections used to download yt-dlp, FFmpeg and Deno.

### Fixed

- The activity log no longer shows your IP address, which YouTube puts in its media links. Worth knowing if you ever pasted a log into a bug report.

## [0.5.0] - 2026-10-12

### Added

- MimirDLP opens the way you left it: same size, and maximized if it was. On Windows it also remembers where the window was on the screen.

### Changed

- Updated guide and screenshots.

## [0.4.1] - 2026-10-11

### Changed

- The Download screen no longer repeats "MimirDLP" in its header, since the window's title bar already shows it.
- The AppStream description no longer says the first launch downloads yt-dlp, FFmpeg and Deno: in the Flatpak they come included.
- Updated translations.

### Fixed

- Automatic subtitles and single-file downloads.

### Removed

- The Scoop manifest from `packaging/`.

## [0.3.0] - 2026-10-10

### Changed

- If MimirDLP is somewhere it can't write to (like Program Files), it now keeps its files in your user folder and saves to your Downloads folder, instead of stopping with an error.
- When a video was already downloaded, its card now says so instead of "Completed".
- Settings are kept when updating through Scoop.

## [0.2.0] - 2026-10-10

### Added

- If you copy a link and switch to MimirDLP, it already shows up in the box. You still press Add yourself.

## [0.1.0] - 2026-10-10

First release. Paste a link, choose video or audio, and download with yt-dlp. You can queue several links at once, and the queue is still there the next time you open it. Portable: extract it anywhere and run it. The first launch downloads yt-dlp, FFmpeg and Deno (around 200 MB) into a `bin` folder next to it. Available in English and Spanish.

[0.11.0]: https://github.com/indep-arg/Osprey/compare/v0.10.1...v0.11.0
[0.10.1]: https://github.com/indep-arg/Osprey/compare/v0.10.0...v0.10.1
[0.10.0]: https://github.com/indep-arg/Osprey/compare/v0.9.0...v0.10.0
[0.9.0]: https://github.com/indep-arg/Osprey/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/indep-arg/MimirDLP/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/indep-arg/MimirDLP/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/indep-arg/MimirDLP/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/indep-arg/MimirDLP/compare/v0.4.1...v0.5.0
[0.4.1]: https://github.com/indep-arg/MimirDLP/compare/v0.3.0...v0.4.1
[0.3.0]: https://github.com/indep-arg/MimirDLP/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/indep-arg/MimirDLP/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/indep-arg/MimirDLP/releases/tag/v0.1.0
