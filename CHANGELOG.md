# Changelog

What a user of Folio notices in each version, newest first.

## Unreleased

- Characters and other models of Zenless Zone Zero open instead of being said not to be installed.
- A mesh of a Unity game that is opened by itself has the textures of the model it belongs to in more cases.
- A Unity model keeps its own materials where the game has others of the same name, some of them without textures.
- Shapes that a Unity game has only for shadows no longer cover a model in grey.

## 0.2.0

2026-12-29

The first public release.

- For Windows 10 and 11, and for Linux.
- Open Unity games as well as those of Unreal Engine: asset bundles and serialized files, scrambled ones with the game's
  tables.
- Browse a game's archives by folder, as the game sees them or archive by archive, with thumbnails.
- Find any file by its path, and show only one kind of file.
- Views of textures, meshes, materials, data tables, properties, text and images, and of any file in hex.
- See models with their colour textures, and play the animations that fit them.
- Extract files, folders and whole archives, at once or from a queue: as the game has them, or as `.png`, `.dds`, `.glb` and
  `.json`.
- Plugins that add a panel beside the open file, from `.folioplugin` files. They run in a sandbox and read only what you allow.
  The first one shows the hashes by which mods name a texture or a model: those of Unreal Engine for WWMI, and the index,
  position, texcoord and blend buffers of Unity.
- Open a game's archives from every folder below the ones you choose.
- See each archive's version of a file that a patch replaced.
- Game profiles, with presets for stock Unreal Engine, Unreal Engine 4.26 and 4.27, Wuthering Waves, and Unity 2019 or later.
- Wuthering Waves, Neverness to Everness, Silver Palace and Zenless Zone Zero are looked for where Steam says they are, on
  Windows also where Epic Games and Kuro's launcher do, and in a `Games` folder of a drive or, on Linux, of your home folder.
- AES keys from a `.json` file as FModel's AES endpoints serve it, or from a text file.
- Each error says in a sentence what is wrong and what to do. The details and a log on your PC help to report it.
- Folio opens the last game again, and the lines between its panes can be dragged.
- Eight languages.
