//! A piece of music, and its conversion to and from Anton's answer set facts.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt::Write;

/// Length of a whole note. It divides evenly by every split that the rhythm rules make.
pub const WHOLE: u32 = 3456;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Style {
    Solo,
    Duet,
    Trio,
    Quartet,
}

impl Style {
    pub fn name(self) -> &'static str {
        match self {
            Self::Solo => "solo",
            Self::Duet => "duet",
            Self::Trio => "trio",
            Self::Quartet => "quartet",
        }
    }

    pub fn parts(self) -> usize {
        match self {
            Self::Solo => 1,
            Self::Duet => 2,
            Self::Trio => 3,
            Self::Quartet => 4,
        }
    }

    /// The highest note number that the rules accept. The lowest is 1.
    pub fn top_note(self) -> i32 {
        match self {
            Self::Solo => 49,
            Self::Duet | Self::Trio => 61,
            Self::Quartet => 68,
        }
    }

    fn parse(text: &str) -> Option<Self> {
        [Self::Solo, Self::Duet, Self::Trio, Self::Quartet].into_iter().find(|s| s.name() == text)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Major,
    Minor,
    Dorian,
    Phrygian,
    Lydian,
    Mixolydian,
}

impl Mode {
    pub fn name(self) -> &'static str {
        match self {
            Self::Major => "major",
            Self::Minor => "minor",
            Self::Dorian => "dorian",
            Self::Phrygian => "phrygian",
            Self::Lydian => "lydian",
            Self::Mixolydian => "mixolydian",
        }
    }

    fn parse(text: &str) -> Option<Self> {
        [Self::Major, Self::Minor, Self::Dorian, Self::Phrygian, Self::Lydian, Self::Mixolydian]
            .into_iter()
            .find(|m| m.name() == text)
    }

    /// The key that uses only natural notes. Anton uses it when a file gives no key.
    fn native_key(self) -> Key {
        match self {
            Self::Major | Self::Minor => Key::C,
            Self::Dorian => Key::D,
            Self::Phrygian => Key::E,
            Self::Lydian => Key::F,
            Self::Mixolydian => Key::G,
        }
    }

    /// Semitones from the fundamental to each of the seven notes of the scale.
    pub fn scale(self) -> [i32; 7] {
        match self {
            Self::Major => [0, 2, 4, 5, 7, 9, 11],
            Self::Minor => [0, 2, 3, 5, 7, 8, 10],
            Self::Dorian => [0, 2, 3, 5, 7, 9, 10],
            Self::Phrygian => [0, 1, 3, 5, 7, 8, 10],
            Self::Lydian => [0, 2, 4, 6, 7, 9, 11],
            Self::Mixolydian => [0, 2, 4, 5, 7, 9, 10],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Key {
    C,
    D,
    E,
    F,
    G,
    A,
    B,
}

impl Key {
    pub const ALL: [Self; 7] = [Self::C, Self::D, Self::E, Self::F, Self::G, Self::A, Self::B];

    /// Semitones above C.
    pub fn offset(self) -> i32 {
        [0, 2, 4, 5, 7, 9, 11][self as usize]
    }

    fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| format!("{k:?}") == text)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TimeSignature {
    #[serde(rename = "2/2")]
    TwoTwo,
    #[serde(rename = "3/4")]
    ThreeFour,
    #[serde(rename = "4/4")]
    FourFour,
    #[serde(rename = "3/8")]
    ThreeEight,
    #[serde(rename = "6/8")]
    SixEight,
    #[serde(rename = "9/8")]
    NineEight,
    #[serde(rename = "12/8")]
    TwelveEight,
}

impl TimeSignature {
    const ALL: [Self; 7] = [
        Self::TwoTwo,
        Self::ThreeFour,
        Self::FourFour,
        Self::ThreeEight,
        Self::SixEight,
        Self::NineEight,
        Self::TwelveEight,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::TwoTwo => "2/2",
            Self::ThreeFour => "3/4",
            Self::FourFour => "4/4",
            Self::ThreeEight => "3/8",
            Self::SixEight => "6/8",
            Self::NineEight => "9/8",
            Self::TwelveEight => "12/8",
        }
    }

    fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.name() == text)
    }

    /// (beats in a bar, written value of one beat)
    pub fn beats(self) -> (u32, u32) {
        let (top, bottom) = self.name().split_once('/').expect("a time signature has a slash");
        (top.parse().expect("number"), bottom.parse().expect("number"))
    }

    /// How many layers `rhythm.lp` uses to divide a bar into beats (`meterDepth`).
    fn layers(self) -> u32 {
        match self {
            Self::TwoTwo => 1,
            Self::ThreeFour | Self::FourFour => 2,
            Self::ThreeEight | Self::SixEight | Self::NineEight | Self::TwelveEight => 3,
        }
    }
}

