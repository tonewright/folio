// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { createRoot } from "react-dom/client";
import "@lumen/core/styles.css";
import "./base.css";
import { App } from "./app/app";

createRoot(document.getElementById("root")).render(<App />);
