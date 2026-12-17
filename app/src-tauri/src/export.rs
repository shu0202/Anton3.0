//! Makes PDF scores with LilyPond and WAV sound with Csound.

use crate::piece::{Mode, Part, Piece, WHOLE};
use crate::process;
use crate::tools::{Tool, Tools};
use serde::Deserialize;
use std::fmt::Write;
use std::path::Path;
use std::sync::atomic::AtomicBool;

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Instrument {
    Basic,
    Voices,
    Flute,
    WindQuartet,
}

impl Instrument {
    fn template(self) -> &'static str {
        match self {
            Self::Basic => include_str!("../../../csound-templates/basic.csd"),
            Self::Voices => include_str!("../../../csound-templates/voices.csd"),
            Self::Flute => include_str!("../../../csound-templates/tobiah_challenge.csd"),
            Self::WindQuartet => include_str!("../../../csound-templates/wind-quartet.csd"),
        }
    }
}

const LETTERS: [(char, i32); 7] = [('c', 0), ('d', 2), ('e', 4), ('f', 5), ('g', 7), ('a', 9), ('b', 11)];

/// Spells a note with the letter that its position in the scale gives it.
fn spell(midi: i32, piece: &Piece) -> String {
    let tonic = piece.key as usize;
    let above = (midi - piece.key.offset()).rem_euclid(12);
    let scale = piece.mode.scale();
    // A note outside the scale is a raised form of the note below it, such as the minor seventh.
    let degree = scale.iter().rposition(|&s| s <= above).unwrap_or(0);
    let (letter, natural) = LETTERS[(tonic + degree) % 7];
    let mut sharps = (midi - natural).rem_euclid(12);
    if sharps > 6 {
        sharps -= 12;
    }
    let accidental = if sharps > 0 { "is" } else { "es" }.repeat(sharps.unsigned_abs() as usize);
    let octave = (midi - sharps).div_euclid(12) - 4; // 0 for the octave below middle C
    let marks = if octave > 0 { "'" } else { "," }.repeat(octave.unsigned_abs() as usize);
    format!("{letter}{accidental}{marks}")
}

fn lilypond_part(piece: &Piece, part: &Part) -> String {
    let mut out = String::new();
    let mut bar = 0;
    for (i, (note, time)) in part.notes.iter().zip(&part.timing).enumerate() {
        if time.bar != bar {
            bar = time.bar;
            out.push_str("| ");
        }
        // Outer triplets come later in the list, and must open first.
        for _ in part.triplets.iter().filter(|t| t.first == i) {
            out.push_str("\\tuplet 3/2 { ");
        }
        let name = note.map_or_else(|| "r".to_string(), |n| spell(piece.midi(n), piece));
        let _ = write!(out, "{name}{} ", time.value);
        for _ in part.triplets.iter().filter(|t| t.last == i) {
            out.push_str("} ");
        }
    }
    out
}

/// The clef that keeps most notes of a part on the staff.
fn is_bass(piece: &Piece, part: &Part) -> bool {
    let notes: Vec<i32> = part.notes.iter().flatten().map(|&n| piece.midi(n)).collect();
    notes.iter().sum::<i32>() < 58 * i32::try_from(notes.len()).unwrap_or(0)
}

pub fn lilypond(piece: &Piece) -> String {
    let title = piece.name.replace('\\', "\\\\").replace('"', "\\\"");
    let key = format!("{:?}", piece.key).to_lowercase();
    let mode = match piece.mode {
        Mode::Major => "major",
        Mode::Minor => "minor",
        other => other.name(),
    };
    let time = match &piece.rhythm {
        Some(r) => format!("\\numericTimeSignature \\time {}", r.time_signature.name()),
        None => "\\omit Staff.TimeSignature \\cadenzaOn".to_string(),
    };
    let mut out = format!(
        "\\version \"2.24.0\"\n\\header {{ title = \"{title}\" tagline = ##f }}\n\\paper {{ indent = 0 }}\n\\score {{ \\new StaffGroup <<\n"
    );
    for part in &piece.parts {
        let clef = if is_bass(piece, part) { "bass" } else { "treble" };
        let music = lilypond_part(piece, part);
        let _ = writeln!(out, "\\new Staff {{ \\clef {clef} \\key {key} \\{mode} {time} {music}\\bar \"|.\" }}");
    }
    out.push_str(">> \\layout { } }\n");
    out
}

pub fn csound(piece: &Piece, instrument: Instrument, tempo: f64) -> Result<String, String> {
    let (head, tail) = instrument
        .template()
        .split_once(";; GENERATED TUNES GO HERE")
        .ok_or("The sound template has no place for the notes.")?;
    let seconds = |ticks: u32| f64::from(ticks) / f64::from(WHOLE / 4) * 60.0 / tempo;
    // Leave room for all the parts to play at the same time.
    let level = -3.0 - 10.0 * (piece.parts.len() as f64).log10();
    let mut out = head.to_string();
    for (p, part) in (1..).zip(&piece.parts) {
        for (i, (note, time)) in part.notes.iter().zip(&part.timing).enumerate() {
            let Some(note) = note else { continue };
            let midi = piece.midi(*note);
            let strong = piece.rhythm.is_some() && (i == 0 || part.timing[i - 1].bar != time.bar);
            let _ = writeln!(
                out,
                "i{p} {:.5} {:.5} {}.{:02} {:.2}",
                seconds(time.start),
                seconds(time.length),
                midi.div_euclid(12) + 3,
                midi.rem_euclid(12),
                if strong { level + 1.5 } else { level },
            );
        }
    }
    let _ = write!(out, "f0 {:.3}\ne\n{tail}", seconds(piece.length()) + 0.5);
    Ok(out)
}

