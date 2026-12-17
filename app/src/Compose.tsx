import { save } from "@tauri-apps/plugin-dialog";
import { useEffect, useState } from "react";
import { api, messageOf, wasStopped, type Instrument, type Key, type Mode, type Piece, type Style, type TimeSignature } from "./api";
import type { Say } from "./App";
import { BARS, capital, describe, KEYS, minimumNotes, MODES, MOST_NOTES, pieceLength, STYLES, TIME_SIGNATURES } from "./music";
import { Score } from "./Score";
import type { Player } from "./usePlayer";

const PLAY_ID = "compose";
const INSTRUMENTS: [Instrument, string][] = [
  ["basic", "Basic"], ["voices", "Voices"], ["flute", "Flute"], ["wind-quartet", "Wind quartet"],
];
const PART_NAMES: Record<Style, string[]> = {
  solo: ["Melody"],
  duet: ["Melody", "Lower voice"],
  trio: ["Melody", "Middle voice", "Lowest voice"],
  quartet: ["Melody", "Second voice", "Third voice", "Lowest voice"],
};

interface Props {
  piece: Piece | null;
  onPiece: (piece: Piece) => void;
  onDiagnose: (piece: Piece) => void;
  player: Player;
  say: Say;
}

export function Compose({ piece, onPiece, onDiagnose, player, say }: Props) {
  const [name, setName] = useState("My piece");
  const [style, setStyle] = useState<Style>("duet");
  const [mode, setMode] = useState<Mode>("major");
  const [key, setKey] = useState<Key>("C");
  const [rhythm, setRhythm] = useState(true);
  const [bars, setBars] = useState(2);
  const [time, setTime] = useState<TimeSignature>("4/4");
  const [counts, setCounts] = useState(["12", "8", "8", "8"]);
  const [instrument, setInstrument] = useState<Instrument>("basic");
  const [tempo, setTempo] = useState("100");
  const [muted, setMuted] = useState([false, false, false, false]);
  const [working, setWorking] = useState(false);
  const [exporting, setExporting] = useState(false);
  const [seconds, setSeconds] = useState(0);
  const [problem, setProblem] = useState("");

  useEffect(() => {
    if (!working) return;
    const begin = Date.now();
    setSeconds(0);
    const timer = setInterval(() => setSeconds(Math.floor((Date.now() - begin) / 1000)), 500);
    return () => clearInterval(timer);
  }, [working]);

  const used = counts.slice(0, STYLES.indexOf(style) + 1);
  const minimum = minimumNotes(rhythm, bars, time);
  const impossible = minimum > MOST_NOTES;
  const isBad = (count: string) => !/^\d+$/.test(count) || Number(count) < minimum || Number(count) > MOST_NOTES;
  const bad = impossible || used.some(isBad);
  const tempoValue = Number(tempo) >= 20 && Number(tempo) <= 400 ? Number(tempo) : 100;

  /** Keeps the number of notes possible when the bars or the time signature change. */
  const changeRhythm = (nextRhythm: boolean, nextBars: number, nextTime: TimeSignature) => {
    setRhythm(nextRhythm);
    setBars(nextBars);
    setTime(nextTime);
    const least = minimumNotes(nextRhythm, nextBars, nextTime);
    setCounts(counts.map((c, part) => (Number(c) < least ? String(Math.min(least + (part ? 0 : 2), MOST_NOTES)) : c)));
  };

  const compose = async () => {
    player.stop();
    setProblem("");
    setWorking(true);
    try {
      const made = await api.compose({
        name: name.trim(), style, mode, key, counts: used.map(Number),
        rhythm: rhythm ? { bars, timeSignature: time } : null,
      });
      setMuted([false, false, false, false]);
      onPiece(made);
    } catch (error) {
      if (!wasStopped(error)) setProblem(messageOf(error));
    } finally {
      setWorking(false);
    }
  };

  const exportAs = async (type: "pdf" | "wav") => {
    if (!piece) return;
    try {
      const path = await save({ defaultPath: `${piece.name}.${type}`, filters: [{ name: type.toUpperCase(), extensions: [type] }] });
      if (!path) return;
      setExporting(true);
      if (type === "pdf") await api.exportPdf(piece, path);
      else await api.exportWav(piece, path, instrument, tempoValue);
      say(`${type.toUpperCase()} file saved.`, path);
    } catch (error) {
      if (!wasStopped(error)) setProblem(messageOf(error));
    } finally {
      setExporting(false);
    }
  };

  const playing = player.id === PLAY_ID;
  const percent = playing && piece ? Math.round((player.position / pieceLength(piece)) * 100) : 0;

  return (
    <>
      <form className="options" aria-label="Piece settings"
        onSubmit={(event) => {
          event.preventDefault();
          void compose();
        }}>
        <h1>Compose</h1>
        <label className="field">
          Name
          <input value={name} maxLength={80} onChange={(e) => setName(e.target.value)} />
        </label>
        <div className="field">
          Ensemble
          <div className="segments" role="group" aria-label="Ensemble">
            {STYLES.map((s) => (
              <button type="button" key={s} aria-pressed={s === style} onClick={() => setStyle(s)}>{capital(s)}</button>
            ))}
          </div>
        </div>
        <div className="pair key">
          <label className="field">
            Mode
            <select value={mode} onChange={(e) => setMode(e.target.value as Mode)}>
              {MODES.map((m) => <option key={m} value={m}>{capital(m)}</option>)}
            </select>
          </label>
          <label className="field">
            Key
            <select value={key} onChange={(e) => setKey(e.target.value as Key)}>
              {KEYS.map((k) => <option key={k}>{k}</option>)}
            </select>
          </label>
        </div>
        <label className="check">
          <input type="checkbox" checked={rhythm} onChange={(e) => changeRhythm(e.target.checked, bars, time)} />
          Use rhythm
        </label>
        {rhythm && (
          <div className="pair">
            <label className="field">
              Bars
              <select value={bars} onChange={(e) => changeRhythm(rhythm, Number(e.target.value), time)}>
                {BARS.map((b) => <option key={b}>{b}</option>)}
              </select>
            </label>
            <label className="field">
              Time signature
              <select value={time} onChange={(e) => changeRhythm(rhythm, bars, e.target.value as TimeSignature)}>
                {TIME_SIGNATURES.map((t) => <option key={t}>{t}</option>)}
              </select>
            </label>
          </div>
        )}
        <div className="field">
          Notes in each part
          <div className="counts">
            {used.map((count, part) => (
              <label className="field" key={part}>
                Part {part + 1}
                <input type="number" min={minimum} max={MOST_NOTES} value={count} aria-invalid={isBad(count)}
                  onChange={(e) => setCounts(counts.map((c, i) => (i === part ? e.target.value : c)))} />
              </label>
            ))}
          </div>
          <span className={`small ${bad ? "hint-bad" : "muted"}`} style={{ fontWeight: 400 }}>
            {impossible
              ? `${bars} bars of ${time} need ${minimum} notes. The limit is ${MOST_NOTES}. Use fewer bars.`
              : `Each part needs ${minimum} to ${MOST_NOTES} notes${rhythm ? ", one or more for each beat" : ""}.`}
          </span>
        </div>
        <label className="field">
          Instrument for WAV
          <select value={instrument} onChange={(e) => setInstrument(e.target.value as Instrument)}>
            {INSTRUMENTS.map(([id, label]) => <option key={id} value={id}>{label}</option>)}
          </select>
        </label>
        <button className="button primary" disabled={bad || working || !name.trim()}>Compose</button>
      </form>

      <main>
        {problem && <div className="notice bad" role="alert">{problem}</div>}
        {working ? (
          <div className="card center" role="status">
            <strong>Looking for a piece that obeys all the rules</strong>
            <span className="muted">More parts and more notes take longer. {seconds > 1 && `${seconds} seconds`}</span>
            <button className="button" onClick={() => void api.stop()}>Stop</button>
          </div>
        ) : !piece ? (
          <div className="center">
            <strong>No piece yet</strong>
            <span className="muted">Select the options, then select Compose. Anton saves each new piece in your library.</span>
          </div>
        ) : (
          <>
            <div className="row wrap">
              <div className="grow">
                <h2 className="title">{piece.name}</h2>
                <div className="muted">{describe(piece)}</div>
              </div>
              <button className="button" onClick={() => onDiagnose(piece)}>Diagnose</button>
              <button className="button" disabled={exporting} onClick={() => void exportAs("pdf")}>Export PDF</button>
              <button className="button" disabled={exporting} onClick={() => void exportAs("wav")}>Export WAV</button>
            </div>
            <Score piece={piece} position={playing ? player.position : null} muted={muted} />
            <div className="row">
              <button className="button primary steady"
                onClick={() => (playing ? player.stop() : player.play(PLAY_ID, piece, tempoValue, muted))}>
                {playing ? "Stop" : "Play"}
              </button>
              <div className="progress" role="progressbar" aria-label="Playback position" aria-valuenow={percent}
                aria-valuemin={0} aria-valuemax={100}>
                <div style={{ width: `${percent}%` }} />
              </div>
              <label className="field tempo">
                Tempo
                <input type="number" min={20} max={400} value={tempo} aria-invalid={Number(tempo) !== tempoValue}
                  onChange={(e) => setTempo(e.target.value)} />
              </label>
            </div>
            <div className="card mixer">
              {piece.parts.map((part, p) => (
                <div key={p}>
                  <strong>Part {p + 1}</strong>
                  <span className="grow muted">{PART_NAMES[piece.style][p]}, {part.notes.length} notes</span>
                  <button className="button steady" aria-pressed={muted[p]} aria-label={`Mute part ${p + 1}`}
                    onClick={() => {
                      player.stop();
                      setMuted(muted.map((m, i) => (i === p ? !m : m)));
                    }}>
                    {muted[p] ? "Unmute" : "Mute"}
                  </button>
                </div>
              ))}
            </div>
          </>
        )}
      </main>
    </>
  );
}
