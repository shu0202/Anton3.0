//! Settings and the files of the library.

use crate::piece::Piece;
use crate::tools::Tools;
use include_dir::{include_dir, Dir};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

static EXAMPLES: Dir = include_dir!("$CARGO_MANIFEST_DIR/../../examples");

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    #[serde(default)]
    pub theme: Theme,
    pub composed_folder: PathBuf,
    pub diagnose_folder: PathBuf,
    #[serde(default)]
    pub tools: Tools,
}

impl Settings {
    /// `music` is the music folder of the user.
    pub fn load(file: &Path, music: &Path) -> Self {
        let saved = fs::read_to_string(file).ok().and_then(|text| serde_json::from_str(&text).ok());
        saved.unwrap_or_else(|| Self {
            theme: Theme::default(),
            composed_folder: music.join("Anton/Composed"),
            diagnose_folder: music.join("Anton/Diagnose"),
            tools: Tools::default(),
        })
    }

    pub fn save(&self, file: &Path) -> Result<(), String> {
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        if let Some(folder) = file.parent() {
            fs::create_dir_all(folder).map_err(|e| format!("Could not save the settings: {e}"))?;
        }
        fs::write(file, text).map_err(|e| format!("Could not save the settings: {e}"))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    Composed,
    Diagnose,
    Example,
    /// An example with errors, for use in Diagnose.
    Broken,
}

#[derive(Debug, Serialize)]
pub struct Entry {
    pub source: Source,
    pub path: Option<PathBuf>,
    pub piece: Piece,
}

const LARGEST_FILE: u64 = 1 << 20;

pub fn open(path: &Path) -> Result<Piece, String> {
    let shown = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let name = shown.strip_suffix(".anton").unwrap_or(&shown);
    let size = fs::metadata(path).map_err(|e| format!("Could not open “{shown}”: {e}"))?.len();
    if size > LARGEST_FILE {
        return Err(format!("“{shown}” is too large to be an Anton piece."));
    }
    let text = fs::read_to_string(path).map_err(|_| format!("“{shown}” is not an Anton piece."))?;
    Piece::from_file_text(name, &text)
}

fn read_folder(folder: &Path, source: Source) -> Vec<Entry> {
    // The folder does not exist until the first piece is saved.
    let Ok(files) = fs::read_dir(folder) else { return vec![] };
    let mut found: Vec<_> = files
        .flatten()
        .filter(|f| f.file_type().is_ok_and(|t| t.is_file()))
        .filter_map(|f| {
            let piece = open(&f.path()).ok()?; // Other files can be in the folder.
            let changed = f.metadata().and_then(|m| m.modified()).ok();
            Some((changed, Entry { source, path: Some(f.path()), piece }))
        })
        .collect();
    found.sort_by_key(|(changed, _)| std::cmp::Reverse(*changed));
    found.into_iter().map(|(_, entry)| entry).collect()
}

pub fn library(settings: &Settings) -> Vec<Entry> {
    let mut all = read_folder(&settings.composed_folder, Source::Composed);
    if settings.diagnose_folder != settings.composed_folder {
        all.extend(read_folder(&settings.diagnose_folder, Source::Diagnose));
    }
    let groups = [
        ("human", Source::Example),
        ("good", Source::Example),
        ("rhythm", Source::Example),
        ("valid", Source::Example),
        ("bad", Source::Broken),
    ];
    for (group, source) in groups {
        for file in EXAMPLES.get_dir(group).into_iter().flat_map(|d| d.files()) {
            let name = file.path().file_name().unwrap_or_default().to_string_lossy();
            if let Some(Ok(piece)) = file.contents_utf8().map(|text| Piece::from_file_text(&name, text)) {
                all.push(Entry { source, path: None, piece });
            }
        }
    }
    all
}

/// Makes a name that is safe as a file name on all systems.
fn safe_name(name: &str) -> String {
    let clean: String =
        name.chars().map(|c| if c.is_control() || r#"/\:*?"<>|"#.contains(c) { '-' } else { c }).take(100).collect();
    let clean = clean.trim().trim_matches('.').trim();
    if clean.is_empty() {
        "Untitled".into()
    } else {
        clean.into()
    }
}

/// Saves a piece in a new file. If the name is in use, the piece gets a number.
pub fn save_new(folder: &Path, piece: &mut Piece) -> Result<PathBuf, String> {
    let fail = |e: std::io::Error| format!("Could not save in {}: {e}", folder.display());
    fs::create_dir_all(folder).map_err(fail)?;
    let base = safe_name(&piece.name);
    for number in 1u32.. {
        let name = if number == 1 { base.clone() } else { format!("{base} {number}") };
        let path = folder.join(format!("{name}.anton"));
        match fs::File::create_new(&path) {
            Ok(mut file) => {
                file.write_all(piece.to_file_text().as_bytes()).map_err(fail)?;
                piece.name = name;
                return Ok(path);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(fail(e)),
        }
    }
    Err("All the names are in use.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(folder: &Path) -> Settings {
        Settings::load(&folder.join("none.json"), folder)
    }

    #[test]
    fn reads_every_example() {
        let folder = tempfile::tempdir().unwrap();
        let expected: usize = ["human", "good", "rhythm", "valid", "bad"]
            .iter()
            .map(|g| EXAMPLES.get_dir(g).unwrap().files().count())
            .sum();
        assert_eq!(library(&settings(folder.path())).len(), expected);
    }

    #[test]
    fn never_replaces_a_saved_piece() {
        let folder = tempfile::tempdir().unwrap();
        let settings = settings(folder.path());
        let mut piece = library(&settings).remove(0).piece;
        piece.name = "../a/b".into();
        let first = save_new(&settings.composed_folder, &mut piece.clone()).unwrap();
        let second = save_new(&settings.composed_folder, &mut piece.clone()).unwrap();
        assert_ne!(first, second);
        assert_eq!(first.parent(), Some(settings.composed_folder.as_path()));
        let saved = library(&settings).into_iter().filter(|e| e.source == Source::Composed).count();
        assert_eq!(saved, 2);
    }
}
