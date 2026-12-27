<div align="center">

<img src="assets/logo-256.png" width="96" alt="Mystify logo">

# Mystify

**A fast, native Windows player for your Spotify library and local music, built in Rust.**

[![Latest release](https://img.shields.io/github/v/release/Angelydapeely56/Mystify?style=flat-square&color=b69aff&label=release)](https://github.com/Angelydapeely56/Mystify/releases/latest)
[![Windows 10 and 11](https://img.shields.io/badge/Windows-10%20%2F%2011-3787e5?style=flat-square)](#install)
[![Built with Rust](https://img.shields.io/badge/built%20with-Rust-dea584?style=flat-square)](#build-from-source)
[![MIT license](https://img.shields.io/badge/license-MIT-48c6a9?style=flat-square)](LICENSE)
[![Support on Ko-fi](https://img.shields.io/badge/Ko--fi-Support%20Mystify-ff5e5b?style=flat-square&logo=ko-fi&logoColor=white)](https://ko-fi.com/livasky)

[**Download for Windows**](https://github.com/Angelydapeely56/Mystify/releases/latest) · [**Donate on Ko-fi**](https://ko-fi.com/livasky) · [What's new](RELEASE_NOTES.md) · [Features](#features) · [Extensions](#extensions) · [Make a theme](docs/themes.md) · [Build from source](#build-from-source)

</div>

<p align="center">
  <img src="docs/images/home.webp" alt="Mystify Home page in Liquid Glass look">
</p>

Mystify puts your music, synced lyrics, queue, Friend Activity, and listening stats in one native window. Pin your library beside an album, unpin it to auto-hide on hover, resize the right panel to fit your workflow, or switch to the mini-player while you work. The interface renders directly on the GPU in Rust — with no Electron, no Chromium, and fast startup.

> [!CAUTION]
> **Security warning — do not trust random PowerShell commands:** Bots on GitHub actively spread malware by posting fake PowerShell "installers", "fixes", or one-line scripts in issues, comments, pull requests, and external links. **Mystify does not use a PowerShell installer or setup script.** Never run PowerShell commands from untrusted sources — only trust official releases, links, and instructions from the repository owner ([@Angelydapeely56](https://github.com/Angelydapeely56)) and [@Livasky](https://github.com/Livasky) in this repository. Official downloads are only published on [GitHub Releases](https://github.com/Angelydapeely56/Mystify/releases).

## Support Mystify

> Mystify is free and open-source. If you enjoy using it and want to support ongoing development, you can leave a voluntary tip on Ko-fi — all features stay free for everyone.
>
> [![Support Mystify on Ko-fi](https://img.shields.io/badge/Support%20Mystify%20on-Ko--fi-ff5e5b?style=for-the-badge&logo=ko-fi&logoColor=white)](https://ko-fi.com/livasky)

## What's new in 0.9.1

| Highlight | How it works |
| --- | --- |
| **Interactive zoomable cover art preview** | Click album, track, playlist, or artist artwork (or the hover expand button on cover art in Full-Screen Mode and Details) to open a centered lightbox with scroll/double-click zoom up to 300%, drag-to-pan inspection, keyboard zoom/pan shortcuts, and Escape or outside-click to close. |
| **Simultaneous active lyric lines** | Overlapping vocals, duets, and ad-libs now stay active and animate simultaneously whenever their timestamps overlap or match, while scroll focus stays anchored on ongoing lead lines during short ad-libs. |
| **Quick Equalizer & live visualizer in Full-Screen Mode** | Click the new **Equalizer** button beside Lyrics, Queue, and `...` in Full-Screen Mode to tweak Basic/Pro bands, presets, effects, and see the live frequency spectrum without leaving full-screen, plus an optional **Visualizer** toggle for a subtle live spectrum along the bottom edge. |
| **Theme gallery, scriptable themes & light themes** | Browse ready-made looks under **Settings → Appearance → Themes**, copy/paste themes as text, rearrange panels or move the player bar, and write CSS + sandboxed JS themes that react to the playing track or time of day. |
| **Liked Songs genre/mood chips & playlist save menu** | Filter **Liked Songs** by genre, mood, or activity chips at the top, click a liked song's heart to add or remove it across multiple playlists at once, and open an artist's **Liked Songs** in its own playable page. |
| **Moving album background & Glass mix editor playhead** | Turn on **Settings → Appearance → Moving background** in Liquid Glass to drift blurred covers and colors while playing, and see artist credits plus a live playhead across both waveforms in the mix editor. |
| **Per-song lyric timing & LRCLIB search fallback** | Click the clock icon below synced lyrics to save a per-song timing offset (applied in the mini player too), with diacritic folding and LRCLIB search fallback for more synced tracks. |
| **Lower RAM/GPU usage, Friend Activity & multi-monitor fixes** | Streams large cached tracks from disk, frees GPU/RAM memory when minimized or in tray, caches Friend Activity with viewport culling, queues multiple offline playlist downloads, plays filtered playlist search results, and fixes mixed-DPI maximize & taskbar tracking on Windows. |
| **Smart shuffle & playbar shuffle icons** | Pick **Smart shuffle** as a 4th shuffle style to mix Spotify-recommended similar tracks into shuffled playlists with sparkle badges in the queue. **Random**, **Balanced**, **Fresh**, and **Smart shuffle** each show their own distinct playbar icon. |
| **Lower RAM & smoother UPnP / Sonos casting** | Streams cached tracks directly from disk instead of buffering whole songs in RAM, shares the live cache limit, advances the queue automatically at track end, and retries speaker discovery after Wi-Fi hiccups. |
| **Accurate & tightly synced lyrics** | Cross-checks multi-source community lyrics against Spotify's official lyrics (text, ending alignment, and automatic master-offset sync), rejects wrong-song/tribute/remix mismatches, and keeps static lyrics cleanly unsynced. |
| **Cleaner Desktop Glass & tray idle memory** | Frees desktop capture buffers and offscreen cover VRAM when minimized or hidden to tray, and stops capture cleanly without UI stalls. |
| **DLNA, UPnP & Sonos casting** | Cast directly to DLNA/UPnP renderers and Sonos speakers from **Devices** alongside Spotify Connect and Google Cast, with Sonos group & artwork support. |
| **Desktop behind the glass (Windows)** | Turn on **Settings → Appearance → Desktop behind the glass** to make Mystify live frosted glass over whatever is behind the window in both layouts and the mini player. |
| **Supporting vocals & multi-source lyrics** | Word-level synced backing vocals render cleanly beneath lead lines, powered by concurrent Spotify, LyricsPlus, BiniLyrics, and LRCLIB fetching. |
| **Liquid Glass Recently played & Previous after restart** | Browse **Recently played** right inside the Liquid Glass queue (including other devices), and step back with **Previous** even after restarting Mystify. |
| **Full Artist discography & Liked Songs by artist** | Artist pages now paginate complete **Albums**, **Singles & EPs**, **Compilations**, and **Features** shelves and have a **Liked Songs by** card that opens your liked songs of that artist as a list you can play. |
| **Lyrics + Queue open together** | Keep synced **Lyrics** and **Queue** open side-by-side in both flat Mystify and Liquid Glass. |
| **Faster startup, Startup display & stability fixes** | Instant cached Home & Library on Frame 1, remembered window position + **Startup display** selector, fixed shuffle queue re-adding, and rock-solid **Settings → Sound** layout when skipping tracks. |
| **Local files in Spotify playlists & rich local playback** | Add PC local files to Spotify playlists, read track/disc tags, folder art, and embedded/sidecar lyrics, and tune the live cache limit slider (`128 MB` to `10 GB`). |

See [RELEASE_NOTES.md](RELEASE_NOTES.md) for the full changelog.

## Install

1. Open [the latest release](https://github.com/Angelydapeely56/Mystify/releases/latest). Download **Mystify-\*-Setup.exe** to install or **Mystify-\*-Portable.exe** to run without installing.
2. Windows builds are unsigned. In PowerShell, verify the download by comparing its hash with the matching line in **SHA256SUMS.txt** on the release page (discard the file if they differ):
   ```powershell
   Get-FileHash -Algorithm SHA256 -LiteralPath '.\Mystify-0.9.1-Setup.exe'
   ```
3. Run the verified file, sign in with Spotify, and select **This computer** in Devices for local playback. Some features require Spotify Premium.

**Upgrading from an earlier Stopify build?** Mystify automatically hands off to/from previous `Stopify.exe` instances and migrates your existing profile to `%LOCALAPPDATA%\mystify` on first launch if that folder is free. Installed and portable builds share that profile.

**On Linux or macOS?** Official builds are Windows-only for now — see [Platform support & running on Linux](#linux-build-from-source) or [building on macOS](#macos-build-from-source).

## Make it yours

| Appearance | Listening | Discovery |
| --- | --- | --- |
| Choose **Liquid Glass** or the flat **Mystify** layout. Customize glass quality, zoom, custom wallpapers/backgrounds, and colors. | Tune the 6- or 12-band equalizer with a live frequency spectrum, set smart crossfade up to 12 seconds, and save volume & EQ per audio output. | Customize Home sections, try **Quick discover** clip previews, follow new releases from your artists, and revisit forgotten favorites. |
| [Create and share a theme](docs/themes.md) | [Pick a shuffle style](#choose-a-shuffle-style) | [Explore history & recaps](#listening-history-and-privacy) |

**Settings → Appearance → Themes** has whole looks to pick from, such as Dynamic, Terminal and Vinyl. They also move and restyle parts of the app, some follow the cover or the time of day while you listen, and Liquid Glass and the Mystify layout both have some. In the Mystify layout you can write your own with CSS variables and JavaScript: **New theme** opens the file, and the app follows each time you save. **Change without code** has pickers for colors, fonts, spacing, and corners. To add a shared theme, drop its file onto the window. Both layouts support custom backgrounds, on Windows **Desktop behind the glass** turns the window into glass over your desktop, and **Automatic themes** lets you schedule day/night presets or follow Windows.

In **Liquid Glass**, turn on **Settings → Appearance → Moving background** to let the blurred cover and the colors of the song drift slowly as music plays. Motion pauses when you pause playback, switch away from Mystify, or enable **Reduce motion** or **Energy saver**.

<p align="center">
  <img src="docs/images/spotify.webp" alt="Album view in the flat Mystify layout">
</p>

<p align="center">
  <img src="docs/images/themes.webp" alt="Themes and appearance settings">
</p>

## Features

### Everyday listening

These controls work when playing on this computer and are supported in both layouts.

| What you want to do | How to do it |
| --- | --- |
| **Add songs to a playlist or queue fast** | Drag any song (or multi-selection) from anywhere in the app onto a sidebar playlist, **Liked Songs**, the Queue panel, or the bottom-bar Queue icon. |
| **Check Friend Activity** | Open **Listening activity** from the bottom bar's `...` menu (or drag it onto a player bar button slot) to see what friends are playing and jump to their playlist, album, or artist. |
| **Rearrange library & playlists** | Drag playlists/folders in the sidebar (**Custom order**) or drag tracks up/down inside your own playlists. |
| **Find the playing song** | Press **Ctrl+J** or open the queue and select **Find song** to scroll straight to it and highlight its row. |
| **Filter a long playlist** | Click the **Search in playlist** button or press **Ctrl+F** to filter the view. **Play** and **Shuffle** then use only the songs that match. To play the whole playlist from a match, turn off **Settings → Audio → Play only the songs found in a playlist**. |
| **Scroll with middle mouse button or touch** | Click or hold the middle mouse button for smooth autoscroll, or swipe on a touchscreen for 1:1 scrolling with inertial coasting (long-press for context menus). |
| **Queue songs, albums, or playlists** | Drag songs to the queue or choose **Add to queue** on any track, album, or playlist. Press **Q** to see queued count & duration, remove items, clear sections, or **Undo**. |
| **Download several playlists** | Choose **Download for offline listening** in the menu of each playlist. They download one after another. **Settings → System → Downloads and storage** shows what is waiting and lets you cancel each one. |
| **See which playlists have a song** | Click the heart of a liked song. Tick or untick your playlists, then choose **Done**. To unlike the song, untick **Liked Songs**. |
| **Play one request** | Right-click a song and choose **Play once**. When it finishes, your previous song resumes where you left off. |
| **Snooze a song** | Right-click it and choose **Snooze song** for 1, 7, or 30 days. Automatic playback skips it until you choose **Stop snoozing**. |
| **Undo a mistake** | Press **Ctrl+Z** within 30 seconds of removing a song from a playlist or Liked Songs. |
| **Find songs for a mood** | Open **Liked Songs** and pick a genre, a mood, or an activity above the list. **Play** and **Shuffle** then take only those songs. |
| **Fix the timing of one song** | Lyrics too early or too late? Click the clock below them and move the lines, or type the seconds. Mystify remembers it for that song. |
| **Search & copy lyrics** | Press **L** to view synced lyrics, use **Find in lyrics**, click any synced line to seek, copy full lyrics with one click, or right-click a line to copy it. |

Hover over **Next** to preview the upcoming track or over the progress bar to scrub with a timestamp preview. Click the track duration on the right to toggle remaining time, scroll over the player bar to adjust volume, and click song titles or album art in **Details** to jump straight to the album or single.

**Window & layout controls.** Mystify remembers your window size and position across restarts, supports **Auto-hide sidebar** (pin/unpin in the header or **Settings**), lets you drag-resize the right side panel, supports touchscreens natively, and adapts cleanly across multi-monitor DPI setups.

**Playlist shortcuts.** Filter **Playlists** in the library by **By you** or **By Spotify**, view the **Date added** column in both layouts, and see unavailable tracks dimmed with **Unlike** still accessible for cleanup. Playlist headers summarize total duration, artist counts, and duplicates. **Add to playlist** remembers your three most recent destinations and warns you about duplicates. Right-click any artist to pin them to **Favorite artists** on Home.

**Playback preferences.** Open **Settings → Audio → Everyday listening**. Mystify remembers shuffle per playlist, starts albums in order, avoids overlapping consecutive album tracks with smart crossfade, supports a final-minute sleep fade and auto-pause on device disconnect, and remembers volume, normalization, and EQ settings per output device.

### Choose a shuffle style

**Right-click Shuffle in the player bar** to pick between four shuffle styles (left-click or press **Ctrl+S** to toggle shuffle). Each style displays its own icon in the playbar so you can see which one is active:

| Style | How Mystify chooses the next songs |
| --- | --- |
| **Random** | Shuffles the remaining songs in no particular order. |
| **Balanced** | Spaces out songs by the same artist whenever the playlist allows it. |
| **Fresh** | Favors tracks you haven't played recently on this computer using local listening history. |
| **Smart shuffle** | Mixes Spotify-recommended similar tracks into your shuffled playlist and marks them with a sparkle badge in the queue. |

You can switch styles mid-playlist without interrupting the current track or manually queued songs. The same setting is available under **Settings → Audio → Everyday listening**. Other Spotify Connect devices control their own playback order.

### Listening history and privacy

Press **Ctrl+H** to browse your **Timeline** or open **Listening stats** — view listening time, top songs, artists, playlists, and skips for today, this week, this month, or the year, click any date on the calendar to inspect that day's plays, or export a shareable listening recap image. Use **Quick discover** to sample short clips of similar songs and save favorites on the fly.

- **Settings → General → Listening history** controls local recording (up to 100,000 plays per account; playback on other Connect devices is excluded).
- Turn off **Remember local listening** to stop recording new entries and sessions without deleting existing data, or choose **Clear history and sessions** to wipe local records.
- Local data is stored in `%LOCALAPPDATA%\mystify\listening\<account-key>.jsonl` and `%LOCALAPPDATA%\mystify\sessions-<account-key>.json`. These controls only affect local files; Spotify playback, likes, and playlist edits still sync with your Spotify account.

### Playback, lyrics, and updates

- Play gapless albums, local music files, and offline downloads with loudness normalization and Lossless support (requires a compatible Spotify Premium account).
- Follow word-by-word synced lyrics where available, with romanization support for Japanese, Korean, and Chinese lyrics, plus one-click full or single-line copy.
- Select **This computer** in **Spotify Connect** to control Mystify from your phone or other devices.
- Move playback to **Google Cast** speakers, TVs and groups on the same network: open **Devices** and pick one. Mystify searches for them only while Devices is open. Sonos, DLNA and UPnP speakers show up there too. If Windows Firewall asks, allow Mystify on private networks.
- When a new version is published, a dismissible update button appears in the sidebar — Mystify never forces an automatic update. Open **Settings → System → About** anytime for full release notes and manual update checks.

<p align="center">
  <img src="docs/images/equalizer.webp" alt="Mystify equalizer with live frequency spectrum">
</p>

<p align="center">
  <img src="docs/images/lyrics.webp" alt="Word-by-word synced lyrics">
</p>

<p align="center">
  <img src="docs/images/sections.webp" alt="Customizing Home page sections">
</p>

## Extensions

Open the **Extensions** tab to browse installed extensions in **Grid** or **List** view, inspect their full descriptions and permissions, reload them, or drop a `.js` file straight onto the Mystify window. Always review an extension's requested permissions before enabling it.

Mystify runs extensions inside a sandboxed **QuickJS** runtime. Use the native `Mystify.*` APIs for settings, playlists, library access, and custom dialogs (legacy API names and a subset of the Spicetify API are also supported).

[Write your first extension](docs/extensions.md) · [API reference](crates/mystify/src/extensions/README.md) · [Example extensions](crates/mystify/src/extensions/examples)

## Build from source

### Windows

Requires [Rust](https://rustup.rs) (1.90+) and the **Visual Studio C++ Build Tools**.

```bash
git clone https://github.com/Angelydapeely56/Mystify.git
cd Mystify
cargo build --locked --release -p mystify
```

Cargo outputs the executable to `target/release/Mystify.exe`.

### Linux (build from source)

> [!NOTE]
> **Platform support (Linux & macOS):** Official prebuilt releases are **Windows-only**, and we will not be adding official releases for new operating systems anytime soon. Mystify is still in early development and we are focusing on polishing performance and features on Windows first. I'm a high school student and don't have the hardware or specs to test on platforms like macOS, and shipping official Linux builds comes with extra maintenance around GPU drivers (especially NVIDIA / Vulkan setups). Once Mystify is more polished, we may revisit official Linux builds. In the meantime, you're welcome to clone the repo, run it locally on Linux, tweak or fix anything for your setup, and open an issue or PR with suggestions!

Linux builds are **experimental and untested** — expect rough edges depending on your distro and GPU driver. You'll need [Rust](https://rustup.rs) (1.90+), a C compiler, a working **Vulkan** driver (Mesa or NVIDIA Vulkan ICD), and the ALSA / OpenSSL development headers:

- **Ubuntu / Debian:**
  ```bash
  sudo apt install build-essential pkg-config libasound2-dev libssl-dev
  ```
- **Fedora:**
  ```bash
  sudo dnf install gcc pkgconf-pkg-config alsa-lib-devel openssl-devel
  ```
- **Arch Linux:**
  ```bash
  sudo pacman -S base-devel pkgconf alsa-lib openssl
  ```

Then clone, build, and run:

```bash
git clone https://github.com/Angelydapeely56/Mystify.git
cd Mystify
cargo build --locked --release -p mystify
./target/release/Mystify
```

Or run directly with `cargo run --locked --release -p mystify`. If you run into rendering issues on Wayland/X11 or NVIDIA, check that Vulkan is working (`vulkaninfo`) or try launching with `WINIT_UNIX_BACKEND=x11`.

### macOS (build from source)

macOS builds are **experimental**. Version 0.6.11 was [tested on one Apple Silicon Mac](https://github.com/Angelydapeely56/Mystify/issues/41), where sign-in and local playback worked. Intel Macs are untested. You'll need [Rust](https://rustup.rs) (1.90+) and the Xcode command line tools:

```bash
xcode-select --install
```

Then clone, build, and run:

```bash
git clone https://github.com/Angelydapeely56/Mystify.git
cd Mystify
cargo build --locked --release -p mystify
./target/release/Mystify
```

Releases don't include a macOS download, so the in-app updater can't update these builds. To update, run `git pull` and build again.

### Run tests

Run the test suite from the repository root:

```bash
cargo test --locked -p rust-glass -p mystify -p mystify-player -p mystify-audio
```

---

## Feedback and contributions

[Suggest a feature](https://github.com/Angelydapeely56/Mystify/issues/new?title=Suggestion%3A%20) · [Report a problem](https://github.com/Angelydapeely56/Mystify/issues) · [Contributor guides](docs/README.md)

Please search existing issues first. For bug reports, include what you did, what you expected, and what happened. **Settings → System → About → Copy debug info** collects build and playback details — review it for any personal information before posting.

## Independent project

Mystify is an unofficial client and is not affiliated with, endorsed by, or sponsored by Spotify AB. Spotify and its logo are trademarks of their respective owners. Spotify’s terms apply when you use its service. All artists, songs, and album covers shown in screenshots are fictional placeholders.

## License

Mystify is licensed under the [MIT License](LICENSE). Bundled resources with separate terms:
- [PlayPlay resources](crates/mystify-core/src/playplay/data/NOTICE.md) (CC BY-NC-SA 4.0, non-commercial)
- [Lyrics reading dictionaries](crates/mystify-core/src/readings/data/NOTICE.md)
- [Google Cast sign-in](crates/mystify-core/src/cast/NOTICE.md) (MIT, adapted from Spotifast)
