// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { Skeleton } from "@lumen/core";
import { t } from "../i18n";

/** What stands where a picture will be. */
export const PreviewSkeleton = () => (
  <div className="loadingPreview" role="status" aria-label={t("Loading")}>
    <Skeleton width="55%" height="auto" />
  </div>
);
