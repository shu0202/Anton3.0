//! Explains the errors that the rules find, and shows which notes they are about.

use crate::piece::Piece;
use serde::Serialize;

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct BrokenRule {
    pub rule: String,
    pub why: String,
    /// Part and notes count from 0. `last` is included.
    pub part: usize,
    pub first: usize,
    pub last: usize,
}

/// The notes that a rule is about, relative to the time that the rule reports.
enum Span {
    Notes(i64, i64),
    WholePart,
}
use Span::{Notes, WholePart};

fn describe(rule: &str) -> (Span, &'static str) {
    match rule {
        // Melody
        "No repeated notes in melodic parts" => (Notes(0, 1), "The melody plays the same note two times in a row."),
        "Last interval is not a second" => {
            (Notes(0, 1), "The melody must move to its last note by a step, not by a leap.")
        }
        "Leap of an octave from a note other than the fundamental" => {
            (Notes(0, 1), "The melody leaps by an octave. Only the fundamental can start an octave leap.")
        }
        "Leaps cancel" => (Notes(0, 2), "The melody leaps, then leaps back by the same interval."),
        "Dissonant contour" => (WholePart, "The lowest and highest notes of the melody are dissonant with each other."),
        "Tri-tone" => (Notes(0, 2), "Two notes of the melody, with one note between them, are a tritone apart."),
        "Impulse not resolved" => {
            (Notes(-1, 1), "After a leap or three steps in one direction, the melody must change direction.")
        }
        "Note skipped" => {
            (WholePart, "The melody does not use all the notes of the mode between its lowest and highest notes.")
        }
        "Repeated pattern" => (Notes(0, 2), "The same two intervals occur again soon after these notes."),
        "Repeated notes" => (Notes(0, 1), "The same two notes occur again soon after these notes."),
        "Split melody" => {
            (Notes(0, 3), "The same interval occurs two notes later, so the part sounds like two melodies.")
        }
        // Harmony
        "Dissonant interval between parts" => (Notes(0, 0), "This note is dissonant with a note in a lower part."),
        "Over maximum distance between parts" => {
            (Notes(0, 0), "This note is more than 16 semitones above the next part.")
        }
        "Parts can not cross" => (Notes(0, 0), "This note is lower than the note in the part below it."),
        "Parts can not meet multiple times" => {
            (Notes(0, 0), "This part plays the same note as the next part for a second time.")
        }
        "No simultaneous parallel leaps" => {
            (Notes(0, 1), "This part moves in the same direction while the part next to it leaps.")
        }
        "Leap to same chromatic position" => (Notes(0, 0), "Two parts leap to the same note name at the same time."),
        "Parallel leap by the same interval" => (Notes(0, 1), "Two parts leap by the same interval at the same time."),
        "Repeated perfect fifth" => (Notes(0, 1), "Two parts are a perfect fifth apart two times in a row."),
        "Repeated perfect octave" => (Notes(0, 1), "Two parts are a perfect octave apart two times in a row."),
        "Consonant interval repeated more than three times" => {
            (Notes(0, 3), "This part keeps the same interval with the next part for four notes.")
        }
        "Repeated last note of scale" => (Notes(0, 0), "Two parts play the last note of the scale at the same time."),
        // Modes
        "Choosen note not in mode" => (Notes(0, 0), "This note is not in the mode of the piece."),
        "Invalid move in a minor key" => {
            (Notes(0, 0), "In minor, the sixth and seventh notes are raised to go up and lowered to go down.")
        }
        "Invalid jump in a minor modeChromaticPosition" => {
            (Notes(0, 1), "Minor mode does not permit a jump between these two notes.")
        }
        "Problem with minor mode melodic resolution" => {
            (Notes(0, 1), "The raised seventh must move to the fundamental.")
        }
        "Invalid minor harmonic combination" => {
            (Notes(0, 0), "Minor mode does not permit this note together with a note in a lower part.")
        }
        // Progression
        "Incorrect progression" => (Notes(0, 1), "Anton does not permit a move by this interval."),
        "Range over two octaves" => {
            (WholePart, "The lowest and highest notes of this part are more than two octaves apart.")
        }
        "Incorrect starting note" => {
            (Notes(0, 0), "This part starts on a note that Anton does not permit for this ensemble.")
        }
        "Must finish on the fundamental" => (Notes(0, 0), "This part must end on the fundamental."),
        "No rest for the wicked" => (Notes(0, 0), "Anton does not permit rests."),
        // Chords
        "Chord not resolved" => (WholePart, "A chord in second inversion does not move to the correct chord."),
        "Middle note of triad doubled" => (WholePart, "Two parts play the middle note of the same chord."),
        "Final note not a tonic chord" => (Notes(0, 0), "The piece must end with the tonic chord."),
        "Final chord not in base position" => {
            (Notes(0, 0), "The lowest part must end on the base note of the last chord.")
        }
        // Rhythm
        "Sudden significant change in duration" => {
            (Notes(0, 1), "The length changes too much from one note to the next.")
        }
        "No fast leaps" => (Notes(0, 1), "The part leaps from a fast note."),
        "Highest note must be slow" | "Lowest note must be slow" => {
            (Notes(0, 0), "This note is too fast for its position in the range of the part.")
        }
        "Should not finish on a fast note" => (Notes(0, 0), "The last two notes of a part must be slower."),
        _ => (WholePart, "The rhythm does not match the bars or the time signature."),
    }
}

