#define WIN32_LEAN_AND_MEAN
#define NOMINMAX

#include <windows.h>
#include <commctrl.h>
#include <mmsystem.h>
#include <shlobj.h>

#include <algorithm>
#include <cwctype>
#include <filesystem>
#include <string>
#include <vector>

#pragma comment(lib, "comctl32.lib")
#pragma comment(lib, "winmm.lib")
#pragma comment(lib, "ole32.lib")

namespace fs = std::filesystem;

namespace {

constexpr wchar_t kWindowClass[] = L"MusifyWindow";

HWND gTrackList = nullptr;
HWND gStatus = nullptr;
HWND gPlayButton = nullptr;
HWND gStopButton = nullptr;
HWND gPreviousButton = nullptr;
HWND gNextButton = nullptr;
HWND gVolume = nullptr;

std::vector<fs::path> gTracks;
std::vector<std::wstring> gTrackTitles;
std::wstring gOpenTrack;
int gCurrentTrack = -1;
bool gIsPaused = false;
bool gShouldAdvanceTrack = true;

std::wstring Lower(std::wstring value) {
    std::transform(value.begin(), value.end(), value.begin(),
                   [](wchar_t ch) { return static_cast<wchar_t>(std::towlower(ch)); });
    return value;
}

bool IsSupportedTrack(const fs::path& path) {
    static const std::vector<std::wstring> supported = {
        L".aac", L".flac", L".m4a", L".mp3", L".ogg", L".wav", L".wma"
    };
    const std::wstring extension = Lower(path.extension().wstring());
    return std::find(supported.begin(), supported.end(), extension) != supported.end();
}

std::wstring MciError(DWORD error) {
    wchar_t buffer[512]{};
    mciGetErrorStringW(error, buffer, 512);
    return buffer;
}

void SetStatus(const std::wstring& text) {
    if (gStatus != nullptr) {
        SetWindowTextW(gStatus, text.c_str());
    }
}

void CloseTrack() {
    mciSendStringW(L"close musify_track", nullptr, 0, nullptr);
    gOpenTrack.clear();
    gIsPaused = false;
}

bool PlayTrack(int index) {
    if (index < 0 || index >= static_cast<int>(gTracks.size())) {
        return false;
    }

    CloseTrack();
    gShouldAdvanceTrack = true;
    gCurrentTrack = index;
    gOpenTrack = gTracks[index].wstring();

    std::wstring escapedPath = gOpenTrack;
    for (std::size_t position = 0;
         (position = escapedPath.find(L"\"", position)) != std::wstring::npos;
         position += 2) {
        escapedPath.replace(position, 1, L"\"\"");
    }
    std::wstring command = L"open \"" + escapedPath +
                           L"\" alias musify_track";
    MCIERROR error = mciSendStringW(command.c_str(), nullptr, 0, nullptr);
    if (error != 0) {
        SetStatus(L"Unable to open: " + gTracks[index].filename().wstring() +
                  L" (" + MciError(error) + L")");
        return false;
    }

    error = mciSendStringW(L"play musify_track notify", nullptr, 0, nullptr);
    if (error != 0) {
        SetStatus(L"Unable to play: " + gTracks[index].filename().wstring());
        CloseTrack();
        return false;
    }

    ListView_SetItemState(gTrackList, index,
                          LVIS_SELECTED | LVIS_FOCUSED,
                          LVIS_SELECTED | LVIS_FOCUSED);
    ListView_EnsureVisible(gTrackList, index, FALSE);
    SetStatus(L"Playing " + gTracks[index].filename().wstring());
    gIsPaused = false;
    return true;
}

void PlaySelected() {
    int index = ListView_GetNextItem(gTrackList, -1, LVNI_SELECTED);
    if (index >= 0) {
        PlayTrack(index);
    }
}

void PauseOrResume() {
    if (gOpenTrack.empty()) {
        PlaySelected();
        return;
    }

    if (gIsPaused) {
        mciSendStringW(L"resume musify_track", nullptr, 0, nullptr);
        gIsPaused = false;
        SetStatus(L"Playing " + gTracks[gCurrentTrack].filename().wstring());
    } else {
        mciSendStringW(L"pause musify_track", nullptr, 0, nullptr);
        gIsPaused = true;
        SetStatus(L"Paused " + gTracks[gCurrentTrack].filename().wstring());
    }
}

void PlayNext() {
    if (gTracks.empty()) {
        return;
    }
    int next = gCurrentTrack + 1;
    if (next >= static_cast<int>(gTracks.size())) {
        next = 0;
    }
    gShouldAdvanceTrack = true;
    PlayTrack(next);
}

void PlayPrevious() {
    if (gTracks.empty()) {
        return;
    }
    int previous = gCurrentTrack - 1;
    if (previous < 0) {
        previous = static_cast<int>(gTracks.size()) - 1;
    }
    gShouldAdvanceTrack = true;
    PlayTrack(previous);
}

void StopTrack() {
    if (gOpenTrack.empty()) {
        return;
    }
    gShouldAdvanceTrack = false;
    mciSendStringW(L"stop musify_track", nullptr, 0, nullptr);
    CloseTrack();
    SetStatus(L"Stopped");
}

void SetVolume(int percent) {
    percent = std::clamp(percent, 0, 100);
    wchar_t command[64];
    swprintf(command, 64, L"setaudio musify_track volume to %d", percent * 10);
    mciSendStringW(command, nullptr, 0, nullptr);
}

void LoadFolder(const fs::path& folder) {
    gTracks.clear();
    gTrackTitles.clear();
    ListView_DeleteAllItems(gTrackList);

    std::error_code error;
    fs::recursive_directory_iterator iterator(
        folder, fs::directory_options::skip_permission_denied, error);
    const fs::recursive_directory_iterator end;

    for (; iterator != end; iterator.increment(error)) {
        if (error) {
            error.clear();
            continue;
        }
        if (!iterator->is_regular_file(error) || error) {
            continue;
        }
        if (IsSupportedTrack(iterator->path())) {
            gTracks.push_back(iterator->path());
        }
    }

    std::sort(gTracks.begin(), gTracks.end(),
              [](const fs::path& a, const fs::path& b) {
                  return Lower(a.filename().wstring()) <
                         Lower(b.filename().wstring());
              });

    for (std::size_t i = 0; i < gTracks.size(); ++i) {
        gTrackTitles.push_back(gTracks[i].filename().wstring());
        LVITEMW item{};
        item.mask = LVIF_TEXT;
        item.iItem = static_cast<int>(i);
        item.pszText = gTrackTitles.back().data();
        ListView_InsertItem(gTrackList, &item);
    }

    gCurrentTrack = -1;
    wchar_t count[128];
    swprintf(count, 128, L"%zu track(s) in %s",
             gTracks.size(), folder.filename().wstring().c_str());
    SetStatus(count);
}

bool ChooseFolder(HWND window) {
    IFileDialog* dialog = nullptr;
    if (FAILED(CoCreateInstance(CLSID_FileOpenDialog, nullptr,
                                CLSCTX_INPROC_SERVER,
                                IID_PPV_ARGS(&dialog)))) {
        return false;
    }

    DWORD options = 0;
    dialog->GetOptions(&options);
    dialog->SetOptions(options | FOS_PICKFOLDERS);

    bool selected = false;
    if (SUCCEEDED(dialog->Show(window))) {
        IShellItem* item = nullptr;
        if (SUCCEEDED(dialog->GetResult(&item))) {
            PWSTR path = nullptr;
            if (SUCCEEDED(item->GetDisplayName(SIGDN_FILESYSPATH, &path))) {
                LoadFolder(fs::path(path));
                CoTaskMemFree(path);
                selected = true;
            }
            item->Release();
        }
    }
    dialog->Release();
    return selected;
}

void LayoutControls(HWND window) {
    RECT client{};
    GetClientRect(window, &client);
    const int width = client.right - client.left;
    const int height = client.bottom - client.top;
    const int buttonWidth = 78;
    const int margin = 12;
    const int controlHeight = 30;
    const int statusHeight = 24;

    MoveWindow(gTrackList, margin, margin, width - 2 * margin,
               height - 3 * margin - controlHeight - statusHeight, TRUE);
    int x = margin;
    MoveWindow(gPreviousButton, x, height - margin - statusHeight - controlHeight,
               buttonWidth, controlHeight, TRUE);
    x += buttonWidth + 6;
    MoveWindow(gPlayButton, x, height - margin - statusHeight - controlHeight,
               buttonWidth, controlHeight, TRUE);
    x += buttonWidth + 6;
    MoveWindow(gStopButton, x, height - margin - statusHeight - controlHeight,
               buttonWidth, controlHeight, TRUE);
    x += buttonWidth + 6;
    MoveWindow(gNextButton, x, height - margin - statusHeight - controlHeight,
               buttonWidth, controlHeight, TRUE);

    const int volumeWidth = 160;
    MoveWindow(gVolume, width - margin - volumeWidth,
               height - margin - statusHeight - controlHeight,
               volumeWidth, controlHeight, TRUE);
    MoveWindow(gStatus, margin, height - statusHeight - 4,
               width - 2 * margin, statusHeight, TRUE);
}

LRESULT CALLBACK WindowProc(HWND window, UINT message, WPARAM wParam, LPARAM lParam) {
    switch (message) {
        case WM_CREATE: {
            INITCOMMONCONTROLSEX controls{};
            controls.dwSize = sizeof(controls);
            controls.dwICC = ICC_LISTVIEW_CLASSES | ICC_STANDARD_CLASSES;
            InitCommonControlsEx(&controls);

            HMENU menu = CreateMenu();
            HMENU file = CreatePopupMenu();
            AppendMenuW(file, MF_STRING, 1001, L"Open Music Folder...");
            AppendMenuW(file, MF_SEPARATOR, 0, nullptr);
            AppendMenuW(file, MF_STRING, 1002, L"Exit");
            AppendMenuW(menu, MF_POPUP, reinterpret_cast<UINT_PTR>(file), L"File");
            SetMenu(window, menu);

            gTrackList = CreateWindowExW(
                WS_EX_CLIENTEDGE, WC_LISTVIEWW, L"",
                WS_CHILD | WS_VISIBLE | LVS_REPORT | LVS_SINGLESEL,
                0, 0, 0, 0, window, reinterpret_cast<HMENU>(2001),
                GetModuleHandleW(nullptr), nullptr);
            ListView_SetExtendedListViewStyle(
                gTrackList, LVS_EX_FULLROWSELECT | LVS_EX_DOUBLEBUFFER);

            LVCOLUMNW column{};
            column.mask = LVCF_TEXT | LVCF_WIDTH;
            column.cx = 500;
            column.pszText = const_cast<wchar_t*>(L"Track");
            ListView_InsertColumn(gTrackList, 0, &column);

            gPreviousButton = CreateWindowW(L"BUTTON", L"Previous",
                WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON,
                0, 0, 0, 0, window, reinterpret_cast<HMENU>(2002),
                GetModuleHandleW(nullptr), nullptr);
            gPlayButton = CreateWindowW(L"BUTTON", L"Play / Pause",
                WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON,
                0, 0, 0, 0, window, reinterpret_cast<HMENU>(2003),
                GetModuleHandleW(nullptr), nullptr);
            gStopButton = CreateWindowW(L"BUTTON", L"Stop",
                WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON,
                0, 0, 0, 0, window, reinterpret_cast<HMENU>(2004),
                GetModuleHandleW(nullptr), nullptr);
            gNextButton = CreateWindowW(L"BUTTON", L"Next",
                WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON,
                0, 0, 0, 0, window, reinterpret_cast<HMENU>(2005),
                GetModuleHandleW(nullptr), nullptr);

            gVolume = CreateWindowExW(
                0, TRACKBAR_CLASSW, L"",
                WS_CHILD | WS_VISIBLE | TBS_HORZ,
                0, 0, 0, 0, window, reinterpret_cast<HMENU>(2006),
                GetModuleHandleW(nullptr), nullptr);
            SendMessageW(gVolume, TBM_SETRANGE, TRUE, MAKELPARAM(0, 100));
            SendMessageW(gVolume, TBM_SETPOS, TRUE, 80);

            gStatus = CreateWindowW(L"STATIC", L"Open a music folder to begin",
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                0, 0, 0, 0, window, reinterpret_cast<HMENU>(2007),
                GetModuleHandleW(nullptr), nullptr);
            return 0;
        }

        case WM_SIZE:
            LayoutControls(window);
            return 0;

        case WM_COMMAND:
            if (HIWORD(wParam) == BN_CLICKED) {
                switch (LOWORD(wParam)) {
                    case 2002: PlayPrevious(); break;
                    case 2003: PauseOrResume(); break;
                    case 2004: StopTrack(); break;
                    case 2005: PlayNext(); break;
                }
            }
            switch (LOWORD(wParam)) {
                case 1001: ChooseFolder(window); break;
                case 1002: PostMessageW(window, WM_CLOSE, 0, 0); break;
            }
            return 0;

        case WM_HSCROLL:
            if (reinterpret_cast<HWND>(lParam) == gVolume) {
                SetVolume(static_cast<int>(SendMessageW(
                    gVolume, TBM_GETPOS, 0, 0)));
            }
            return 0;

        case WM_NOTIFY: {
            const NMHDR* notification =
                reinterpret_cast<const NMHDR*>(lParam);
            if (notification->hwndFrom == gTrackList &&
                notification->code == NM_DBLCLK) {
                PlaySelected();
            }
            return 0;
        }

        case MM_MCINOTIFY:
            if (wParam == MCI_NOTIFY_SUCCESSFUL &&
                gShouldAdvanceTrack &&
                !gTracks.empty()) {
                gShouldAdvanceTrack = false;
                PlayNext();
            }
            return 0;

        case WM_DESTROY:
            StopTrack();
            PostQuitMessage(0);
            return 0;
    }
    return DefWindowProcW(window, message, wParam, lParam);
}

}  // namespace

