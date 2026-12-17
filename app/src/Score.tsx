import { useEffect, useLayoutEffect, useRef, useState, type KeyboardEvent } from "react";
import {
  Accidental, Barline, Beam, Formatter, Renderer, Stave, StaveConnector, StaveNote, Stem, Tuplet, VexFlow, Voice,
} from "vexflow";
import type { Part, Piece } from "./api";
import { isBass, keySignature, noteName, spell } from "./music";

export interface NoteRef {
  part: number;
  index: number;
}

interface Props {
  piece: Piece;
  position: number | null;
  muted?: boolean[];
  /** The notes of the selected error. */
  error?: { part: number; first: number; last: number } | null;
  selected?: NoteRef;
  onSelect?: (note: NoteRef) => void;
  onMove?: (direction: 1 | -1) => void;
}

interface Box {
  part: number;
  index: number;
  left: number;
  top: number;
  width: number;
  height: number;
}

interface Drawn {
  elements: (SVGElement | undefined)[][];
  boxes: Box[];
}

const STAFF_HEIGHT = 40;
const HEADROOM = 40; // VexFlow keeps this space above each staff
const STAFF_GAP = 56;
const NOTE_SPACE = 44;
const GROUP_WITHOUT_BARS = 8;

/** Splits a part into bars. Without rhythm, a group of notes only lets the score continue on a new line. */
const barOf = (piece: Piece, part: Part, index: number) =>
  piece.rhythm ? part.timing[index].bar : Math.floor(index / GROUP_WITHOUT_BARS);

/** How many beats one beam can join. */
function beamSize(piece: Piece) {
  const time = piece.rhythm?.timeSignature;
  return time?.endsWith("/8") ? 3 : 1;
}

