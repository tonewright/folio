// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

// The hashes by which XXMI and its importers know a texture or a model in a game, worked out from the game's files.

/** CRC-32C, with its polynomial from the lowest bit on. */
const TABLE = Uint32Array.from({ length: 256 }, (_, n) => {
  for (let bit = 0; bit < 8; bit++) n = n & 1 ? (n >>> 1) ^ 0x82f63b78 : n >>> 1;
  return n;
});
function crc32c(crc, { buffer, byteOffset, byteLength }) {
  const bytes = new Uint8Array(buffer, byteOffset, byteLength);
  crc = ~crc;
  for (let i = 0; i < bytes.length; i++) crc = TABLE[(crc ^ bytes[i]) & 255] ^ (crc >>> 8);
  return ~crc >>> 0;
}
/** Returns the hash of `bytes` and of what Direct3D is told of them, as an importer writes it. */
const hashOf = (bytes, ...description) => crc32c(crc32c(0, bytes), Uint32Array.from(description)).toString(16).padStart(8, "0");

const VERTEX_BUFFER = 1;
const INDEX_BUFFER = 2;
const SHADER_RESOURCE = 8;
const UNORDERED_ACCESS = 128;

/** The formats that have a twin in sRGB, by the first of each family, which has no type. */
const FAMILIES = [[27, 28, 29], [70, 71, 72], [73, 74, 75], [76, 77, 78], [90, 87, 91], [92, 88, 93], [97, 98, 99]];
/** Returns the format that a texture is made in. Unreal Engine leaves the type open where it can, and Unity does not. */
const madeIn = (engine, dxgi) => (engine === "unreal" && FAMILIES.find((family) => family.includes(dxgi))?.[0]) || dxgi;

/** Returns the hash of a texture whose first level is `level`, which is number `n` of all, as `folio.level(n)` returns it. */
export function textureHash({ width, height, count, dxgi, bytes }, n, engine) {
  const levels = count - n <= 1 ? 1 : 32 - Math.clz32(Math.max(width, height));
  return hashOf(bytes, width, height, levels, 1, madeIn(engine, dxgi), 1, 0, 0, SHADER_RESOURCE, 0, 0);
}

/** What the game does with a buffer. Both engines let a shader read the places of a model that it moves. */
function usesOf(engine, holds, moved) {
  if (holds === "index") return INDEX_BUFFER;
  if (holds !== "position") return VERTEX_BUFFER;
  if (engine === "unreal") return VERTEX_BUFFER | SHADER_RESOURCE;
  return moved ? VERTEX_BUFFER | SHADER_RESOURCE | UNORDERED_ACCESS : VERTEX_BUFFER;
}

/** Returns the hash of one of the buffers of a mesh, as `folio.buffers()` returns it. */
export const bufferHash = ({ holds, bytes }, moved, engine) =>
  hashOf(bytes, bytes.length, 0, usesOf(engine, holds, moved), 0, 0, 0);

const f32 = Math.fround;
const COLUMNS = 9;
const ROWS = 8;
/** The least side of the level that a dHash is taken of. */
const SIDE = 256;

/** What a graphics card reads for each stored value, in numbers as precise as its own. */
function valuesOf(srgb) {
  const linear = (v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);
  return Float32Array.from({ length: 256 }, (_, n) => (srgb ? linear(n / 255) : n / 255));
}

/** Returns the dHash of a picture: 64 samples, each with a bit that tells whether it is brighter than the one after it. */
export function dhash({ width, height, rgba }, srgb) {
  const [colours, plain] = [valuesOf(srgb), valuesOf(false)];
  /** The two pixels on either side of a place, and how near it is to the second. */
  function beside(place, side) {
    const at = Math.min(Math.max(f32(f32(place * side) - 0.5), 0), side - 1);
    const low = Math.floor(at);
    return [low, Math.min(low + 1, side - 1), f32(at - low)];
  }
  const between = (a, b, share) => f32(a + f32(f32(b - a) * share));
  function sample(u, v) {
    const [[left, right, across], [top, bottom, down]] = [beside(u, width), beside(v, height)];
    return [0, 1, 2, 3].map((channel) => {
      const read = (x, y) => (channel < 3 ? colours : plain)[rgba[(y * width + x) * 4 + channel]];
      const row = (y) => between(read(left, y), read(right, y), across);
      return between(row(top), row(bottom), down);
    });
  }
  const light = (x, y) => sample(f32((x + 0.5) / COLUMNS), f32((y + 0.5) / ROWS)).reduce((sum, value) => f32(sum + value), 0);
  let bits = 0n;
  for (let y = 0; y < ROWS; y++)
    for (let x = 0; x < COLUMNS - 1; x++) if (light(x, y) > light(x + 1, y)) bits |= 1n << BigInt(y * (COLUMNS - 1) + x);
  // A picture without a bit is told by its colour, as so many ones for each channel.
  if (!bits) for (const value of sample(0.5, 0.5)) bits = (bits << 16n) + (1n << BigInt(Math.floor(value * 16 + 0.5))) - 1n;
  return bits.toString(16).padStart(16, "0");
}

