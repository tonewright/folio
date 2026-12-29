# Working in Folio

The rules for people and agents. [CONTRIBUTING](CONTRIBUTING.md) has the set-up, checks and commit format,
[ARCHITECTURE](docs/ARCHITECTURE.md) the parts and how they fit.

Before a change, look at the working tree and leave other people's changes alone. Then read ARCHITECTURE for the part you
change, and find the code and tests that already cover it.

## Product

- **Read only.** Never write among a game's files. Never read them while the game runs.
- **No network.** Keys come from a file the person chose.
- **Never show a key** or a line of a key file: not in an error, log, test, commit or message.
- **Check every length and count** before using it. A damaged file gives a clear error, never a crash, a hang or unbounded
  memory.
- **Support any game.** What is specific to one game is a row in `engine/presets.rs` or `profiles.rs`, and what is specific to
  one engine is in its folder in `engine`. No other code depends on which game is open.
- **Fix it in the right repository.** Urtext reads formats, Tessitura decodes textures, Scena draws models, Lumen has the
  controls. Do not work around them here.
- **Require no other tool.** Folio reads the forms FModel uses, but no step needs FModel.

## Code

- A part uses only those below it. `test/layers.test.js` holds the order; add a new part there and to ARCHITECTURE.
- One implementation of each thing. A replacement deletes the old one. A test compares what Rust and the interface share.
- One subject a file, at most 500 lines of code, tests and styles included. No `util`, `common`, `helpers` or `misc`. No
  module cycles. Split the Rust crate by subject at 5,000 lines without tests.
- Write plain code first. Add an interface at the second use.
- Keep logic out of drawing, as functions with tests.
- Fix the cause. If a change only hides a problem, say so.
- A commit that adds a dependency says why. Prefer the version Tauri already builds.
- Comment what other modules use, in one or two lines. Private code and tests get a comment only for a hazard the code cannot
  show. Trim older comments when their code changes.
- Run `cargo fmt` on Rust. Format the interface by hand.

## Tests

- One test for each behaviour, named after it. Extend an existing test before adding one, and delete duplicates.
- A fixed bug leaves a test that failed before.
- No test asserts a measured time, needs a game or leaves files in the temp folder. Rust tests write below
  `src-tauri/target`; your own scratch files go in `local/`, which Git ignores.

## Interface

- Short copy in a player's words, with no ellipsis. Technical detail is one click deeper. Warn only when it is rare, true and
  the person can act on it.
- Every text is in every language, in the words already used there.
- Actions sit on the right, the primary one rightmost. One primary action a screen, never in a row.
- Load slow things in parts or in the background, and drop answers that come too late.
- Try a change on the sample (`npm run sample`), in a wide and a narrow window.

## Working

- Start code early and run only the tests of what changed. Run all the checks once, at the end.
- Do what is best for the person using Folio. Other tools are a comparison, not a model. Record a design choice and what it
  beat in the commit or under ARCHITECTURE's Choices.
- Measure the release build before and after a change that could cost time or memory.
- Finish one feature or fix at a time, with its tests, docs and texts.
- Someone who did not write it reviews a large change for code, architecture and performance; an agent uses other agents,
  once a first diff works. Review a small change in place. Name only reviews that took place.
- Say which checks ran, which did not, and what you did not try in the program.
- Work in the main checkout; no worktree is needed. Stage only your own files.
- Commit when the maintainer asks. Push, tag, release or publish only with their approval.
- `src-tauri/Cargo.lock` matches the revisions in `tools/libraries.json`. If a build beside a newer library rewrites it, restore it.
- Stop only programs you started.
- Never commit a game's file or picture, a key, mappings, a log, a machine's path, a person's name or credit to an AI tool.

## Docs

- State each fact once and link to it. Say what is true now; history is in Git.
- A change updates the docs it makes wrong, the README in every language, and the [CHANGELOG](CHANGELOG.md) if a user
  notices it.
- The README is for a player: second person, short sentences, numbered steps, tables for choices and problems. Bold is only
  for the screen's words and keys. Check each behaviour in the code before writing it.
- Plain words, at most 200 lines a doc. Never call a character her or him.
- Write down what was hard to learn: about Folio in ARCHITECTURE, about game files in Urtext's docs.
- Credit code or knowledge from other projects in [NOTICES](NOTICES.md), with its licence.
