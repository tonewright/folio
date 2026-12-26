# How Folio is made

Folio is a [Tauri](https://tauri.app) app: a Rust program that reads archives, and an interface in React that asks it
for things. Every call goes from `src/backend/backend.js` to `src-tauri/src/commands.rs`. What the two sides must agree
on beyond that, the tests [compare](#what-the-tests-hold).

```
 screens ──> state ──> backend.js ══ commands.rs ──> library ──> catalogue
 (React)    (pure)                                   views   ──> Urtext, Tessitura, Scena's wire format
```

## Rust, in `src-tauri`

| Module | Does |
| :--- | :--- |
| `commands` | The commands, and the open game they share. The only module that knows Tauri. |
| `profiles` | What a profile is, the sample's, and the games found on this PC |
| `library` | Opens a profile's archives, reports each, and reads a file as the game sees it or from one archive |
| `catalogue` | Every path of every archive: the folders, the files below one, and those that match a search |
| `engine` | How each preset's files differ from the stock engine's |
| `keys`, `input` | Read the key file, and any file a person chooses, up to a limit |
| `views` | One module for each way to look at a file, and `about`, which says which of them a file has |
| `document` | A package's properties as a flat list of nodes, which the tree, the table and their searches read |
| `kind` | What kind of file one is, by its class, its extension or its first bytes |
| `kept` | Holds the last thing made, for the views that are asked for a part at a time |
| `packet` | Writes what is not JSON |
| `hands` | Works on several things at a time, as when archives open |
| `process` | Refuses to read while the game runs |

`build` generates the sample library as Folio is compiled.

A command runs on a thread of its own pool and holds the open game by a shared pointer. Closing a game therefore never
waits, and its files are released when the last read ends.

**The catalogue** lists each archive as it opens, and keeps one sorted list of files with the archives that hold each. A
folder is a range of that list, so it opens as fast in a game of 400,000 files as in the sample.

**Long things come in parts.** A list of files, a tree's branch, a table and a file's bytes are asked for by offset and
limit, so the interface never holds more than it shows and a little beside it.

**A packet** carries a picture, a mesh with its textures or a text: the length of a JSON header, the header, then the raw
data. A mesh's textures stay compressed, as the GPU reads them. A
4096-pixel texture is 64 MB, which would be far slower as JSON.

## The interface, in `src`

| Folder | Holds |
| :--- | :--- |
| `backend` | Every call to Rust, the reading of packets, and the hooks that ask and wait |
| `state` | Where the person is, the games, and which one is open |
| `app` | The window, its bars and the shortcuts |
| `browse` | The tree, the list of files and their thumbnails |
| `viewer` | The open file: its head and tabs, and a component for each view in `viewer/views` |
| `settings`, `palette` | One screen each, with its styles beside it |
| `parts` | What several screens draw |

Four ideas carry it:

- **State is a value, and a change is a function.** `state/browser.js` holds where the person is: the screen, the place
  and the places behind and ahead. A place is a folder, what is searched for in it and the open file. Each step takes
  that state and returns the next. It has no React in it, so its tests are plain calls. `app/shortcuts.js` treats a key
  press the same way, and `state/games.js` the list of games.
- **Whatever can come too late is handled once.** `backend/latest.js` holds the answer to the latest question and drops
  the others, and `backend/supply.js` holds the pieces of what comes in parts and loads only those still wanted.
  Everything asks through these two. `state/opener.js` opens one game at a time, and of those asked for meanwhile only
  the last.
- **A long list draws what shows.** `parts/virtual.jsx` draws the files, the trees, tables, texts and bytes, and
  `parts/window.js` works out which rows those are.
- **A text is its own key.** `t("Choose file")` looks up the English text. An error from Rust is looked up in the same
  way, so it is written once, where it happens.

## What the tests hold

- The Rust tests write archives with Urtext's fixtures, encrypted ones too, and open them as the app does.
- The interface's tests cover its state, shortcuts, packets, loading and lists, and what the views work out.
- `test/contract.test.js` compares the two sides' sources: the commands, the fields of a profile, the presets, the kinds
  of files and the views.
- `test/paths.json` lists what counts as a package and as a match, and both sides are tested on it.
- `test/locales.test.js` compares the languages with each other, with the texts the code names and with Rust's errors.

Nothing tests the drawing itself. Try a change of it on the sample, in a wide and a narrow window.

## Add a view

1. Write its reading in a module of `src-tauri/src/views`, with a command in `commands.rs` and its function in
   `backend.js`.
2. Add it to `View`, and to what `about` gives a kind of file.
3. Add its component in `src/viewer/views`, and its tab in `src/viewer/views.js`.

## Choices

- **Local key files only.** Folio makes no network request, so nobody has to trust it with one.
- **Libraries by path.** Urtext, Tessitura, Scena and Lumen change together with Folio, and a checkout beside it needs
  no release between them.
- **One Rust crate.** Only Tauri's commands would stay behind in a second, and a build compiles both either way.
