Musify Windows x64 beta
=======================

1. Extract every file in this ZIP to a folder.
2. Double-click Musify-Beta.exe.
3. Choose Add folder to scan your local music, or drag files/folders into the
   app window.
4. Search by song file name, then double-click a result or select it and press
   Play.
5. To search YouTube, enter a title and press Search YouTube. YouTube opens in
   your browser, where playback happens on the official site.

This is a portable app; no installer or additional Musify DLLs are required.
It uses Windows system audio support, so codec availability can affect playback.
Settings are stored in %APPDATA%\Musify.
YouTube search uses the public website and needs no API key; Musify does not
download or extract YouTube audio.

SHA256SUMS.txt contains the executable checksum. Verify it from PowerShell with:

  (Get-FileHash .\Musify-Beta.exe -Algorithm SHA256).Hash

Compare the result with the Musify-Beta.exe entry in SHA256SUMS.txt.