function draw(host: HTMLDivElement, piece: Piece, width: number): Drawn {
  host.replaceChildren();
  const bars = Math.max(...piece.parts.map((p) => barOf(piece, p, p.notes.length - 1))) + 1;
  const signature = keySignature(piece);
  const clefs = piece.parts.map((p) => (isBass(piece, p) ? "bass" : "treble"));

  const notes = piece.parts.map((part, p) =>
    part.notes.map((note, i) => {
      const duration = String(part.timing[i].value);
      if (note === null) return new StaveNote({ keys: ["b/4"], duration: `${duration}r`, clef: clefs[p] });
      const { letter, sharps, octave } = spell(piece, note);
      const accidental = (sharps > 0 ? "#" : "b").repeat(Math.abs(sharps));
      return new StaveNote({ keys: [`${letter}${accidental}/${octave}`], duration, clef: clefs[p], autoStem: true });
    }),
  );
  const beams = piece.parts.flatMap((part, p) => {
    const groups = new Map<number, StaveNote[]>();
    part.timing.forEach((time, i) => {
      const group = Math.floor(time.beat / beamSize(piece));
      if (time.value >= 8) groups.set(group, [...(groups.get(group) ?? []), notes[p][i]]);
    });
    return [...groups.values()].filter((g) => g.length > 1).map((g) => new Beam(g, true));
  });
  const triplets = piece.parts.flatMap((part, p) =>
    // Make the inner triplets first, then the outer ones.
    part.triplets.map((t) => {
      const members = notes[p].slice(t.first, t.last + 1);
      // Put the number next to the beam, away from the other notes.
      const location = members[0].getStemDirection() === Stem.UP ? 1 : -1;
      return new Tuplet(members, { numNotes: 3, notesOccupied: 2, bracketed: !members[0].hasBeam(), location });
    }),
  );

  if (!piece.rhythm) {
    // Without bar lines, an accidental stays valid until the next one for the same note.
    for (const row of notes) {
      const voice = new Voice({ numBeats: 4, beatValue: 4 }).setMode(Voice.Mode.SOFT).addTickables(row);
      Accidental.applyAccidentals([voice], signature.name);
    }
  }

  // Put as many bars on each line as fit.
  const columns = Array.from({ length: bars }, (_, bar) =>
    new Set(piece.parts.flatMap((p) => p.timing.filter((_, i) => barOf(piece, p, i) === bar).map((t) => t.start))).size,
  );
  const opening = 90 + 10 * Math.abs(signature.accidentals);
  const lines: number[][] = [];
  let used = Infinity;
  for (let bar = 0; bar < bars; bar++) {
    const need = columns[bar] * NOTE_SPACE + 20;
    if (used + need > width) {
      lines.push([]);
      used = opening;
    }
    lines[lines.length - 1].push(bar);
    used += need;
  }

  // Notes far above or below a staff need more space. Line 5 is the top line of a staff and line 1 the bottom.
  const staves = piece.parts.length;
  const reach = notes.map((row) => row.map((note) => note.getKeyProps()[0].line));
  const above = reach.map((r) => Math.max(0, Math.max(...r) - 5) * 10);
  const below = reach.map((r) => Math.max(0, 1 - Math.min(...r)) * 10);
  const tops = [Math.max(0, above[0] - 25)];
  for (let p = 1; p < staves; p++) {
    tops.push(tops[p - 1] + STAFF_HEIGHT + Math.max(STAFF_GAP, below[p - 1] + above[p] + 30));
  }
  const lineHeight = tops[staves - 1] + HEADROOM + STAFF_HEIGHT + Math.max(36, below[staves - 1] + 12);
  const renderer = new Renderer(host, Renderer.Backends.SVG);
  renderer.resize(width, lines.length * lineHeight + 8);
  const context = renderer.getContext();

  lines.forEach((line, l) => {
    const top = l * lineHeight;
    const total = line.reduce((sum, bar) => sum + columns[bar], 0);
    // A short last line keeps the same note spacing as the full lines.
    const space = Math.min((width - 2 - opening) / total, NOTE_SPACE * 3);
    let x = 1;
    line.forEach((bar, b) => {
      const wide = columns[bar] * space + (b === 0 ? opening : 0);
      const row = piece.parts.map((_, p) => {
        const stave = new Stave(x, top + tops[p], wide);
        if (b === 0) {
          stave.addClef(clefs[p]).addKeySignature(signature.name);
          if (bar === 0 && piece.rhythm) stave.addTimeSignature(piece.rhythm.timeSignature);
        }
        if (bar === bars - 1) stave.setEndBarType(Barline.type.END);
        else if (!piece.rhythm) stave.setEndBarType(Barline.type.NONE);
        if (b > 0) stave.setBegBarType(Barline.type.NONE);
        return stave.setContext(context);
      });
      Stave.formatBegModifiers(row);
      const voices = piece.parts.map((part, p) => {
        const members = notes[p].filter((_, i) => barOf(piece, part, i) === bar);
        return new Voice({ numBeats: 4, beatValue: 4 }).setMode(Voice.Mode.SOFT).addTickables(members);
      });
      if (piece.rhythm) voices.forEach((voice) => Accidental.applyAccidentals([voice], signature.name));
      const formatter = new Formatter();
      voices.forEach((voice) => formatter.joinVoices([voice]));
      const start = Math.max(...row.map((s) => s.getNoteStartX()));
      row.forEach((s) => s.setNoteStartX(start));
      formatter.format(voices, x + wide - start - 24);
      row.forEach((stave) => stave.draw());
      voices.forEach((voice, p) => voice.draw(context, row[p]));
      if (staves > 1) {
        const join = (type: "singleLeft" | "singleRight" | "boldDoubleRight") => new StaveConnector(row[0], row[staves - 1]).setType(type).setContext(context).draw();
        if (b === 0) join("singleLeft");
        if (bar === bars - 1) join("boldDoubleRight");
        else if (piece.rhythm) join("singleRight");
      }
      x += wide;
    });
  });
  beams.forEach((beam) => beam.setContext(context).draw());
  triplets.forEach((triplet) => triplet.setContext(context).draw());

  const boxes = notes.flatMap((row, part) =>
    row.map((note, index) => {
      // Show the box around the note and its stem.
      const { topY, baseY } = note.getStemExtents();
      const top = Math.min(topY, baseY) - 10;
      const height = Math.abs(topY - baseY) + 20;
      return { part, index, left: note.getAbsoluteX() - 9, top, width: 30, height };
    }),
  );
  return { elements: notes.map((row) => row.map((n) => n.getSVGElement())), boxes };
}

