#![windows_subsystem = "windows"]

mod audio;
mod library;
mod storage;

use audio::Player;
use library::Track;
use std::ffi::c_void;
use std::path::{Path, PathBuf};

type Handle = *mut c_void;
type Hwnd = Handle;
type Hinstance = Handle;
type Wparam = usize;
type Lparam = isize;
type Lresult = isize;

const WS_OVERLAPPEDWINDOW: u32 = 0x00cf_0000;
const WS_VISIBLE: u32 = 0x1000_0000;
const WS_CHILD: u32 = 0x4000_0000;
const WS_BORDER: u32 = 0x0080_0000;
const WS_VSCROLL: u32 = 0x0020_0000;
const ES_AUTOHSCROLL: u32 = 0x0080;
const BS_PUSHBUTTON: u32 = 0;
const LBS_NOTIFY: u32 = 0x0001;
const CBS_DROPDOWNLIST: u32 = 0x0003;
const TBS_HORZ: u32 = 0;
const TBS_NOTICKS: u32 = 0x0010;
const COLOR_WINDOW: usize = 5;

const WM_CREATE: u32 = 0x0001;
const WM_DESTROY: u32 = 0x0002;
const WM_SIZE: u32 = 0x0005;
const WM_COMMAND: u32 = 0x0111;
const WM_HSCROLL: u32 = 0x0114;
const WM_TIMER: u32 = 0x0113;
const WM_KEYDOWN: u32 = 0x0100;
const WM_DROPFILES: u32 = 0x0233;
const MM_MCINOTIFY: u32 = 0x03b9;
const MCI_NOTIFY_SUCCESSFUL: usize = 1;
const EN_CHANGE: usize = 0x0300;
const LBN_DBLCLK: usize = 2;
const CBN_SELCHANGE: usize = 1;
const LB_RESETCONTENT: u32 = 0x0184;
const LB_ADDSTRING: u32 = 0x0180;
const LB_GETCURSEL: u32 = 0x0188;
const CB_RESETCONTENT: u32 = 0x014b;
const CB_ADDSTRING: u32 = 0x0143;
const CB_GETCURSEL: u32 = 0x0147;
const CB_GETLBTEXT: u32 = 0x0148;
const CB_SETCURSEL: u32 = 0x014e;
const TBM_SETRANGE: u32 = 0x0406;
const TBM_SETPOS: u32 = 0x0405;
const TBM_GETPOS: u32 = 0x0400;
const TB_THUMBTRACK: usize = 5;
const TB_THUMBPOSITION: usize = 4;
const TB_ENDTRACK: usize = 8;
const ID_SEARCH: usize = 1001;
const ID_FOLDER: usize = 1002;
const ID_PLAYLISTS: usize = 1003;
const ID_PLAYLIST_NAME: usize = 1004;
const ID_CREATE_PLAYLIST: usize = 1005;
const ID_ADD_PLAYLIST: usize = 1006;
const ID_TRACKS: usize = 1007;
const ID_QUEUE: usize = 1008;
const ID_QUEUE_ADD: usize = 1009;
const ID_QUEUE_CLEAR: usize = 1010;
const ID_PREVIOUS: usize = 1011;
const ID_PLAY: usize = 1012;
const ID_STOP: usize = 1013;
const ID_NEXT: usize = 1014;
const ID_SHUFFLE: usize = 1015;
const ID_REPEAT: usize = 1016;
const ID_SEEK: usize = 1017;
const ID_VOLUME: usize = 1018;
const ID_MUTE: usize = 1019;
const APP_TIMER: usize = 1;

#[repr(C)]
struct Point {
    x: i32,
    y: i32,
}

#[repr(C)]
struct Message {
    hwnd: Hwnd,
    message: u32,
    wparam: Wparam,
    lparam: Lparam,
    time: u32,
    point: Point,
    private: u32,
}

type WindowProc = unsafe extern "system" fn(Hwnd, u32, Wparam, Lparam) -> Lresult;

