// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// The tabs of the viewer, by `View` in src-tauri/src/views/mod.rs.
//
// Each view is a component that takes `{ session, file, about, act }`: `session` is the id of the open game, and `about` what
// `readAbout` returned for the file.

import { AnimationView } from "./views/animation";
import { BytesView } from "./views/bytes";
import { ImageView } from "./views/image";
import { MaterialView } from "./views/material";
import { ModelView } from "./views/model";
import { PictureView } from "./views/picture";
import { PropertiesView } from "./views/properties";
import { TableView } from "./views/table";
import { TextView } from "./views/text";
import { UsesView } from "./views/uses";

export const VIEWS = {
  picture: { label: "Picture", View: PictureView },
  model: { label: "Model", View: ModelView },
  animation: { label: "Animation", View: AnimationView },
  material: { label: "Material", View: MaterialView },
  table: { label: "Table", View: TableView },
  image: { label: "Image", View: ImageView },
  text: { label: "Text", View: TextView },
  properties: { label: "Properties", View: PropertiesView },
  uses: { label: "Uses", View: UsesView },
  bytes: { label: "Hex", View: BytesView },
};
