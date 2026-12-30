# Contributing to Folio

Open an issue before you write anything larger than a fix. Report a security problem [in private](SECURITY.md). The
[code of conduct](https://github.com/tonewright/.github/blob/main/CODE_OF_CONDUCT.md) applies to everyone.

Read [how Folio is made](docs/ARCHITECTURE.md) and [the rules](CLAUDE.md) before you change it. Contributions are under the
[MIT licence](LICENSE).

## Set up

You need [Node](https://nodejs.org) 22.18 or later, [rustup](https://rustup.rs), and the MSVC build tools on Windows or
[Tauri's packages](https://v2.tauri.app/start/prerequisites/#linux) on Linux. The commands below are PowerShell's, and most work
in any shell.

Clone Folio into a folder of its own:

```powershell
git clone https://github.com/tonewright/folio
cd folio
npm run libraries
npm ci --ignore-scripts
npm start
```

`npm run libraries` clones the six libraries that Folio builds against beside it, each at the revision in
[`tools/libraries.json`](tools/libraries.json), and builds those of the interface. A library that is there already stays as it is.

At another revision a library can need another `Cargo.lock`, and Cargo then stops at `--locked`. Leave that option out to try one,
and move the revision together with the lock file.

`npm run build` makes the program, `src-tauri/target/release/folio.exe`, or `folio` on Linux.

## Checks

Run these before a pull request. They need no game.

```powershell
npm run ui
npm test
cargo fmt --check --manifest-path src-tauri/Cargo.toml
cargo clippy --locked --release --all-targets --manifest-path src-tauri/Cargo.toml -- -D warnings
```

To try Folio without a game, run `npm run sample`. It makes up a small one in `local/sample`. Add that folder as a game, with
the `Study.usmap` in it as its property mappings and the preset for Unreal Engine 4.26.

To try the plugins of this repository, set `$env:FOLIO_PLUGINS` to the full path of its `plugins` folder and start Folio. Its
plugins are then on. `FOLIO_DATA` names another folder for the plugins that Folio keeps.

A change of `src-tauri/src/plugins/sandbox` or `src/plugins/run.js` needs the check that no test can make. Run
`npm run build`, then `npm run sandbox` on Windows: it starts Folio with a plugin that tries to get out. Linux has another browser
engine, and nothing drives that. There, start Folio with `FOLIO_PLUGINS` set to `test/sandbox/plugins`, open a texture and run
**Hostile** twice. Every line but the last two must say `shut`.

To test on an installed game, close it and run:

```powershell
$env:FOLIO_PAKS = "D:\Games\Example\Content\Paks"
cargo test --locked --release --manifest-path src-tauri/Cargo.toml -- --ignored --nocapture
```

`FOLIO_ENGINE`, the id of a [preset](src-tauri/src/engine/presets.rs), `FOLIO_PROCESS`, `FOLIO_KEYS` and `FOLIO_MAPPINGS`
fill in the rest of the profile.

## Translate

Corrections are welcome in a pull request or an issue. The interface's texts are in [`src/locales`](src/locales), one file a
language, and the README's translations in [`docs/readme`](docs/readme).

- `#` stands for a number or a name.
- `|` separates plural forms, in the order of the language's plural rules: `# file|# files`.
- Bold words in the README are the interface's own, so change both.

To add a language, add its file to `src/locales`, its name to `src/i18n.js` and its README to `docs/readme`.

## Update the README's pictures

If your change shows in the pictures, take them again and look at each. They show the sample, never a real game.

```powershell
npm run build
npm run pictures
```

## Pull requests

For an interface change, try `npm run sample` in both wide and narrow windows. Describe what changed
for the reader and check each translation, screenshot and guide that shows the affected view.

## Commit

One commit is one complete change, with its tests and docs. The subject is a
[Conventional Commit](https://www.conventionalcommits.org) of at most 72 characters that says what is now true:

```text
fix: a folder with no thumbnails opens
```

Use `feat`, `fix`, `perf`, `refactor`, `docs`, `test`, `build`, `ci`, `chore` or `revert`. The body says why, what changed,
what you measured and what you left out.

## Release

For maintainers:

1. Put the version into `package.json`, `src-tauri/Cargo.toml` and `src-tauri/tauri.conf.json`, let npm and Cargo write it into their
   lock files, and put the date into the [CHANGELOG](CHANGELOG.md).
2. Once GitHub has checked that commit, push the tag, such as `v0.2.0`.
3. GitHub tests, builds and packs that version, and drafts a release. Try the programs in its archives, then publish the draft.

To pack a build of your own, run `npm run build` and `npm run pack`. It fills `local/release` with the archive for your system.
