# Privacy

Osprey runs on your computer. There's no account, telemetry, analytics, ads or crash reporting, and there's no Osprey server to send anything to.

Last changed on 2026-12-13 ([history](https://github.com/indep-arg/Osprey/commits/main/PRIVACY.md)).

## What it reads

- The links you type or paste.
- The clipboard, when the window gets the focus and the link box is empty. If the clipboard holds one or more links, they show up in gray in the link box, and nothing is queued until you press **Add**. Any other text is ignored and not kept. The app only writes to the clipboard when you press "Copy link" or "Copy diagnostic information".
- Your browser's cookies, only if you pick a browser in Settings, "Advanced options", "Signing in" (off by default). Osprey passes the browser's name and profile to yt-dlp (`--cookies-from-browser`), and yt-dlp reads that browser's cookies on your computer and sends them only to the site of the link being downloaded. Osprey never reads, copies or saves them itself, and yt-dlp isn't told to save them to a file. "Don't use cookies" turns it off.
- A video's password, if you type one. yt-dlp gets it privately: it's never written to disk or put on yt-dlp's command line, and it's forgotten when the app closes.

## What it keeps on your computer

Everything goes in one folder, which depends on how Osprey was installed:

- Unzipped by hand: next to the app.
- With winget: also next to the app, inside `%LOCALAPPDATA%\Microsoft\WinGet\Packages\indep-arg.Osprey_Microsoft.Winget.Source_8wekyb3d8bbwe`.
- Somewhere it can't write to, like `Program Files` or `winget install --scope machine`: `%LOCALAPPDATA%\Osprey` on Windows, `~/.local/share/Osprey` on Linux.

| File | What's in it |
|---|---|
| `osprey.config` | The settings, including the download folder and the browser and profile picked for cookies |
| `osprey.window` | The window's size and position |
| `osprey.queue` | Links not downloaded yet or that failed, with their options and why they failed. A link leaves the file when it finishes or when you remove it. |
| `download_archive.txt` | The download history, only if you turn it on (off by default): one line per video, with the site's name and the video's ID. Its name and place can be changed in Settings. |
| `osprey.update` | The day of the last update check and the newest version it saw |
| `bin/` | yt-dlp, FFmpeg and Deno, and which versions are installed |
| `webview/` | The cache of what draws the window (WebView2 on Windows, WebKitGTK on Linux). The interface doesn't store anything in it. |

Outside that folder:

- On Linux, "Show Osprey in the applications menu" writes a launcher and the icon to `~/.local/share`. Turning it off removes them.
- yt-dlp keeps a cache, mostly code some sites need such as YouTube's player, in `~/.cache/yt-dlp` (`%USERPROFILE%\.cache\yt-dlp` on Windows).
- Downloads go to the folder you choose. With "Embed title, artist and date" on (off by default), yt-dlp also writes the video's title, uploader, date, description and link into the file.

The activity log and the thumbnails in the queue only live in memory and are gone when the app closes.

### Deleting your data

- Removing a link from the queue removes it from `osprey.queue`.
- Deleting `download_archive.txt` clears the history, and turning the history off stops it.
- To remove everything, close Osprey and delete its folder (and `%LOCALAPPDATA%\Osprey` or `~/.local/share/Osprey` if there is one), then yt-dlp's cache folder.
- With winget, `winget uninstall --purge indep-arg.Osprey` also deletes the files the app created.

## What goes over the network

These are all the connections Osprey makes:

1. GitHub, to download yt-dlp, FFmpeg and Deno and their checksums: the first time Osprey opens, and when you press "Check for updates" (☰, "Setup and updates").
2. GitHub again, at most once a day when the app starts, to see if there's a newer Osprey. It's one request to `https://github.com/indep-arg/Osprey/releases/latest` with only the app's name and version (like `osprey-core/0.10.0`). It doesn't download or install anything, and Settings, "Updates" turns it off.
3. The site of each link you add. When you add a link, yt-dlp asks the site for its title, duration and formats, and Osprey fetches the thumbnail from where the site says. When you download, yt-dlp and FFmpeg fetch the media from the site's servers. For some sites, like YouTube, yt-dlp uses Deno to run the site's own code on your computer, to get past the checks the site makes before it serves a video.
4. SponsorBlock (`sponsor.ajay.app`), only if you turn it on (off by default), to know which parts of a video are sponsored. yt-dlp sends it the first characters of a hash of the video's ID, not the link.

Like any server, each of these sees your IP address and the requests made to it, and the sites also get your cookies if you turned them on. Their own privacy policies apply: [GitHub's](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement), [SponsorBlock's](https://gist.github.com/ajayyy/aa9f8ded2b573d4f73a3ffa0ef74f796) and each site's.

"Copy diagnostic information" puts the versions of Osprey and its tools, the system and how the app was installed on the clipboard. It has no folders, links or user names, and goes nowhere unless you paste it somewhere.

## Questions

Open an [issue](https://github.com/indep-arg/Osprey/issues). Security problems go privately, as [SECURITY.md](SECURITY.md) explains.
