// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useState } from "react";
import { LineTabs } from "@lumen/core";
import { count, t } from "../i18n";
import { IconArrowUpRight } from "../icons";
import { FileRow } from "../parts/file-row";
import { assetName } from "../paths";
import "./inspector.css";

function detail(value) {
  if (typeof value === "boolean") return t(value ? "Yes" : "No");
  return typeof value === "number" ? count(value) : String(value);
}

/** What is known of the open file, and what it refers to. */
export function Inspector({ path, item, open }) {
  const [tab, setTab] = useState("about");
  return (
    <section className="about">
      <LineTabs
        ariaLabel={t("Details")}
        tabs={[
          { id: "about", label: t("Details") },
          { id: "inside", label: t("Objects") },
        ]}
        active={tab}
        onSelect={setTab}
      />
      <h1>{assetName(path)}</h1>
      <p>{t(item.kind)}</p>
      {tab === "about" ? (
        <>
          <h4>{t("File")}</h4>
          <div className="break">{path}</div>
          {item.size !== undefined && (
            <div className="pair">
              <span>{t("Size")}</span>
              {count(item.size)} B
            </div>
          )}
          {Object.entries(item.info).map(([key, value]) => (
            <div key={key} className="pair">
              <span>{t(key)}</span>
              {detail(value)}
            </div>
          ))}
        </>
      ) : (
        <>
          <h4>{t("Objects")}</h4>
          {item.objects.length ? (
            item.objects.map((object, i) => (
              <div className="break" key={i}>
                {object}
              </div>
            ))
          ) : (
            <p>{t("No exported objects.")}</p>
          )}
        </>
      )}
      {item.links.length > 0 && <h4>{t("References")}</h4>}
      {item.links.map((link, i) => (
        <FileRow
          key={i}
          label={link.label === "Parent" ? t(link.label) : link.label}
          hint={link.name}
          title={link.name}
          disabled={!link.path}
          onClick={() => open(link.path)}
          end={link.path && <IconArrowUpRight />}
        />
      ))}
    </section>
  );
}
