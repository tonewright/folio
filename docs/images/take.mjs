// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// Takes the pictures of the README in every language, of the sample in a built Folio: `npm run pictures`.

import { cpSync, mkdirSync, readdirSync, writeFileSync } from "node:fs";
import { basename, join } from "node:path";
import { fileURLToPath } from "node:url";
import { driven, root, sleep } from "../../test/drive.js";

const SIZE = { width: 1280, height: 800, deviceScaleFactor: 1.25, mobile: false };
const here = fileURLToPath(new URL(".", import.meta.url));
const languages = readdirSync(join(root, "src/locales")).map((file) => basename(file, ".json"));

// A plugin that nobody has allowed is off, until its picture is taken.
const prepare = (data) => cpSync(join(root, "plugins/hashes"), join(data, "plugins/hashes"), { recursive: true });

await driven({ prepare }, async ({ send, click, open }) => {
  await send("Emulation.setDeviceMetricsOverride", SIZE);
  for (const language of languages) {
    const folder = join(here, language);
    mkdirSync(folder, { recursive: true });
    async function take(name, wait = 1500) {
      await sleep(wait);
      const { data } = await send("Page.captureScreenshot", { format: "webp", quality: 84 });
      writeFileSync(join(folder, name + ".webp"), Buffer.from(data, "base64"));
    }
    await open({ language, extract: { to: "D:\\Extracted" } });
    for (const folder of ["Client", "Content", "Art"]) await click(".branch", folder);
    await take("browse");
    await click(".tile", "SM_Elixir");
    await take("model", 2500);
    await click(".entryRow", "MI_JadeGlass");
    await take("material");
    await click(".branch", "Data");
    await click(".tile", "DT_Glazes");
    await take("table");
    await click(".branch", "Art");
    for (const name of ["SM_Elixir", "T_Jade", "T_Orchid", "T_Lagoon"]) await click(".tile", name, { ctrlKey: true });
    await click(".marksBar button", "", { at: 1 });
    await click(".branch", "Data", { type: "contextmenu" });
    await click(".menu button", "", { at: 1 });
    await click(".rail button", "", { at: 2 });
    await take("queue");
    const turnPlugin = () => click(".pluginControl input");
    await click(".rail button", "", { at: 4 });
    await turnPlugin();
    await click(".offer button", "", { at: 1 });
    await click(".rail button");
    await click(".branch", "Art");
    await click(".tile", "T_Jade");
    await click(".pluginButton button");
    await click(".menu button");
    // This waits for what the plugin has to say.
    await click(".pluginItem");
    await take("plugin");
    await click(".rail button", "", { at: 4 });
    await turnPlugin();
    console.log(language);
  }
});
