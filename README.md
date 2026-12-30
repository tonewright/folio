<h1 align="center">Folio</h1>

<p align="center">See what is inside an Unreal Engine or Unity game: its textures, models, materials and data. Then take out what you need.</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/licence-MIT-d9c08a?labelColor=161920" alt="Licence: MIT"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-d9c08a?labelColor=161920" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/Linux-x86__64-d9c08a?labelColor=161920" alt="Linux">
  <img src="https://img.shields.io/badge/Unreal%20Engine-4%20%7C%205-d9c08a?labelColor=161920" alt="Unreal Engine 4 and 5">
  <img src="https://img.shields.io/badge/Unity-2019%2B-d9c08a?labelColor=161920" alt="Unity 2019 or later">
</p>

<p align="center">
  English ·
  <a href="docs/readme/zh-CN.md">简体中文</a> ·
  <a href="docs/readme/ko.md">한국어</a> ·
  <a href="docs/readme/ja.md">日本語</a> ·
  <a href="docs/readme/de.md">Deutsch</a> ·
  <a href="docs/readme/fr.md">Français</a> ·
  <a href="docs/readme/es.md">Español</a> ·
  <a href="docs/readme/uk.md">Українська</a>
</p>

![A glazed vessel turning in Folio, beside the folder it lies in](docs/images/en/model.webp)

- Browse every file of a game by folder, with thumbnails, even when there are hundreds of thousands.
- Find any file as you type.
- Turn a model with its textures on, play its animations, and read materials, data tables and properties.
- Extract a file, a folder or the whole game, as pictures, `.glb` and `.json` or as the original files.
- See which files a patch replaced, and what they were before.

Folio only reads. It never changes a game, and it never uses the network.

## Get started

