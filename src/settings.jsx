import { t, gameName, languages } from "./i18n";
import { useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { Button, BarButton, SettingList, Setting, Switch, Select, glyph } from "@lumen/core";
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
const engines = () => ({
  stock: "Unreal Engine · " + t("Default"),
  ue4: "UE 4.26 / 4.27 · 522",
  kuro: "Wuthering Waves · UE4",
});
const blank = () => ({
  id: crypto.randomUUID(),
  name: "",
  folders: [],
  keyfile: "",
  mappings: "",
  engine: "stock",
  process: "",
});
export function Settings({ language, onLanguage, adding, list, active, save, remove, packages, setPackages, exit }) {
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
                  ? { name: t("Property mappings"), extensions: ["usmap"] }
                  : { name: t("AES key file"), extensions: ["txt", "keys"] },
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
        <BarButton label={t("Clear file")} onClick={() => update(k, "")}>
          <Clear />
        </BarButton>
      )}
      <Button size="sm" onClick={() => pick(k)}>
        {p[k] ? t("Change") : t("Choose file")}
      </Button>
    </div>
  );
  return (
    <div className="settings">
      <aside className="profiles">
        <label className="lm-field">
          <input
            type="search"
            placeholder={t("Find a game")}
            aria-label={t("Find a game")}
            value={query}
            onChange={(e) => filter(e.target.value)}
          />
        </label>
        <h4>{t("Game profiles")}</h4>
        {list
          .filter((g) => gameName(g).toLowerCase().includes(query.toLowerCase()))
          .map((g) => (
            <button
              key={g.id}
              className="lm-bed lm-bed--row profile"
              data-lit={g.id === p.id ? "" : undefined}
              onClick={() => choose(g)}
            >
              {g.id === "sample" ? <Box size={18} /> : <Pad size={18} />}
              <span>{gameName(g)}</span>
              {g.id === active.id && <Tick size={14} />}
            </button>
          ))}
        <Button leading={<Add />} onClick={() => choose(blank())}>
          {t("Add game")}
        </Button>
        <div className="private">{t("Profiles stay on this PC. Folio saves only the path to your key file.")}</div>
      </aside>
      <div className="sheet">
        <div className="scroll">
          <div className="section">
            <h1>{gameName(p) || t("New game")}</h1>
            <p>{sample ? t("Sample files for testing previews.") : t("Quit the game before opening its files.")}</p>
            {!sample && (
              <>
                <div className="fields">
                  <label>
                    {t("Profile name")}
                    <div className="lm-field">
                      <input
                        aria-label={t("Profile name")}
                        maxLength="70"
                        value={p.name}
                        onChange={(e) => update("name", e.target.value)}
                      />
                    </div>
                  </label>
                  <div className="engineField">
                    {t("Engine preset")}
                    <Select
                      className="enginePicker"
                      ariaLabel={t("Engine preset")}
                      value={p.engine}
                      options={Object.entries(engines()).map(([value, label]) => ({ value, label }))}
                      onChange={(v) => update("engine", v)}
                    />
                  </div>
                </div>
                <div className="folderHead">
                  <b>{t("Archive folders")}</b>
                  <Button leading={<Add />} size="sm" onClick={() => pick("folders")}>
                    {t("Add folder")}
                  </Button>
                </div>
                <p>{t("Add folders with .pak or .utoc files. Later folders take priority.")}</p>
                {p.folders.map((path, i) => (
                  <div className="folder" key={path}>
                    <Folder />
                    <span>{path}</span>
                    <BarButton label={t("Change folder")} onClick={() => pick("folders", i)}>
                      <Next />
                    </BarButton>
                    <BarButton
                      label={t("Remove folder")}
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
                    label={t("AES key file")}
                    hint={t("One hex key per line.")}
                    control={file("keyfile", Key, t("None"))}
                  />
                  <Setting
                    label={t("Property mappings")}
                    hint={t("Use the .usmap for this game version.")}
                    control={file("mappings", File, t("None"))}
                  />
                  <Setting
                    label={t("Game process")}
                    hint={t("Pause file access while this process runs.")}
                    control={
                      <div className="lm-field">
                        <input
                          aria-label={t("Game process")}
                          value={p.process}
                          onChange={(e) => update("process", e.target.value)}
                          placeholder={t("Optional .exe name")}
                        />
                      </div>
                    }
                  />
                </SettingList>
              </>
            )}
            <h4>Folio</h4>
            <Setting
              label={t("Language")}
              control={
                <Select
                  className="languagePicker"
                  ariaLabel={t("Language")}
                  options={languages}
                  value={language}
                  onChange={onLanguage}
                />
              }
            />
            <Setting
              label={t("Show packages first")}
              hint={t("Show all files if no packages are available.")}
              control={<Switch label={t("Show packages first")} checked={packages} onChange={setPackages} />}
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
              {confirm ? t("Confirm removal") : t("Remove profile")}
            </Button>
          )}
          <span role="alert">{error}</span>
          <Button onClick={exit}>{t("Cancel")}</Button>
          <Button variant="accent" disabled={!canSave && !sample} onClick={() => save({ ...p, name: p.name.trim() })}>
            {t("Save and open")}
          </Button>
        </footer>
      </div>
    </div>
  );
}
