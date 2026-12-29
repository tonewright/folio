// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// Settings kept in the web view's storage, which each account of a PC has of its own.

/** Returns the stored value of `key`, or `fallback` if there is none or it cannot be read. */
export function stored(key, fallback) {
  try {
    return JSON.parse(localStorage.getItem("folio." + key)) ?? fallback;
  } catch {
    return fallback;
  }
}

export function store(key, value) {
  localStorage.setItem("folio." + key, JSON.stringify(value));
}