1. Download Folio from the [latest release](https://github.com/tonewright/folio/releases/latest) and unpack it: `Folio-*-windows.zip` for Windows, `Folio-*-linux.tar.gz` for Linux.
2. Quit your game. Folio does not read a game that is running.
3. Start `Folio.exe`, or `folio` on Linux, and choose your game. If it is not there, [add it](#add-a-game).
4. Choose a folder on the left, then a file.

> [!NOTE]
> Windows can warn you before the first start, as Folio is not signed. The page of the release says what to do then.

Folio opens your last game when it starts. Choose another at the top right.

On Windows, Folio needs [WebView2](https://developer.microsoft.com/microsoft-edge/webview2), which Windows 11 already has. On Linux it needs
[WebKitGTK 4.1](https://webkitgtk.org): the package `libwebkit2gtk-4.1-0` on Debian 12, Ubuntu 22.04 and later, `webkit2gtk4.1` on Fedora, or
`webkit2gtk-4.1` on Arch.

## Look around

![The files of a folder with their thumbnails](docs/images/en/browse.webp)

**Folders** shows the files as the game loads them. **Archives** shows what each archive holds, with the files that a patch
has replaced. Choose **Close archives** there before you play.

| File | What you see |
| :--- | :--- |
| Texture | The picture, up to 4096 pixels wide, whole or one channel at a time |
| Model | Its shape to turn, with its textures, plain, as a wireframe or by its normals |
| Animation | It plays on a model that it fits. To see those of a model, choose **Find animations** under it. |
| Material | Its textures, colours, numbers and switches, and its parent |
| Data table | Its rows, which you can filter |
| Any other asset | Its properties, which you can search, and the files it uses |
| Text or image | The whole file: text up to 32 MB, and pictures such as `.png` |
| Any file | Its bytes |

A name in gold opens the file it stands for.

<table>
  <tr>
    <td width="50%"><img src="docs/images/en/material.webp" alt="A material with its textures, colours and numbers"></td>
    <td width="50%"><img src="docs/images/en/table.webp" alt="A data table whose rows link to textures"></td>
  </tr>
</table>

| To do this | Use |
| :--- | :--- |
| Find a file anywhere | Type, then **Enter** opens the first match |
| Search files, games and screens at once | **Ctrl+K** |
| Find something in the open file | **Ctrl+F** |
| Open the next or the previous file | **↓** and **↑** |
| Go back and forward | **Alt+←** and **Alt+→** |
| Turn a model, move it or come closer | Drag, **Shift** and drag, or scroll |
| Select several files | **Ctrl** or **Shift** and click, or **Ctrl+A** |
| Make a pane wider or narrower | Drag the line beside it. Double-click it to reset the width. |
| Leave a search, a selection or a file | **Escape** |

## Extract files

![The queue, with files and a folder waiting, and where to save them](docs/images/en/queue.webp)

1. Right-click a file, a folder or an archive. You can select several files first.
2. Choose **Extract**, or **Add to queue** to collect more. The queue is the third button on the left edge.
3. Choose where to save and the format, then choose **Extract**. You can go on browsing meanwhile.

| Format | What you get |
| :--- | :--- |
| **Ready to use** | Textures as `.png` or `.dds`, models as `.glb` with their bones and colour textures, and everything else as `.json` |
| **Original files** | The game's own files, unchanged |

Files keep the folders they have in the game, and replace files of the same name in the folder you chose. Sounds, animations
and face shapes are not converted. If a file cannot be converted, you get its original, and Folio tells you why.

## Plugins

![The panel of a plugin beside a texture, with its hashes](docs/images/en/plugin.webp)

A plugin adds a panel beside the open file. [Hashes](plugins/hashes), the first one, shows the hashes by which
mods name a texture or a model. You can download it with the [latest release](https://github.com/tonewright/folio/releases/latest).

1. Drop a `.folioplugin` file on Folio's window, or choose **Add plugin** in **Settings**.
2. See what the plugin can read, then choose **Add plugin**.
3. Open a file, choose **Plugins** at the top right and then the plugin. One panel shows at a time.

A plugin reads only what you agreed to. It cannot go online, change files or see your keys. Folio does not check who made it.

You can [write your own](docs/PLUGINS.md) in a few lines of JavaScript.

## Add a game

Folio looks for Wuthering Waves, Neverness to Everness, Silver Palace and Zenless Zone Zero where Steam, Epic Games and
Kuro's launcher say they are, and in a `Games` folder at the top of each drive. For any other game, choose **Add game**:

| Setting | What to enter |
| :--- | :--- |
| **Archive folders** | The folder with the game's `.pak` or `.utoc` files, often `Content\Paks`. For a Unity game, the folder whose name ends in `_Data`. Folders inside it are read too. |
| **Engine preset** | Leave the first one for an Unreal Engine game, unless yours is Wuthering Waves or its files do not open. For a Unity game, choose **Unity 2019 or later**. |
| **AES key file** | The game's keys, if its files are encrypted. |
| **Property mappings** | A `.usmap` file for this version of the game. Most Unreal Engine 5 games need one. |
| **Key file** | Unity only: a `.txt` file with the scramble tables, in hexadecimal digits, of a game that scrambles its archives. Zenless Zone Zero is one. |
| **Type layouts** | Unity only: a `.txt` file with the fields of each type, for the few games that leave them out. |
| **Game process** | The name of the game's `.exe`, so that Folio can tell when it runs. |

For Wuthering Waves add two folders, `Client\Content` and `Client\Saved\Resources`, in that order. The second holds the
game's updates.

### Keys

Folio comes with no keys and downloads none. Give it a file of your own:

- `.json`, in the form that FModel reads.
- `.txt` or `.keys`, with one key of 64 hexadecimal digits on each line.

Folio remembers where the file is, never what is in it.

## Something is not right

| You see | What to do |
| :--- | :--- |
| **Locked** beside an archive | It needs a key. After a game update, get a new key file and open the game again. |
| Folio asks you to quit the game | It reads nothing while the game runs. If you have just quit, wait a moment. |
| Models or properties do not open | Add the **Property mappings** for this version of the game, or try another **Engine preset**. |
| A model is not installed | The game has not downloaded this part yet. |
| A model looks pale or plain | Folio shows a model's colour textures, not the effects that the game adds. |
| The game is new or heavily changed | It may use formats of its own that Folio cannot read. [Tell us](https://github.com/tonewright/folio/issues/new/choose). |
| Anything else goes wrong | Choose **Details**, then **Copy details**, and [report it](https://github.com/tonewright/folio/issues/new/choose). |

## Languages

Folio speaks English, Chinese, Korean, Japanese, German, French, Spanish and Ukrainian. Choose yours in **Settings**. No
native speaker has checked the translations yet, so [corrections](CONTRIBUTING.md#translate) are welcome.

## Take part

[CONTRIBUTING](CONTRIBUTING.md) says how to build and change Folio, [ARCHITECTURE](docs/ARCHITECTURE.md) how it is made, and
the [CHANGELOG](CHANGELOG.md) what is new. Everyone follows the [code of conduct](https://github.com/tonewright/.github/blob/main/CODE_OF_CONDUCT.md).

## Licence

Folio's own code is under the [MIT licence](LICENSE). A built Folio contains libraries under GPL-3.0-or-later, so
passing it on follows the GPL. The [NOTICES](NOTICES.md) have the details.

Unreal Engine is a trademark of Epic Games, and Unity is one of Unity Technologies. Folio has no part in either, or in the
studios whose games it reads. Use it only with files you have the right to open.
