// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { createRoot } from "react-dom/client";
import { Button } from "@lumen/core";
import "@lumen/core/styles.css";
import "./base.css";
import { App } from "./app/app";
import { note } from "./backend/backend";
import { followCalm } from "./calm";
import { isKnown } from "./faults";
import { t } from "./i18n";
import { Failure } from "./parts/failure";
import { Guard } from "./parts/guard";

followCalm();
// What no screen shows. An error with a fault is in the log already.
const missed = (error) => isKnown(error) || note(error);
addEventListener("error", ({ error, message }) => missed(error ?? message));
addEventListener("unhandledrejection", ({ reason }) => missed(reason));

const stopped = (fault) => (
  <Failure title={t("This window stopped working")} fault={fault}>
    <Button variant="accent" onClick={() => location.reload()}>
      {t("Restart")}
    </Button>
  </Failure>
);
createRoot(document.getElementById("root")).render(
  <Guard failed={stopped}>
    <App />
  </Guard>,
);
