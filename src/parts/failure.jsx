// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// How every screen says what went wrong: the reason in a sentence, and the technical details behind a button.

import { createContext, useContext, useState } from "react";
import { Button } from "@lumen/core";
import { showLog } from "../backend/backend";
import { detailsOf, faultOf, isMended } from "../faults";
import { reason, t } from "../i18n";
import { useCopy } from "./copy";
import "./failure.css";

const Mend = createContext(null);
/** Gives the failures inside it `value`, which opens the settings of the game. */
export const Mending = Mend.Provider;
/** Returns what opens the settings of the game, if they can mend `fault`. */
function useMend(fault) {
  const mend = useContext(Mend);
  return isMended(fault) ? mend : null;
}

/** A button that copies `text`, to report what went wrong. */
export function CopyDetails({ text, size }) {
  const [copied, copy] = useCopy();
  return (
    <Button size={size} onClick={() => copy(text)}>
      {copied ? t("Copied") : t("Copy details")}
    </Button>
  );
}

/** A button that shows the log, or says why there is none. */
export function ShowLog({ size }) {
  const [fault, setFault] = useState(null);
  return (
    <Button size={size} disabled={!!fault} onClick={() => showLog().catch((error) => setFault(faultOf(error)))}>
      {reason(fault) || t("Show log")}
    </Button>
  );
}

function Details({ fault: { code, cause }, file }) {
  const rows = [
    [t("Code"), code],
    [t("Cause"), cause],
    [t("File"), file],
    ["Folio", __VERSION__],
  ];
  return (
    <dl className="details">
      {rows.map(
        ([name, value]) =>
          value && (
            <div key={name}>
              <dt>{name}</dt>
              <dd>{value}</dd>
            </div>
          ),
      )}
    </dl>
  );
}

/** Returns whether the details of `fault` show, and what shows or hides them. Those of another one start hidden. */
function useDetails(fault, file) {
  const of = [fault.code, file].join(" ");
  const [shown, show] = useState(null);
  const open = shown === of;
  return [open, () => show(open ? null : of)];
}

const Tools = ({ fault, file, size }) => (
  <>
    <ShowLog size={size} />
    <CopyDetails text={detailsOf(fault, file, __VERSION__)} size={size} />
  </>
);

/**
 * Stands in the place of what could not be shown. `title` says what did not work and `fault` why, and `file` is the path of the
 * game's file that it is about. `children` are buttons that help, in the place of the one to the game's settings.
 */
export function Failure({ title, fault, file, children }) {
  const [open, toggle] = useDetails(fault, file);
  const mend = useMend(fault);
  return (
    <div className="notice" role="alert">
      <h2>{title}</h2>
      <p>{reason(fault)}</p>
      {open && <Details fault={fault} file={file} />}
      <div>
        {open ? (
          <Tools fault={fault} file={file} />
        ) : (
          <Button onClick={toggle}>{t("Details")}</Button>
        )}
        {children ??
          (mend && (
            <Button variant="accent" onClick={mend}>
              {t("Game settings")}
            </Button>
          ))}
      </div>
    </div>
  );
}

/** Says what went wrong beside what still shows. */
export function Problem({ fault, file }) {
  const [open, toggle] = useDetails(fault, file);
  const mend = useMend(fault);
  return (
    <div className="problem">
      {reason(fault)}{" "}
      <button type="button" className="link" aria-expanded={open} onClick={toggle}>
        {t("Details")}
      </button>
      {mend && (
        <button type="button" className="link" onClick={mend}>
          {t("Game settings")}
        </button>
      )}
      {open && (
        <>
          <Details fault={fault} file={file} />
          <div className="problemTools">
            <Tools fault={fault} file={file} size="sm" />
          </div>
        </>
      )}
    </div>
  );
}
