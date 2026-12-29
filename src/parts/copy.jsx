// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useEffect, useState } from "react";
import { BarButton } from "@lumen/core";
import { t } from "../i18n";
import { IconCheck, IconCopy } from "../icons";

/** How long the button says that it has copied, in milliseconds. */
const SAID = 1_200;

/** Returns whether something was just copied, and what copies a text. */
export function useCopy() {
  const [copied, setCopied] = useState(false);
  useEffect(() => {
    if (!copied) return;
    const timer = setTimeout(() => setCopied(false), SAID);
    return () => clearTimeout(timer);
  }, [copied]);
  return [copied, (text) => navigator.clipboard.writeText(text).then(() => setCopied(true))];
}

/** A button that copies `text`. */
export function Copy({ label, text }) {
  const [copied, copy] = useCopy();
  return (
    <BarButton small label={copied ? t("Copied") : label} onClick={() => copy(text)}>
      {copied ? <IconCheck /> : <IconCopy />}
    </BarButton>
  );
}
