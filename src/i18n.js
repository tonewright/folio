// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// The interface's strings. Each is looked up by its English text, which is also shown where a language lacks it.

import { filled } from "./plural.js";
import { store, stored } from "./storage";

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
const ids = languages.map((language) => language.value);

/** Returns the stored language, or the first of the system's that Folio has, or English. */
function detect() {
  const saved = stored("language", null);
  if (ids.includes(saved)) return saved;
  for (const tag of navigator.languages?.length ? navigator.languages : [navigator.language]) {
    const lower = tag.toLowerCase();
    const id =
      ids.find((s) => s.toLowerCase() === lower) ?? ids.find((s) => s.toLowerCase().split("-")[0] === lower.split("-")[0]);
    if (id) return id;
  }
  return "en";
}

/** The language in use. */
export let locale = detect();
document.documentElement.lang = locale;

export function changeLanguage(id) {
  if (!ids.includes(id)) return;
  document.documentElement.lang = locale = id;
  store("language", id);
}

/** Returns the text `key` in the language in use, with `value` in the place of its "#": a text, or a number of things. */
export function t(key, value) {
  const words = messages["./locales/" + locale + ".json"];
  const text = Object.hasOwn(words, key) ? words[key] : key;
  return value === undefined ? text : filled(text, value, locale);
}

export const count = (n) => n.toLocaleString(locale);

/** `n` of a hundred, such as "50%". */
export const percent = (n) => (n / 100).toLocaleString(locale, { style: "percent" });

/** A time such as "12 s" or "3 min". */
export function duration(seconds) {
  const [value, unit] = seconds < 90 ? [seconds, "second"] : [seconds / 60, "minute"];
  return Math.max(1, Math.round(value)).toLocaleString(locale, { style: "unit", unit, unitDisplay: "short" });
}

/** A place in an animation, such as "1.25 s". */
export const seconds = (n) =>
  n.toLocaleString(locale, { style: "unit", unit: "second", unitDisplay: "narrow", minimumFractionDigits: 2, maximumFractionDigits: 2 });

const UNITS = {
  en: ["B", "KB", "MB", "GB", "TB"],
  fr: ["o", "Ko", "Mo", "Go", "To"],
  uk: ["Б", "КБ", "МБ", "ГБ", "ТБ"],
};

/** A size of `n` bytes, such as "1.4 MB". */
export function bytes(n) {
  const units = UNITS[locale] ?? UNITS.en;
  const power = n < 1024 ? 0 : Math.min(units.length - 1, Math.floor(Math.log2(n) / 10));
  return (n / 1024 ** power).toLocaleString(locale, { maximumFractionDigits: power ? 1 : 0 }) + " " + units[power];
}

/**
 * Translates an error from Rust: a sentence, then its causes, each after ": ". What the engine or the system says stays as
 * it is.
 */
export const diagnostic = (message) => message?.split(": ").map(t).join(": ") ?? "";
