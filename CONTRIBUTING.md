# Contributing to Folio

Open an issue before you write anything larger than a fix. Report a security problem [in private](SECURITY.md). The
[code of conduct](CODE_OF_CONDUCT.md) applies to everyone.

Read [how Folio is made](docs/ARCHITECTURE.md) and [the rules](CLAUDE.md) before you change it. Contributions are under the
[MIT licence](LICENSE).

## Set up

You need Windows, the MSVC build tools, [Node](https://nodejs.org) 22.18 or later and [rustup](https://rustup.rs).

Clone Folio and the six libraries it builds against into one folder, each library at the revision that `Cargo.lock` was made
with:

```powershell
git clone https://github.com/tonewright/folio
$libraries = [ordered]@{
  urtext    = "38547908dab00cb450b398afb96bac4fa112d535"
  tessitura = "0a3ebd69ad1c45bb28d5ada631771663ce592373"
  prelude   = "418ceeac7d545e23ff9c85df0093d6e5827342af"
  inlay     = "18ebf9b81237df3d9b956f06615363d3c4f0f4fb"
  scena     = "f60f22df3695c94d43cc0a5a8777d331ab277fb6"
  lumen     = "c9a0bb2eb03adb958e9c533b2e623a85175660a7"
}
foreach ($name in $libraries.Keys) {
  git clone "https://github.com/tonewright/$name"
  git -C $name checkout --detach $libraries[$name]
}
```

Build the two that the interface uses, then start Folio:

```powershell
foreach ($name in "lumen", "scena") {
  npm --prefix $name ci
  npm --prefix $name run build
}
cd folio
npm ci --ignore-scripts
npm start
```

A library at another revision can need another `Cargo.lock`. Cargo then stops at `--locked`. Leave that option out to try one, and
move the revision here together with the lock file.

`npm run build` makes the program, `src-tauri/target/release/folio.exe`.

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
`npm run build`, then `npm run sandbox`: it starts Folio with a plugin that tries to get out.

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

## Commit

One commit is one complete change, with its tests and docs. The subject is a
[Conventional Commit](https://www.conventionalcommits.org) of at most 72 characters that says what is now true:

```text
fix: a folder with no thumbnails opens
```

Use `feat`, `fix`, `perf`, `refactor`, `docs`, `test`, `build`, `ci`, `chore` or `revert`. The body says why, what changed,
what you measured and what you left out.
