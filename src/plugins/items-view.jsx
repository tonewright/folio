// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { t } from "../i18n";
import { Copy } from "../parts/copy";
import { Picture } from "../parts/picture";

const DRAWN = {
  heading: ({ text }) => <h4>{text}</h4>,
  text: ({ text }) => <p>{text}</p>,
  value: ({ label, value, path }, open) => (
    <div className="pluginValue">
      <span>{label}</span>
      {path ? (
        <button type="button" className="link" title={path} onClick={() => open(path)}>
          {value}
        </button>
      ) : (
        <code>{value}</code>
      )}
      <Copy label={t("Copy")} text={value} />
    </div>
  ),
  table: ({ columns, rows }) => (
    <div className="pluginTable">
      <table>
        <thead>
          <tr>
            {columns.map((column, i) => (
              <th key={i}>{column}</th>
            ))}
          </tr>
        </thead>
        <tbody>
          {rows.map((row, i) => (
            <tr key={i}>
              {row.map((cell, i) => (
                <td key={i}>{cell}</td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  ),
  picture: (item) => (
    <figure>
      <Picture item={item} />
      <figcaption>{item.label}</figcaption>
    </figure>
  ),
};

/** Draws the items that `itemsOf` let through, all as text or pixels. `open(path)` opens a file. */
export const Items = ({ items, open }) =>
  items.map((item, i) => {
    const { type } = item;
    return (
      <div key={i} className="pluginItem" data-type={type}>
        {DRAWN[type](item, open)}
      </div>
    );
  });