int WINAPI wWinMain(HINSTANCE instance, HINSTANCE, PWSTR, int showCommand) {
    if (FAILED(CoInitializeEx(nullptr, COINIT_APARTMENTTHREADED))) {
        return 1;
    }

    WNDCLASSEXW windowClass{};
    windowClass.cbSize = sizeof(windowClass);
    windowClass.lpfnWndProc = WindowProc;
    windowClass.hInstance = instance;
    windowClass.hCursor = LoadCursorW(nullptr, IDC_ARROW);
    windowClass.hbrBackground = reinterpret_cast<HBRUSH>(COLOR_WINDOW + 1);
    windowClass.lpszClassName = kWindowClass;
    windowClass.hIcon = LoadIconW(nullptr, IDI_APPLICATION);

    if (!RegisterClassExW(&windowClass)) {
        CoUninitialize();
        return 1;
    }

    HWND window = CreateWindowExW(
        0, kWindowClass, L"Musify Beta",
        WS_OVERLAPPEDWINDOW,
        CW_USEDEFAULT, CW_USEDEFAULT, 900, 600,
        nullptr, nullptr, instance, nullptr);

    if (window == nullptr) {
        CoUninitialize();
        return 1;
    }

    ShowWindow(window, showCommand);
    UpdateWindow(window);

    MSG message{};
    while (GetMessageW(&message, nullptr, 0, 0) > 0) {
        TranslateMessage(&message);
        DispatchMessageW(&message);
    }

    CoUninitialize();
    return static_cast<int>(message.wParam);
}
