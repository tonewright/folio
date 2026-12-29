// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// Adds to the archives in local/release what a release has beside them: `npm run draft`. That is the Hashes plugin, the
// checksums of all and the notes.

import { createHash } from "node:crypto";
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { filesOf, packed } from "../plugins/pack.mjs";
import { notesOf } from "./notes.mjs";

process.chdir(fileURLToPath(new URL("../", import.meta.url)));
const { version } = JSON.parse(readFileSync("package.json", "utf8"));
const TO = "local/release/";

const archives = ["windows.zip", "linux.tar.gz"].map((system) => `Folio-${version}-${system}`);
const missing = archives.filter((name) => !readdirSync(TO).includes(name));
if (missing.length) throw new Error("There is no " + missing.join(" and no "));

const plugin = JSON.parse(readFileSync("plugins/hashes/plugin.json", "utf8"));
const added = `${plugin.id}-${plugin.version}.folioplugin`;
writeFileSync(TO + added, packed(filesOf("plugins/hashes")));
const sums = [...archives, added].map((name) => `${createHash("sha256").update(readFileSync(TO + name)).digest("hex")}  ${name}\n`);
writeFileSync(TO + "SHA256SUMS", sums.join(""));
writeFileSync(TO + "notes.md", notesOf(readFileSync("CHANGELOG.md", "utf8"), version));
console.log(sums.join(""));