#[repr(C)]
struct WindowClass {
    style: u32,
    procedure: Option<WindowProc>,
    class_extra: i32,
    window_extra: i32,
    instance: Hinstance,
    icon: Handle,
    cursor: Handle,
    background: Handle,
    menu_name: *const u16,
    class_name: *const u16,
}

#[repr(C)]
struct BrowseInfo {
    owner: Hwnd,
    root: Handle,
    display_name: *mut u16,
    title: *const u16,
    flags: u32,
    callback: Option<unsafe extern "system" fn(Hwnd, u32, Lparam, Lparam) -> i32>,
    param: Lparam,
    image: i32,
}

#[link(name = "user32")]
unsafe extern "system" {
    fn RegisterClassW(class: *const WindowClass) -> u16;
    fn CreateWindowExW(
        ex_style: u32,
        class_name: *const u16,
        window_name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: Hwnd,
        menu: Handle,
        instance: Hinstance,
        param: Handle,
    ) -> Hwnd;
    fn DefWindowProcW(hwnd: Hwnd, message: u32, wparam: Wparam, lparam: Lparam) -> Lresult;
    fn GetMessageW(message: *mut Message, hwnd: Hwnd, min: u32, max: u32) -> i32;
    fn TranslateMessage(message: *const Message) -> i32;
    fn DispatchMessageW(message: *const Message) -> Lresult;
    fn PostQuitMessage(code: i32);
    fn ShowWindow(hwnd: Hwnd, command: i32) -> i32;
    fn UpdateWindow(hwnd: Hwnd) -> i32;
    fn GetModuleHandleW(name: *const u16) -> Hinstance;
    fn LoadCursorW(instance: Hinstance, name: *const u16) -> Handle;
    fn SendMessageW(hwnd: Hwnd, message: u32, wparam: Wparam, lparam: Lparam) -> Lresult;
    fn SetWindowTextW(hwnd: Hwnd, text: *const u16) -> i32;
    fn GetWindowTextLengthW(hwnd: Hwnd) -> i32;
    fn GetWindowTextW(hwnd: Hwnd, text: *mut u16, max: i32) -> i32;
    fn GetDlgItem(hwnd: Hwnd, id: i32) -> Hwnd;
    fn MoveWindow(hwnd: Hwnd, x: i32, y: i32, width: i32, height: i32, repaint: i32) -> i32;
    fn GetClientRect(hwnd: Hwnd, rect: *mut Rect) -> i32;
    fn SetTimer(hwnd: Hwnd, id: usize, interval: u32, callback: Handle) -> usize;
    fn KillTimer(hwnd: Hwnd, id: usize) -> i32;
    fn GetKeyState(key: i32) -> i16;
    fn SetFocus(hwnd: Hwnd) -> Hwnd;
    fn GetFocus() -> Hwnd;
    fn GetClassNameW(hwnd: Hwnd, name: *mut u16, max: i32) -> i32;
}

#[repr(C)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[link(name = "comctl32")]
unsafe extern "system" {
    fn InitCommonControls();
}

#[link(name = "shell32")]
unsafe extern "system" {
    fn SHBrowseForFolderW(info: *mut BrowseInfo) -> Handle;
    fn SHGetPathFromIDListW(item: Handle, path: *mut u16) -> i32;
    fn DragAcceptFiles(hwnd: Hwnd, accept: i32);
    fn DragQueryFileW(drop: Handle, index: u32, path: *mut u16, length: u32) -> u32;
    fn DragFinish(drop: Handle);
}

#[link(name = "ole32")]
unsafe extern "system" {
    fn CoTaskMemFree(memory: Handle);
}

static mut APP: *mut App = std::ptr::null_mut();

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe fn make_control(parent: Hwnd, class: &str, text: &str, style: u32, id: usize) -> Hwnd {
    let class = wide(class);
    let text = wide(text);
    CreateWindowExW(
        0,
        class.as_ptr(),
        text.as_ptr(),
        WS_CHILD | WS_VISIBLE | style,
        0,
        0,
        0,
        0,
        parent,
        id as Handle,
        GetModuleHandleW(std::ptr::null()),
        std::ptr::null_mut(),
    )
}

