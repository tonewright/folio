# How Folio is made

Folio is a [Tauri](https://tauri.app) app: a Rust program that reads archives, and an interface in React that asks it
for things. Every call goes from `src/backend/backend.js` to `src-tauri/src/commands.rs`. What the two sides must agree
on beyond that, the tests [compare](#what-the-tests-hold).

```
 screens ──> state ──> backend.js ══ commands.rs ──> views, extract ──> assets ──> library ──> catalogue
 (React)    (pure)                                      Urtext, Tessitura, Prelude, Inlay, Scena's wire format
```

On both sides a part uses only those of the rows below its own, and never the other way round.
[`test/layers.test.js`](../test/layers.test.js) holds this.

## Rust, in `src-tauri/src`

| Module | Does |
| :--- | :--- |
| `commands` | The commands, and the open game they share. The only module that knows Tauri. |
| `views` | A `Viewer` answers what the interface asks of an open file, with a module for each way to look at one |
| `extract` | Writes what a person picked to a folder: the original files, or pictures, `.glb` and `.json`. One job runs at a time. |
| `assets` | What a view and an extracted file are both made from: a texture's levels, a mesh's vertices and triangles, a material's settings, a package's properties |
| `library` | Opens a profile's archives, reports each, and reads a file as the game sees it or from one archive |
| `catalogue` | Every path of every archive: the folders, the files below one, and those that match a search |
| `profiles` | What a profile is, and the games that launchers or a `Games` folder hold |
| `keys` | Reads the key file |
| `process` | Refuses to read while the game runs |
| `engine` | How each preset's files differ from the stock engine's |
| `kind` | What kind of file one is, by its class, its extension or its first bytes |
| `advice` | What a person is told of an error, and which setting may help |
| `input` | Reads any file a person chooses, up to a limit |
| `hands` | Works on several things at a time, as when archives open |
| `kept` | Holds the last thing made, for the views that are asked for a part at a time |
| `names` | The parts of a file's path, and the files that belong to one package |
| `packet` | Writes what is not JSON |
| `lock` | Takes a lock, also after a thread that held it has failed |

`examples/sample` makes up a small game, which Folio does not carry: the tests open it, and so does `npm run pictures`.

A command runs on a thread of its own pool and holds the open game by a shared pointer. Closing a game therefore never
waits, and its files are released when the last read ends.

**The catalogue** lists each archive as it opens, and keeps one sorted list of files with the archives that hold each. A
folder is a range of that list, so it opens as fast in a game of 400,000 files as in one of 20.

**Long things come in parts.** A list of files, a tree's branch, a table and a file's bytes are asked for by offset and
limit, so the interface never holds more than it shows and a little beside it.

**A packet** carries a picture, a mesh with its textures or a text: the length of a JSON header, the header, then the raw
data. A mesh's textures stay compressed, as the GPU reads them. A 4096-pixel texture is 64 MB, which would be far slower as
JSON.

**An extraction** takes picks: single files, and queries, so a folder, an archive and a search are each one pick. Every
thread takes one file from its archive to the disk by itself, because creating a file takes Windows far longer than reading
and unpacking it takes Folio. A file is there whole or not at all: one that fails or is cancelled is removed, and one that
replaces another does so once it is whole. Nothing is written among the game's own files. A package that cannot be converted
is written as its original files and listed. A whole list that is marked is still one query, with the paths that are left
out, so the interface never holds the paths of 400,000 files.

## The interface, in `src`

| Folder | Holds |
| :--- | :--- |
| `app` | The window, its bars and the shortcuts |
| `browse` | The tree, the list of files, and those opened last |
| `settings`, `palette` | One screen each, with its styles beside it |
| `viewer` | The open file: its head and tabs, and a component for each view in `viewer/views` |
| `extract` | The queue, the dialog and the menu that extract files, and what can be done with marked ones |
| `files` | How a file looks wherever it is listed: its kind's name and icon, and its thumbnail |
| `parts` | What several screens draw |
| `state` | Where the person is, the games, which one is open, and what is extracted |
| `backend` | Every call to Rust, the reading of packets, and the hooks that ask and wait |

Five ideas carry it:

- **State is a value, and a change is a function.** `state/browser.js` holds where the person is: the screen, the place
  and the places behind and ahead. A place is a folder, what is searched for in it and the open file. Each step takes
  that state and returns the next. It has no React in it, so its tests are plain calls. `app/shortcuts.js` treats a key
  press the same way, `state/games.js` the list of games, `state/marks.js` the marked files and `state/queue.js` an
  extraction.
- **Whatever can come too late is handled once.** `backend/latest.js` holds the answer to the latest question and drops
  the others, and `backend/supply.js` holds the pieces of what comes in parts and loads only those still wanted.
  Everything asks through these two. `state/opener.js` opens one game at a time, and of those asked for meanwhile only
  the last.
- **A pane's width is a style.** `parts/divider.jsx` is the line between two panes. It sets a CSS variable that the pane's
  width reads, so a drag draws nothing anew in React, and stores it. The least widths are in the panes' own styles.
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
- `test/layers.test.js` holds which part may use which.
- `test/locales.test.js` compares the languages with each other, with the texts the code names and with Rust's errors.
- `test/readme.test.js` compares the README with its translations and with the interface's words, and follows every link.

Nothing tests the drawing itself. Try a change of it on the [sample](../CONTRIBUTING.md#checks), in a wide and a narrow window.

## Add a view

1. Write its reading as a method of `Viewer` in a module of `src-tauri/src/views`, with a command in `commands.rs` and its
   function in `backend.js`. What an extracted file is made from too goes in `assets`.
2. Add it to `View`, and to what `about` gives a kind of file.
3. Add its component in `src/viewer/views`, and its tab in `src/viewer/views.js`.

## Choices

- **Local key files only.** Folio makes no network request, so nobody has to trust it with one.
- **Libraries by path.** Urtext, Tessitura, Prelude, Inlay, Scena and Lumen change together with Folio, and a
  checkout beside it needs no release between them.
- **One Rust crate.** Only Tauri's commands would stay behind in a second, and a build compiles both either way.
