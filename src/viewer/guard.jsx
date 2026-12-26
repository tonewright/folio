// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { Component } from "react";
import { t } from "../i18n";
import { Notice } from "../parts/notice";

/** Shows a notice in place of a view that fails to draw, until `of` names another. Without it the whole window would go. */
export class Guard extends Component {
  state = { error: null, of: this.props.of };

  static getDerivedStateFromError = (error) => ({ error });
  static getDerivedStateFromProps = ({ of }, state) => (of === state.of ? null : { of, error: null });

  render() {
    const { error } = this.state;
    return error ? <Notice title={t("Preview unavailable")} hint={String(error)} /> : this.props.children;
  }
}
