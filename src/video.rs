use std::ffi::{c_char, c_void, CStr, CString};
use std::mem::transmute_copy;
use std::path::Path;

type Handle = *mut c_void;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(name: *const u16) -> Handle;
    fn GetProcAddress(module: Handle, name: *const c_char) -> *mut c_void;
    fn FreeLibrary(module: Handle) -> i32;
}

type MpvCreate = unsafe extern "C" fn() -> Handle;
type MpvSetOptionString = unsafe extern "C" fn(Handle, *const c_char, *const c_char) -> i32;
type MpvInitialize = unsafe extern "C" fn(Handle) -> i32;
type MpvCommand = unsafe extern "C" fn(Handle, *const *const c_char) -> i32;
type MpvGetPropertyString = unsafe extern "C" fn(Handle, *const c_char) -> *mut c_char;
type MpvFree = unsafe extern "C" fn(*mut c_void);
type MpvTerminateDestroy = unsafe extern "C" fn(Handle);
type MpvWaitEvent = unsafe extern "C" fn(Handle, f64) -> *const MpvEvent;

#[repr(C)]
struct MpvEvent {
    event_id: i32,
    error: i32,
    reply_userdata: u64,
    data: *mut c_void,
}

struct Api {
    module: Handle,
    create: MpvCreate,
    set_option_string: MpvSetOptionString,
    initialize: MpvInitialize,
    command: MpvCommand,
    get_property_string: MpvGetPropertyString,
    free: MpvFree,
    terminate_destroy: MpvTerminateDestroy,
    wait_event: MpvWaitEvent,
}

impl Api {
    unsafe fn load() -> Result<Self, String> {
        let name: Vec<u16> = "libmpv-2.dll".encode_utf16().chain(Some(0)).collect();
        let module = LoadLibraryW(name.as_ptr());
        if module.is_null() {
            return Err(
                "Could not load libmpv-2.dll. Keep the bundled video runtime beside Musify.".into(),
            );
        }

        unsafe fn symbol<T: Copy>(module: Handle, name: &'static CStr) -> Result<T, String> {
            let address = GetProcAddress(module, name.as_ptr());
            if address.is_null() {
                return Err(format!(
                    "libmpv is missing symbol {}",
                    name.to_string_lossy()
                ));
            }
            Ok(transmute_copy(&address))
        }

        let result = (|| {
            Ok(Self {
                module,
                create: symbol(module, c"mpv_create")?,
                set_option_string: symbol(module, c"mpv_set_option_string")?,
                initialize: symbol(module, c"mpv_initialize")?,
                command: symbol(module, c"mpv_command")?,
                get_property_string: symbol(module, c"mpv_get_property_string")?,
                free: symbol(module, c"mpv_free")?,
                terminate_destroy: symbol(module, c"mpv_terminate_destroy")?,
                wait_event: symbol(module, c"mpv_wait_event")?,
            })
        })();
        if result.is_err() {
            FreeLibrary(module);
        }
        result
    }

    fn command(&self, context: Handle, args: &[&str]) -> Result<(), String> {
        let strings = args
            .iter()
            .map(|arg| CString::new(*arg).map_err(|_| "Invalid command text".to_string()))
            .collect::<Result<Vec<_>, _>>()?;
        let mut pointers = strings.iter().map(|arg| arg.as_ptr()).collect::<Vec<_>>();
        pointers.push(std::ptr::null());
        let result = unsafe { (self.command)(context, pointers.as_ptr()) };
        if result < 0 {
            Err(format!("libmpv rejected the command (error {result})"))
        } else {
            Ok(())
        }
    }

    fn property(&self, context: Handle, name: &str) -> Option<String> {
        let name = CString::new(name).ok()?;
        let value = unsafe { (self.get_property_string)(context, name.as_ptr()) };
        if value.is_null() {
            return None;
        }
        let text = unsafe { CStr::from_ptr(value) }
            .to_string_lossy()
            .into_owned();
        unsafe { (self.free)(value.cast()) };
        Some(text)
    }

    fn pump_events(&self, context: Handle) {
        for _ in 0..64 {
            let event = unsafe { (self.wait_event)(context, 0.0) };
            if event.is_null() || unsafe { (*event).event_id } == 0 {
                break;
            }
        }
    }
}

pub struct Player {
    api: Option<Api>,
    context: Handle,
    open: bool,
    error: Option<String>,
}

