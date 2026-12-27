// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

const ORDER = ["one", "few", "many", "other"];

/**
 * Returns `text` with `value` in the place of its "#". For a number, the text can hold a form for one, for few and for many
 * things, in this order and with "|" between them. The last form stands for those that the language does not have.
 */
export function filled(text, value, locale) {
  const forms = text.split("|");
  const at = typeof value === "number" ? ORDER.indexOf(new Intl.PluralRules(locale).select(value)) : forms.length;
  return forms[Math.min(at, forms.length - 1)].replace("#", () => value.toLocaleString(locale));
}