unsafe fn set_text(hwnd: Hwnd, text: &str) {
    SetWindowTextW(hwnd, wide(text).as_ptr());
}

unsafe fn read_text(hwnd: Hwnd) -> String {
    let length = GetWindowTextLengthW(hwnd).max(0) as usize;
    let mut buffer = vec![0u16; length + 1];
    let read = GetWindowTextW(hwnd, buffer.as_mut_ptr(), buffer.len() as i32).max(0) as usize;
    String::from_utf16_lossy(&buffer[..read])
}

struct App {
    window: Hwnd,
    search: Hwnd,
    playlists: Hwnd,
    playlist_name: Hwnd,
    tracks_list: Hwnd,
    queue_list: Hwnd,
    status: Hwnd,
    seek: Hwnd,
    volume: Hwnd,
    play_button: Hwnd,
    tracks: Vec<Track>,
    visible: Vec<usize>,
    queue: Vec<PathBuf>,
    data: storage::AppData,
    player: Player,
    current: Option<usize>,
    repeat: u8,
    shuffle: bool,
    muted: bool,
    volume_value: u32,
    seeking: bool,
    active_playlist: String,
}

impl App {
    unsafe fn create(window: Hwnd) -> Self {
        let mut app = Self {
            window,
            search: std::ptr::null_mut(),
            playlists: std::ptr::null_mut(),
            playlist_name: std::ptr::null_mut(),
            tracks_list: std::ptr::null_mut(),
            queue_list: std::ptr::null_mut(),
            status: std::ptr::null_mut(),
            seek: std::ptr::null_mut(),
            volume: std::ptr::null_mut(),
            play_button: std::ptr::null_mut(),
            tracks: Vec::new(),
            visible: Vec::new(),
            queue: Vec::new(),
            data: storage::load(),
            player: Player::new(),
            current: None,
            repeat: 0,
            shuffle: false,
            muted: false,
            volume_value: 80,
            seeking: false,
            active_playlist: String::new(),
        };
        app.create_controls();
        app.refresh_playlists();
        let roots = app.data.folders.clone();
        for folder in roots {
            if folder.is_dir() {
                app.scan_folder(&folder, false);
            }
        }
        app.refresh_tracks();
        SetTimer(window, APP_TIMER, 250, std::ptr::null_mut());
        app
    }

    unsafe fn create_controls(&mut self) {
        self.search = make_control(
            self.window,
            "EDIT",
            "",
            ES_AUTOHSCROLL | WS_BORDER,
            ID_SEARCH,
        );
        self.playlists = make_control(
            self.window,
            "COMBOBOX",
            "",
            CBS_DROPDOWNLIST | WS_VSCROLL,
            ID_PLAYLISTS,
        );
        self.playlist_name = make_control(
            self.window,
            "EDIT",
            "",
            ES_AUTOHSCROLL | WS_BORDER,
            ID_PLAYLIST_NAME,
        );
        self.tracks_list = make_control(
            self.window,
            "LISTBOX",
            "",
            LBS_NOTIFY | WS_BORDER | WS_VSCROLL,
            ID_TRACKS,
        );
        self.queue_list = make_control(
            self.window,
            "LISTBOX",
            "",
            LBS_NOTIFY | WS_BORDER | WS_VSCROLL,
            ID_QUEUE,
        );
        self.status = make_control(
            self.window,
            "STATIC",
            "Choose a music folder to get started",
            0,
            0,
        );
        self.seek = make_control(
            self.window,
            "msctls_trackbar32",
            "",
            TBS_HORZ | TBS_NOTICKS,
            ID_SEEK,
        );
        self.volume = make_control(
            self.window,
            "msctls_trackbar32",
            "",
            TBS_HORZ | TBS_NOTICKS,
            ID_VOLUME,
        );
        self.play_button = make_control(self.window, "BUTTON", "Play", BS_PUSHBUTTON, ID_PLAY);

        make_control(
            self.window,
            "BUTTON",
            "Add folder",
            BS_PUSHBUTTON,
            ID_FOLDER,
        );
        make_control(
            self.window,
            "BUTTON",
            "Create playlist",
            BS_PUSHBUTTON,
            ID_CREATE_PLAYLIST,
        );
        make_control(
            self.window,
            "BUTTON",
            "Add to playlist",
            BS_PUSHBUTTON,
            ID_ADD_PLAYLIST,
        );
        make_control(
            self.window,
            "BUTTON",
            "Queue selected",
            BS_PUSHBUTTON,
            ID_QUEUE_ADD,
        );
        make_control(
            self.window,
            "BUTTON",
            "Clear queue",
            BS_PUSHBUTTON,
            ID_QUEUE_CLEAR,
        );
        make_control(
            self.window,
            "BUTTON",
            "Previous",
            BS_PUSHBUTTON,
            ID_PREVIOUS,
        );
        make_control(self.window, "BUTTON", "Stop", BS_PUSHBUTTON, ID_STOP);
        make_control(self.window, "BUTTON", "Next", BS_PUSHBUTTON, ID_NEXT);
        make_control(
            self.window,
            "BUTTON",
            "Shuffle: off",
            BS_PUSHBUTTON,
            ID_SHUFFLE,
        );
        make_control(
            self.window,
            "BUTTON",
            "Repeat: off",
            BS_PUSHBUTTON,
            ID_REPEAT,
        );
        make_control(self.window, "BUTTON", "Mute", BS_PUSHBUTTON, ID_MUTE);
        SendMessageW(self.seek, TBM_SETRANGE, 1, (1000isize) << 16);
        SendMessageW(self.volume, TBM_SETRANGE, 1, (100isize) << 16);
        SendMessageW(self.volume, TBM_SETPOS, 1, self.volume_value as isize);
        DragAcceptFiles(self.window, 1);
    }

