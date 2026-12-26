// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import test from "node:test";
import assert from "node:assert/strict";
import { read } from "./sources.js";
import { assetName, extensionOf, fileName, folderName, isPackage, matches, shortName } from "../src/paths.js";

test("a path splits into its folder and its file", () => {
  assert.deepEqual([folderName("Game/Art/T_A.uasset"), fileName("Game/Art/T_A.uasset")], ["Game/Art/", "T_A.uasset"]);
  assert.deepEqual([folderName("readme"), fileName("readme")], ["", "readme"]);
});

test("only an asset loses its extension in a title", () => {
  assert.deepEqual(["a/T_A.UASSET", "a/T_A.uexp"].map(assetName), ["T_A", "T_A.uexp"]);
});

test("an extension is in lower case and never of a folder", () => {
  assert.deepEqual(["a/B.INI", "a.b/c", "a/.x"].map(extensionOf), ["ini", "", "x"]);
});

test("an object is named by its package where both have one name", () => {
  const names = ["/Game/Art/T_A.T_A", "/Game/Art/T_A", "/Game/Map.Map:Level.Rock", "/Game/T_A.T_AB"];
  assert.deepEqual(names.map(shortName), ["T_A", "T_A", "Map.Map:Level.Rock", "T_A.T_AB"]);
});

test("a package and a match are what Rust says they are", () => {
  const cases = JSON.parse(read("test/paths.json"));
  for (const [path, result] of cases.packages) assert.equal(isPackage(path), result, path);
  for (const [path, query, result] of cases.matches) assert.equal(matches(path, query), result, query);
});
