# Notices

Folio's own code is under the [MIT licence](LICENSE), Copyright 2026 stringwright.

## A built Folio is under the GPL

Folio links these libraries, all GPL-3.0-or-later, Copyright 2026 stringwright:

| Library | For |
| :--- | :--- |
| [Urtext](https://github.com/tonewright/urtext) | reading archives and what is in them |
| [Portamento](https://github.com/tonewright/portamento), through Urtext | decoding animations |
| [Tessitura](https://github.com/tonewright/tessitura) | decoding textures |
| [Prelude](https://github.com/tonewright/prelude) | finding games, and whether one runs |
| [Inlay](https://github.com/tonewright/inlay) | writing `.glb` files |
| [Scena](https://github.com/tonewright/scena) | drawing meshes |
| [Lumen](https://github.com/tonewright/lumen) | the controls and their look |

The MIT licence lets Folio's code be combined with them, and the program that results is covered by the GPL as a whole.
Whoever passes on a built Folio must follow GPL-3.0-or-later: include its text and offer the source of Folio and of
these libraries at the revisions used. Code taken from this repository alone stays under the MIT licence.

Urtext derives from work of others, among it a decoder that is under the GPL itself. A program that ships Urtext must name
that work, as its [notices](https://github.com/tonewright/urtext/blob/main/NOTICES.md) say. Portamento, Tessitura and
Scena have notices of their own.

## Other libraries

| Library | Licence |
| :--- | :--- |
| Tauri and its dialog plugin | MIT or Apache-2.0 |
| React | MIT |
| Lucide | ISC |
| React Aria, through Lumen | Apache-2.0 |
| serde, serde_json, anyhow, crc32fast, sha2, libc, windows-sys | MIT or Apache-2.0 |
| zip | MIT |

They bring libraries of their own, a few of them under MPL-2.0, BSD, Zlib or Unicode-3.0. To list what a build contains,
run `cargo tree -e normal --format "{p} {l}"` in `src-tauri`.

## The Hashes plugin

[`plugins/hashes`](https://github.com/tonewright/folio/tree/main/plugins/hashes) is Folio's own code. The rules by which it
hashes are those of Libretto, GPL-3.0-or-later, Copyright 2026 stringwright, which follows 3DMigoto.

## The sample

The sample in the pictures is made up by
[`src-tauri/examples/sample`](https://github.com/tonewright/folio/tree/main/src-tauri/examples/sample) and holds nothing from
a game. Folio does not contain it.
