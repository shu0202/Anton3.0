// The commands of the Rust side. See src-tauri/src/lib.rs.
import { invoke } from "@tauri-apps/api/core";

export type Style = "solo" | "duet" | "trio" | "quartet";
export type Mode = "major" | "minor" | "dorian" | "phrygian" | "lydian" | "mixolydian";
export type Key = "C" | "D" | "E" | "F" | "G" | "A" | "B";
export type TimeSignature = "2/2" | "3/4" | "4/4" | "3/8" | "6/8" | "9/8" | "12/8";
export type Theme = "system" | "light" | "dark";
export type Tool = "gringo" | "clasp" | "lilypond" | "csound";
export type Instrument = "basic" | "voices" | "flute" | "wind-quartet";

export interface Timing {
  start: number;
  length: number;
  value: number;
  bar: number;
  beat: number;
}

export interface Part {
  notes: (number | null)[];
  timing: Timing[];
  triplets: { first: number; last: number }[];
}

export interface Piece {
  name: string;
  style: Style;
  mode: Mode;
  key: Key;
  rhythm: { timeSignature: TimeSignature; bars: number; splits: unknown[] } | null;
  parts: Part[];
}

export interface BrokenRule {
  rule: string;
  why: string;
  part: number;
  first: number;
  last: number;
}

export interface Entry {
  source: "composed" | "diagnose" | "example" | "broken";
  path: string | null;
  piece: Piece;
}

export interface Settings {
  theme: Theme;
  composedFolder: string;
  diagnoseFolder: string;
}

export interface ToolStatus {
  tool: Tool;
  version: string | null;
  path: string | null;
}

export interface ComposeRequest {
  name: string;
  style: Style;
  mode: Mode;
  key: Key;
  rhythm: { bars: number; timeSignature: TimeSignature } | null;
  counts: number[];
}

export const api = {
  getSettings: () => invoke<Settings>("get_settings"),
  setTheme: (theme: Theme) => invoke<Settings>("set_theme", { theme }),
  setFolder: (folder: "composed" | "diagnose", path: string) => invoke<Settings>("set_folder", { folder, path }),
  setTool: (tool: Tool, path: string) => invoke<Settings>("set_tool", { tool, path }),
  listTools: () => invoke<ToolStatus[]>("list_tools"),
  listPieces: () => invoke<Entry[]>("list_pieces"),
  openPiece: (path: string) => invoke<Piece>("open_piece", { path }),
  savePiece: (piece: Piece) => invoke<Piece>("save_piece", { piece }),
  compose: (request: ComposeRequest) => invoke<Piece>("compose", { request }),
  diagnose: (piece: Piece) => invoke<{ broken: BrokenRule[] }>("diagnose", { piece }),
  stop: () => invoke<void>("stop"),
  exportPdf: (piece: Piece, path: string) => invoke<void>("export_pdf", { piece, path }),
  exportWav: (piece: Piece, path: string, instrument: Instrument, tempo: number) =>
    invoke<void>("export_wav", { piece, path, instrument, tempo }),
  showFile: (path: string) => invoke<void>("show_file", { path }),
};

/** The Rust side rejects with this text when the user stops a job. That is not an error. */
export const wasStopped = (error: unknown) => error === "stopped";
export const messageOf = (error: unknown) => (error instanceof Error ? error.message : String(error));
