// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

/** A file in a list: a name over a fainter line. */
export function FileRow({ icon, end, label, hint, title, disabled, onClick }) {
  return (
    <button className="asset lm-bed lm-bed--row" title={title} disabled={disabled} onClick={onClick}>
      {icon}
      <span>
        {label}
        <small>{hint}</small>
      </span>
      {end}
    </button>
  );
}
