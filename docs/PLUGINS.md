# Write a plugin

A plugin adds a panel beside the open file. It is a small JavaScript program that reads what Folio lets it read of that file
and returns what to show. It needs no build step and no knowledge of how Folio is made.

[`plugins/hashes`](../plugins/hashes) is a whole one, in two files.

## Start

1. Make a folder named as your plugin's id, such as `my-plugins/sizes`, with these two files:

   ```json
   {
     "api": 1,
     "id": "sizes",
     "name": "Sizes",
     "version": "1.0.0",
     "author": "you",
     "description": "How large a texture is.",
     "kinds": ["texture"],
     "reads": ["pixels"]
   }
   ```

   ```js
   // main.js
   export async function panel(file, folio) {
     const { full, format } = await folio.pixels();
     return [
       { type: "heading", text: file.name },
       { type: "value", label: "Size", value: full.join(" × ") },
       { type: "value", label: "Format", value: format },
     ];
   }
   ```

2. Start Folio with the folder that holds it. The plugins in there are on, and stay on when you change them:

   ```powershell
   $env:FOLIO_PLUGINS = "D:\my-plugins"
   .\Folio.exe
   ```

   On Linux that is `FOLIO_PLUGINS=~/my-plugins ./folio`.

3. Open a texture, choose **Plugins** at the top right and then your plugin. After you change the plugin, come back to Folio's window and it runs again.

Folio calls `panel` when a file opens, when you come back after changing the plugin, and for **Run
again**. What an error that it throws says is behind **Details** in the panel, and in Folio's log. If a call to `folio` fails and
you do not catch it, the panel gives Folio's own reason, in the person's language.

## plugin.json

| Field | Holds |
| :--- | :--- |
| `api` | `1`, the oldest version of this page that has all the plugin needs. Later versions of Folio run it too. |
| `id` | Up to 40 lower-case letters, digits and hyphens, not starting with a hyphen. It must stay the same in every version, as updates go by it. |
| `name`, `author` | Up to 40 and 60 characters |
| `version` | Three numbers, such as `1.0.0` |
| `description` | Up to 200 characters, or left out |
| `translations` | The `name` and `description` in other languages, such as `{ "de": { "name": "Größen" } }`, or left out |
| `kinds` | The kinds of files it is for: `texture`, `mesh`, `animation`, `material`, `table`, `package` for any other asset, `image`, `text`, `other` |
| `reads` | What it reads, from the table below, or left out. Ask for no more than you use: a person sees the list before they add the plugin. |

Folio refuses a file with any other field.

## What it can read

`file` is `{ path, name, kind, class, parts, engine }`, where `engine` is `unreal` or `unity`. Each of these returns a promise, which fails with a reason that you can catch:

| Call | In `reads` | Returns |
| :--- | :--- | :--- |
| `folio.pixels(level)` | `pixels` | The picture of a texture as RGBA, at most 4096 pixels wide, with its full size and format. With a number, that of one level. |
| `folio.level(number)` | `level` | One level of a texture as the game stores it, `0` being the largest, with its format and how many there are |
| `folio.geometry()` | `geometry` | Positions, normals, texture coordinates, triangles, materials and bones of a model |
| `folio.buffers()` | `buffers` | The buffers of each mesh of a model, byte for byte as the game hands them to the graphics card. For Unreal Engine only that of the positions. |
| `folio.bytes({ part, offset, length })` | `bytes` | Bytes of the file or of a part of it, such as `.uexp`, up to 64 MB at a time |
| `folio.material()` | `material` | The textures, colours, numbers and switches of a material |
| `folio.properties()` | `properties` | Every object of an asset with its properties |
| `folio.uses()` | `uses` | What the file refers to, as `{ name, path, class }`. `path` is null for what is not in the open archives. |
| `folio.open(path)` | `uses` | The same calls for a file that `uses()` returned |
| `folio.asset(name)` | nothing | One of the plugin's own files, such as a table or a `.wasm` module, or null |

`folio.language` is the language that Folio is shown in, such as `en` or `zh-CN`, for the texts of your panel. Fall back to
English for one that you do not have, as Folio can get more.
[`folio.d.ts`](../plugins/folio.d.ts) has every field and type. Copy it beside your `main.js` and add the two lines at its top, and
an editor checks your code against it.

`pixels` and `geometry` are what Folio draws from. For a hash that a modding tool shows in a game, use `level` and `buffers`,
and add how the game describes them to Direct3D, as [`plugins/hashes`](../plugins/hashes/main.js) does. It was compared with
Overtone for Wuthering Waves and with a frame of Zenless Zone Zero. Another game can describe its data in its own way.

## What it can show

`panel` returns a list of items, drawn from the top:

| Item | Shows |
| :--- | :--- |
| `{ type: "heading", text }` | A heading |
| `{ type: "text", text }` | A paragraph |
| `{ type: "value", label, value, path }` | A value with a button to copy it. With a `path` it opens that file. |
| `{ type: "table", columns, rows }` | A table of texts and numbers |
| `{ type: "picture", label, width, height, rgba }` | A picture, four bytes a pixel |

Everything is drawn as text or pixels: a plugin cannot add HTML, styles or controls of its own.

## Limits

| Of | At most |
| :--- | :--- |
| A run | 10 seconds of the plugin's own time. What Folio reads for it does not count. |
| Calls to `folio` | 1,000 a run |
| A panel | 1,000 items and 2,000 characters a text. All its tables have 8,000 cells, in up to 8 columns. All its pictures have 4,194,304 pixels, with sides up to 1,024. |
| A plugin | 32 MB, 200 files, 7 folders deep |
| File names | 80 English letters, digits, spaces, `-`, `_` and `.`. Hidden files, whose name starts with a dot, are left out. |

A plugin runs in a [sandbox](PLUGIN-DESIGN.md#the-sandbox) that is new for every run, so nothing stays in memory from one file to
the next. In it there is:

- no network, and no other window, page or storage.
- no file but those that Folio reads for it, and none that it can change.
- no key, no path on the PC and no list of the game's files.
- no `import` from another address. Put everything into `main.js`. If a bundler makes it, keep your
  sources and `node_modules` outside the plugin's folder.
- WebAssembly, by `WebAssembly.instantiate(await folio.asset("tool.wasm"))`.

## Share it

Zip the folder, change the extension to `.folioplugin` and hand out the file. In a checkout of Folio with
[Node](https://nodejs.org), this does it and writes `local\sizes-1.0.0.folioplugin`:

```powershell
node plugins/pack.mjs D:\my-plugins\sizes
```

A person adds it in **Settings** with **Add plugin**, or drops it on Folio's window. Folio shows who made it and what it reads,
and asks. To update a plugin, raise its `version` and share the new file. It takes the place of the old one. If the name or
author differs, Folio asks whether to replace the other plugin.

Folio has no store, does not look for updates and does not check who wrote a plugin.