    unsafe fn layout(&self) {
        let mut rect = Rect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        GetClientRect(self.window, &mut rect);
        let width = rect.right - rect.left;
        let height = rect.bottom - rect.top;
        let margin = 12;
        let queue_width = (width / 4).clamp(190, 300);
        MoveWindow(self.search, margin, 10, width / 4, 28, 1);
        MoveWindow(
            GetDlgItem(self.window, ID_FOLDER as i32),
            width / 4 + 22,
            10,
            100,
            28,
            1,
        );
        MoveWindow(self.playlists, width / 4 + 130, 10, 150, 200, 1);
        MoveWindow(self.playlist_name, width / 4 + 290, 10, 130, 28, 1);
        MoveWindow(
            GetDlgItem(self.window, ID_CREATE_PLAYLIST as i32),
            width / 4 + 428,
            10,
            105,
            28,
            1,
        );
        MoveWindow(
            GetDlgItem(self.window, ID_ADD_PLAYLIST as i32),
            width / 4 + 540,
            10,
            115,
            28,
            1,
        );
        MoveWindow(
            GetDlgItem(self.window, ID_QUEUE_ADD as i32),
            width / 4 + 662,
            10,
            110,
            28,
            1,
        );
        let list_height = (height - 160).max(100);
        MoveWindow(
            self.tracks_list,
            margin,
            50,
            width - queue_width - 3 * margin,
            list_height,
            1,
        );
        MoveWindow(
            GetDlgItem(self.window, ID_QUEUE_CLEAR as i32),
            width - queue_width - margin,
            50,
            queue_width,
            26,
            1,
        );
        MoveWindow(
            self.queue_list,
            width - queue_width - margin,
            80,
            queue_width,
            list_height - 30,
            1,
        );
        let controls_y = height - 90;
        MoveWindow(
            GetDlgItem(self.window, ID_PREVIOUS as i32),
            margin,
            controls_y,
            76,
            30,
            1,
        );
        MoveWindow(self.play_button, margin + 82, controls_y, 66, 30, 1);
        MoveWindow(
            GetDlgItem(self.window, ID_STOP as i32),
            margin + 154,
            controls_y,
            58,
            30,
            1,
        );
        MoveWindow(
            GetDlgItem(self.window, ID_NEXT as i32),
            margin + 218,
            controls_y,
            60,
            30,
            1,
        );
        MoveWindow(
            GetDlgItem(self.window, ID_SHUFFLE as i32),
            margin + 284,
            controls_y,
            90,
            30,
            1,
        );
        MoveWindow(
            GetDlgItem(self.window, ID_REPEAT as i32),
            margin + 380,
            controls_y,
            90,
            30,
            1,
        );
        MoveWindow(
            self.seek,
            margin + 476,
            controls_y,
            (width - 790).max(100),
            30,
            1,
        );
        MoveWindow(self.volume, width - 250, controls_y, 160, 30, 1);
        MoveWindow(
            GetDlgItem(self.window, ID_MUTE as i32),
            width - 80,
            controls_y,
            68,
            30,
            1,
        );
        MoveWindow(self.status, margin, height - 48, width - 2 * margin, 24, 1);
    }

