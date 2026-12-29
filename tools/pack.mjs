// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// Packs a built Folio as a release has it: `npm run pack`, after `npm run build`. Fills local/release with the archive for
// Windows, the Hashes plugin, their checksums and the notes.

import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { filesOf, packed } from "../plugins/pack.mjs";
import { git, libraries } from "./libraries.mjs";
import { licenceOfRust, licencesOfCrates, licencesOfPackages } from "./licences.mjs";
import { notesOf } from "./notes.mjs";

process.chdir(fileURLToPath(new URL("../", import.meta.url)));
const { version } = JSON.parse(readFileSync("package.json", "utf8"));
const TO = "local/release/";

/** Returns where the source of the repository in `folder` is, as it was built. */
function sourceOf(name, folder) {
  if (git(folder, "status", "--porcelain", "--untracked-files=no")) throw new Error(`${name} has changes that no revision holds`);
  return `https://github.com/tonewright/${name}/tree/${git(folder, "rev-parse", "HEAD")}`;
}

const sources = [["folio", "."], ...Object.entries(libraries)].map(([name, folder]) => sourceOf(name, folder));
// Those that Cargo itself takes from their repositories.
for (const [, at, revision] of readFileSync("src-tauri/Cargo.lock", "utf8").matchAll(/^source = "git\+(https:[^?#"]+)[^#"]*#(\w+)"$/gm))
  sources.push(`${at}/tree/${revision}`);

const SOURCE = `Folio's own code is under the MIT licence, in LICENSE. This program contains libraries under GPL-3.0-or-later, so as a whole it is
under that licence, in GPL-3.0.txt. The licences of all it contains are in the folder licences.

It was built from this source:

${[...new Set(sources)].join("\n")}

The other libraries are those that src-tauri/Cargo.lock and package-lock.json of Folio name, and package-lock.json of Lumen. They
are at https://crates.io and https://www.npmjs.com.
`;

const program = [
  ["Folio.exe", readFileSync("src-tauri/target/release/folio.exe")],
  ["LICENSE", readFileSync("LICENSE")],
  ["GPL-3.0.txt", readFileSync(libraries.urtext + "/LICENSE")],
  ["NOTICES.md", readFileSync("NOTICES.md")],
  ["SOURCE.txt", Buffer.from(SOURCE)],
  ...[licenceOfRust(), ...(await licencesOfPackages()), ...licencesOfCrates()].map(([name, bytes]) => ["licences/" + name, bytes]),
];
const plugin = JSON.parse(readFileSync("plugins/hashes/plugin.json", "utf8"));
const made = [
  [`Folio-${version}-windows.zip`, packed(program)],
  [`${plugin.id}-${plugin.version}.folioplugin`, packed(filesOf("plugins/hashes"))],
];

rmSync(TO, { recursive: true, force: true });
mkdirSync(TO, { recursive: true });
for (const [name, bytes] of made) writeFileSync(TO + name, bytes);
const sums = made.map(([name, bytes]) => `${createHash("sha256").update(bytes).digest("hex")}  ${name}\n`);
writeFileSync(TO + "SHA256SUMS", sums.join(""));
writeFileSync(TO + "notes.md", notesOf(readFileSync("CHANGELOG.md", "utf8"), version));
for (const [name, bytes] of made) console.log(name, bytes.length);