fn last_error(output: &process::Output) -> String {
    let all = format!("{}\n{}", output.stdout, output.stderr);
    all.lines().rfind(|l| l.to_lowercase().contains("error")).unwrap_or("").trim().to_string()
}

fn save(made: &Path, target: &Path) -> Result<(), String> {
    std::fs::copy(made, target).map(|_| ()).map_err(|e| format!("Could not save {}: {e}", target.display()))
}

pub fn pdf(tools: &Tools, piece: &Piece, target: &Path, stop: &AtomicBool) -> Result<(), String> {
    let folder = tempfile::tempdir().map_err(|e| e.to_string())?;
    std::fs::write(folder.path().join("score.ly"), lilypond(piece)).map_err(|e| e.to_string())?;
    let mut command = tools.command(Tool::Lilypond)?;
    command.current_dir(folder.path()).args(["--pdf", "-o", "score", "score.ly"]);
    let output = process::run(&mut command, stop)?;
    if output.code != Some(0) {
        return Err(format!("LilyPond could not make the PDF. {}", last_error(&output)));
    }
    save(&folder.path().join("score.pdf"), target)
}

pub fn wav(
    tools: &Tools,
    piece: &Piece,
    instrument: Instrument,
    tempo: f64,
    target: &Path,
    stop: &AtomicBool,
) -> Result<(), String> {
    if !(20.0..=400.0).contains(&tempo) {
        return Err("Set a tempo from 20 to 400.".into());
    }
    let folder = tempfile::tempdir().map_err(|e| e.to_string())?;
    std::fs::write(folder.path().join("piece.csd"), csound(piece, instrument, tempo)?).map_err(|e| e.to_string())?;
    let mut command = tools.command(Tool::Csound)?;
    command.current_dir(folder.path()).args(["-d", "-W", "-o", "piece.wav", "piece.csd"]);
    let output = process::run(&mut command, stop)?;
    let made = folder.path().join("piece.wav");
    if output.code != Some(0) || !made.is_file() {
        return Err(format!("Csound could not make the WAV file. {}", last_error(&output)));
    }
    save(&made, target)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::piece::Key;

    fn piece(key: Key, mode: &str, notes: &[i32]) -> Piece {
        let facts: Vec<String> = (1..)
            .zip(notes)
            .map(|(t, n)| format!("choosenNote(1,{t},{n})"))
            .chain([format!("mode({mode})"), "style(solo)".into()])
            .collect();
        Piece::from_facts("x", Some(key), facts.iter().map(String::as_str)).unwrap()
    }

    fn spelled(piece: &Piece) -> Vec<String> {
        piece.parts[0].notes.iter().flatten().map(|&n| spell(piece.midi(n), piece)).collect()
    }

    #[test]
    fn spells_notes_by_their_scale() {
        assert_eq!(spelled(&piece(Key::C, "major", &[25, 24, 13, 37])), ["c'", "b", "c", "c''"]);
        assert_eq!(spelled(&piece(Key::F, "major", &[25, 30])), ["f'", "bes'"]);
        assert_eq!(spelled(&piece(Key::C, "minor", &[28, 33, 34, 35, 36])), ["ees'", "aes'", "a'", "bes'", "b'"]);
        assert_eq!(spelled(&piece(Key::B, "lydian", &[25, 31, 36])), ["b'", "eis''", "ais''"]);
    }

    #[test]
    fn makes_a_pdf_and_wav_files() {
        let text = include_str!("../../../examples/rhythm/quartet-chord-example.1");
        let piece = Piece::from_file_text("A \"quoted\" \\ name", text).unwrap();
        let folder = tempfile::tempdir().unwrap();
        let stop = AtomicBool::new(false);
        let target = folder.path().join("out.pdf");
        pdf(&Tools::default(), &piece, &target, &stop).unwrap();
        assert!(std::fs::read(&target).unwrap().starts_with(b"%PDF"));
        for instrument in [Instrument::Basic, Instrument::Voices, Instrument::Flute, Instrument::WindQuartet] {
            let target = folder.path().join(format!("{instrument:?}.wav"));
            wav(&Tools::default(), &piece, instrument, 80.0, &target, &stop).unwrap();
            let sound = std::fs::read(&target).unwrap();
            assert!(sound.starts_with(b"RIFF"));
            let samples: Vec<i16> =
                sound[44..].as_chunks::<2>().0.iter().map(|b| i16::from_le_bytes([b[0], b[1]])).collect();
            let peak = samples.iter().map(|s| s.unsigned_abs()).max().unwrap();
            println!("{instrument:?}: peak {peak}, {} samples", samples.len());
            assert!(peak > 1000, "{instrument:?} is silent");
        }
    }
}