    unsafe fn status(&self, message: &str) {
        set_text(self.status, message);
    }

    unsafe fn scan_folder(&mut self, folder: &Path, persist: bool) {
        if !folder.is_dir() {
            self.status("That location is not a folder");
            return;
        }
        if persist && !self.data.folders.iter().any(|path| path == folder) {
            self.data.folders.push(folder.to_path_buf());
        }
        self.status(&format!("Scanning {}...", folder.display()));
        for track in library::scan(folder) {
            if !self
                .tracks
                .iter()
                .any(|existing| existing.path == track.path)
            {
                self.tracks.push(track);
            }
        }
        self.tracks.sort_by_key(|track| track.title.to_lowercase());
        if persist {
            self.save();
        }
        self.refresh_tracks();
        self.status(&format!("{} songs in your library", self.tracks.len()));
    }

    unsafe fn add_file(&mut self, path: PathBuf, play: bool) {
        if !library::supported(&path) {
            return;
        }
        let index = if let Some(index) = self.tracks.iter().position(|track| track.path == path) {
            index
        } else {
            let Some(title) = path.file_stem() else {
                return;
            };
            self.tracks.push(Track {
                path: path.clone(),
                title: title.to_string_lossy().into_owned(),
            });
            self.tracks.len() - 1
        };
        self.refresh_tracks();
        if play {
            self.play_index(index);
        }
    }

    unsafe fn refresh_tracks(&mut self) {
        SendMessageW(self.tracks_list, LB_RESETCONTENT, 0, 0);
        self.visible.clear();
        let query = read_text(self.search).to_lowercase();
        let allowed = self.data.playlists.get(&self.active_playlist);
        for (index, track) in self.tracks.iter().enumerate() {
            if !query.is_empty() && !track.title.to_lowercase().contains(&query) {
                continue;
            }
            if let Some(paths) = allowed {
                if !paths
                    .iter()
                    .any(|path| path == &track.path.to_string_lossy())
                {
                    continue;
                }
            }
            let row = if self.active_playlist.is_empty() || allowed.is_some() {
                track.title.clone()
            } else {
                continue;
            };
            SendMessageW(
                self.tracks_list,
                LB_ADDSTRING,
                0,
                wide(&row).as_ptr() as isize,
            );
            self.visible.push(index);
        }
    }

    unsafe fn refresh_playlists(&mut self) {
        SendMessageW(self.playlists, CB_RESETCONTENT, 0, 0);
        SendMessageW(
            self.playlists,
            CB_ADDSTRING,
            0,
            wide("All songs").as_ptr() as isize,
        );
        for name in self.data.playlists.keys() {
            SendMessageW(
                self.playlists,
                CB_ADDSTRING,
                0,
                wide(name).as_ptr() as isize,
            );
        }
        SendMessageW(self.playlists, CB_SETCURSEL, 0, 0);
        self.active_playlist.clear();
    }

    unsafe fn refresh_queue(&mut self) {
        SendMessageW(self.queue_list, LB_RESETCONTENT, 0, 0);
        for path in &self.queue {
            let title = path.file_stem().unwrap_or_default().to_string_lossy();
            SendMessageW(
                self.queue_list,
                LB_ADDSTRING,
                0,
                wide(&title).as_ptr() as isize,
            );
        }
    }

    unsafe fn save(&self) {
        if let Err(error) = storage::save(&self.data) {
            self.status(&format!("Could not save settings: {error}"));
        }
    }

