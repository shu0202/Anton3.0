//! Finds the programs that Anton needs. An app that starts from the Finder does not get the
//! PATH of the terminal, so this also looks in the usual installation folders.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tool {
    Gringo,
    Clasp,
    Lilypond,
    Csound,
}

impl Tool {
    pub const ALL: [Self; 4] = [Self::Gringo, Self::Clasp, Self::Lilypond, Self::Csound];

    fn file_name(self) -> String {
        let name = match self {
            Self::Gringo => "gringo",
            Self::Clasp => "clasp",
            Self::Lilypond => "lilypond",
            Self::Csound => "csound",
        };
        format!("{name}{}", std::env::consts::EXE_SUFFIX)
    }
}

#[derive(Debug, Serialize)]
pub struct ToolStatus {
    pub tool: Tool,
    pub version: Option<String>,
    pub path: Option<PathBuf>,
}

/// Locations that the user selected. Anton looks for all other programs itself.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Tools(BTreeMap<Tool, PathBuf>);

fn folders() -> Vec<PathBuf> {
    let mut all: Vec<PathBuf> =
        std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default();
    #[cfg(unix)]
    all.extend(["/opt/homebrew/bin", "/usr/local/bin", "/opt/local/bin", "/opt/anaconda3/bin"].map(PathBuf::from));
    #[allow(deprecated)] // The old problem with home_dir on Windows is fixed.
    if let Some(home) = std::env::home_dir() {
        let conda = ["anaconda3", "miniconda3", "miniforge3"];
        let bin = if cfg!(windows) { "Library/bin" } else { "bin" };
        all.extend(conda.map(|c| home.join(c).join(bin)));
        all.push(home.join(".local/bin"));
    }
    all
}

impl Tools {
    pub fn set(&mut self, tool: Tool, path: PathBuf) {
        self.0.insert(tool, path);
    }

    pub fn find(&self, tool: Tool) -> Option<PathBuf> {
        let selected = self.0.get(&tool).filter(|p| p.is_file()).cloned();
        selected.or_else(|| folders().iter().map(|f| f.join(tool.file_name())).find(|p| p.is_file()))
    }

    pub fn command(&self, tool: Tool) -> Result<Command, String> {
        let path = self.find(tool).ok_or_else(|| {
            format!("Anton cannot find {}. Install it, or select its location in Settings.", tool.file_name())
        })?;
        Ok(Command::new(path))
    }

    pub fn status(&self) -> Vec<ToolStatus> {
        std::thread::scope(|scope| {
            let checks = Tool::ALL.map(|tool| {
                scope.spawn(move || {
                    let path = self.find(tool);
                    ToolStatus { tool, version: path.as_deref().and_then(version), path }
                })
            });
            checks.into_iter().filter_map(|c| c.join().ok()).collect()
        })
    }
}

/// Finds the first number like 5.7.1 in the output of `program --version`.
fn version(path: &Path) -> Option<String> {
    let out = Command::new(path).arg("--version").stdin(Stdio::null()).output().ok()?;
    let text = [out.stdout, out.stderr].concat();
    String::from_utf8_lossy(&text)
        .split(|c: char| c.is_whitespace() || c == '(' || c == ')')
        .map(|w| w.trim_end_matches(['.', ',']))
        .find(|w| w.contains('.') && w.chars().all(|c| c.is_ascii_digit() || c == '.'))
        .map(String::from)
}
