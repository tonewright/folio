// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { locale } from "../i18n";

/** Returns the name and description of a plugin in the language in use, or as its manifest has them. */
export const wordsOf = ({ name, description, translations }) => ({ name, description, ...translations[locale] });