    unsafe fn selected_track(&self) -> Option<usize> {
        let row = SendMessageW(self.tracks_list, LB_GETCURSEL, 0, 0);
        self.visible.get(row as usize).copied()
    }

    unsafe fn play_index(&mut self, index: usize) {
        let Some(track) = self.tracks.get(index) else {
            return;
        };
        let path = track.path.clone();
        let title = track.title.clone();
        match self.player.play(&path, self.window) {
            Ok(()) => {
                self.current = Some(index);
                self.status(&format!("Playing {title}"));
                set_text(self.play_button, "Pause");
            }
            Err(error) => self.status(&error),
        }
    }

    unsafe fn play_next(&mut self) {
        if !self.queue.is_empty() {
            let path = self.queue.remove(0);
            self.refresh_queue();
            self.add_file(path, true);
            return;
        }
        if self.tracks.is_empty() {
            return;
        }
        let next = if self.shuffle {
            ((self.player.position() as usize).wrapping_add(1)) % self.tracks.len()
        } else {
            self.current.map_or(0, |index| index + 1)
        };
        if next >= self.tracks.len() {
            if self.repeat != 2 {
                self.player.stop();
                set_text(self.play_button, "Play");
                self.status("Playback complete");
                return;
            }
            self.play_index(0);
        } else {
            self.play_index(next);
        }
    }

    unsafe fn command(&mut self, id: usize, notification: usize) {
        match id {
            ID_FOLDER => {
                if let Some(folder) = choose_folder(self.window) {
                    self.scan_folder(&folder, true);
                }
            }
            ID_CREATE_PLAYLIST => {
                let name = read_text(self.playlist_name).trim().to_string();
                if name.is_empty() {
                    self.status("Enter a playlist name first");
                } else if self.data.playlists.contains_key(&name) {
                    self.status("That playlist already exists");
                } else {
                    self.data.playlists.insert(name.clone(), Vec::new());
                    self.save();
                    self.refresh_playlists();
                    self.status(&format!("Created playlist {name}"));
                }
            }
            ID_ADD_PLAYLIST => {
                if self.active_playlist.is_empty() {
                    self.status("Choose a playlist first");
                } else if let Some(index) = self.selected_track() {
                    let path = self.tracks[index].path.to_string_lossy().into_owned();
                    let entries = self
                        .data
                        .playlists
                        .entry(self.active_playlist.clone())
                        .or_default();
                    if !entries.contains(&path) {
                        entries.push(path);
                        self.save();
                        self.status("Added song to playlist");
                    }
                }
            }
            ID_PLAYLISTS if notification == CBN_SELCHANGE => {
                let selection = SendMessageW(self.playlists, CB_GETCURSEL, 0, 0);
                if selection <= 0 {
                    self.active_playlist.clear();
                } else {
                    let mut name = vec![0u16; 512];
                    SendMessageW(
                        self.playlists,
                        CB_GETLBTEXT,
                        selection as usize,
                        name.as_mut_ptr() as isize,
                    );
                    self.active_playlist = String::from_utf16_lossy(
                        &name[..name.iter().position(|ch| *ch == 0).unwrap_or(name.len())],
                    );
                }
                self.refresh_tracks();
            }
            ID_SEARCH if notification == EN_CHANGE => self.refresh_tracks(),
            ID_QUEUE_ADD => {
                if let Some(index) = self.selected_track() {
                    self.queue.push(self.tracks[index].path.clone());
                    self.refresh_queue();
                    self.status("Added to Up next");
                }
            }
            ID_QUEUE_CLEAR => {
                self.queue.clear();
                self.refresh_queue();
                self.status("Queue cleared");
            }
            ID_PREVIOUS => {
                if self.player.position() > 3000 {
                    self.player.seek(0, self.window);
                } else if let Some(index) = self.current {
                    self.play_index(index.saturating_sub(1));
                }
            }
            ID_PLAY => {
                if self.player.is_open() {
                    self.player.pause_or_resume();
                    if self.player.is_paused() {
                        set_text(self.play_button, "Play");
                    } else {
                        set_text(self.play_button, "Pause");
                    }
                } else if let Some(index) = self.selected_track() {
                    self.play_index(index);
                }
            }
            ID_STOP => {
                self.player.stop();
                set_text(self.play_button, "Play");
                self.status("Stopped");
            }
            ID_NEXT => self.play_next(),
            ID_SHUFFLE => {
                self.shuffle = !self.shuffle;
                set_text(
                    GetDlgItem(self.window, ID_SHUFFLE as i32),
                    if self.shuffle {
                        "Shuffle: on"
                    } else {
                        "Shuffle: off"
                    },
                );
            }
            ID_REPEAT => {
                self.repeat = (self.repeat + 1) % 3;
                let text = match self.repeat {
                    1 => "Repeat: one",
                    2 => "Repeat: all",
                    _ => "Repeat: off",
                };
                set_text(GetDlgItem(self.window, ID_REPEAT as i32), text);
            }
            ID_MUTE => {
                self.muted = !self.muted;
                self.player
                    .set_volume(if self.muted { 0 } else { self.volume_value });
                set_text(
                    GetDlgItem(self.window, ID_MUTE as i32),
                    if self.muted { "Unmute" } else { "Mute" },
                );
            }
            ID_TRACKS if notification == LBN_DBLCLK => {
                if let Some(index) = self.selected_track() {
                    self.play_index(index);
                }
            }
            ID_QUEUE if notification == LBN_DBLCLK => {
                let row = SendMessageW(self.queue_list, LB_GETCURSEL, 0, 0) as usize;
                if row < self.queue.len() {
                    let path = self.queue.remove(row);
                    self.refresh_queue();
                    self.add_file(path, true);
                }
            }
            _ => {}
        }
    }

