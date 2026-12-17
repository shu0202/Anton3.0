import { open } from "@tauri-apps/plugin-dialog";
import { useCallback, useEffect, useRef, useState } from "react";
import { api, messageOf, wasStopped, type BrokenRule, type Key, type Mode, type Piece, type Style } from "./api";
import type { Say } from "./App";
import { capital, describe, KEYS, MODES, newPiece, nextNote, noteName, STYLES } from "./music";
import { Score, type NoteRef } from "./Score";
import type { Player } from "./usePlayer";

const PLAY_ID = "diagnose";

interface Props {
  /** The piece that a different screen asks to check. */
  request: Piece | null;
  player: Player;
  say: Say;
}

const where = ({ part, first, last }: BrokenRule) =>
  `Part ${part + 1}, ${first === last ? `note ${first + 1}` : `notes ${first + 1} to ${last + 1}`}`;

export function Diagnose({ request, player, say }: Props) {
  const [original, setOriginal] = useState<Piece | null>(null);
  const [piece, setPiece] = useState<Piece | null>(null);
  /** null means that the piece has changed after the last check. */
  const [broken, setBroken] = useState<BrokenRule[] | null>(null);
  const [current, setCurrent] = useState(0);
  const [selected, setSelected] = useState<NoteRef>({ part: 0, index: 0 });
  const [checking, setChecking] = useState(false);
  const [problem, setProblem] = useState("");
  const dialog = useRef<HTMLDialogElement>(null);
  const latest = useRef(0);

  const check = useCallback(async (target: Piece) => {
    const turn = ++latest.current;
    setProblem("");
    setBroken(null);
    setChecking(true);
    try {
      const result = await api.diagnose(target);
      if (turn !== latest.current) return; // The user opened or changed a piece.
      setBroken(result.broken);
      setCurrent(0);
      if (result.broken[0]) setSelected({ part: result.broken[0].part, index: result.broken[0].first });
    } catch (error) {
      if (turn === latest.current && !wasStopped(error)) setProblem(messageOf(error));
    } finally {
      if (turn === latest.current) setChecking(false);
    }
  }, []);

  const start = useCallback((next: Piece, checkNow: boolean) => {
    latest.current++;
    setChecking(false);
    setProblem("");
    setBroken(null);
    setOriginal(next);
    setPiece(next);
    setSelected({ part: 0, index: 0 });
    if (checkNow) void check(next);
  }, [check]);

  useEffect(() => {
    if (request) start(request, true);
  }, [request, start]);

  const openFile = async () => {
    try {
      const { diagnoseFolder } = await api.getSettings();
      const path = await open({ multiple: false, defaultPath: diagnoseFolder });
      if (path) start(await api.openPiece(path), true);
    } catch (error) {
      setProblem(messageOf(error));
    }
  };

  const savePiece = async () => {
    if (!piece) return;
    try {
      const saved = await api.savePiece(piece);
      setPiece(saved);
      setOriginal(saved);
      say(`Saved as “${saved.name}” in your library.`);
    } catch (error) {
      setProblem(messageOf(error));
    }
  };

  const note = piece?.parts[selected.part]?.notes[selected.index] ?? null;
  const target = (direction: 1 | -1) => (piece && note !== null ? nextNote(piece, note, direction) : null);
  const move = (direction: 1 | -1) => {
    const next = target(direction);
    if (!piece || next === null) return;
    player.stop();
    latest.current++; // The result of a check that runs now is out of date.
    if (checking) void api.stop();
    setChecking(false);
    setBroken(null);
    setProblem("");
    setPiece({
      ...piece,
      parts: piece.parts.map((part, p) =>
        p === selected.part ? { ...part, notes: part.notes.map((n, i) => (i === selected.index ? next : n)) } : part,
      ),
    });
  };

  const playing = player.id === PLAY_ID;
  const error = broken?.[current] ?? null;

  return (
    <main>
      <div className="row wrap">
        <div className="grow">
          <h1>{piece?.name ?? "Diagnose"}</h1>
          {piece && <div className="muted">{describe(piece)}</div>}
        </div>
        <button className="button" onClick={() => dialog.current?.showModal()}>New piece</button>
        <button className="button" onClick={() => void openFile()}>Open file</button>
        {piece && (
          <>
            <button className="button" onClick={() => void savePiece()}>Save copy</button>
            <button className="button primary" disabled={checking} onClick={() => void check(piece)}>Check piece</button>
          </>
        )}
      </div>
      {problem && <div className="notice bad" role="alert">{problem}</div>}

      {!piece ? (
        <div className="center">
          <strong>No piece is open</strong>
          <span className="muted">Open a file, make a new piece, or select Diagnose on a piece in the library.</span>
        </div>
      ) : (
        <>
          <Score piece={piece} position={playing ? player.position : null} error={error}
            selected={selected} onSelect={setSelected} onMove={move} />
          <div className="row wrap">
            <button className="button steady"
              onClick={() => (playing ? player.stop() : player.play(PLAY_ID, piece, 120))}>
              {playing ? "Stop" : "Play"}
            </button>
            <div className="grow" aria-live="polite">
              <strong>Part {selected.part + 1}, note {selected.index + 1}</strong>{" "}
              <span className="muted">{noteName(piece, note)}</span>
            </div>
            <button className="button" disabled={target(-1) === null} onClick={() => move(-1)}>Lower note</button>
            <button className="button" disabled={target(1) === null} onClick={() => move(1)}>Raise note</button>
            <button className="button" disabled={piece === original} onClick={() => original && start(original, true)}>
              Undo changes
            </button>
          </div>
          {checking ? (
            <div className="notice row" role="status">
              <span className="grow">Checking the piece. A quartet with rhythm can take 10 seconds or more.</span>
              <button className="button" onClick={() => void api.stop()}>Stop</button>
            </div>
          ) : broken === null ? (
            !problem && <div className="notice" role="status">Select “Check piece” to find the broken rules.</div>
          ) : broken.length === 0 ? (
            <div className="notice" role="status">No broken rules. This piece obeys all of Anton's rules.</div>
          ) : (
            <>
              <h2>{broken.length} broken {broken.length === 1 ? "rule" : "rules"}</h2>
              <div className="rules">
                {broken.map((b, i) => (
                  <button key={i} aria-pressed={i === current}
                    onClick={() => {
                      setCurrent(i);
                      setSelected({ part: b.part, index: b.first });
                    }}>
                    <strong>{b.rule}</strong>
                    <span>{b.why}</span>
                    <span className="small muted">{where(b)}</span>
                  </button>
                ))}
              </div>
            </>
          )}
        </>
      )}

      <dialog ref={dialog} aria-labelledby="new-piece">
        <form method="dialog"
          onSubmit={(event) => {
            const data = new FormData(event.currentTarget);
            const text = (name: string) => String(data.get(name));
            start(
              newPiece(text("name").trim() || "Untitled", text("style") as Style, text("mode") as Mode,
                text("key") as Key, Number(text("count"))),
              false,
            );
          }}>
          <h2 id="new-piece">New piece</h2>
          <label className="field">Name<input name="name" defaultValue="Untitled" maxLength={80} /></label>
          <label className="field">
            Ensemble
            <select name="style">{STYLES.map((s) => <option key={s} value={s}>{capital(s)}</option>)}</select>
          </label>
          <div className="pair key">
            <label className="field">
              Mode
              <select name="mode">{MODES.map((m) => <option key={m} value={m}>{capital(m)}</option>)}</select>
            </label>
            <label className="field">Key<select name="key">{KEYS.map((k) => <option key={k}>{k}</option>)}</select></label>
          </div>
          <label className="field">
            Notes in each part
            <input name="count" type="number" min={2} max={64} required defaultValue={8} />
          </label>
          <div className="row">
            <button type="button" className="button" onClick={() => dialog.current?.close()}>Cancel</button>
            <button className="button primary">Make piece</button>
          </div>
        </form>
      </dialog>
    </main>
  );
}
