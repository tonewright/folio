// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

/** What a screen says in place of its content, with the buttons that help. */
export function Notice({ title, hint, children }) {
  return (
    <div className="notice">
      <h2>{title}</h2>
      <p>{hint}</p>
      <div>{children}</div>
    </div>
  );
}
