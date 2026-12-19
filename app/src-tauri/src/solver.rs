//! Runs `gringo | clasp` and reads the answer.

use crate::piece::{Key, Piece};
use crate::process;
use crate::program::{self, ComposeRequest};
use crate::rules::{self, BrokenRule};
use crate::tools::{Tool, Tools};
use serde::{Deserialize, Serialize};
use std::sync::atomic::AtomicBool;

#[derive(Deserialize)]
struct Report {
    #[serde(rename = "Result")]
    result: String,
    #[serde(rename = "Call", default)]
    calls: Vec<Call>,
}

#[derive(Deserialize)]
struct Call {
    #[serde(rename = "Witnesses", default)]
    witnesses: Vec<Witness>,
}

#[derive(Deserialize)]
struct Witness {
    #[serde(rename = "Value", default)]
    facts: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Diagnosis {
    pub broken: Vec<BrokenRule>,
}

/// With a seed, returns the facts of a random answer. Without one, returns the best answer. Returns
/// `None` if there is no answer.
fn solve(tools: &Tools, input: String, seed: Option<u32>, stop: &AtomicBool) -> Result<Option<Vec<String>>, String> {
    let mut gringo = tools.command(Tool::Gringo)?;
    let mut clasp = tools.command(Tool::Clasp)?;
    clasp.arg("--outf=2");
    clasp.arg(format!("--parallel-mode={}", threads()));
    if let Some(seed) = seed {
        clasp.args(["--rand-freq=0.05".to_string(), format!("--seed={seed}"), "1".to_string()]);
    } else {
        clasp.arg("0"); // continue until the best answer is proved
    }
    let (grounder, solver) = process::pipe(input, &mut gringo, &mut clasp, stop)?;
    if grounder.code != Some(0) {
        return Err(format!("gringo could not read the rules. {}", first_error(&grounder.stderr)));
    }
    let report: Report = serde_json::from_str(&solver.stdout)
        .map_err(|_| format!("clasp gave no result. {}", first_error(&solver.stderr)))?;
    match report.result.as_str() {
        "UNSATISFIABLE" => Ok(None),
        "SATISFIABLE" | "OPTIMUM FOUND" => report
            .calls
            .into_iter()
            .flat_map(|c| c.witnesses)
            .next_back()
            .map(|w| Some(w.facts))
            .ok_or_else(|| "clasp gave an empty result.".into()),
        other => Err(format!("clasp stopped early ({other}). {}", first_error(&solver.stderr))),
    }
}

/// The number of clasp threads: all cores but two, so that the computer stays usable, and at most 8.
/// More than 8 threads did not make the search faster in the measurements in `document/phases.md`.
fn threads() -> usize {
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    cores.saturating_sub(2).clamp(1, 8)
}

fn first_error(text: &str) -> &str {
    text.lines().find(|l| l.to_lowercase().contains("error")).unwrap_or("").trim()
}

pub fn compose(tools: &Tools, request: &ComposeRequest, seed: u32, stop: &AtomicBool) -> Result<Piece, String> {
    let facts = solve(tools, program::compose(request)?, Some(seed), stop)?.ok_or(
        "No piece obeys all the rules with these settings. Add one or two notes to a part, or use a different mode.",
    )?;
    read(&request.name, request.key, &facts)
}

fn read(name: &str, key: Key, facts: &[String]) -> Result<Piece, String> {
    Piece::from_facts(name, Some(key), facts.iter().map(String::as_str))
}

pub fn diagnose(tools: &Tools, piece: &Piece, stop: &AtomicBool) -> Result<Diagnosis, String> {
    // The rules ignore a note outside the range, and then they can report a bad piece as correct.
    for (p, part) in (1..).zip(&piece.parts) {
        for (t, note) in (1..).zip(&part.notes) {
            if note.is_some_and(|n| !(1..=piece.style.top_note()).contains(&n)) {
                return Err(format!("Part {p}, note {t} is too high or too low for a {}.", piece.style.name()));
            }
        }
    }
    let facts = solve(tools, program::diagnose(piece)?, None, stop)?
        .ok_or("Anton cannot check this piece, because the rules cannot represent it.")?;
    Ok(Diagnosis { broken: rules::explain(piece, &facts) })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::piece::{Mode, Style, TimeSignature};
    use crate::program::RhythmRequest;
    use std::sync::atomic::Ordering;
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    fn running() -> AtomicBool {
        AtomicBool::new(false)
    }

    fn example(path: &str) -> Piece {
        let text = std::fs::read_to_string(format!("{}/../../examples/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap();
        Piece::from_file_text(path, &text).unwrap()
    }

    fn request(style: Style, rhythm: Option<(u32, TimeSignature)>, counts: &[u32]) -> ComposeRequest {
        ComposeRequest {
            name: "test".into(),
            style,
            mode: Mode::Major,
            key: Key::D,
            rhythm: rhythm.map(|(bars, time_signature)| RhythmRequest { bars, time_signature }),
            counts: counts.to_vec(),
        }
    }

    #[test]
    fn finds_the_two_errors_of_the_broken_duet() {
        let found = diagnose(&Tools::default(), &example("bad/broken-duet.1"), &running()).unwrap();
        let mut spans: Vec<_> = found.broken.iter().map(|b| (b.rule.as_str(), b.first, b.last)).collect();
        spans.sort();
        assert_eq!(spans, [("Leaps cancel", 0, 2), ("Split melody", 3, 6)]);
    }

    #[test]
    fn composed_pieces_obey_the_rules() {
        let cases = [
            request(Style::Solo, None, &[8]),
            request(Style::Duet, Some((2, TimeSignature::FourFour)), &[12, 8]),
            request(Style::Solo, Some((2, TimeSignature::TwoTwo)), &[6]),
            request(Style::Solo, Some((2, TimeSignature::ThreeFour)), &[8]),
            request(Style::Solo, Some((3, TimeSignature::ThreeEight)), &[10]),
            request(Style::Solo, Some((2, TimeSignature::SixEight)), &[14]),
            request(Style::Solo, Some((1, TimeSignature::NineEight)), &[11]),
            request(Style::Solo, Some((1, TimeSignature::TwelveEight)), &[14]),
            request(Style::Quartet, None, &[8, 8, 8, 8]),
        ];
        for case in cases {
            let piece = compose(&Tools::default(), &case, 7, &running()).unwrap();
            let counts: Vec<u32> = piece.parts.iter().map(|p| p.notes.len() as u32).collect();
            assert_eq!(counts, case.counts);
            if let Some(r) = &piece.rhythm {
                let (beats, value) = r.time_signature.beats();
                assert_eq!(piece.length(), r.bars * beats * crate::piece::WHOLE / value);
            }
            assert_eq!(piece.key, Key::D);
            assert!(diagnose(&Tools::default(), &piece, &running()).unwrap().broken.is_empty());
        }
    }

    #[test]
    fn does_not_call_a_piece_correct_when_a_note_is_out_of_range() {
        let mut piece = example("good/hippo.1");
        piece.parts[0].notes[3] = Some(90);
        let error = diagnose(&Tools::default(), &piece, &running()).unwrap_err();
        assert!(error.contains("Part 1, note 4"), "{error}");
    }

    #[test]
    fn agrees_with_the_folders_of_the_examples() {
        let settings = crate::store::Settings::load("none".as_ref(), "none".as_ref());
        for entry in crate::store::library(&settings) {
            let start = Instant::now();
            let found = diagnose(&Tools::default(), &entry.piece, &running()).unwrap();
            let name = &entry.piece.name;
            println!("{name}: {:?} {:.1?}", found.broken.iter().map(|b| &b.rule).collect::<Vec<_>>(), start.elapsed());
            if entry.source == crate::store::Source::Broken {
                assert!(!found.broken.is_empty(), "{name}");
            } else if !name.starts_with("Thakar") && !name.starts_with("old-") {
                assert!(found.broken.is_empty(), "{name}");
            }
        }
    }

    #[test]
    fn stops_quickly() {
        let stop = Arc::new(running());
        let signal = stop.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(300));
            signal.store(true, Ordering::Relaxed);
        });
        let start = Instant::now();
        let hard = request(Style::Quartet, Some((8, TimeSignature::TwelveEight)), &[64; 4]);
        // 8 bars of 12/8 need 96 notes, so use a size that the app permits.
        assert!(compose(&Tools::default(), &hard, 1, &stop).is_err());
        let hard = request(Style::Quartet, Some((8, TimeSignature::FourFour)), &[40; 4]);
        assert_eq!(compose(&Tools::default(), &hard, 1, &stop).unwrap_err(), process::STOPPED);
        assert!(start.elapsed() < Duration::from_secs(2));
    }
}
