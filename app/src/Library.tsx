import { useEffect, useMemo, useState } from "react";
import { api, messageOf, type Entry, type Piece } from "./api";
import type { Say } from "./App";
import { capital, pieceLength } from "./music";
import type { Player } from "./usePlayer";

const FILTERS = ["All", "My pieces", "Examples"] as const;

interface Props {
  open: boolean;
  onOpen: (piece: Piece) => void;
  onDiagnose: (piece: Piece) => void;
  player: Player;
  say: Say;
}

const isMine = (entry: Entry) => entry.source === "composed" || entry.source === "diagnose";
const info = ({ piece, source }: Entry) =>
  `${capital(piece.style)}${piece.rhythm ? " with rhythm" : ""}, ${capital(piece.mode)}${source === "broken" ? ", has errors" : ""}`;

/** A small picture of the melody and the other parts. */
function Contour({ piece }: { piece: Piece }) {
  const all = piece.parts.flatMap((p) => p.notes).filter((n) => n !== null);
  const low = Math.min(...all);
  const range = Math.max(...all) - low || 1;
  const scale = 260 / pieceLength(piece);
  const line = (p: number) =>
    piece.parts[p].timing
      .map((t, i) => {
        const note = piece.parts[p].notes[i];
        return note === null ? "" : `M${t.start * scale + 1} ${66 - (60 * (note - low)) / range}h${Math.max(t.length * scale - 3, 1)}`;
      })
      .join("");
  return (
    <svg viewBox="0 0 260 72" preserveAspectRatio="none" fill="none" aria-hidden="true">
      {piece.parts.map((_, p) => p > 0 && <path key={p} d={line(p)} stroke="var(--field)" strokeWidth="3.5" />)}
      <path d={line(0)} stroke="var(--accent)" strokeWidth="4" />
    </svg>
  );
}

export function Library({ open, onOpen, onDiagnose, player, say }: Props) {
  const [entries, setEntries] = useState<Entry[] | null>(null);
  const [query, setQuery] = useState("");
  const [filter, setFilter] = useState<(typeof FILTERS)[number]>("All");

  useEffect(() => {
    if (open) api.listPieces().then(setEntries).catch((e) => say(messageOf(e)));
  }, [open, say]);

  const shown = useMemo(() => {
    const words = query.trim().toLowerCase().split(/\s+/);
    return (entries ?? []).filter((entry) => {
      if (filter !== "All" && isMine(entry) !== (filter === "My pieces")) return false;
      const text = `${entry.piece.name} ${info(entry)}`.toLowerCase();
      return words.every((word) => text.includes(word));
    });
  }, [entries, query, filter]);

  return (
    <main>
      <div className="row wrap">
        <h1 className="grow">Library</h1>
        <input className="search" type="search" aria-label="Search pieces" placeholder="Search by name or mode"
          value={query} onChange={(e) => setQuery(e.target.value)} />
        <div className="segments filters" role="group" aria-label="Show">
          {FILTERS.map((f) => <button key={f} aria-pressed={f === filter} onClick={() => setFilter(f)}>{f}</button>)}
        </div>
      </div>
      <div className="pieces">
        {shown.map((entry) => {
          const { piece } = entry;
          const id = entry.path ?? `${entry.source}/${piece.name}`;
          const playing = player.id === id;
          return (
            <article className="card" key={id}>
              <Contour piece={piece} />
              <div>
                <h2>{piece.name}</h2>
                <div className="muted">{info(entry)}</div>
              </div>
              <div className="row">
                <button className="button" aria-label={`${playing ? "Stop" : "Play"} ${piece.name}`}
                  onClick={() => (playing ? player.stop() : player.play(id, piece, 120))}>
                  {playing ? "Stop" : "Play"}
                </button>
                {entry.source === "composed" ? (
                  <button className="button" aria-label={`Open ${piece.name}`} onClick={() => onOpen(piece)}>Open</button>
                ) : (
                  <button className="button" aria-label={`Diagnose ${piece.name}`} onClick={() => onDiagnose(piece)}>Diagnose</button>
                )}
              </div>
            </article>
          );
        })}
      </div>
      {entries && shown.length === 0 && (
        <div className="center">
          <span className="muted">
            {filter === "My pieces" && !query
              ? "You have no pieces yet. Anton adds each piece that you compose."
              : "No piece matches your search. Try a different name or mode."}
          </span>
        </div>
      )}
    </main>
  );
}
