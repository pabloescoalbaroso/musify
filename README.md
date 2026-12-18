I'm developing Musify, a free and open source music application, similar in purpose to Spotify but built to be open and freely available. The app is designed to run natively on Windows.

Development started a few weeks ago. The project is in its early stages, the repository was created recently, and SOME parts of the code have been released. The planned first release is February 2027.

The project is currently in its first beta. We are trying our best to make Musify available for free on mobile as well.

The application is written in C++. The beta provides a native Windows window with folder browsing, a track library, playback controls, and volume control. It is free and open source.

## Building the beta

Musify requires Windows 10 or newer, CMake 3.16 or newer, and a C++17 compiler such as Visual Studio 2022.

```powershell
cmake -S . -B build
cmake --build build --config Release
```

The executable is created only in the local build directory. Source code and project files are kept in this repository.

I chose to make Musify open source because it is the best thing to do for an open source project. I intend to maintain the project after the first release and to keep it free for users.