/// Names in the rule files that contain old spelling or variable names.
fn title(rule: &str) -> &str {
    match rule {
        "Choosen note not in mode" => "Note not in mode",
        "Invalid jump in a minor modeChromaticPosition" => "Invalid jump in minor",
        "No rest for the wicked" => "No rests",
        "Parts can not cross" => "Parts cross",
        "Parts can not meet multiple times" => "Parts meet again",
        "Problem with minor mode melodic resolution" => "Seventh not resolved",
        other => other,
    }
}

fn parse(fact: &str) -> Option<(usize, i64, &str)> {
    let mut args = fact.strip_prefix("error(")?.strip_suffix(')')?.splitn(3, ',');
    let part: usize = args.next()?.trim().parse().ok()?;
    let time: i64 = args.next()?.trim().parse().ok()?;
    Some((part.checked_sub(1)?, time - 1, args.next()?.trim().trim_matches('"')))
}

pub fn explain(piece: &Piece, facts: &[String]) -> Vec<BrokenRule> {
    let mut broken: Vec<BrokenRule> = facts
        .iter()
        .filter_map(|f| parse(f))
        .filter_map(|(part, time, rule)| {
            let end = i64::try_from(piece.parts.get(part)?.notes.len()).ok()? - 1;
            let (span, why) = describe(rule);
            let (first, last) = match span {
                Notes(from, to) => ((time + from).clamp(0, end), (time + to).clamp(0, end)),
                WholePart => (0, end),
            };
            Some(BrokenRule {
                rule: title(rule).to_string(),
                why: why.to_string(),
                part,
                first: usize::try_from(first).ok()?,
                last: usize::try_from(last).ok()?,
            })
        })
        .collect();
    broken.sort_by(|a, b| (a.part, a.first, a.last, &a.rule).cmp(&(b.part, b.first, b.last, &b.rule)));
    broken.dedup();
    broken
}

#[cfg(test)]
mod tests {
    use super::*;

    /// If a rule file gets a new error message, this test shows that `describe` needs it too.
    #[test]
    fn describes_every_error_in_the_rule_files() {
        let files = [
            include_str!("../../../rules/melody.lp"),
            include_str!("../../../rules/harmony.lp"),
            include_str!("../../../rules/modes.lp"),
            include_str!("../../../rules/progression.lp"),
            include_str!("../../../rules/chord.lp"),
            include_str!("../../../rules/styles/solo.lp"),
            include_str!("../../../rules/styles/duet.lp"),
            include_str!("../../../rules/styles/trio.lp"),
            include_str!("../../../rules/styles/quartet.lp"),
        ];
        let generic = describe("").1;
        for line in files.iter().flat_map(|f| f.lines()).filter(|l| l.starts_with("#const err_")) {
            let rule = line.split('"').nth(1).unwrap();
            assert_ne!(describe(rule).1, generic, "{rule}");
        }
    }
}