/// One division in the rhythm tree: the node at `depth` splits into `parts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Split {
    pub depth: u32,
    pub node: u64,
    pub parts: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Rhythm {
    pub time_signature: TimeSignature,
    pub bars: u32,
    /// For each part, the splits at and below the level of the beats.
    pub splits: Vec<Vec<Split>>,
}

/// Where a note is in time, and how to write it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Timing {
    pub start: u32,
    pub length: u32,
    /// 4 is a quarter note, 8 an eighth note.
    pub value: u32,
    pub bar: u32,
    pub beat: u32,
}

/// Three equal notes in the time of two, from note `first` to note `last`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Triplet {
    pub first: usize,
    pub last: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Part {
    /// Anton note numbers. 25 is the fundamental near middle C. `None` is a rest.
    pub notes: Vec<Option<i32>>,
    #[serde(default)]
    pub timing: Vec<Timing>,
    #[serde(default)]
    pub triplets: Vec<Triplet>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Piece {
    pub name: String,
    pub style: Style,
    pub mode: Mode,
    pub key: Key,
    pub rhythm: Option<Rhythm>,
    pub parts: Vec<Part>,
}

#[derive(Debug, PartialEq)]
enum Term {
    Int(i64),
    Text(String),
}

struct Atom {
    name: String,
    args: Vec<Term>,
}

impl Atom {
    fn parse(text: &str) -> Option<Self> {
        let (name, rest) = text.trim().split_once('(')?;
        let args = rest.strip_suffix(')')?;
        if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            return None;
        }
        let args = args
            .split(',')
            .map(|a| {
                let a = a.trim();
                a.parse().map_or_else(|_| Term::Text(a.trim_matches('"').to_string()), Term::Int)
            })
            .collect();
        Some(Self { name: name.to_string(), args })
    }

    fn ints<const N: usize>(&self) -> Option<[i64; N]> {
        let ints: Vec<i64> =
            self.args.iter().map(|t| if let Term::Int(i) = t { Some(*i) } else { None }).collect::<Option<_>>()?;
        ints.try_into().ok()
    }

    fn text(&self, index: usize) -> Option<&str> {
        match self.args.get(index)? {
            Term::Text(t) => Some(t),
            Term::Int(_) => None,
        }
    }
}

fn to_index(value: i64) -> Option<usize> {
    usize::try_from(value).ok().filter(|v| (1..=4096).contains(v)).map(|v| v - 1)
}

impl Piece {
    /// Reads a file in Anton's example format.
    pub fn from_file_text(name: &str, text: &str) -> Result<Self, String> {
        let mut key = None;
        let mut code = String::new();
        for line in text.lines() {
            if let Some(value) = line.trim().strip_prefix("% key:") {
                key = Key::parse(value.trim());
            }
            code.push_str(line.split('%').next().unwrap_or(""));
            code.push('\n');
        }
        Self::from_facts(name, key, code.split('.'))
    }

