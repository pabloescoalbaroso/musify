use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct Track {
    pub path: PathBuf,
    pub title: String,
}

pub fn supported(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|value| value.to_str())
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str(),
        "3g2"
            | "3gp"
            | "asf"
            | "avi"
            | "divx"
            | "flv"
            | "m2ts"
            | "m2v"
            | "m4v"
            | "mkv"
            | "mov"
            | "mp4"
            | "mpe"
            | "mpeg"
            | "mpg"
            | "mts"
            | "mxf"
            | "ogm"
            | "ogv"
            | "qt"
            | "rm"
            | "rmvb"
            | "ts"
            | "vob"
            | "webm"
            | "wmv"
    )
}

#[cfg(test)]
mod tests {
    use super::supported;
    use std::path::Path;

    #[test]
    fn recognizes_common_video_container_extensions_case_insensitively() {
        for path in [
            "movie.mp4",
            "movie.MKV",
            "movie.webm",
            "movie.avi",
            "movie.mov",
            "movie.m2ts",
        ] {
            assert!(supported(Path::new(path)), "{} should be recognized", path);
        }
    }

    #[test]
    fn does_not_scan_non_video_files() {
        for path in ["song.mp3", "notes.txt", "movie"] {
            assert!(
                !supported(Path::new(path)),
                "{} should not be scanned",
                path
            );
        }
    }
}

pub fn scan(folder: &Path) -> Vec<Track> {
    let mut paths = Vec::new();
    let mut pending = vec![folder.to_path_buf()];
    while let Some(directory) = pending.pop() {
        let Ok(entries) = fs::read_dir(directory) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                pending.push(path);
            } else if path.is_file() && supported(&path) {
                paths.push(path);
            }
        }
    }
    paths.sort_by_key(|path| {
        path.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase()
    });
    paths
        .into_iter()
        .map(|path| Track {
            title: path
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
            path,
        })
        .collect()
}
