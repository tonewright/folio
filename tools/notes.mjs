// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

const START = `- **Windows 10 or 11**: unpack the \`.zip\` and start \`Folio.exe\`.
- **Linux**: unpack the \`.tar.gz\` and start \`folio\`. It needs WebKitGTK 4.1, and glibc 2.35 or later.

The [README](https://github.com/tonewright/folio#get-started) says how to go on.

Folio is not signed, so Windows can ask before the first start: choose **More info**, then **Run anyway**. To check first that the
file is the one from here, compare \`Get-FileHash\` or \`sha256sum\` of it with \`SHA256SUMS\`.
`;

/** Returns what the release page of `version` says: how to start, and that version's part of the changelog. */
export function notesOf(changelog, version) {
  const part = changelog.split(/^## /m).find((part) => part.split("\n")[0] === version);
  if (!part) throw new Error("The changelog has no part for " + version);
  const text = `${START}\n## What is new\n\n${part.slice(version.length).trim()}\n`;
  // A release page breaks a line wherever its text does. What starts a line of its own keeps it.
  return text.replace(/(\S)\n(?!$|\n| *([-*#|>]|\d+\. )) */g, "$1 ");
}
