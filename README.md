# Folio

A local, read-only browser for Unreal Engine files. Windows prototype built with Tauri 2, React, Lumen, Urtext, Tessitura and Scena.

## Try it

Run Folio.exe on Windows with WebView2. It starts with a generated sample every time. The 15 BC7 textures live in a pak. The 21,760-triangle static mesh lives in an IoStore container. Both use the same readers as a game. No game files are bundled.

Close the game first. Select its profile or use **Add game**. Add each directory that directly contains archives. Later folders mount last. Select an engine preset and any required build-specific mappings. Choose **Save and open**. **Archives** lists each archive with its status and file size. For an IoStore index, the size belongs to the .utoc file itself. Type to filter by name, folder or status. **Close archives** releases the profile before you play.

The first setup recognizes specific folder layouts for Wuthering Waves, Neverness to Everness and Silver Palace. Detection does not imply the installed build can be decoded. Stock Unreal, UE4 version 522 and a Wuthering Waves preset are available. The process check runs before opening archives and reading assets on Windows when an executable name is configured. It does not monitor a running game.

**Settings → Folio → Language** applies immediately. First launch uses the first supported language in your system preferences, with English as the fallback. Folio offers English, Simplified Chinese, Korean, Japanese, German, French, Spanish and Ukrainian. The translations await language review. Technical details from the engine and operating system can appear in the original language.

Settings live in this Windows user's WebView storage. A profile holds only a path to an optional, authorized local key file. Rust reads it on mount. Use whitespace-separated 64-digit hexadecimal values in a local .txt or .keys file. Keep this file private and outside the checkout. No network key service is used. Removing a profile never removes its files.

## Find an asset

- **Ctrl+K** searches package and file paths across the mounted game. It also finds profiles and commands. Use the arrow keys and **Enter** to open a match.
- **Ctrl+Enter** opens all matching paths in the library. Type to filter that set. Terms separated by spaces must all match the path. **Escape** clears the local filter first, then the global scope.
- Type directly in the library, recent files or archive report to filter the current view. **Ctrl+F** or **/** focuses the filter. Paths are paged in groups of 80, with three recent result sets cached in Rust.
- Select a texture to inspect RGB and individual channels. Drag a mesh to orbit, scroll to zoom, or Shift-drag to pan. Inspector shows package objects and available references. Move to the top edge for the window controls.

## Scope

Preview uses the first installed mesh LOD with clay or normal shading. Original game shaders, material application, animations, writing archives and export are outside this prototype. Mesh previews are bounded to 3 million vertices and 12 million indices. Full texture previews pick the first available mip up to 4096 pixels per side. Tiles need an installed mip up to 256 pixels per side. Other files show up to 2048 bytes. Search covers names and paths, not file contents.

## Build locally

Use Node 22.18+, npm, Rust 1.95 and the Windows MSVC build tools. Keep these checkouts beside this repository. The revisions below identify the local setup. Path dependencies follow the checkouts.

| Sibling | Revision used |
|---|---|
| urtext | 674eb5e40ad143390bd3091b526e56c394c15c3c |
| tessitura | 3428026448dc25b428b6372298495fd7cc5eccd9 |
| scena | a04a0df33998b050789b9e415cd2691b781c1574 |
| lumen | 8e95186390afa27570e23a7152121dd02f307baf |

Build Lumen and Scena first with npm ci and npm run build in each. Then run these commands from Folio.

```powershell
npm ci --ignore-scripts
npm run build
node --test
cargo test --locked --release --manifest-path src-tauri/Cargo.toml
```

The executable is src-tauri/target/release/folio.exe. Run npm start for a local development build. The optional ignored test needs FOLIO_PAKS, FOLIO_ENGINE and FOLIO_PROCESS and a closed game. It mounts with no keys, prints counts and search timings, and checks a file preview if one exists.

## Credits

Folio is GPL-3.0-or-later. See LICENSE. The interaction patterns and shell measurements follow Timbre in Overtone. The Wuthering Waves archive and package preset follows Overtone's overtone-game-files Unreal departures. The sample writer builds on Urtext's Unreal fixture layouts. Lumen supplies the shared controls and visual tokens. Scena supplies the WebGL renderer and wire format. Tessitura encodes the generated samples and decodes texture previews.
