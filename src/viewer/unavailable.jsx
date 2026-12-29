// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { t } from "../i18n";
import { Failure } from "../parts/failure";

/** What stands in the place of a view of `file` that cannot be shown, and why. */
export const Unavailable = ({ fault, file }) => <Failure title={t("Could not show this file")} fault={fault} file={file?.path} />;
