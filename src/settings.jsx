import { Picker } from "./search";
import { useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { Button, BarButton, SettingList, Setting, Switch, glyph } from "@lumen/core";
import { FolderOpen, Plus, X, Boxes, Gamepad2, KeyRound, FileCode2, Check, Trash2, ArrowRight } from "lucide-react";
const [Folder, Add, Clear, Box, Pad, Key, File, Tick, Trash, Next] = [
  FolderOpen,
  Plus,
  X,
  Boxes,
  Gamepad2,
  KeyRound,
  FileCode2,
  Check,
  Trash2,
  ArrowRight,
].map(glyph);
const engines = {
  stock: "Unreal Engine · Stock",
  ue4: "Unreal 4.26 / 4.27 · Version 522",
  kuro: "Wuthering Waves · Modified UE4",
};
const blank = () => ({
  id: crypto.randomUUID(),
  name: "",
  folders: [],
  keyfile: "",
  mappings: "",
  engine: "stock",
  process: "",
});
export function Settings({ adding, list, active, save, remove, packages, setPackages, exit }) {
  const [p, set] = useState(() => (adding ? blank() : active)),
    [error, warn] = useState(""),
    [confirm, ask] = useState(false);
  const [query, filter] = useState("");
  const sample = p.id === "sample";
  const update = (k, v) => {
    set({ ...p, [k]: v });
    warn("");
    ask(false);
  };
  const choose = (item) => {
    set(item);
    warn("");
    ask(false);
  };
  async function pick(k, i) {
    try {
      const dir = k === "folders";
      const path = await open({
        directory: dir,
        multiple: false,
        ...(dir
          ? {}
          : {
              filters: [
                k === "mappings"
                  ? { name: "Mappings", extensions: ["usmap"] }
                  : { name: "Local key file", extensions: ["txt", "keys"] },
              ],
            }),
      });
      if (!path) return;
      if (!dir) return update(k, path);
      const paths = p.folders.slice();
      paths[i ?? paths.length] = path;
      update(k, [...new Set(paths)]);
    } catch (e) {
      warn(String(e));
    }
  }
  const canSave = p.name.trim() && p.folders.length > 0;
  const file = (k, Icon, empty) => (
    <div className="file">
      <Icon />
      <span title={p[k]}>{p[k] ? p[k].split(/[\\/]/).pop() : empty}</span>
      {p[k] && (
        <BarButton label="Clear file" onClick={() => update(k, "")}>
          <Clear />
        </BarButton>
      )}
      <Button size="sm" onClick={() => pick(k)}>
        {p[k] ? "Change" : "Choose file"}
      </Button>
    </div>
  );
  return (
    <div className="settings">
      <aside className="profiles">
        <label className="lm-field">
          <input
            type="search"
            placeholder="Find a game"
            aria-label="Find a game"
            value={query}
            onChange={(e) => filter(e.target.value)}
          />
        </label>
        <h4>Game profiles</h4>
        {list
          .filter((g) => g.name.toLowerCase().includes(query.toLowerCase()))
          .map((g) => (
            <button
              key={g.id}
              className="lm-bed lm-bed--row profile"
              data-lit={g.id === p.id ? "" : undefined}
              onClick={() => choose(g)}
            >
              {g.id === "sample" ? <Box size={18} /> : <Pad size={18} />}
              <span>{g.name}</span>
              {g.id === active.id && <Tick size={14} />}
            </button>
          ))}
        <Button leading={<Add />} onClick={() => choose(blank())}>
          Add game
        </Button>
        <div className="private">
          Stored on this PC
          <br />
          Only file paths are saved for keys.
        </div>
      </aside>
      <div className="sheet">
        <div className="scroll">
          <div className="section">
            <h1>{p.name || "New game"}</h1>
            <p>
              {sample
                ? "A generated Unreal archive and IoStore container for testing the viewer."
                : "Close the game before opening its archives."}
            </p>
            {!sample && (
              <>
                <div className="fields">
                  <label>
                    Profile name
                    <div className="lm-field">
                      <input
                        aria-label="Profile name"
                        maxLength="70"
                        value={p.name}
                        onChange={(e) => update("name", e.target.value)}
                        placeholder="Name this game"
                      />
                    </div>
                  </label>
                  <div className="engineField">
                    Engine preset
                    <Picker
                      name="Engine preset"
                      value={p.engine}
                      options={Object.entries(engines).map(([id, name]) => ({ id, name }))}
                      onChange={(v) => update("engine", v)}
                    />
                  </div>
                </div>
                <div className="folderHead">
                  <b>Archive folders</b>
                  <Button leading={<Add />} size="sm" onClick={() => pick("folders")}>
                    Add folder
                  </Button>
                </div>
                <p>Choose the folders containing .pak and .utoc files. Later folders take priority.</p>
                {p.folders.map((path, i) => (
                  <div className="folder" key={path}>
                    <Folder />
                    <span>{path}</span>
                    <BarButton label="Change folder" onClick={() => pick("folders", i)}>
                      <Next />
                    </BarButton>
                    <BarButton
                      label="Remove folder"
                      onClick={() =>
                        update(
                          "folders",
                          p.folders.filter((v) => v !== path),
                        )
                      }
                    >
                      <Clear />
                    </BarButton>
                  </div>
                ))}
                <SettingList>
                  <Setting
                    label="AES key file"
                    hint="Optional. One authorized key per line, in hexadecimal."
                    control={file("keyfile", Key, "No key file")}
                  />
                  <Setting
                    label="Property mappings"
                    hint="Use a .usmap matching your installed build."
                    control={file("mappings", File, "No mappings")}
                  />
                  <Setting
                    label="Game process"
                    hint="Block reads while this executable is running."
                    control={
                      <div className="lm-field">
                        <input
                          aria-label="Game process"
                          value={p.process}
                          onChange={(e) => update("process", e.target.value)}
                          placeholder="Optional .exe name"
                        />
                      </div>
                    }
                  />
                </SettingList>
              </>
            )}
            <h4>Folio</h4>
            <Setting
              label="Start with packages only"
              hint="Show all files when a game has no accessible packages."
              control={<Switch label="Start with packages only" checked={packages} onChange={setPackages} />}
            />
          </div>
        </div>
        <footer className="actions">
          {!sample && list.some((g) => g.id === p.id) && (
            <Button
              variant={confirm ? "danger-fill" : "danger"}
              leading={<Trash />}
              onClick={() => (confirm ? remove(p.id) : ask(true))}
            >
              {confirm ? "Confirm removal" : "Remove profile"}
            </Button>
          )}
          <span role="alert">{error}</span>
          <Button onClick={exit}>Cancel</Button>
          <Button variant="accent" disabled={!canSave} onClick={() => save({ ...p, name: p.name.trim() })}>
            {sample ? "Open sample" : "Save and open"}
          </Button>
        </footer>
      </div>
    </div>
  );
}
