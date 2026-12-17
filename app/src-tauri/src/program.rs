//! Builds the answer set program for the solver. This replaces `programBuilder.pl`.

use crate::piece::{measure_depth_of, Key, Mode, Piece, Style, TimeSignature};
use include_dir::{include_dir, Dir};
use serde::Deserialize;

static RULES: Dir = include_dir!("$CARGO_MANIFEST_DIR/../../rules");

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RhythmRequest {
    pub bars: u32,
    pub time_signature: TimeSignature,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ComposeRequest {
    pub name: String,
    pub style: Style,
    pub mode: Mode,
    pub key: Key,
    pub rhythm: Option<RhythmRequest>,
    /// The number of notes in each part.
    pub counts: Vec<u32>,
}

fn add_rules(path: &str, out: &mut String) -> Result<(), String> {
    let file = RULES
        .get_file(path)
        .and_then(|f| f.contents_utf8())
        .ok_or_else(|| format!("The rule file {path} is missing from the app."))?;
    for line in file.lines() {
        match line.strip_prefix("#include \"rules/") {
            Some(rest) => add_rules(rest.trim_end().trim_end_matches('"'), out)?,
            None => {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    Ok(())
}

fn add_task(style: Style, rhythm: bool, task: &str, out: &mut String) -> Result<(), String> {
    add_rules(&format!("styles/{}.lp", style.name()), out)?;
    add_rules(if rhythm { "rhythm.lp" } else { "monorhythmic.lp" }, out)?;
    add_rules(&format!("tasks/{task}.lp"), out)
}

pub fn compose(request: &ComposeRequest) -> Result<String, String> {
    if request.counts.len() != request.style.parts() {
        return Err("Give the number of notes for each part.".into());
    }
    let minimum = request.rhythm.as_ref().map_or(4, |r| r.bars * r.time_signature.beats().0);
    if request.counts.iter().any(|&c| c < minimum || c > 64) {
        return Err(format!("Each part needs from {minimum} to 64 notes."));
    }
    let mut out = String::new();
    for (p, count) in (1..).zip(&request.counts) {
        out.push_str(&format!("partTimeMax({p},{count}).\n"));
    }
    out.push_str(&format!("mode({}).\nstyle({}).\n", request.mode.name(), request.style.name()));
    if let Some(rhythm) = &request.rhythm {
        let depth = measure_depth_of(rhythm.bars)?;
        let time = rhythm.time_signature.name();
        out.push_str(&format!(
            "measureLimit({}).\nmeasureDepth({depth}).\n\
             meterDepthConfig(F,\"{time}\") :- fareyTree(F).\n\
             treeTimeSignature(F,\"{time}\") :- fareyTree(F).\n",
            rhythm.bars
        ));
    }
    add_task(request.style, request.rhythm.is_some(), "compose", &mut out)?;
    Ok(out)
}

/// A program whose answer explains the piece with the fewest errors.
pub fn diagnose(piece: &Piece) -> Result<String, String> {
    let mut out = piece.to_facts();
    add_task(piece.style, piece.rhythm.is_some(), "explain", &mut out)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn includes_every_rule_file() {
        let text = include_str!("../../../examples/rhythm/quartet-chord-example.1");
        let program = diagnose(&Piece::from_file_text("q", text).unwrap()).unwrap();
        assert!(!program.contains("\n#include"));
        for rule in ["Split melody", "Chord not resolved", "Dissonant interval between parts", "No fast leaps"] {
            assert!(program.contains(rule), "{rule}");
        }
    }
}