    unsafe fn timer(&mut self) {
        if self.player.is_open() && !self.seeking {
            let length = self.player.duration();
            if length > 0 {
                let position = self.player.position().min(length) as u64;
                SendMessageW(
                    self.seek,
                    TBM_SETPOS,
                    1,
                    (position.saturating_mul(1000) / length as u64) as isize,
                );
            }
        }
    }
}

unsafe fn choose_folder(owner: Hwnd) -> Option<PathBuf> {
    let title = wide("Choose a music folder");
    let mut display = [0u16; 260];
    let mut info = BrowseInfo {
        owner,
        root: std::ptr::null_mut(),
        display_name: display.as_mut_ptr(),
        title: title.as_ptr(),
        flags: 0x0001 | 0x0040,
        callback: None,
        param: 0,
        image: 0,
    };
    let item = SHBrowseForFolderW(&mut info);
    if item.is_null() {
        return None;
    }
    let mut path = vec![0u16; 32768];
    let result = SHGetPathFromIDListW(item, path.as_mut_ptr());
    CoTaskMemFree(item);
    if result == 0 {
        return None;
    }
    let length = path.iter().position(|ch| *ch == 0).unwrap_or(path.len());
    Some(PathBuf::from(String::from_utf16_lossy(&path[..length])))
}

