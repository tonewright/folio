// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useEffect, useState } from "react";
import { BarButton } from "@lumen/core";
import { t } from "../i18n";
import { IconCheck, IconCopy } from "../icons";

/** How long the button says that it has copied, in milliseconds. */
const SAID = 1_200;

/** A button that copies `text`. */
export function Copy({ label, text }) {
  const [copied, setCopied] = useState(false);
  useEffect(() => {
    if (!copied) return;
    const timer = setTimeout(() => setCopied(false), SAID);
    return () => clearTimeout(timer);
  }, [copied]);
  return (
    <BarButton small label={copied ? t("Copied") : label} onClick={() => navigator.clipboard.writeText(text).then(() => setCopied(true))}>
      {copied ? <IconCheck /> : <IconCopy />}
    </BarButton>
  );
}