impl Player {
    pub fn new() -> Self {
        Self {
            api: None,
            context: std::ptr::null_mut(),
            open: false,
            error: None,
        }
    }

    pub fn attach(&mut self, video_window: usize) {
        if let Err(error) = self.initialize(video_window) {
            self.error = Some(error);
        }
    }

    fn initialize(&mut self, video_window: usize) -> Result<(), String> {
        let api = unsafe { Api::load()? };
        let context = unsafe { (api.create)() };
        if context.is_null() {
            unsafe { FreeLibrary(api.module) };
            return Err("libmpv could not create a player instance".into());
        }

        let options = [
            ("wid", video_window.to_string()),
            ("force-window", "yes".into()),
            ("keep-open", "yes".into()),
            ("osc", "no".into()),
            ("input-default-bindings", "no".into()),
            ("terminal", "no".into()),
            ("profile", "fast".into()),
            ("hwdec", "auto-safe".into()),
        ];
        for (name, value) in options {
            let name = CString::new(name).expect("static option name");
            let value = CString::new(value).map_err(|_| "Invalid libmpv option".to_string())?;
            let result = unsafe { (api.set_option_string)(context, name.as_ptr(), value.as_ptr()) };
            if result < 0 {
                unsafe {
                    (api.terminate_destroy)(context);
                    FreeLibrary(api.module);
                }
                return Err(format!("libmpv rejected option {}", name.to_string_lossy()));
            }
        }
        if unsafe { (api.initialize)(context) } < 0 {
            unsafe {
                (api.terminate_destroy)(context);
                FreeLibrary(api.module);
            }
            return Err("libmpv failed to initialize its video output".into());
        }
        self.api = Some(api);
        self.context = context;
        Ok(())
    }

    pub fn unavailable_error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    pub fn play(&mut self, path: &Path) -> Result<(), String> {
        let api = self.api.as_ref().ok_or_else(|| {
            self.error
                .clone()
                .unwrap_or_else(|| "Video playback is unavailable".into())
        })?;
        let path = path.to_string_lossy();
        api.command(self.context, &["loadfile", &path, "replace"])?;
        self.open = true;
        Ok(())
    }

    pub fn stop(&mut self) {
        if self.open {
            if let Some(api) = &self.api {
                let _ = api.command(self.context, &["stop"]);
            }
        }
        self.open = false;
    }

    pub fn pause_or_resume(&self) {
        if !self.open {
            return;
        }
        if let Some(api) = &self.api {
            let value = if self.is_paused() { "no" } else { "yes" };
            let _ = api.command(self.context, &["set", "pause", value]);
        }
    }

    pub fn seek(&self, milliseconds: u32) {
        if let Some(api) = &self.api {
            if self.open {
                let seconds = milliseconds as f64 / 1000.0;
                let _ = api.command(
                    self.context,
                    &["seek", &format!("{seconds:.3}"), "absolute+exact"],
                );
            }
        }
    }

    pub fn set_volume(&self, percent: u32) {
        if let Some(api) = &self.api {
            let _ = api.command(
                self.context,
                &["set", "volume", &percent.min(100).to_string()],
            );
        }
    }

    fn numeric_property(&self, property: &str) -> u32 {
        self.api
            .as_ref()
            .and_then(|api| api.property(self.context, property))
            .and_then(|value| value.parse::<f64>().ok())
            .filter(|value| value.is_finite() && *value >= 0.0)
            .map(|seconds| (seconds * 1000.0).min(u32::MAX as f64) as u32)
            .unwrap_or(0)
    }

    pub fn position(&self) -> u32 {
        self.numeric_property("time-pos")
    }

    pub fn duration(&self) -> u32 {
        self.numeric_property("duration")
    }

    pub fn is_paused(&self) -> bool {
        self.api
            .as_ref()
            .and_then(|api| api.property(self.context, "pause"))
            .is_some_and(|value| value == "yes" || value == "true")
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn eof_reached(&self) -> bool {
        self.api
            .as_ref()
            .and_then(|api| api.property(self.context, "eof-reached"))
            .is_some_and(|value| value == "yes" || value == "true")
    }

    pub fn pump_events(&self) {
        if let Some(api) = &self.api {
            api.pump_events(self.context);
        }
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        if let Some(api) = self.api.take() {
            if !self.context.is_null() {
                unsafe { (api.terminate_destroy)(self.context) };
            }
            unsafe { FreeLibrary(api.module) };
        }
    }
}
