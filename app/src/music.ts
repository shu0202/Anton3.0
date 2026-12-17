import type { Key, Mode, Part, Piece, Style, TimeSignature } from "./api";

export const WHOLE = 3456; // must be the same as in piece.rs
export const QUARTER = WHOLE / 4;

export const STYLES: Style[] = ["solo", "duet", "trio", "quartet"];
export const MODES: Mode[] = ["major", "minor", "dorian", "phrygian", "lydian", "mixolydian"];
export const KEYS: Key[] = ["C", "D", "E", "F", "G", "A", "B"];
export const TIME_SIGNATURES: TimeSignature[] = ["2/2", "3/4", "4/4", "3/8", "6/8", "9/8", "12/8"];
export const BARS = [1, 2, 3, 4, 6, 8];
export const MOST_NOTES = 64;

/** The notes on which each part can start, and the highest note of each ensemble. See rules/styles. */
export const START: Record<Style, number[]> = {
  solo: [25],
  duet: [37, 25],
  trio: [37, 32, 25],
  quartet: [44, 37, 32, 25],
};
const TOP: Record<Style, number> = { solo: 49, duet: 61, trio: 61, quartet: 68 };

const NATURAL = [0, 2, 4, 5, 7, 9, 11];
const SCALE: Record<Mode, number[]> = {
  major: [0, 2, 4, 5, 7, 9, 11],
  minor: [0, 2, 3, 5, 7, 8, 10],
  dorian: [0, 2, 3, 5, 7, 9, 10],
  phrygian: [0, 1, 3, 5, 7, 8, 10],
  lydian: [0, 2, 4, 6, 7, 9, 11],
  mixolydian: [0, 2, 4, 5, 7, 9, 10],
};

const mod = (a: number, b: number) => ((a % b) + b) % b;
export const capital = (text: string) => text.charAt(0).toUpperCase() + text.slice(1);

export const toMidi = (piece: Piece, note: number) => note + 35 + NATURAL[KEYS.indexOf(piece.key)];

/** Spells a note with the letter that its position in the scale gives it. */
export function spell(piece: Piece, note: number) {
  const midi = toMidi(piece, note);
  const tonic = KEYS.indexOf(piece.key);
  const above = mod(midi - NATURAL[tonic], 12);
  // A note outside the scale is a raised form of the note below it, such as the minor seventh.
  const degree = SCALE[piece.mode].filter((s) => s <= above).length - 1;
  const letter = (tonic + degree) % 7;
  let sharps = mod(midi - NATURAL[letter], 12);
  if (sharps > 6) sharps -= 12;
  return { letter: KEYS[letter], sharps, octave: Math.floor((midi - sharps) / 12) - 1 };
}

export function noteName(piece: Piece, note: number | null) {
  if (note === null) return "Rest";
  const { letter, sharps, octave } = spell(piece, note);
  return letter + (sharps > 0 ? "♯" : "♭").repeat(Math.abs(sharps)) + octave;
}

/** The major key with the same key signature, as VexFlow names it. */
export function keySignature(piece: Piece) {
  const major = { C: 0, D: 2, E: 4, F: -1, G: 1, A: 3, B: 5 }[piece.key];
  const shift = { major: 0, minor: -3, dorian: -2, phrygian: -4, lydian: 1, mixolydian: -1 }[piece.mode];
  const accidentals = major + shift; // sharps are positive, flats are negative
  const names = ["Cb", "Gb", "Db", "Ab", "Eb", "Bb", "F", "C", "G", "D", "A", "E", "B", "F#", "C#"];
  return { name: names[accidentals + 7], accidentals };
}

/** The next note up or down that the mode permits, or null at the end of the range. */
export function nextNote(piece: Piece, note: number, direction: 1 | -1) {
  const allowed = new Set(SCALE[piece.mode]);
  if (piece.mode === "minor") allowed.add(9).add(11); // raised sixth and seventh
  for (let n = note + direction; n >= 1 && n <= TOP[piece.style]; n += direction) {
    if (allowed.has(mod(n - 1, 12))) return n;
  }
  return null;
}

export function isBass(piece: Piece, part: Part) {
  const notes = part.notes.filter((n) => n !== null).map((n) => toMidi(piece, n));
  return notes.reduce((sum, n) => sum + n, 0) < 58 * notes.length;
}

export const minimumNotes = (rhythm: boolean, bars: number, time: TimeSignature) =>
  rhythm ? bars * Number(time.split("/")[0]) : 4;

export const pieceLength = (piece: Piece) =>
  Math.max(...piece.parts.map((p) => p.timing[p.timing.length - 1]).map((t) => t.start + t.length));

export function describe(piece: Piece) {
  const what = `${capital(piece.style)} in ${piece.key} ${piece.mode}`;
  if (piece.rhythm) {
    const { bars, timeSignature } = piece.rhythm;
    return `${what}, ${timeSignature}, ${bars} ${bars === 1 ? "bar" : "bars"}`;
  }
  const counts = piece.parts.map((p) => p.notes.length);
  if (counts.length === 1) return `${what}, ${counts[0]} notes`;
  return counts.every((c) => c === counts[0])
    ? `${what}, ${counts[0]} notes in each part`
    : `${what}, ${counts.join(", ")} notes`;
}

export function newPiece(name: string, style: Style, mode: Mode, key: Key, count: number): Piece {
  const timing = Array.from({ length: count }, (_, i) => ({
    start: i * QUARTER, length: QUARTER, value: 4, bar: 0, beat: i,
  }));
  const parts = START[style].map((n) => ({ notes: Array<number>(count).fill(n), timing, triplets: [] }));
  return { name, style, mode, key, rhythm: null, parts };
}
