// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// Packs a built Folio as a release has it: `npm run pack`, after `npm run build`. Fills local/release with the archive for the
// system that it was built on. draft.mjs adds what is alike for all of them.

import { execFileSync } from "node:child_process";
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { packed } from "../plugins/pack.mjs";
import { git, libraries } from "./libraries.mjs";
import { licenceOfRust, licencesOfCrates, licencesOfPackages } from "./licences.mjs";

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

/** Returns a gzipped tar archive of `files` in the folder `name`, the first of which a person can start. */
function tarred(name, files) {
  const at = mkdtempSync(join(tmpdir(), "folio-pack-"));
  try {
    for (const [path, bytes] of files) {
      const to = join(at, name, path);
      mkdirSync(dirname(to), { recursive: true });
      writeFileSync(to, bytes);
    }
    chmodSync(join(at, name, files[0][0]), 0o755);
    // Without an owner or the present time, the same files always make the same archive.
    const alike = ["--sort=name", "--owner=0", "--group=0", "--numeric-owner", "--mode=u=rwX,go=rX", "--mtime=1980-01-01T00:00Z"];
    return execFileSync("tar", ["-cz", ...alike, "-C", at, name], { maxBuffer: 1 << 28 });
  } finally {
    rmSync(at, { recursive: true });
  }
}

const name = `Folio-${version}`;
const SYSTEMS = {
  win32: { built: "folio.exe", program: "Folio.exe", archive: "-windows.zip", pack: packed },
  linux: { built: "folio", program: "folio", archive: "-linux.tar.gz", pack: (files) => tarred(name, files) },
};
const system = SYSTEMS[process.platform];
if (!system) throw new Error("Folio is packed on Windows and Linux alone");

const files = [
  [system.program, readFileSync("src-tauri/target/release/" + system.built)],
  ["LICENSE", readFileSync("LICENSE")],
  ["GPL-3.0.txt", readFileSync(libraries.urtext + "/LICENSE")],
  ["NOTICES.md", readFileSync("NOTICES.md")],
  ["SOURCE.txt", Buffer.from(SOURCE)],
  ...[licenceOfRust(), ...(await licencesOfPackages()), ...licencesOfCrates()].map(([name, bytes]) => ["licences/" + name, bytes]),
];
const bytes = system.pack(files);
rmSync(TO, { recursive: true, force: true });
mkdirSync(TO, { recursive: true });
writeFileSync(TO + name + system.archive, bytes);
console.log(name + system.archive, bytes.length);
