# How plugins run

A plugin is JavaScript of someone whom Folio does not know. It is treated as a game's file is: as something that may be broken
or hostile. [PLUGINS](PLUGINS.md) is the guide for its author, and [ARCHITECTURE](ARCHITECTURE.md) has the rest of Folio.

## The sandbox

```mermaid
flowchart LR
  subgraph app["Folio's window"]
    panel["panel.jsx<br>the one panel"] --> run["run.js<br>starts, times, ends"]
    run --> answer["answer.js<br>what it may ask"]
    run --> items["items.js<br>what it may show"]
    answer --> reads["reads.js"] --> backend["backend.js"]
  end
  subgraph box["Sandboxed frame, an origin of its own"]
    subgraph worker["Worker"]
      main["the plugin's main.js"]
    end
  end
  answer <== "one message port" ==> main
  backend --> rust["Rust"]
```

**The browser is the wall.** The frame has the `sandbox` attribute without `allow-same-origin`, so it has no access to the
window, its storage or Tauri's commands. Its page comes from an address of its own, `plugin.localhost`, with a policy that lets it load
nothing. A worker in it holds the plugin, and has neither a page nor a window. What is left is one message port. WebKitGTK,
the browser on Linux, has one cache for all sandboxes, so `worker.js` takes away the cache, and the way to a second worker that
would have it, before it loads the plugin.

**Every rule is on Folio's side of the port**, since a plugin can change anything on its own. `answer.js` refuses a read that
the manifest does not name, and a path that `uses()` did not return in that run. It reads one thing at a time, so what a plugin
asks for at once does not pile up in Folio's memory. `items.js` copies the fields it
knows and drops the rest, and React draws them as text.

## A run

```mermaid
sequenceDiagram
  participant P as Panel
  participant H as run.js
  participant W as Plugin in its worker
  participant R as Rust
  P->>H: file, plugin
  H->>R: what kind of file, the plugin's files
  R-->>H: files, if they are still those allowed
  H->>W: new sandbox, code, file
  loop up to 1,000 times
    W->>H: read "pixels"
    Note over H: in the manifest? the clock rests
    H->>R: picture
    R-->>H: packet
    H-->>W: pixels
  end
  W-->>H: items, or an error
  H->>H: check the items, remove the sandbox
  H-->>P: what to draw
```

A run ends with its sandbox, also when another file opens, or when the plugin has used 10 seconds of its own. Removing the frame
stops even a loop that never ends. A new sandbox takes about 20 ms.

## The panel

**There is one.** `state/browser.js` holds the id of the plugin that it shows, or null, so opening one closes another. The menu at the end of the bar chooses it, and `app` alone joins the two. On a
narrow window it takes the room of the folders, then of the list.

## Adding one

Adding a plugin does not run it. Folio copies its files and remembers which ones the person allowed:

```mermaid
flowchart TD
  file["A .folioplugin file<br>chosen, dropped or double-clicked"] --> check{"Names, sizes and<br>plugin.json right?"}
  check -- no --> refuse["Says why"]
  check -- yes --> ask{"Person agrees to what<br>it is and reads?"}
  ask -- no --> nothing["Nothing is kept"]
  ask -- yes --> copy["In the folder plugins/id<br>SHA-256 kept in plugins.json"]
  copy --> on["On"]
  on -- "a file in it changes" --> off["Off"]
  folder["A folder that a person or<br>a program puts there"] --> off
  off -- "turned on in the settings" --> ask
```

All of it is in Folio's data folder: `plugins`, with a folder for each, and `plugins.json` with the hash of the files that
were allowed.

## The contract

What a plugin finds and what its manifest can say is version 1 of `API` in `plugins/manifest.rs`. Every addition raises it, and a
plugin names the oldest version that has all it needs, so an older Folio can say that it is too old. Plugins of earlier versions
go on working. A change that would break them needs an answer for each version in `reads.js`.

## Choices

- **Plugins in the browser's sandbox.** WebAssembly in Rust would add an engine for it and leave an author with a compiler to set
  up. The webview is there, and is built to run what it does not trust. A sandbox has no limit on memory, which is its price.
- **A plugin returns data, not a page.** Its panel looks like the rest of Folio, and there is no markup to check.
