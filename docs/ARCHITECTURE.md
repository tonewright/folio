# How Folio is made

Folio is a [Tauri](https://tauri.app) app: a Rust program that reads archives, and an interface in React that asks it for
things. Every call goes from `src/backend/backend.js` to `src-tauri/src/commands.rs`. What the two sides must agree on
beyond that, the tests [compare](#what-the-tests-hold).

```
 screens ──> state ──> backend.js ══ commands.rs ──> library ──> Urtext
 (React)    (pure)                                   search      Tessitura
                                                     preview     Scena's wire format
```

## Rust, in `src-tauri`

| Module | Does |
| :--- | :--- |
| `commands` | The commands, and the open game they share. The only module that knows Tauri. |
| `profiles` | What a profile is, the sample's, and the games found on this PC |
| `library` | Opens a profile's archives and reports each |
| `engine` | How each preset's files differ from the stock engine's |
| `keys`, `input` | Read the key file, and any file a person chooses, up to a limit |
| `search` | Finds paths, and keeps the last results so that typing on only narrows them |
| `preview`, `packet` | Read one file, and write it in the form the interface takes |
| `process` | Refuses to read while the game runs |

`build` generates the sample library as Folio is compiled.

A command runs on a thread of its own pool and holds the open game by a shared pointer. Closing a game therefore never
waits, and its files are released when the last read ends.

**A packet** carries a preview: the length of a JSON header, the header, then raw pixels or a mesh. A 4096-pixel texture is 64
MB, which would be far slower as JSON.

## The interface, in `src`

| Folder | Holds |
| :--- | :--- |
| `backend` | Every call to Rust, the reading of packets, and the hooks that ask and wait |
| `state` | Where the person is, the games, and which one is open |
| `app` | The window, its bars and the shortcuts |
| `library`, `viewer`, `archives`, `settings`, `palette` | One screen each, with its styles beside it |
| `parts` | What several screens draw |

Three ideas carry it:

- **State is a value, and a change is a function.** `state/browser.js` holds where the person is: the screen, the filters
  and the files behind and ahead. Each step takes that state and returns the next. It has no React in it, so its tests are
  plain calls. `app/shortcuts.js` treats a key press the same way, and `state/games.js` the list of games.
- **Whatever can come too late is handled once.** `backend/latest.js` holds the answer to the latest question and drops the
  others. Search, the palette and the viewer all ask through it. `state/opener.js` opens one game at a time, and of those
  asked for meanwhile only the last.
- **A text is its own key.** `t("Open library")` looks up the English text. An error from Rust is looked up in the same way,
  so it is written once, where it happens.

## What the tests hold

- The Rust tests write archives with Urtext's fixtures, encrypted ones too, and open them as the app does.
- The interface's tests cover its state, shortcuts, packets and lists.
- `test/contract.test.js` compares the two sides' sources: the commands, the fields of a profile and the presets.
- `test/paths.json` lists what counts as a package and as a match, and both sides are tested on it.
- `test/locales.test.js` compares the languages with each other, with the texts the code names and with Rust's errors.

Nothing tests the drawing itself. Try a change of it on the sample, in a wide and a narrow window.

## Choices

- **Local key files only.** Folio makes no network request, so nobody has to trust it with one.
- **Libraries by path.** Urtext, Tessitura, Scena and Lumen change together with Folio, and a checkout beside it needs no
  release between them.
- **One Rust crate.** Only Tauri's commands would stay behind in a second, and a build compiles both either way.
