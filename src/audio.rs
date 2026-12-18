use std::ffi::c_void;
use std::path::Path;

type Hwnd = *mut c_void;

#[link(name = "winmm")]
unsafe extern "system" {
    fn mciSendStringW(
        command: *const u16,
        return_string: *mut u16,
        return_length: u32,
        callback: Hwnd,
    ) -> u32;
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

fn send(command: &str, window: Hwnd) -> bool {
    let command = wide(command);
    unsafe { mciSendStringW(command.as_ptr(), std::ptr::null_mut(), 0, window) == 0 }
}

pub struct Player {
    open: bool,
    paused: bool,
    volume: u32,
}

impl Player {
    pub fn new() -> Self {
        Self {
            open: false,
            paused: false,
            volume: 800,
        }
    }

    pub fn play(&mut self, path: &Path, window: Hwnd) -> Result<(), String> {
        self.stop();
        let escaped = path.to_string_lossy().replace('"', "\"\"");
        let command = format!("open \"{escaped}\" alias musify_track");
        if !send(&command, std::ptr::null_mut()) {
            return Err("Windows could not open this audio file".into());
        }
        self.open = true;
        send(
            "set musify_track time format milliseconds",
            std::ptr::null_mut(),
        );
        let command = format!("setaudio musify_track volume to {}", self.volume.min(1000));
        send(&command, std::ptr::null_mut());
        if !send("play musify_track notify", window) {
            self.stop();
            return Err("Windows could not play this audio format".into());
        }
        self.paused = false;
        Ok(())
    }

    pub fn pause_or_resume(&mut self) {
        if !self.open {
            return;
        }
        if self.paused {
            if send("resume musify_track", std::ptr::null_mut()) {
                self.paused = false;
            }
        } else if send("pause musify_track", std::ptr::null_mut()) {
            self.paused = true;
        }
    }

    pub fn stop(&mut self) {
        if self.open {
            send("stop musify_track", std::ptr::null_mut());
            send("close musify_track", std::ptr::null_mut());
        }
        self.open = false;
        self.paused = false;
    }

    pub fn seek(&mut self, milliseconds: u32, window: Hwnd) {
        if !self.open {
            return;
        }
        if send(
            &format!("seek musify_track to {milliseconds}"),
            std::ptr::null_mut(),
        ) && !self.paused
        {
            send("play musify_track notify", window);
        }
    }

    pub fn position(&self) -> u32 {
        self.status("position")
    }

    pub fn duration(&self) -> u32 {
        self.status("length")
    }

    fn status(&self, property: &str) -> u32 {
        if !self.open {
            return 0;
        }
        let command = wide(&format!("status musify_track {property}"));
        let mut result = [0u16; 64];
        let code = unsafe {
            mciSendStringW(
                command.as_ptr(),
                result.as_mut_ptr(),
                64,
                std::ptr::null_mut(),
            )
        };
        if code != 0 {
            return 0;
        }
        String::from_utf16_lossy(&result)
            .trim_matches(char::from(0))
            .parse()
            .unwrap_or(0)
    }

    pub fn set_volume(&mut self, percent: u32) {
        self.volume = percent.min(100) * 10;
        if self.open {
            send(
                &format!("setaudio musify_track volume to {}", self.volume),
                std::ptr::null_mut(),
            );
        }
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn is_paused(&self) -> bool {
        self.paused
    }
}

impl Default for Player {
    fn default() -> Self {
        Self::new()
    }
}
