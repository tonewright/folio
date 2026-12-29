// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useState } from "react";
import { Select } from "@lumen/core";
import { keyOf, useAnswer } from "../../backend/answer";
import { readPartners } from "../../backend/backend";
import { stemOf } from "../../paths";

/**
 * Finds the animations that fit the model `file`, or the models that fit an animation. A null file finds nothing.
 *
 * Returns the file that the answer is `of`, which is the last one while another is `pending`, and the `chosen` one, at first the one that Rust names, with the `picker` that a person changes it with, which is named `label`.
 * `rest` names the choice of none, if there is one. `none` says that nothing fits.
 */
export function usePartners(session, file, label, rest) {
  const { value, error, pending, retry } = useAnswer(session, file && keyOf(file.path, file.archive), async () => ({ file, ...(await readPartners(file)) }));
  const [picked, pick] = useState(null);
  const { paths, first } = value ?? { paths: [], first: 0 };
  // What was picked for another file may not fit this one.
  const held = paths.includes(picked) || (rest && picked === "");
  const path = held ? picked : (paths[first] ?? "");
  const options = paths.map((path) => ({ value: path, label: stemOf(path) }));
  return {
    of: value?.file ?? null,
    pending,
    error,
    retry,
    none: !!value && !paths.length,
    chosen: path ? { path, archive: null } : null,
    picker: paths.length > 0 && (
      <Select
        className="partners"
        ariaLabel={label}
        options={rest ? [{ value: "", label: rest }, ...options] : options}
        value={path}
        onChange={pick}
      />
    ),
  };
}
