// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useLayoutEffect, useRef } from "react";
import "./modal.css";

/** A dialog over everything else. `focus` is a ref to what takes the keys first. Escape and a click beside it call `close`. */
export function Modal({ label, className, focus, close, children }) {
  const dialog = useRef();
  useLayoutEffect(() => {
    const element = dialog.current;
    element.showModal();
    focus?.current?.focus();
    return () => element.close();
  }, []);
  return (
    <dialog
      ref={dialog}
      aria-label={label}
      className={"modal " + className}
      onCancel={close}
      onClick={(e) => {
        if (e.target === dialog.current) close();
      }}
    >
      {children}
    </dialog>
  );
}

/** A dialog that asks something under its `title`, with its `answers` at the end. */
export const Question = ({ title, className, focus, close, answers, children }) => (
  <Modal label={title} className={"question " + className} focus={focus} close={close}>
    <section>
      <h2>{title}</h2>
      {children}
      <footer>{answers}</footer>
    </section>
  </Modal>
);
