import { useCallback, useEffect, useRef, useState } from "react";
import { api, messageOf, type Piece, type Settings, type Theme } from "./api";
import { Compose } from "./Compose";
import { Diagnose } from "./Diagnose";
import { ComposeIcon, DiagnoseIcon, LibraryIcon, SettingsIcon } from "./icons";
import { Library } from "./Library";
import { SettingsScreen } from "./SettingsScreen";
import { usePlayer } from "./usePlayer";

type Screen = "compose" | "diagnose" | "library" | "settings";
export type Say = (text: string, file?: string) => void;

const SCREENS = [
  { id: "compose", label: "Compose", Icon: ComposeIcon },
  { id: "diagnose", label: "Diagnose", Icon: DiagnoseIcon },
  { id: "library", label: "Library", Icon: LibraryIcon },
  { id: "settings", label: "Settings", Icon: SettingsIcon },
] as const;

/** Uses the theme of the device while the setting is "system". */
function useTheme(theme: Theme | undefined) {
  useEffect(() => {
    const device = matchMedia("(prefers-color-scheme: dark)");
    const apply = () => {
      const dark = theme === "dark" || (theme !== "light" && device.matches);
      document.documentElement.dataset.theme = dark ? "dark" : "light";
    };
    apply();
    device.addEventListener("change", apply);
    return () => device.removeEventListener("change", apply);
  }, [theme]);
}

export function App() {
  const [screen, setScreen] = useState<Screen>("compose");
  const [settings, setSettings] = useState<Settings | null>(null);
  const [composed, setComposed] = useState<Piece | null>(null);
  const [checked, setChecked] = useState<Piece | null>(null);
  const [toast, setToast] = useState<{ text: string; file?: string } | null>(null);
  const timer = useRef(0);
  const player = usePlayer();
  useTheme(settings?.theme);

  const say = useCallback<Say>((text, file) => {
    clearTimeout(timer.current);
    setToast({ text, file });
    timer.current = window.setTimeout(() => setToast(null), file ? 8000 : 5000);
  }, []);

  useEffect(() => {
    api.getSettings().then(setSettings).catch((e) => say(messageOf(e)));
  }, [say]);

  const go = (next: Screen) => {
    player.stop();
    setScreen(next);
  };
  const diagnose = (piece: Piece) => {
    // A new object starts a new check, also when the piece is the same.
    setChecked({ ...piece });
    go("diagnose");
  };

  return (
    <div className="app">
      <nav className="ribbon" aria-label="Main">
        <div className="brand">Anton</div>
        {SCREENS.map(({ id, label, Icon }) => (
          <button key={id} className={id === "settings" ? "last" : undefined}
            aria-current={id === screen ? "page" : undefined} onClick={() => go(id)}>
            <Icon />
            {label}
          </button>
        ))}
      </nav>
      {/* The screens stay in place, so a search or an edit continues while you look at a different screen. */}
      <div className="screen compose" hidden={screen !== "compose"}>
        <Compose piece={composed} onPiece={setComposed} onDiagnose={diagnose} player={player} say={say} />
      </div>
      <div className="screen" hidden={screen !== "diagnose"}>
        <Diagnose request={checked} player={player} say={say} />
      </div>
      <div className="screen" hidden={screen !== "library"}>
        <Library open={screen === "library"} onDiagnose={diagnose} player={player} say={say}
          onOpen={(piece) => {
            setComposed(piece);
            go("compose");
          }} />
      </div>
      <div className="screen" hidden={screen !== "settings"}>
        {settings && <SettingsScreen open={screen === "settings"} settings={settings} onChange={setSettings} say={say} />}
      </div>
      {toast && (
        <div className="toast" role="status">
          {toast.text}
          {toast.file && (
            <button onClick={() => api.showFile(toast.file!).catch((e) => say(messageOf(e)))}>Show file</button>
          )}
        </div>
      )}
    </div>
  );
}
