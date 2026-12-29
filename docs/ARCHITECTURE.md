# How Folio is made

Folio is a [Tauri](https://tauri.app) app: a Rust program that reads archives, and an interface in React that asks it
for things. Every call goes from `src/backend/backend.js` to `src-tauri/src/commands.rs`. What the two sides must agree
on beyond that, the tests [compare](#what-the-tests-hold).

```mermaid
flowchart LR
  subgraph interface["Interface: React, in src"]
    screens["Screens"] --> state["state<br>pure functions"] --> backend["backend.js"]
  end
  subgraph rust["Rust, in src-tauri/src"]
    commands["commands.rs"] --> work["views, extract"] --> library["library"] --> engine["engine<br>unreal, unity"]
    commands --> store["plugins"]
  end
  backend == "calls and packets" ==> commands
  engine --> urtext[("Urtext")]
  screens -. "asks and answers" .- sandbox["Sandbox<br>a plugin"]
```

On both sides a part uses only those of the rows below its own, and never the other way round.
[`test/layers.test.js`](../test/layers.test.js) holds this.

## Rust, in `src-tauri/src`

| Module | Does |
| :--- | :--- |
| `commands` | The commands, and the open game they share. The only module that knows Tauri, but for `main` and the page in `plugins/sandbox`. What fails goes to the log here. |
| `views` | A `Viewer` answers what the interface asks of an open file, with a module for each way to look at one |
| `extract` | Writes what a person picked to a folder: the original files, or pictures, `.glb` and `.json`. One job runs at a time. |
| `library` | Holds the open game: opens a profile's archives, reports each, reads a file as the game sees it or from one archive, and tells which animations fit a model |
| `plugins` | What a plugin is, those on this PC and which are allowed, and the page they run in |
| `engine` | What Folio asks of a game, the presets, and a folder for each engine that answers |
| `assets` | What an engine gives and a view or an extracted file is made from, alike for every engine: a texture's levels, a model with its bones, an animation's poses, a material's settings, an asset's properties |
| `catalogue` | Every path of every archive: the folders, the files below one, and those that match a search |
| `profiles` | What a profile is, and the games that launchers or a `Games` folder hold |
| `process` | Refuses to read while the game runs |
| `kind` | The kinds of files, and that of a loose file by its extension or its first bytes |
| `input` | Reads any file a person chooses, up to a limit |
| `system` | What Windows and Linux do each in their own way: show a folder, tell how much of a disk is free, and where games lie |
| `log` | Writes `folio.log`, in the form of [Overtone's lines](#errors-and-the-log) |
| `fault` | What can go wrong, each as a code, and an error as the interface gets it |
| `hands` | Works on several things at a time, as when archives open |
| `kept` | Holds the last thing made, for the views that are asked for a part at a time |
| `names` | The extension of a path |
| `packet` | Writes what is not JSON |
| `whole` | Writes a file of Folio's own whole or not at all |
| `lock` | Takes a lock, also after a thread that held it has failed |
| `private` | Takes keys and the names of accounts out of a text |

`examples/sample` makes up a small game, which Folio does not carry: the tests open it, and so does `npm run pictures`.

A command runs on a thread of its own pool and holds the open game by a shared pointer. Closing a game therefore never
waits, and its files are released when the last read ends.

**An engine** is a folder in `engine` that implements four traits. `Engine` opens the archives in a profile's folders,
`Game` finds files, `Naming` says what their paths tell, and a `Reader` reads files for one thread, which keeps its memory
from file to file. What it returns has no trace of the engine in it, but for the axes of a model. Only that folder may name
the library that reads the engine's files. A preset is a row in `engine/presets.rs`: an engine, set for the games that change
it. How their files differ stands in the engine's folder, as in `engine/unreal/games.rs`.

**A Unity asset has no path of its own**, so Folio makes one: that of its asset bundle, or else of the file on disk that holds
it, then its name and its class, such as `StreamingAssets/hats.ab/Felt.Texture2D`. An object of a scene that draws something
is a model with everything in it. Finding every asset of a large game takes seconds, so what was found is kept in Folio's own
cache folder, and only files that changed are read again.

**An animation** is posed in Rust for the bones of one model and sent as matrices, 32 samples at a time. The interface draws
between two samples. Which animations fit a model is told by the skeleton both name in Unreal Engine, and by the paths of the
bones in Unity. They are looked for in the model's folder, then in each folder above, up to the first with more than 5,000
files to open. The largest is shown first, as many hold a single pose.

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
replaces another does so once it is whole. Nothing is written among the game's own files. An asset that cannot be converted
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
| `plugins` | Runs a plugin, answers what it asks for, and draws its panel, the question before one is added and the list in the settings |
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
  The screens ask through these two. A plugin's run is stopped instead, as it goes on by itself, and the list of plugins
  keeps only what it found last. `state/opener.js` opens one game at a time, and of those asked for meanwhile only the last.
- **A pane's width is a style.** `parts/divider.jsx` is the line between two panes. It sets a CSS variable that the pane's
  width reads, so a drag draws nothing anew in React, and stores it. The least widths are in the panes' own styles.
- **A long list draws what shows.** `parts/virtual.jsx` draws the files, the trees, tables, texts and bytes, and
  `parts/window.js` works out which rows those are.
- **A text is its own key.** `t("Choose file")` looks up the English text, so a text that changes has to be translated anew.

## Errors and the log

**An error has a code**, a `Fault` in `fault.rs`, which it carries as its context. The last one it is given names it, so
none is given to an error that may have a better one. The technical causes follow it in English. `engine/told.rs` gives a fault to what Urtext refuses, for every engine alike. An
error without one is `internal`, a mistake in Folio.

**The sentence for a code is in `src/faults.js`**, in the words of a player, and translated like any other text:

- The title says what did not work, and belongs to the screen. The sentence says why, and a second one what to do, if there is
  something.
- At most 100 characters, with a full stop. "Could not", never "cannot", "failed to", "invalid" or "error".
- The code, the causes and the file are behind **Details**, never translated, with buttons to copy them and to show the log.

`parts/failure.jsx` draws it: `Failure` in the place of a screen, `Problem` beside what still shows.

**The log** is `folio.log` in `%LOCALAPPDATA%\org.tonewright.folio\logs`, in `~/.local/share/org.tonewright.folio/logs` on Linux, or in the folder `logs` of `FOLIO_DATA`. At 1 MB it
becomes `folio.old.log`. Its lines have the form of Overtone's log, so that one reader fits both:

```text
14:02:25:310        - ERROR view     could not show a model | code=damaged-model file=Game/A.uasset cause="no bones"
```

| Level | Written when |
| :--- | :--- |
| `ERROR` | Something a person asked for failed, Rust panicked, or a part of the window did |
| `WARN` | It was done without a part: an archive, a model's texture, an extracted file, every view of a file but its bytes |
| `INFO` | A game opened, an extraction ended, a plugin was added, removed or turned on or off |

The same failure is written once a run. Browsing is not written, nor a thumbnail that cannot be shown. `private.rs` takes out
what a person would not hand on, also from the causes on screen.

## Plugins

A plugin runs in a sandboxed frame and returns data for a panel to draw. [How plugins run](PLUGIN-DESIGN.md) has the rules and
diagrams, and [PLUGINS](PLUGINS.md) is the guide for authors.

## What the tests hold

- The Rust tests write archives of both engines with Urtext's fixtures, encrypted ones too, and open them as the app does.
- The interface's tests cover its state, shortcuts, packets, loading and lists, and what the views work out.
- `test/contract.test.js` compares the two sides' sources: the commands, the fields of a profile, the engines of the
  presets, the kinds of files, the views, and what a plugin can read and show with its types.
- `test/plugins.test.js` runs plugins against the rules of what they may have, without the browser's part of the sandbox.
- `test/paths.json` lists what counts as a match, and both sides are tested on it.
- `test/layers.test.js` holds which part may use which, and that only an engine's folder names its library.
- `test/locales.test.js` compares the languages with each other and with the texts the code names, and the sentences with
  Rust's faults and [their rules](#errors-and-the-log).
- `test/readme.test.js` compares the README with its translations and with the interface's words, and follows every link.

Nothing tests the drawing itself. Try a change of it on the [sample](../CONTRIBUTING.md#checks), in a wide and a narrow window.

## Add a view

1. Write its reading as a method of `Viewer` in a module of `src-tauri/src/views`, with a command in `commands.rs` and its
   function in `backend.js`. What an extracted file is made from too goes in `assets`.
2. Add it to `View`, and to what `about` gives a kind of file.
3. Add its component in `src/viewer/views`, and its tab in `src/viewer/views.js`.

## Add a preset or an engine

A game that an engine reads already, but whose files differ from the engine's own, needs a row in
`src-tauri/src/engine/presets.rs`. The interface lists what is there, and a name that is not a game's needs its translations.
To find the game on a PC as well, add a row in `profiles.rs`.

For another engine:

1. Add a folder in `src-tauri/src/engine` that implements `Engine`, `Game`, `Reader` and `Naming`, and its preset.
2. Say in `src/settings/engines.js` which folders and files a person gives it.
3. Add its library to `Cargo.toml` and [`libraries.json`](../tools/libraries.json), and tests beside `src-tauri/src/tests/unity.rs`.

## Choices

- **A trait for engines, not an enum.** With an enum every view had a branch for each engine. A third engine now touches no
  view.
- **A Unity model is a whole prefab.** Its meshes alone have neither their places, nor bones by name, nor materials.
- **Poses are made in Rust.** The rules of an engine stay in its folder, and the interface only draws matrices.
- **Local key files only.** Folio makes no network request, so nobody has to trust it with one.
- **Libraries by path.** Urtext, Tessitura, Prelude, Inlay, Scena and Lumen change together with Folio, and a
  checkout beside it needs no release between them.
- **The system's WebKitGTK on Linux, not an AppImage with one.** The browser is the wall around a plugin and the reader of what a
  damaged file makes, so it should get the updates of the system. A copy would also make the download far larger, and
  break where its graphics libraries do not fit those of the system. The price is that a person may have to install a package.
- **One Rust crate.** Only Tauri's commands would stay behind in a second, and a build compiles both either way.
