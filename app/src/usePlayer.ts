import { useCallback, useEffect, useRef, useState } from "react";
import type { Piece } from "./api";
import { pieceLength, QUARTER, toMidi } from "./music";

export interface Player {
  /** The id of the piece that plays now. */
  id: string | null;
  /** The position of the latest note, in the same unit as Timing.start. */
  position: number;
  play: (id: string, piece: Piece, tempo: number, muted?: boolean[]) => void;
  stop: () => void;
}

export function usePlayer(): Player {
  const [now, setNow] = useState<{ id: string | null; position: number }>({ id: null, position: 0 });
  const context = useRef<AudioContext | null>(null);
  const frame = useRef(0);

  const stop = useCallback(() => {
    cancelAnimationFrame(frame.current);
    void context.current?.close();
    context.current = null;
    setNow({ id: null, position: 0 });
  }, []);

  const play = useCallback((id: string, piece: Piece, tempo: number, muted: boolean[] = []) => {
    stop();
    const audio = new AudioContext();
    context.current = audio;
    const seconds = 60 / tempo / QUARTER;
    const begin = audio.currentTime + 0.08;
    const starts = new Set<number>();
    piece.parts.forEach((part, p) => {
      part.timing.forEach((time, i) => {
        starts.add(time.start);
        const note = part.notes[i];
        if (note === null || muted[p]) return;
        const at = begin + time.start * seconds;
        const length = time.length * seconds;
        const oscillator = audio.createOscillator();
        const gain = audio.createGain();
        oscillator.type = "triangle";
        oscillator.frequency.value = 440 * 2 ** ((toMidi(piece, note) - 69) / 12);
        gain.gain.setValueAtTime(0, at);
        gain.gain.linearRampToValueAtTime(0.5 / piece.parts.length, at + 0.015);
        gain.gain.exponentialRampToValueAtTime(0.001, at + length * 0.98);
        oscillator.connect(gain).connect(audio.destination);
        oscillator.start(at);
        oscillator.stop(at + length);
      });
    });
    const order = [...starts].sort((a, b) => a - b);
    const end = pieceLength(piece);
    let index = 0;
    setNow({ id, position: 0 });
    const tick = () => {
      const position = (audio.currentTime - begin) / seconds;
      if (position >= end) return stop();
      const before = index;
      while (index + 1 < order.length && order[index + 1] <= position) index++;
      if (index !== before) setNow({ id, position: order[index] });
      frame.current = requestAnimationFrame(tick);
    };
    frame.current = requestAnimationFrame(tick);
  }, [stop]);

  useEffect(() => stop, [stop]);
  return { ...now, play, stop };
}
