# Musify

Musify is a free, open-source native Windows music player. It plays music from
folders you choose, works offline, stores library folders and playlists locally,
and has no accounts, ads, subscriptions, or telemetry.
(STILL IN VERY EARLY BETA SONG PLAYER ISN'T COMPLETED YET)

The beta source and Windows executable are published in this repository.

## Download for Windows

Download and extract [`Musify-Windows-x64.zip`](dist/Musify-Windows-x64.zip),
then double-click `Musify-Beta.exe`. The archive contains the app, quick-start
instructions, license, and checksum. It does not need additional Musify DLLs;
Windows system audio codecs may affect which file formats can play.

## Early beta

- Recursively scan folders containing MP3, FLAC, WAV, OGG, and M4A files.
- Drag audio files or folders from File Explorer into the app.
- Use the dark sidebar layout to navigate the library and Up next queue.
- Search songs by file title, then double-click a result or select it and press
  Play.
- Send a search to YouTube with no API key; results and playback open on
  YouTube's official website in your browser.
- Play, pause, stop, skip, seek, and adjust volume.
- Shuffle and repeat-one/repeat-all controls, plus an Up next queue.
- Create playlists and add selected library tracks.
- Persist folder and playlist data as JSON under `%APPDATA%\Musify\library.json`.
- Use Space to play/pause, Left/Right to seek, and Ctrl+F to focus search.

The current beta uses Windows MCI for playback, so actual codec support depends
on the Windows installation. MP3 and WAV are the best-supported formats. The
scanner recognizes FLAC, OGG, and M4A, but Windows may not have a decoder for
them. Track labels currently use file names; embedded metadata and cover art
are not yet implemented.

YouTube search opens the official site in the browser; it does not scrape
results, extract audio, or play YouTube streams inside Musify. Other online
streaming providers, gapless playback, album/artist views, playlist
rename/delete/reordering, native media keys/taskbar/SMTC integration, and a
mobile client are not part of this beta. The app does not send local audio or
library data anywhere.

## Build on Windows

Install the Rust stable toolchain and the Visual Studio 2022 C++ build tools
(required by the Windows linker). From PowerShell in this repository:

```powershell
rustup target add x86_64-pc-windows-msvc
cargo build --release --target x86_64-pc-windows-msvc
.\target\x86_64-pc-windows-msvc\release\Musify-Beta.exe
```

The release profile enables LTO and strips debug symbols. The executable is
created in `target`; it is not an installer. Windows system libraries and
available audio codecs are still required.

## Build from Linux with MinGW

Install Rust, the MinGW-w64 x86-64 toolchain, and the Rust GNU Windows target:

```sh
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```

The project has no third-party Rust crate dependencies.

## Project layout

- `src/main.rs` — Win32 window, controls, input, and event routing
- `src/audio.rs` — Windows MCI playback and seek/volume state
- `src/library.rs` — local folder scanning
- `src/storage.rs` — JSON persistence in the user's AppData directory

## License

Musify is distributed under the MIT License. See [LICENSE](LICENSE).
