// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { diagnostic, t } from "../i18n";
import { Notice } from "../parts/notice";

/** What stands in the place of a view that cannot be shown, and why. */
export const Unavailable = ({ error = "" }) => <Notice title={t("Preview unavailable")} hint={diagnostic(String(error))} />;
