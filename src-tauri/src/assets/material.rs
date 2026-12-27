// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! The material of a package.

use anyhow::{Context, Result};
use urtext_unreal::{Material, Object, Package};

/// Returns the material of a package with the object that states it.
pub fn read<'p>(package: &'p Package<'p>) -> Result<(Object<'p>, Material)> {
    let read = |object| Ok(Material::read(object)?.map(|material| (object, material)));
    package.find(read)?.context("This file is not a material.")
}
