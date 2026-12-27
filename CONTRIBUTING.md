# Contributing to Folio

Open an issue before you write anything larger than a fix. Report a security problem [in private](SECURITY.md). The
[code of conduct](CODE_OF_CONDUCT.md) applies to everyone.

Read [how Folio is made](docs/ARCHITECTURE.md) and [the rules](CLAUDE.md) before you change it. Contributions are under the
[MIT licence](LICENSE).

## Set up

You need Windows, the MSVC build tools, [Node](https://nodejs.org) 22.18 or later and [rustup](https://rustup.rs).

Clone Folio and the six libraries it builds against into one folder:

```powershell
git clone https://github.com/tonewright/folio
git clone https://github.com/tonewright/urtext
git clone https://github.com/tonewright/tessitura
git clone https://github.com/tonewright/prelude
git clone https://github.com/tonewright/inlay
git clone https://github.com/tonewright/scena
git clone https://github.com/tonewright/lumen
```

If a newer library does not build, check out the revision Folio was last tested with:

| Library | Revision |
| :--- | :--- |
| urtext | `2763fd2e4f948e14e16601da94d1212f2e1465cf` |
| tessitura | `3428026448dc25b428b6372298495fd7cc5eccd9` |
| prelude | `cd4310cdded3f3987c87954d2dfb6bdcd52b1f36` |
| inlay | `05f46b83b795e43fb2304b04c23da5db86e9c835` |
| scena | `a04a0df33998b050789b9e415cd2691b781c1574` |
| lumen | `8e95186390afa27570e23a7152121dd02f307baf` |

Run `npm ci` and `npm run build` in `lumen` and in `scena`. Then, in `folio`:

```powershell
npm ci --ignore-scripts
npm start
```

`npm run build` makes the program, `src-tauri/target/release/folio.exe`.

## Checks

Run these before a pull request. They need no game.

```powershell
npm run ui
npm test
cargo fmt --check --manifest-path src-tauri/Cargo.toml
cargo clippy --locked --release --all-targets --manifest-path src-tauri/Cargo.toml -- -D warnings
```

To test on an installed game, close it and run:

```powershell
$env:FOLIO_PAKS = "D:\Games\Example\Content\Paks"
cargo test --locked --release --manifest-path src-tauri/Cargo.toml -- --ignored --nocapture
```

`FOLIO_ENGINE` (`stock`, `ue4` or `kuro`), `FOLIO_PROCESS`, `FOLIO_KEYS` and `FOLIO_MAPPINGS` fill in the rest of the profile.

## Translate

Corrections are welcome in a pull request or an issue. The interface's texts are in [`src/locales`](src/locales), one file a
language, and the README's translations in [`docs/readme`](docs/readme).

- `#` stands for a number or a name.
- `|` separates plural forms, in the order of the language's plural rules: `# file|# files`.
- Bold words in the README are the interface's own, so change both.

To add a language, add its file to `src/locales`, its name to `src/i18n.js` and its README to `docs/readme`.

## Update the README's pictures

If your change shows in the pictures, take them again and look at each. They show the sample library, never a game.

```powershell
npm run build
npm run pictures
```

## Commit

One commit is one complete change, with its tests and docs. The subject is a
[Conventional Commit](https://www.conventionalcommits.org) of at most 72 characters that says what is now true:

```text
fix: a folder with no thumbnails opens
```

Use `feat`, `fix`, `perf`, `refactor`, `docs`, `test`, `build`, `ci`, `chore` or `revert`. The body says why, what changed,
what you measured and what you left out.
