// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { Component } from "react";
import { note } from "../backend/backend";
import { faultOf } from "../faults";

/**
 * Shows what `failed(fault)` returns in the place of children that fail to draw, until `of` names others. Without it the whole
 * window would go blank.
 */
export class Guard extends Component {
  state = { error: null, of: this.props.of };

  static getDerivedStateFromError = (error) => ({ error });
  static getDerivedStateFromProps = ({ of }, state) => (of === state.of ? null : { of, error: null });

  componentDidCatch(error) {
    note(error);
  }

  render() {
    const { error } = this.state;
    return error ? this.props.failed(faultOf(error)) : this.props.children;
  }
}
