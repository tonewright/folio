// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// The kinds of files, by `Kind` in src-tauri/src/kind.rs.

import {
  IconBinary,
  IconBox,
  IconBraces,
  IconCircleDot,
  IconFileText,
  IconImage,
  IconImages,
  IconRun,
  IconTable,
} from "../icons";

/** The name of one file of each kind, the name of many, and its icon. */
export const KINDS = {
  texture: { label: "Texture", many: "Textures", Icon: IconImage },
  mesh: { label: "Model", many: "Models", Icon: IconBox },
  animation: { label: "Animation", many: "Animations", Icon: IconRun },
  material: { label: "Material", many: "Materials", Icon: IconCircleDot },
  table: { label: "Data table", many: "Data tables", Icon: IconTable },
  package: { label: "Asset", many: "Other assets", Icon: IconBraces },
  image: { label: "Image", many: "Images", Icon: IconImages },
  text: { label: "Text", many: "Text files", Icon: IconFileText },
  other: { label: "File", many: "Other files", Icon: IconBinary },
};
