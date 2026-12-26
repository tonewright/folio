// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useRef } from "react";
import { BarButton } from "@lumen/core";
import { t } from "../i18n";
import { IconClose, IconSearch } from "../icons";

/** A field to find things in. `input` is a ref to it, `onEnter(back)` is called for Enter, and `end` stands at its end. Escape clears it. */
export function FindField({ label, value, onChange, onEnter, input, end, className = "" }) {
  const own = useRef();
  const field = input ?? own;
  return (
    <div className={"lm-field find " + className}>
      <IconSearch />
      <input
        type="search"
        ref={field}
        aria-label={label}
        placeholder={label}
        value={value}
        onChange={(e) => onChange(e.target.value)}
        onKeyDown={(e) => {
          if (e.nativeEvent.isComposing) return;
          if (e.key === "Escape" && value) onChange("");
          else if (e.key === "Enter" && onEnter) onEnter(e.shiftKey);
          else return;
          e.preventDefault();
        }}
      />
      {value ? (
        <BarButton
          small
          label={t("Clear")}
          onClick={() => {
            onChange("");
            field.current.focus();
          }}
        >
          <IconClose />
        </BarButton>
      ) : (
        end
      )}
    </div>
  );
}
