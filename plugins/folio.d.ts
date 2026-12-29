// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// The types of version 1 of what Folio gives a plugin, and of what it takes back. docs/PLUGINS.md is the guide to it.
// To have an editor check a plugin, copy this file beside its `main.js` and begin that with:
//
//   // @ts-check
//   /** @type {import("./folio").Panel} */
//   export async function panel(file, folio) {}

/** The function that `main.js` exports as `panel`. */
export type Panel = (file: File, folio: Folio) => Item[] | Promise<Item[]>;

/** "package" is any other asset. */
export type Kind = "texture" | "mesh" | "animation" | "material" | "table" | "package" | "image" | "text" | "other";

/** The open file. */
export interface File {
  /** Its path in the game. */
  path: string;
  /** Its name, without the folders and the extension. */
  name: string;
  kind: Kind;
  /** What the engine calls it, such as "Texture2D", or null for a file that is no asset. */
  class: string | null;
  /** The files that it is made of, by their extensions. */
  parts: { name: string; size: number }[];
  /** The engine that the game was made with. */
  engine: "unreal" | "unity";
}

/** What can be read of a file. A read that `plugin.json` does not name fails, as does one that the file has no answer for. */
export interface Reads {
  /** Needs "pixels". The picture of a texture, up to 4096 pixels wide, or the one of its levels with the number `level`. */
  pixels(level?: number): Promise<Pixels>;
  /** Needs "level". One level of a texture as the game stores it, by its number from the largest, 0, on. */
  level(level: number): Promise<Level>;
  /** Needs "geometry". The shape of a model, with the most detail that it has. */
  geometry(): Promise<Geometry>;
  /** Needs "buffers". The buffers of each mesh of a model. Unreal Engine packs most anew, so only "position" is there for it. */
  buffers(): Promise<Mesh[]>;
  /** Needs "bytes". Bytes of one of the `parts`, or of the file itself without `part`. Fewer come at its end. */
  bytes(range?: { part?: string; offset?: number; length?: number }): Promise<Uint8Array>;
  /** Needs "material". */
  material(): Promise<Material>;
  /**
   * Needs "properties". Every object of an asset, as Folio extracts them to `.json`: `{ name, class, properties }` for Unreal
   * Engine, with the `rows` of a data table, and `{ id, class, properties }` for Unity. What Folio cannot read is
   * `{ $unread: why }`. A whole number above 2^53 is a text of its digits.
   */
  properties(): Promise<unknown>;
  /** Needs "uses". What the file refers to. */
  uses(): Promise<(Link & { class: string | null })[]>;
}

export interface Folio extends Reads {
  /** Returns the reads of another file, by a path that `uses()` returned in this run. */
  open(path: string): Reads;
  /** Returns one of the plugin's own files, by its path in the plugin's folder, or null. */
  asset(name: string): Promise<Uint8Array | null>;
  /** The language that Folio is shown in, such as "en" or "zh-CN". */
  language: string;
}

/** Another file. `path` is null for one that is not in the game's open archives. */
export interface Link {
  name: string;
  path: string | null;
}

/** What a material sets. One of Unreal Engine that has a parent states only what differs from it. */
export interface Material {
  parent: Link | null;
  textures: { name: string; texture: Link | null }[];
  /** `colour` is red, green, blue and alpha in sRGB, up to 255. `stated` is the same as the file has it, often above 1. */
  colours: { name: string; colour: [number, number, number, number]; stated: string[] }[];
  numbers: { name: string; value: string }[];
  switches: { name: string; on: boolean }[];
}

export interface Pixels {
  width: number;
  height: number;
  /** The width and height that the texture has in the game. */
  full: [number, number];
  /** The format that the game stores it in, such as "BC7". */
  format: string;
  /** Four bytes a pixel: red, green, blue and alpha, row by row from the top. */
  rgba: Uint8ClampedArray;
}

export interface Level {
  width: number;
  height: number;
  /** How many levels the texture has. */
  count: number;
  /** The first level that the game holds as soon as it shows the texture. It loads the larger ones when it needs them. */
  resident: number;
  /** The number that DXGI has for the format, or null for one that Folio cannot decode. */
  dxgi: number | null;
  srgb: boolean;
  /** Whether Folio changed `bytes` from a form that `dxgi` has no number for. */
  converted: boolean;
  /** Whether `pixels` gives the colours that a graphics card reads. It has less detail for a format above 8 bits a colour. */
  exact: boolean;
  /** Whether the first row is the lowest one. `pixels` always starts with the highest. */
  bottomUp: boolean;
  /** Nothing if the level is not installed. */
  bytes: Uint8Array;
}

/** One mesh, as the game hands it to the graphics card. */
export interface Mesh {
  name: string;
  /** Whether bones or blend shapes move it. */
  moved: boolean;
  /** Its indices, and then its vertices by their slots. "position" can hold more than the places. */
  buffers: { holds: "index" | "position" | "texcoord" | "blend"; bytes: Uint8Array }[];
}

export interface Geometry {
  /** Three numbers a vertex, in the axes of the engine, which are left-handed. */
  positions: Float32Array;
  normals: Float32Array;
  /** The sets of texture coordinates, each with two numbers a vertex, counted from the top left of the picture. */
  coordinates: Float32Array[];
  /** Three vertices a triangle. */
  indices: Uint32Array;
  /** The indices that each material draws, from `first` on. */
  parts: { name: string; first: number; count: number }[];
  /** The names of the bones, or none for a model without them. */
  bones: string[];
  up: "y" | "z";
  /** How many units are a metre. */
  metre: number;
}

/** What the panel draws, from the top. docs/PLUGINS.md has the limits. */
export type Item =
  | { type: "heading"; text: string }
  | { type: "text"; text: string }
  /** A value to copy. With `path` it opens that file. */
  | { type: "value"; label: string; value: string | number; path?: string | null }
  | { type: "table"; columns: string[]; rows: (string | number)[][] }
  /** Four bytes a pixel. */
  | { type: "picture"; label: string; width: number; height: number; rgba: Uint8Array | Uint8ClampedArray };