unsafe extern "system" fn window_proc(
    window: Hwnd,
    message: u32,
    wparam: Wparam,
    lparam: Lparam,
) -> Lresult {
    if message == WM_CREATE {
        APP = Box::into_raw(Box::new(App::create(window)));
        return 0;
    }
    if APP.is_null() {
        return DefWindowProcW(window, message, wparam, lparam);
    }
    let app = &mut *APP;
    match message {
        WM_SIZE => app.layout(),
        WM_COMMAND => app.command(wparam & 0xffff, (wparam >> 16) & 0xffff),
        WM_TIMER => app.timer(),
        WM_HSCROLL => {
            let control = lparam as Hwnd;
            if control == app.volume {
                app.volume_value = SendMessageW(app.volume, TBM_GETPOS, 0, 0).clamp(0, 100) as u32;
                if !app.muted {
                    app.player.set_volume(app.volume_value);
                }
            } else if control == app.seek {
                match (wparam >> 16) & 0xffff {
                    TB_THUMBTRACK | TB_THUMBPOSITION => app.seeking = true,
                    TB_ENDTRACK => {
                        app.seeking = false;
                        let position =
                            SendMessageW(app.seek, TBM_GETPOS, 0, 0).clamp(0, 1000) as u32;
                        app.player.seek(
                            ((app.player.duration() as u64 * position as u64) / 1000) as u32,
                            window,
                        );
                    }
                    _ => {}
                }
            }
        }
        WM_DROPFILES => {
            let drop = wparam as Handle;
            let count = DragQueryFileW(drop, u32::MAX, std::ptr::null_mut(), 0);
            for index in 0..count {
                let length = DragQueryFileW(drop, index, std::ptr::null_mut(), 0) as usize;
                let mut path = vec![0u16; length + 1];
                DragQueryFileW(drop, index, path.as_mut_ptr(), path.len() as u32);
                let path = String::from_utf16_lossy(&path[..length]);
                let path = PathBuf::from(path);
                if path.is_dir() {
                    app.scan_folder(&path, true);
                } else {
                    app.add_file(path, true);
                }
            }
            DragFinish(drop);
        }
        MM_MCINOTIFY if wparam == MCI_NOTIFY_SUCCESSFUL => {
            if app.repeat == 1 {
                if let Some(index) = app.current {
                    app.play_index(index);
                }
            } else if app.repeat == 2 || !app.queue.is_empty() {
                app.play_next();
            } else if let Some(index) = app.current {
                if index + 1 < app.tracks.len() {
                    app.play_next();
                } else {
                    app.status("Playback complete");
                    set_text(app.play_button, "Play");
                }
            }
        }
        WM_DESTROY => {
            KillTimer(window, APP_TIMER);
            app.player.stop();
            app.save();
            drop(Box::from_raw(APP));
            APP = std::ptr::null_mut();
            PostQuitMessage(0);
            return 0;
        }
        _ => return DefWindowProcW(window, message, wparam, lparam),
    }
    0
}

fn main() {
    unsafe {
        InitCommonControls();
        let instance = GetModuleHandleW(std::ptr::null());
        let class_name = wide("MusifyRustWindow");
        let class = WindowClass {
            style: 0,
            procedure: Some(window_proc),
            class_extra: 0,
            window_extra: 0,
            instance,
            icon: std::ptr::null_mut(),
            cursor: LoadCursorW(std::ptr::null_mut(), 32512usize as *const u16),
            background: (COLOR_WINDOW + 1) as Handle,
            menu_name: std::ptr::null(),
            class_name: class_name.as_ptr(),
        };
        if RegisterClassW(&class) == 0 {
            return;
        }
        let title = wide("Musify - Free Music Player");
        let window = CreateWindowExW(
            0,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            100,
            100,
            1180,
            760,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            instance,
            std::ptr::null_mut(),
        );
        if window.is_null() {
            return;
        }
        ShowWindow(window, 5);
        UpdateWindow(window);
        let mut message = std::mem::zeroed::<Message>();
        while GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) > 0 {
            if message.message == WM_KEYDOWN {
                let mut class = [0u16; 32];
                GetClassNameW(GetFocus(), class.as_mut_ptr(), class.len() as i32);
                let is_edit = String::from_utf16_lossy(&class)
                    .trim_matches(char::from(0))
                    .eq_ignore_ascii_case("Edit");
                if !is_edit && message.wparam == 0x20 && !APP.is_null() {
                    (*APP).command(ID_PLAY, 0);
                    continue;
                }
                if !is_edit && message.wparam == 0x25 && !APP.is_null() {
                    (*APP)
                        .player
                        .seek((*APP).player.position().saturating_sub(5000), (*APP).window);
                    continue;
                }
                if !is_edit && message.wparam == 0x27 && !APP.is_null() {
                    (*APP)
                        .player
                        .seek((*APP).player.position().saturating_add(5000), (*APP).window);
                    continue;
                }
                if !is_edit
                    && message.wparam == b'F' as usize
                    && GetKeyState(0x11) < 0
                    && !APP.is_null()
                {
                    SetFocus((*APP).search);
                    continue;
                }
            }
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}
