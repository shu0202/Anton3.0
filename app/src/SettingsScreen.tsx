import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { useEffect, useState } from "react";
import { api, messageOf, type Settings, type Theme, type Tool, type ToolStatus } from "./api";
import type { Say } from "./App";

const THEMES: [Theme, string, string][] = [
  ["system", "Use device theme", "Changes with your computer"],
  ["light", "Light", "Always light"],
  ["dark", "Dark", "Always dark"],
];
const TOOLS: Record<Tool, [string, string]> = {
  gringo: ["gringo", "Prepares the rules"],
  clasp: ["clasp", "Finds the pieces"],
  lilypond: ["LilyPond", "Exports PDF scores"],
  csound: ["Csound", "Exports WAV sound"],
};

interface Props {
  open: boolean;
  settings: Settings;
  onChange: (settings: Settings) => void;
  say: Say;
}

export function SettingsScreen({ open, settings, onChange, say }: Props) {
  const [tools, setTools] = useState<ToolStatus[] | null>(null);

  useEffect(() => {
    if (open) api.listTools().then(setTools).catch((e) => say(messageOf(e)));
  }, [open, say]);

  const apply = async (change: Promise<Settings>) => {
    try {
      onChange(await change);
    } catch (error) {
      say(messageOf(error));
    }
  };
  const pickFolder = async (folder: "composed" | "diagnose", current: string) => {
    const path = await openDialog({ directory: true, defaultPath: current });
    if (path) await apply(api.setFolder(folder, path));
  };
  const pickTool = async (tool: Tool) => {
    const path = await openDialog({ multiple: false, title: `Select the ${tool} program` });
    if (!path) return;
    await apply(api.setTool(tool, path));
    setTools(await api.listTools());
  };

  const folders = [
    ["composed", "Composed pieces", settings.composedFolder],
    ["diagnose", "Pieces to diagnose", settings.diagnoseFolder],
  ] as const;

  return (
    <main className="settings">
      <h1>Settings</h1>
      <fieldset>
        <legend>Theme</legend>
        <div className="themes">
          {THEMES.map(([id, label, info]) => (
            <label key={id}>
              <input type="radio" name="theme" checked={settings.theme === id} onChange={() => void apply(api.setTheme(id))} />
              <span>{label}<small>{info}</small></span>
            </label>
          ))}
        </div>
      </fieldset>
      <section className="folders">
        <h2>Folders</h2>
        {folders.map(([id, label, path]) => (
          <div className="row" key={id}>
            <label className="field grow">{label}<input readOnly value={path} /></label>
            <button className="button" aria-label={`Change the folder: ${label}`} onClick={() => void pickFolder(id, path)}>Change</button>
          </div>
        ))}
      </section>
      <section>
        <h2>Required programs</h2>
        <p className="muted" style={{ margin: "4px 0 12px" }}>Anton needs gringo and clasp. The other two are for export only.</p>
        {tools === null && <p className="muted">Looking for the programs.</p>}
        {tools?.map(({ tool, version, path }) => (
          <div className="tool" key={tool} title={path ?? undefined}>
            <strong>{TOOLS[tool][0]}</strong>
            <span className="grow muted">{TOOLS[tool][1]}</span>
            <span className={version ? undefined : "hint-bad"}>{version ?? (path ? "Does not start" : "Not found")}</span>
            <button className="button" aria-label={`Select the location of ${TOOLS[tool][0]}`} onClick={() => void pickTool(tool)}>Select</button>
          </div>
        ))}
      </section>
    </main>
  );
}
