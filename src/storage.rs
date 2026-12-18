use std::collections::BTreeMap;
use std::fs;
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn MoveFileExW(existing: *const u16, replacement: *const u16, flags: u32) -> i32;
}

#[derive(Default)]
pub struct AppData {
    pub folders: Vec<PathBuf>,
    pub playlists: BTreeMap<String, Vec<String>>,
}

enum Json {
    String(String),
    Array(Vec<Json>),
    Object(BTreeMap<String, Json>),
}

struct Parser {
    chars: Vec<char>,
    at: usize,
}

impl Parser {
    fn new(input: &str) -> Self {
        Self {
            chars: input.chars().collect(),
            at: 0,
        }
    }

    fn space(&mut self) {
        while self.chars.get(self.at).is_some_and(|ch| ch.is_whitespace()) {
            self.at += 1;
        }
    }

    fn string(&mut self) -> Option<String> {
        self.space();
        if self.chars.get(self.at) != Some(&'"') {
            return None;
        }
        self.at += 1;
        let mut output = String::new();
        while let Some(&ch) = self.chars.get(self.at) {
            self.at += 1;
            match ch {
                '"' => return Some(output),
                '\\' => {
                    let escaped = *self.chars.get(self.at)?;
                    self.at += 1;
                    match escaped {
                        '"' => output.push('"'),
                        '\\' => output.push('\\'),
                        '/' => output.push('/'),
                        'b' => output.push('\u{8}'),
                        'f' => output.push('\u{c}'),
                        'n' => output.push('\n'),
                        'r' => output.push('\r'),
                        't' => output.push('\t'),
                        'u' => {
                            let end = self.at.checked_add(4)?;
                            let digits: String = self.chars.get(self.at..end)?.iter().collect();
                            output.push(char::from_u32(u32::from_str_radix(&digits, 16).ok()?)?);
                            self.at = end;
                        }
                        _ => return None,
                    }
                }
                value if value >= '\u{20}' => output.push(value),
                _ => return None,
            }
        }
        None
    }

    fn value(&mut self) -> Option<Json> {
        self.space();
        match self.chars.get(self.at).copied()? {
            '"' => self.string().map(Json::String),
            '[' => {
                self.at += 1;
                let mut values = Vec::new();
                loop {
                    self.space();
                    if self.chars.get(self.at) == Some(&']') {
                        self.at += 1;
                        return Some(Json::Array(values));
                    }
                    values.push(self.value()?);
                    self.space();
                    match self.chars.get(self.at) {
                        Some(',') => self.at += 1,
                        Some(']') => {
                            self.at += 1;
                            return Some(Json::Array(values));
                        }
                        _ => return None,
                    }
                }
            }
            '{' => {
                self.at += 1;
                let mut values = BTreeMap::new();
                loop {
                    self.space();
                    if self.chars.get(self.at) == Some(&'}') {
                        self.at += 1;
                        return Some(Json::Object(values));
                    }
                    let key = self.string()?;
                    self.space();
                    if self.chars.get(self.at) != Some(&':') {
                        return None;
                    }
                    self.at += 1;
                    let value = self.value()?;
                    values.insert(key, value);
                    self.space();
                    match self.chars.get(self.at) {
                        Some(',') => self.at += 1,
                        Some('}') => {
                            self.at += 1;
                            return Some(Json::Object(values));
                        }
                        _ => return None,
                    }
                }
            }
            _ => None,
        }
    }
}

fn quote(text: &str) -> String {
    let mut out = String::from("\"");
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ch if ch < '\u{20}' => {
                out.push_str(&format!("\\u{:04x}", ch as u32));
            }
            ch => out.push(ch),
        }
    }
    out.push('"');
    out
}

fn string_array(values: &[String]) -> String {
    format!(
        "[{}]",
        values
            .iter()
            .map(|value| quote(value))
            .collect::<Vec<_>>()
            .join(",")
    )
}

fn data_path() -> Option<PathBuf> {
    let appdata = std::env::var_os("APPDATA").or_else(|| std::env::var_os("LOCALAPPDATA"))?;
    let directory = PathBuf::from(appdata).join("Musify");
    fs::create_dir_all(&directory).ok()?;
    Some(directory.join("library.json"))
}

pub fn load() -> AppData {
    let Some(file) = data_path() else {
        return AppData::default();
    };
    let Ok(input) = fs::read_to_string(file) else {
        return AppData::default();
    };
    let mut parser = Parser::new(&input);
    let Some(Json::Object(mut root)) = parser.value() else {
        return AppData::default();
    };
    let mut data = AppData::default();
    if let Some(Json::Array(folders)) = root.remove("folders") {
        data.folders = folders
            .into_iter()
            .filter_map(|value| match value {
                Json::String(path) => Some(PathBuf::from(path)),
                _ => None,
            })
            .collect();
    }
    if let Some(Json::Object(playlists)) = root.remove("playlists") {
        data.playlists = playlists
            .into_iter()
            .map(|(name, values)| {
                let tracks = match values {
                    Json::Array(values) => values
                        .into_iter()
                        .filter_map(|value| match value {
                            Json::String(path) => Some(path),
                            _ => None,
                        })
                        .collect(),
                    _ => Vec::new(),
                };
                (name, tracks)
            })
            .collect();
    }
    data
}

pub fn save(data: &AppData) -> std::io::Result<()> {
    let file = data_path().ok_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::NotFound, "APPDATA is unavailable")
    })?;
    let folders = data
        .folders
        .iter()
        .map(|path| quote(&path.to_string_lossy()))
        .collect::<Vec<_>>()
        .join(",");
    let playlists = data
        .playlists
        .iter()
        .map(|(name, tracks)| format!("{}:{}", quote(name), string_array(tracks)))
        .collect::<Vec<_>>()
        .join(",");
    let json = format!("{{\"folders\":[{folders}],\"playlists\":{{{playlists}}}}}");
    let temporary = file.with_extension("json.tmp");
    fs::write(&temporary, json)?;
    let temporary_wide: Vec<u16> = temporary
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let file_wide: Vec<u16> = file
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    if unsafe { MoveFileExW(temporary_wide.as_ptr(), file_wide.as_ptr(), 0x1 | 0x8) } == 0 {
        Err(std::io::Error::last_os_error())
    } else {
        Ok(())
    }
}
