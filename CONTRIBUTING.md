# Contributing to Folio

Thank you for helping. For anything larger than a fix, open an issue before you write it. Report a security problem
[in private](SECURITY.md). Everyone follows the [code of conduct](CODE_OF_CONDUCT.md).

## Set up

You need Windows with the MSVC build tools, [Node](https://nodejs.org) 22.18 or later, and Rust through
[rustup](https://rustup.rs), which installs the pinned version by itself.

Folio builds against four libraries checked out beside it:

```powershell
git clone https://github.com/tonewright/folio
git clone https://github.com/tonewright/urtext
git clone https://github.com/tonewright/tessitura
git clone https://github.com/tonewright/scena
git clone https://github.com/tonewright/lumen
```

These are the revisions it was last tested with. If a newer one does not build, check these out:

| Library | Revision |
| :--- | :--- |
| urtext | `bc6e0009151b054af97d4a4f11109cad83d3cba3` |
| tessitura | `3428026448dc25b428b6372298495fd7cc5eccd9` |
| scena | `a04a0df33998b050789b9e415cd2691b781c1574` |
| lumen | `8e95186390afa27570e23a7152121dd02f307baf` |

Run `npm ci` and `npm run build` in `lumen` and in `scena`. Then, in `folio`:

```powershell
npm ci --ignore-scripts
npm start
```

`npm run build` makes the program, `src-tauri/target/release/folio.exe`.

## Checks

Run all of these before a pull request. They need no game: the tests make their own archives.

```powershell
npm run ui
npm test
cargo fmt --check --manifest-path src-tauri/Cargo.toml
cargo clippy --locked --release --all-targets --manifest-path src-tauri/Cargo.toml -- -D warnings
```

`node --test "test/*.test.js"` alone takes under a second. To try a game that is installed and closed:

```powershell
$env:FOLIO_PAKS = "D:\Games\Example\Content\Paks"
cargo test --locked --release --manifest-path src-tauri/Cargo.toml -- --ignored --nocapture
```

`FOLIO_ENGINE` (`stock`, `ue4` or `kuro`), `FOLIO_PROCESS`, `FOLIO_KEYS` and `FOLIO_MAPPINGS` fill in the rest of the profile.
Never commit a game's files, mappings or keys.

## Make a change

Read [how Folio is made](docs/ARCHITECTURE.md) first.

- **One home for each thing.** Look for the code that does it already. What Folio needs of a format belongs in Urtext.
- **Each part uses only what lies below it.** `test/layers.test.js` holds the order.
- **Logic apart from drawing.** What can be a function of its arguments is one, with a test. A test states one behaviour.
- **Plain, short words**, in the interface, the docs and the names. A comment says why, or what a name cannot.
- **Every text is translated.** Add a new string to all of `src/locales`. The tests find a language that lacks it, and a
  string that nothing uses.

## Translate

The interface's texts are in [`src/locales`](src/locales), a file for each language, and the README's translations in
[`docs/readme`](docs/readme). A correction to either is welcome from anyone who speaks the language well, in a pull request or
an issue.

- `#` in a text stands for a number or a name. The forms of a plural are separated by `|`, in the order of the language's own
  plural rules: `# file|# files`.
- A word in bold in the README is one of the interface, so change both. The tests compare them.

To add a language, add its file to `src/locales`, its name to `src/i18n.js` and its README to `docs/readme`.

## Take the pictures

The README's pictures show the sample library, never a game. If a change shows in them, build Folio, take them again and look
at each:

```powershell
npm run build
npm run pictures
```

## Commit

One commit holds one whole change with its tests and docs. Its subject is a
[Conventional Commit](https://www.conventionalcommits.org) of at most 72 characters: `type(scope): what is now true`.

A contribution is under the [MIT licence](LICENSE).