export function Score({ piece, position, muted, error, selected, onSelect, onMove }: Props) {
  const frame = useRef<HTMLDivElement>(null);
  const host = useRef<HTMLDivElement>(null);
  const [width, setWidth] = useState(0);
  const [fontsReady, setFontsReady] = useState(false);
  const [drawn, setDrawn] = useState<Drawn | null>(null);

  useEffect(() => {
    // VexFlow contains its fonts. It measures the symbols, so the fonts must be ready first.
    void Promise.all(VexFlow.getFonts().map((font) => document.fonts.load(`30px "${font}"`))).then(() =>
      setFontsReady(true),
    );
  }, []);

  useLayoutEffect(() => {
    const page = frame.current!; // VexFlow sets a fixed width on `host`
    const measure = () => setWidth(page.clientWidth);
    measure(); // The observer can wait until the window is visible.
    const observer = new ResizeObserver(measure);
    observer.observe(page);
    return () => observer.disconnect();
  }, []);

  useLayoutEffect(() => {
    // The width is 0 while a different screen is open.
    if (fontsReady && width > 0) setDrawn(draw(host.current!, piece, width));
  }, [piece, width, fontsReady]);

  useLayoutEffect(() => {
    drawn?.elements.forEach((row, p) =>
      row.forEach((element, i) => {
        const time = piece.parts[p]?.timing[i];
        const plays =
          position !== null && !muted?.[p] && !!time && time.start <= position && position < time.start + time.length;
        element?.classList.toggle("plays", plays);
        element?.classList.toggle("wrong", !!error && error.part === p && i >= error.first && i <= error.last);
      }),
    );
  }, [drawn, piece, position, muted, error]);

  const onKeyDown = (event: KeyboardEvent, note: NoteRef) => {
    const go = (index: number) => {
      const next = frame.current?.querySelector<HTMLElement>(`[data-note="${note.part}-${index}"]`);
      if (next) {
        next.focus();
        onSelect?.({ part: note.part, index });
      }
    };
    if (event.key === "ArrowUp") onMove?.(1);
    else if (event.key === "ArrowDown") onMove?.(-1);
    else if (event.key === "ArrowLeft") go(note.index - 1);
    else if (event.key === "ArrowRight") go(note.index + 1);
    else return;
    event.preventDefault();
  };

  return (
    <div className="card score">
      <div className="score-page" ref={frame}>
        <div ref={host} role="img" aria-label={`Score of ${piece.name}`} />
        {onSelect &&
          drawn?.boxes.map((box) => {
            const on = selected?.part === box.part && selected.index === box.index;
            const note = piece.parts[box.part]?.notes[box.index];
            if (note === undefined) return null;
            return (
              <button
                key={`${box.part}-${box.index}`}
                data-note={`${box.part}-${box.index}`}
                className={on ? "note on" : "note"}
                style={{ left: box.left, top: box.top, width: box.width, height: box.height }}
                aria-label={`Part ${box.part + 1}, note ${box.index + 1}, ${noteName(piece, note)}`}
                aria-pressed={on}
                tabIndex={on ? 0 : -1}
                onClick={() => onSelect(box)}
                onKeyDown={(event) => onKeyDown(event, box)}
              />
            );
          })}
      </div>
    </div>
  );
}
