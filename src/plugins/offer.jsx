// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useRef } from "react";
import { Button } from "@lumen/core";
import { t } from "../i18n";
import { Problem } from "../parts/failure";
import { Question } from "../parts/modal";
import { wordsOf } from "./words";
import "./offer.css";

/** What a plugin can read, by the names of its manifest. */
const READS = {
  pixels: { label: "Texture pictures" },
  level: { label: "Texture bytes" },
  buffers: { label: "Model buffers" },
  geometry: { label: "Model shapes" },
  bytes: { label: "File bytes" },
  material: { label: "Material settings" },
  properties: { label: "Asset properties" },
  uses: { label: "Files that a file uses" },
};

/** Says what the plugin is and what it can read. `from` is the version or the name that another one gives way for. */
function About({ manifest, from, replaces, more }) {
  const { version, author, reads } = manifest;
  const { description } = wordsOf(manifest);
  return (
    <>
      <p>
        {from}
        {version} · {author}
      </p>
      {description && <p>{description}</p>}
      <h4>{t("Can read")}</h4>
      <ul>
        {reads.map((read) => (
          <li key={read}>
            {t(READS[read].label)}
            {replaces && more.includes(read) && <small>{t("New")}</small>}
          </li>
        ))}
        {!reads.length && <li>{t("File names and kinds")}</li>}
      </ul>
      <p>{t("It cannot go online or change files. Its author is not verified.")}</p>
    </>
  );
}

/** Returns what is asked of the plugin `offered`: the title, the button's text and what stands before the version. */
function question({ manifest, replaces, held }) {
  const { name } = wordsOf(manifest);
  if (held) return { title: t("Turn on #?", name), action: t("Turn on") };
  if (!replaces) return { title: t("Add #?", name), action: t("Add plugin") };
  const old = wordsOf(replaces);
  // One with the id of another takes its place, whoever made it.
  if (old.name !== name || replaces.author !== manifest.author)
    return { title: t("Replace #?", old.name + " · " + replaces.author), action: t("Replace"), from: name + " " };
  const from = replaces.version !== manifest.version && replaces.version + " → ";
  return { title: t("Update #?", name), action: t("Update"), from };
}

/** Asks whether to let the plugin `offered` run, or says why that cannot be done, as `usePlugins` has it. */
export function Offer({ offered, accept, decline }) {
  const { manifest, error } = offered;
  const focus = useRef();
  const { title, action, from } = manifest ? question(offered) : { title: t("Could not add the plugin") };
  return (
    <Question
      title={title}
      className="offer"
      focus={focus}
      close={decline}
      answers={
        <>
          <Button ref={manifest ? null : focus} onClick={decline}>
            {manifest ? t("Cancel") : t("Close")}
          </Button>
          {manifest && (
            <Button ref={focus} variant="accent" onClick={accept}>
              {action}
            </Button>
          )}
        </>
      }
    >
      {manifest && <About {...offered} from={from} />}
      {error && <Problem fault={error} />}
    </Question>
  );
}
