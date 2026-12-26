const messages = import.meta.glob("./locales/*.json", { eager: true, import: "default" });
export const languages = Object.entries({
  en: "English",
  "zh-CN": "简体中文",
  ko: "한국어",
  ja: "日本語",
  de: "Deutsch",
  fr: "Français",
  es: "Español",
  uk: "Українська",
}).map(([value, label]) => ({ value, label }));
const ids = languages.map((o) => o.value);
function detect() {
  try {
    const saved = localStorage.getItem("folio.locale");
    if (ids.includes(saved)) return saved;
  } catch {}
  for (const tag of navigator.languages?.length ? navigator.languages : [navigator.language]) {
    const lower = tag.toLowerCase();
    const id =
      ids.find((s) => s.toLowerCase() === lower) ?? ids.find((s) => s.toLowerCase().split("-")[0] === lower.split("-")[0]);
    if (id) return id;
  }
  return "en";
}
export let locale = detect();
document.documentElement.lang = locale;
export function changeLanguage(id) {
  if (!ids.includes(id)) return;
  document.documentElement.lang = locale = id;
  try {
    localStorage.setItem("folio.locale", id);
  } catch {}
}
export function t(key) {
  const words = messages["./locales/" + locale + ".json"];
  return Object.hasOwn(words, key) ? words[key] : key;
}
export const count = (n) => n.toLocaleString(locale);
export const gameName = (g) => (g.id === "sample" ? t("Sample library") : g.name);
export const gameOptions = (list) => list.map((g) => ({ value: g.id, label: gameName(g) }));
export function diagnostic(message) {
  if (!message) return "";
  if (/^Close .+ before reading this game\./.test(message)) return t("Quit the game before opening its files.");
  if (message.startsWith("No .pak or .utoc files found.")) return t("No .pak or .utoc files found.");
  if (message.startsWith("Cannot open the selected key file"))
    return t("Cannot open the selected key file") + message.slice("Cannot open the selected key file".length);
  if (message.startsWith("Cannot open ")) return t("Cannot open folder") + " · " + message.slice(12);
  return message.split(": ").map(t).join(": ");
}
