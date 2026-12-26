# Folio

**Browse the textures, meshes and packages of an Unreal Engine game, without the engine.**

Folio opens a game's `.pak` and IoStore archives on Windows, finds any file by its path and shows what is in it. It only
reads: it never changes a game, and it sends nothing anywhere.

![The library, with thumbnails of the sample's textures](docs/images/library.png)

## Start

1. Run `Folio.exe`. Windows needs [WebView2](https://developer.microsoft.com/microsoft-edge/webview2), which Windows 11
   has. A small sample library opens, so you can try everything before you add a game.
2. Quit your game. Then choose it at the top right, or choose **Add game** and add the folder that holds its archives.
3. Choose **Save and open**.

**Archives** lists what opened. Choose **Close archives** before you play.

| To | Do this |
| :--- | :--- |
| Search every file, game and screen | **Ctrl+K**, then **Enter** to open a match or **Ctrl+Enter** to keep all of them |
| Filter the list in front of you | Type, or press **Ctrl+F** or **/** |
| Leave the filter, the search or the file | **Escape** |
| Turn a mesh, move it or go closer | Drag, **Shift** and drag, or scroll |
| Look at one channel of a texture | **R**, **G**, **B** or **A** above it |
| See a file's details and what it refers to | **Inspector** |
| Minimize, maximize or close the window | Move the pointer to the top edge |

## Set up a game

Until you have a game in your list, Folio looks for Wuthering Waves, Neverness to Everness and Silver Palace in the `Games`
folder of each drive. For any other game, or one you install later, choose **Add game**:

| Setting | What it is |
| :--- | :--- |
| **Archive folders** | The folders that directly hold `.pak` or `.utoc` files. A file in a later folder replaces the same file in an earlier one. |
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

| File | Preview |
| :--- | :--- |
| Texture | The largest installed level of up to 4096 pixels, whole or by channel |
| Skeletal or static mesh | The first installed level of detail, as clay or by its normals |
| Material | Its parent and textures, which open with a click |
| Any other package | Its objects and what it imports |
| Any other file | Its first 2048 bytes |

It does not draw materials on meshes, play animations, search inside files, export or change archives.

Folio speaks English, Chinese, Korean, Japanese, German, French, Spanish and Ukrainian. No native speaker has reviewed the
translations yet, and corrections to [`src/locales`](src/locales) are welcome.

## Build it

[CONTRIBUTING](CONTRIBUTING.md) says how to build and test Folio, and [ARCHITECTURE](docs/ARCHITECTURE.md) how it is made.

## Licence

Folio's own code is under the [MIT licence](LICENSE). A built `Folio.exe` also contains libraries under
GPL-3.0-or-later, so whoever passes the program on does so under the GPL. [NOTICES](NOTICES.md) has the details.

Unreal Engine is a trademark of Epic Games. Folio has no part in Epic Games or in any studio whose games it reads. Use it
with files you have the right to open.
