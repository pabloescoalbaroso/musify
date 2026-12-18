# Musify

Musify is an early-beta, free and open-source native Windows video player. It
plays local files using the bundled libmpv runtime; no account, ads, or network
connection are needed for local playback.

## Download for Windows

Download and extract [`Musify-Windows-x64.zip`](dist/Musify-Windows-x64.zip),
then run `Musify-Beta.exe`. Keep `libmpv-2.dll` in the same folder as the
executable. The ZIP also contains the licenses, third-party notices, and
checksums. This portable package is large because it includes libmpv and its
video codec support.

## Current beta

- Recursively scan folders for common video containers, including MP4, MKV,
  WebM, AVI, MOV, WMV, MPEG, and TS.
- Drag video files or folders from File Explorer into the app. Dropped files
  with less common extensions are also passed to libmpv for playback.
- Search the indexed library by file name and organize videos into local
  playlists.
- Play, pause, stop, skip, seek, adjust volume, shuffle, and repeat.
- Store library folders and playlists locally in
  `%APPDATA%\Musify\library.json`.
- Use Space to play/pause and Left/Right to seek.

Musify does not literally support every video format. Playback depends on the
container, codecs, and features enabled in the bundled libmpv build. This is an
early beta; broad codec coverage is provided by libmpv, but some files may not
play. The app scans by common file extensions, while drag-and-drop can attempt
other files directly.

## Build on Windows

Install the Rust stable toolchain and Visual Studio 2022 C++ build tools. From
PowerShell in this repository:

```powershell
rustup target add x86_64-pc-windows-msvc
cargo build --release --target x86_64-pc-windows-msvc
.\target\x86_64-pc-windows-msvc\release\Musify-Beta.exe
```

For playback during development, place the x64 GPL `libmpv-2.dll` from the
official [mpv v0.42.0 release](https://github.com/mpv-player/mpv/releases/tag/v0.42.0)
beside the executable. The release ZIP workflow downloads the pinned asset and
verifies its SHA-256 before packaging it.

## Project layout

- `src/main.rs` — Win32 window, controls, input, and event routing
- `src/video.rs` — dynamically loaded libmpv API and playback controls
- `src/library.rs` — local video-folder scanning
- `src/storage.rs` — JSON persistence in the user's AppData directory
- `.github/workflows/windows.yml` — Windows build and portable ZIP packaging

## License

Musify is licensed under the GNU GPL version 2 or (at your option) any later
version. See [LICENSE](LICENSE). The bundled libmpv runtime is GPL-licensed;
see [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt) and the included
`LICENSE.GPL.txt` for its license and source information.
