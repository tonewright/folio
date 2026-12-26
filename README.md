# Folio

**Browse the textures, meshes and packages of an Unreal Engine game, without the engine.**

Folio opens a game's `.pak` and IoStore archives on Windows, shows their folders as the game sees them or archive by
archive, and shows what is in each file. It only reads: it never changes a game, and it sends nothing anywhere.

![A folder's files beside a material, with its textures as pictures](docs/images/material.png)

## Start

1. Run `Folio.exe`. Windows needs [WebView2](https://developer.microsoft.com/microsoft-edge/webview2), which Windows 11
   has. A small sample library opens, so you can try everything before you add a game.
2. Quit your game. Then choose it at the top right, or choose **Add game** and add the folder that holds its archives.
3. Choose **Save and open**.

Over the tree, **Folders** shows the game's files as it loads them, and **Archives** what each archive holds, with the files
that a patch has replaced. Choose **Close archives** there before you play.

| To | Do this |
| :--- | :--- |
| Find a file anywhere | Type, or press **/**, then **Enter** to open the first |
| Show only one kind of file | **Textures**, **Meshes** and the others above the list |
| Go through a list | **↑** and **↓** beside an open file |
| Go back and forward | **Alt+←** and **Alt+→** |
| Find something in the open file | **Ctrl+F**, then **Enter** for the next match |
| Leave the search or the file | **Escape** |
| Search files, games and screens at once | **Ctrl+K** |
| Turn a mesh, move it or go closer | Drag, **Shift** and drag, or scroll |
| See another archive's version of a file | The archive's name after **Also in** |
| Minimize, maximize or close the window | Move the pointer to the top edge |

## Set up a game

Until you have a game in your list, Folio looks for Wuthering Waves, Neverness to Everness and Silver Palace in the `Games`
folder of each drive. For any other game, or one you install later, choose **Add game**:

| Setting | What it is |
| :--- | :--- |
| **Archive folders** | The folders that hold `.pak` or `.utoc` files, at any depth. A file in a later folder replaces the same file in an earlier one. For Wuthering Waves these are `Client\Content`, which holds its textures beside `Paks`, and `Client\Saved\Resources`, which holds its patches. |
| **Engine preset** | `Unreal Engine · Default` for the stock engine, `UE 4.26 / 4.27 · 522` where packages do not state their version, or `Wuthering Waves · UE4`. |
| **AES key file** | The keys of encrypted archives. See below. |
| **Property mappings** | A `.usmap` of this version of the game. Unreal Engine 5 games mostly need one. |
| **Game process** | The game's `.exe`. Folio reads nothing while it runs. |

A game that Folio finds is not always one it can read: a studio can change the engine's formats.

### Keys

An archive that needs a key shows as **Locked**. Folio has no keys and downloads none. Choose a file of your own:

- **`.json`**, as FModel's AES endpoints serve it, with a `mainKey`, `dynamicKeys` or both. For Wuthering Waves this is the
  `keys.json` of [wuwa-keys](https://github.com/yarik0chka/wuwa-keys).

  ```json
  { "mainKey": "0x…", "dynamicKeys": [{ "guid": "…", "key": "0x…" }] }
  ```

- **`.txt`** or **`.keys`**, with one key of 64 hexadecimal digits on each line.

Folio tries every key on every archive, so it does not read the GUIDs. When a game update adds locked archives, get a new
file and open the game again. Folio stores where the file is, never what is in it.

## What it shows

| File | Views |
| :--- | :--- |
| Texture | The largest installed level of up to 4096 pixels, whole or by channel |
| Skeletal or static mesh | The first installed level of detail: with its colour textures, in plain clay, as a wireframe or by its normals |
| Material | Its textures as pictures, its colours, numbers and switches, and its parent |
| Data table | Its rows as a grid that you can filter |
| Any package | Its properties as a tree that you can search, and the packages it uses |
| Text, such as `.json` and `.ini` | The whole file, up to 32 MB |
| Image, such as `.png` | The picture |
| Any file | All its bytes in hex, beside what of them is readable |

What a file refers to opens with a click. Packages of most Unreal Engine 5 games need their **Property mappings** for this.

Folio draws a mesh with one colour texture for each material, not with the game's own shaders, so what a shader tints or
mixes looks pale. It does not play sounds or animations, read a game's own databases, or save or change files.

![A data table, with links to its textures](docs/images/table.png)

Folio speaks English, Chinese, Korean, Japanese, German, French, Spanish and Ukrainian. No native speaker has reviewed the
translations yet, and corrections to [`src/locales`](src/locales) are welcome.

## Build it

[CONTRIBUTING](CONTRIBUTING.md) says how to build and test Folio, and [ARCHITECTURE](docs/ARCHITECTURE.md) how it is made.

## Licence

Folio's own code is under the [MIT licence](LICENSE). A built `Folio.exe` also contains libraries under
GPL-3.0-or-later, so whoever passes the program on does so under the GPL. [NOTICES](NOTICES.md) has the details.

Unreal Engine is a trademark of Epic Games. Folio has no part in Epic Games or in any studio whose games it reads. Use it
with files you have the right to open.
