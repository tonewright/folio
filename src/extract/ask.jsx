// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useRef } from "react";
import { Button } from "@lumen/core";
import { bytes, diagnostic, t } from "../i18n";
import { Modal } from "../parts/modal";
import { useAmounts } from "./amounts";
import { describe } from "./describe";
import { Options } from "./options";
import "./ask.css";

/** Asks where to extract the entries `asked`, and as what. */
export function Ask({ session, extraction }) {
  const { options, setOption, running, cancel, start } = extraction;
  const { entries, after } = extraction.asked;
  const { total, error } = useAmounts(session.id, entries);
  const go = useRef();
  const many = entries.length > 1;
  const size = total && [!many && total.files > 1 && t("# files", total.files), bytes(total.bytes)].filter(Boolean).join(", ");
  const title = t("Extract #", many ? t("# files", entries.length) : describe(entries[0], session).name);
  return (
    <Modal label={title} className="ask" focus={go} close={cancel}>
      <section>
        <h2>{title}</h2>
        <p>{running ? t("Another extraction is still running.") : error ? diagnostic(error) : size || "\u00a0"}</p>
        <Options options={options} setOption={setOption} />
        <footer>
          <Button onClick={cancel}>{t("Cancel")}</Button>
          <Button ref={go} variant="accent" disabled={!options.to || running} onClick={() => {
              start(entries);
              after?.();
            }}>
            {t("Extract")}
          </Button>
        </footer>
      </section>
    </Modal>
  );
}