    /// Reads the facts of an answer set. Facts that do not describe the piece are ignored.
    pub fn from_facts<'a>(
        name: &str,
        key: Option<Key>,
        facts: impl IntoIterator<Item = &'a str>,
    ) -> Result<Self, String> {
        let mut style = None;
        let mut mode = None;
        let mut has_rhythm = false;
        let mut time_signature = None;
        let mut bars = None;
        let mut measure_depth = None;
        let mut notes: BTreeMap<usize, BTreeMap<usize, Option<i32>>> = BTreeMap::new();
        let mut splits: BTreeMap<usize, Vec<Split>> = BTreeMap::new();

        for atom in facts.into_iter().filter_map(Atom::parse) {
            match atom.name.as_str() {
                "style" => style = atom.text(0).and_then(Style::parse).or(style),
                "mode" => mode = atom.text(0).and_then(Mode::parse).or(mode),
                "rhythm" => has_rhythm |= atom.ints() == Some([1]),
                "measureLimit" => bars = atom.ints().map(|[n]| n),
                "measureDepth" => measure_depth = atom.ints().map(|[n]| n),
                "treeTimeSignature" => {
                    time_signature = atom.text(1).and_then(TimeSignature::parse).or(time_signature);
                }
                "choosenNote" => {
                    if let Some([p, t, n]) = atom.ints() {
                        if let (Some(p), Some(t), Ok(n)) = (to_index(p), to_index(t), i32::try_from(n)) {
                            notes.entry(p).or_default().insert(t, Some(n));
                        }
                    }
                }
                "rest" => {
                    if let Some([p, t]) = atom.ints() {
                        if let (Some(p), Some(t)) = (to_index(p), to_index(t)) {
                            notes.entry(p).or_default().insert(t, None);
                        }
                    }
                }
                "expand" => {
                    if let Some([p, d, n, e]) = atom.ints() {
                        if let (Some(p), Ok(depth), Ok(node), Ok(parts)) =
                            (to_index(p), d.try_into(), n.try_into(), e.try_into())
                        {
                            splits.entry(p).or_default().push(Split { depth, node, parts });
                        }
                    }
                }
                _ => {}
            }
        }

        if notes.is_empty() {
            return Err(format!("“{name}” has no notes."));
        }
        let style = style.ok_or_else(|| format!("“{name}” has no ensemble (style)."))?;
        let mode = mode.ok_or_else(|| format!("“{name}” has no mode."))?;
        let mut parts = Vec::new();
        for p in 0..style.parts() {
            let found = notes.remove(&p).ok_or_else(|| format!("Part {} of “{name}” has no notes.", p + 1))?;
            if found.keys().copied().ne(0..found.len()) {
                return Err(format!("Part {} of “{name}” has a missing note.", p + 1));
            }
            parts.push(Part { notes: found.into_values().collect(), timing: vec![], triplets: vec![] });
        }

        let rhythm = if has_rhythm {
            let missing = || format!("“{name}” uses rhythm, but its time signature or bars are missing.");
            let time_signature = time_signature.ok_or_else(missing)?;
            let bars = bars.and_then(|b| u32::try_from(b).ok()).filter(|b| (1..=64).contains(b)).ok_or_else(missing)?;
            let measure_depth = measure_depth.and_then(|d| u32::try_from(d).ok()).ok_or_else(missing)?;
            if measure_depth != measure_depth_of(bars)? {
                return Err(format!("“{name}” has an incorrect number of bars."));
            }
            let beat_depth = measure_depth + time_signature.layers();
            let splits = (0..style.parts())
                .map(|p| {
                    let mut s = splits.remove(&p).unwrap_or_default();
                    s.retain(|s| s.depth >= beat_depth);
                    s.sort_by_key(|s| (s.depth, s.node));
                    s
                })
                .collect();
            Some(Rhythm { time_signature, bars, splits })
        } else {
            None
        };

        let mut piece =
            Self { name: name.to_string(), style, mode, key: key.unwrap_or_else(|| mode.native_key()), rhythm, parts };
        piece.lay_out()?;
        Ok(piece)
    }

    /// Calculates when each note starts and how to write it.
    pub fn lay_out(&mut self) -> Result<(), String> {
        if self.parts.len() != self.style.parts() {
            return Err("The number of parts does not match the ensemble.".into());
        }
        for (index, part) in self.parts.iter_mut().enumerate() {
            part.triplets.clear();
            part.timing = match &self.rhythm {
                None => (0u32..)
                    .zip(&part.notes)
                    .map(|(i, _)| Timing { start: i * WHOLE / 4, length: WHOLE / 4, value: 4, bar: 0, beat: i })
                    .collect(),
                Some(rhythm) => {
                    let splits = rhythm.splits.get(index).ok_or("A part has no rhythm.")?;
                    rhythm_timing(rhythm, splits, &mut part.triplets)?
                }
            };
            if part.timing.len() != part.notes.len() {
                return Err(format!("The rhythm of part {} does not match its notes.", index + 1));
            }
        }
        Ok(())
    }

    /// Total length, where a whole note is `WHOLE`.
    pub fn length(&self) -> u32 {
        self.parts.iter().filter_map(|p| p.timing.last()).map(|t| t.start + t.length).max().unwrap_or(0)
    }

    pub fn midi(&self, note: i32) -> i32 {
        note + 35 + self.key.offset()
    }

    /// Writes the piece in Anton's example format, which `programBuilder.pl` also reads.
    pub fn to_file_text(&self) -> String {
        let mut out = format!("% Made with Anton\n% key: {:?}\n", self.key);
        out.push_str(&self.to_facts());
        out
    }

    pub fn to_facts(&self) -> String {
        let mut out = String::new();
        // Writing to a String cannot fail.
        let _ = self.write_facts(&mut out);
        out
    }

    fn write_facts(&self, out: &mut String) -> std::fmt::Result {
        if let Some(rhythm) = &self.rhythm {
            let depth = measure_depth_of(rhythm.bars).map_err(|_| std::fmt::Error)?;
            writeln!(out, "rhythm(1).\nmeasureLimit({}).\nmeasureDepth({depth}).", rhythm.bars)?;
            for (p, splits) in (1..).zip(&rhythm.splits) {
                let name = rhythm.time_signature.name();
                writeln!(out, "treeTimeSignature({p},\"{name}\").\nmeterDepthConfig({p},\"{name}\").")?;
                for s in splits {
                    writeln!(out, "expand({p},{},{},{}).", s.depth, s.node, s.parts)?;
                }
            }
        }
        writeln!(out, "mode({}).", self.mode.name())?;
        for (p, part) in (1..).zip(&self.parts) {
            writeln!(out, "part({p}).")?;
            for (t, note) in (1..).zip(&part.notes) {
                match note {
                    Some(n) => writeln!(out, "choosenNote({p},{t},{n}).")?,
                    None => writeln!(out, "rest({p},{t}).")?,
                }
            }
            writeln!(out, "partTimeMax({p},{}).", part.notes.len())?;
        }
        writeln!(out, "style({}).", self.style.name())
    }
}