/** Puts the last row first, as the engine stores it. */
function turned({ width, height, rgba }) {
  const rows = new Uint8ClampedArray(rgba.length);
  for (let y = 0; y < height; y++) rows.set(rgba.subarray(y * width * 4, (y + 1) * width * 4), (height - 1 - y) * width * 4);
  return { width, height, rgba: rows };
}

/** What the panel says. The buffers have the names that importers give them, in every language. */
export const WORDS = {
  en: {
    game: "Game hash",
    sizes: "One for each size that the game loads.",
    more: "There are more than this panel can show.",
  },
  de: {
    game: "Spiel-Hash",
    sizes: "Einer für jede Größe, die das Spiel lädt.",
    more: "Es gibt mehr, als hier angezeigt werden kann.",
  },
  es: {
    game: "Hash del juego",
    sizes: "Uno por cada tamaño que carga el juego.",
    more: "Hay más de los que caben en este panel.",
  },
  fr: {
    game: "Hachage du jeu",
    sizes: "Un pour chaque taille que le jeu charge.",
    more: "Il y en a plus que ce panneau ne peut en afficher.",
  },
  ja: {
    game: "ゲームのハッシュ",
    sizes: "ゲームが読み込むサイズごとに一つです。",
    more: "ここに表示しきれないハッシュがあります。",
  },
  ko: {
    game: "게임 해시",
    sizes: "게임이 불러오는 크기마다 하나입니다.",
    more: "여기에 다 표시할 수 없는 해시가 더 있습니다.",
  },
  uk: {
    game: "Хеш гри",
    sizes: "По одному на кожен розмір, який завантажує гра.",
    more: "Їх більше, ніж може показати ця панель.",
  },
  "zh-CN": {
    game: "游戏哈希值",
    sizes: "游戏加载的每种尺寸各有一个。",
    more: "还有更多哈希值无法在此显示。",
  },
};

const heading = (text) => ({ type: "heading", text });
const value = (label, value) => ({ type: "value", label, value });

async function texture(file, folio, words) {
  const first = await folio.level(0);
  const { width, height, count, resident, dxgi, srgb, converted, exact, bottomUp } = first;
  const hashes = [];
  for (let n = 0; n <= resident && !converted; n++) {
    const level = n ? await folio.level(n) : first;
    if (dxgi && level.bytes.length) hashes.push(value(`${level.width} × ${level.height}`, textureHash(level, n, file.engine)));
  }
  const items = hashes.length ? [heading(words.game), ...hashes] : [];
  if (hashes.length > 1) items.push({ type: "text", text: words.sizes });
  const small = [...Array(count).keys()].findLast((n) => Math.min(width, height) >> n >= SIDE) ?? 0;
  if (!exact || !(await folio.level(small)).bytes.length) return items;
  const picture = await folio.pixels(small);
  return [...items, heading("dHash"), value(`${picture.width} × ${picture.height}`, dhash(bottomUp ? turned(picture) : picture, srgb))];
}

/** The most items that Folio draws. */
const ITEMS = 1_000;

async function mesh({ engine }, folio, words) {
  const label = (holds) => (holds === "index" ? "ib" : holds);
  const items = (await folio.buffers()).flatMap(({ name, moved, buffers }) => [
    heading(name),
    ...buffers.map((buffer) => value(label(buffer.holds), bufferHash(buffer, moved, engine))),
  ]);
  return items.length > ITEMS ? [...items.slice(0, ITEMS - 1), { type: "text", text: words.more }] : items;
}

export const panel = (file, folio) => (file.kind === "texture" ? texture : mesh)(file, folio, WORDS[folio.language] ?? WORDS.en);
