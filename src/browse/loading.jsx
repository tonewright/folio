// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { Skeleton } from "@lumen/core";
import { t } from "../i18n";
import "./loading.css";

/** What stands where the files of a game will be. */
export const BrowseLoading = () => (
  <div className="browseLoading" role="status" aria-label={t("Loading")}>
    {Array.from({ length: 24 }, (_, i) => (
      <Skeleton key={i} width="100%" height="auto" />
    ))}
  </div>
);