/// The rules build bars from splits by two and by three, so only 2^a * 3^b bars are possible.
pub fn measure_depth_of(bars: u32) -> Result<u32, String> {
    let mut left = bars;
    let mut depth = 1;
    for factor in [2, 3] {
        while left > 0 && left.is_multiple_of(factor) {
            left /= factor;
            depth += 1;
        }
    }
    if left == 1 {
        Ok(depth)
    } else {
        Err(format!("{bars} bars is not possible. Use 1, 2, 3, 4, 6 or 8 bars."))
    }
}

struct Walk<'a> {
    splits: &'a BTreeMap<(u32, u64), u32>,
    timing: Vec<Timing>,
    triplets: &'a mut Vec<Triplet>,
}

impl Walk<'_> {
    fn visit(&mut self, depth: u32, node: u64, at: Timing) -> Result<(), String> {
        let Some(&parts) = self.splits.get(&(depth, node)) else {
            self.timing.push(at);
            return Ok(());
        };
        if !(1..=3).contains(&parts) || !at.length.is_multiple_of(parts) || depth > 16 {
            return Err("The piece has a rhythm that Anton cannot read.".into());
        }
        let length = at.length / parts;
        // Two or three notes inside one note are both written one value shorter.
        let value = if parts == 1 { at.value } else { at.value * 2 };
        let first = self.timing.len();
        for i in 0..parts {
            self.visit(
                depth + 1,
                node * 3 + u64::from(i),
                Timing { start: at.start + i * length, length, value, ..at },
            )?;
        }
        if parts == 3 {
            self.triplets.push(Triplet { first, last: self.timing.len() - 1 });
        }
        Ok(())
    }
}

fn rhythm_timing(rhythm: &Rhythm, splits: &[Split], triplets: &mut Vec<Triplet>) -> Result<Vec<Timing>, String> {
    let (beats, value) = rhythm.time_signature.beats();
    let depth = measure_depth_of(rhythm.bars)? + rhythm.time_signature.layers();
    let roots: Vec<u64> = splits.iter().filter(|s| s.depth == depth).map(|s| s.node).collect();
    if roots.len() != (rhythm.bars * beats) as usize {
        return Err("The rhythm does not fill all the bars.".into());
    }
    let map = splits.iter().map(|s| ((s.depth, s.node), s.parts)).collect();
    let mut walk = Walk { splits: &map, timing: vec![], triplets };
    let length = WHOLE / value;
    for (i, node) in (0u32..).zip(roots) {
        walk.visit(depth, node, Timing { start: i * length, length, value, bar: i / beats, beat: i })?;
    }
    Ok(walk.timing)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_the_layers_of_bars() {
        assert_eq!(measure_depth_of(1), Ok(1));
        assert_eq!(measure_depth_of(2), Ok(2));
        assert_eq!(measure_depth_of(6), Ok(3));
        assert_eq!(measure_depth_of(8), Ok(4));
        assert!(measure_depth_of(0).is_err());
        assert!(measure_depth_of(5).is_err());
    }

    #[test]
    fn keeps_a_piece_the_same_after_it_is_written_and_read() {
        let text = include_str!("../../../examples/rhythm/quartet-chord-example.1");
        let mut piece = Piece::from_file_text("q", text).unwrap();
        piece.key = Key::G;
        let again = Piece::from_file_text("q", &piece.to_file_text()).unwrap();
        assert_eq!(piece, again);
    }

    #[test]
    fn fills_each_bar_exactly() {
        let text = include_str!("../../../examples/rhythm/quartet-chord-example.1");
        let piece = Piece::from_file_text("q", text).unwrap();
        for part in &piece.parts {
            let total: u32 = part.timing.iter().map(|t| t.length).sum();
            assert_eq!(total, 2 * WHOLE);
            for pair in part.timing.windows(2) {
                assert_eq!(pair[0].start + pair[0].length, pair[1].start);
            }
        }
        assert!(piece.parts.iter().any(|p| !p.triplets.is_empty()));
    }

    #[test]
    fn rejects_a_file_with_a_missing_note() {
        let text = "style(solo). mode(major). choosenNote(1,1,25). choosenNote(1,3,25).";
        assert!(Piece::from_file_text("x", text).unwrap_err().contains("missing note"));
    }
}
