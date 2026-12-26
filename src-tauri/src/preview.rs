// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Reads one file for the interface to show, as a [packet](crate::packet).

use crate::library::Library;
use crate::packet::{Header, Link, Picture};
use crate::search::is_package;
use anyhow::{bail, ensure, Context, Result};
use scena_wire::{Axis, Mesh, Payload, Space};
use serde_json::json;
use tessitura::{Format, Image};
use urtext_unreal::assets::{Lod, Slot};
use urtext_unreal::files::{Ranges, Reader};
use urtext_unreal::{Material, Package, ReadAt, Reference, SkeletalMesh, StaticMesh, Streams, Texture, Worker};

/// The most bytes shown of a file that is not a package.
const FILE_BYTES: u64 = 2048;
/// The longest side of a texture preview, in pixels.
const PREVIEW_SIDE: u32 = 4096;
/// The longest side of a thumbnail, in pixels.
const THUMBNAIL_SIDE: u32 = 256;
const MESH_VERTICES: u32 = 3_000_000;
const MESH_INDICES: usize = 12_000_000;
const OBJECTS: usize = 80;
const LINKS: usize = 256;

impl Library {
    /// Reads what the viewer shows of the file at `path`.
    pub fn preview(&self, path: &str) -> Result<Vec<u8>> {
        ensure!(self.game.files().holds(path), "This file is not mounted.");
        if !is_package(path) {
            return self.file(path);
        }
        let mut worker = Worker::default();
        let mut loaded = self.game.package(path, &mut worker)?.context("Package not found")?.load()?;
        let objects = loaded.package.objects().take(OBJECTS);
        let mut header = Header {
            objects: objects.map(|object| format!("{} · {}", object.name(), object.class().unwrap_or("?"))).collect(),
            ..Header::default()
        };
        if let Some(texture) = loaded.package.find(Texture::read)? {
            return preview_texture(header, &texture, &mut loaded.streams);
        }
        if let Some(mesh) = loaded.package.find(SkeletalMesh::read)? {
            header.kind = "Skeletal mesh".into();
            return self.mesh(header, &mesh.slots, &mesh.lods, &mut loaded.streams);
        }
        if let Some(mesh) = loaded.package.find(StaticMesh::read)? {
            header.kind = "Static mesh".into();
            return self.mesh(header, &mesh.slots, &mesh.lods, &mut loaded.streams);
        }
        self.references(header, &loaded.package)
    }

    /// Reads a small picture of the package at `path`, or only its class if it is not a texture.
    pub fn thumbnail(&self, path: &str) -> Result<Vec<u8>> {
        let mut worker = Worker::default();
        let opened = self.game.package(path, &mut worker)?.context("Package not found")?;
        if opened.header.exported(Texture::CLASSES).is_none() {
            let class = opened.header.exports().iter().find_map(|export| opened.header.class(export));
            return Header::new(class.unwrap_or("Package")).packet(&[]);
        }
        let mut loaded = opened.load()?;
        let texture = loaded.package.find(Texture::read)?;
        let image = texture.map(|texture| decode(&texture, &mut loaded.streams, THUMBNAIL_SIDE)).transpose()?.flatten();
        picture(Header::new("Texture"), image)
    }

    fn file(&self, path: &str) -> Result<Vec<u8>> {
        let mut reader = Reader::default();
        let mut member = self.game.files().member(path, &mut reader)?.context("No readable member")?;
        let size = member.len();
        let mut start = Vec::new();
        member.range(0, size.min(FILE_BYTES) as usize, &mut start)?;
        Header { size: Some(size), ..Header::new("File") }.packet(&start)
    }

    /// Shows the first level of detail that is installed.
    fn mesh<S: ReadAt>(
        &self,
        mut header: Header,
        slots: &[Slot],
        lods: &[Lod],
        streams: &mut Streams<'_, S>,
    ) -> Result<Vec<u8>> {
        let materials = slots.iter().filter_map(|slot| Some((&slot.name, slot.material.as_ref()?)));
        header.links = materials.take(LINKS).map(|(slot, material)| self.link(slot, material)).collect();
        for (level, lod) in lods.iter().enumerate() {
            let Some(geometry) = geometry(lod, streams)? else { continue };
            header.info = [
                ("Vertices", json!(geometry.vertices)),
                ("Triangles", json!(geometry.triangles)),
                ("LOD", json!(level)),
                ("LODs", json!(lods.len())),
                ("Slots", json!(slots.len())),
            ]
            .into();
            return header.packet(&geometry.payload);
        }
        bail!("No installed geometry for this mesh.")
    }

    /// Shows what a package without a picture refers to: a material's parent and textures, or any other's imports.
    fn references(&self, mut header: Header, package: &Package<'_>) -> Result<Vec<u8>> {
        if let Some(material) = package.find(Material::read)? {
            header.kind = if material.master { "Material" } else { "Material instance" }.into();
            let parent = material.parent.iter().map(|parent| ("Parent", parent));
            let textures = material.textures.iter().filter_map(|t| Some((t.name.as_ref(), t.texture.as_ref()?)));
            let imported = parent.chain(textures).filter_map(|(label, reference)| match reference {
                Reference::Imported { package, .. } => Some(self.link(label, package)),
                _ => None,
            });
            header.links = imported.take(LINKS).collect();
        } else {
            header.kind = "Package".into();
            let imported = package.header().imports().filter_map(|import| match import {
                Reference::Imported { package, name, .. } => Some(self.link(&name, &package)),
                _ => None,
            });
            header.links = imported.take(LINKS).collect();
        }
        header.packet(&[])
    }

    fn link(&self, label: &str, package: &str) -> Link {
        let path = self.game.files().package_named(package).map(str::to_owned);
        Link { label: label.into(), name: package.into(), path }
    }
}

fn preview_texture<S: ReadAt>(mut header: Header, texture: &Texture, streams: &mut Streams<'_, S>) -> Result<Vec<u8>> {
    let largest = texture.levels.first().context("No texture levels")?;
    header.kind = "Texture".into();
    header.info = [
        ("Dimensions", json!(format!("{} × {}", largest.width, largest.height))),
        ("Format", json!(texture.format)),
        ("Mip levels", json!(texture.levels.len())),
        ("sRGB", json!(texture.srgb)),
    ]
    .into();
    let image = decode(texture, streams, PREVIEW_SIDE)?.context("No installed mip at or below 4096 pixels.")?;
    picture(header, Some(image))
}

fn picture(mut header: Header, image: Option<Image>) -> Result<Vec<u8>> {
    let Some(Image { width, height, rgba }) = image else { return header.packet(&[]) };
    header.picture = Some(Picture { width, height });
    header.packet(&rgba)
}

/// Decodes the largest installed level of `texture` whose sides are at most `side` pixels.
fn decode<S: ReadAt>(texture: &Texture, streams: &mut Streams<'_, S>, side: u32) -> Result<Option<Image>> {
    let format = texture.dxgi().and_then(Format::from_dxgi).context("Texture format not supported by Tessitura")?;
    for level in &texture.levels {
        let (width, height) = (level.width, level.height);
        if width.max(height) > side || width.min(height) == 0 {
            continue;
        }
        if let Some(pixels) = streams.pixels(level)? {
            return Ok(Some(format.decode(pixels, width, height)?));
        }
    }
    Ok(None)
}

struct Geometry {
    vertices: u32,
    triangles: usize,
    /// A Scena payload with one mesh, named `asset`.
    payload: Vec<u8>,
}

/// Reads a level of detail, or returns `None` if it is not installed or draws nothing.
fn geometry<S: ReadAt>(lod: &Lod, streams: &mut Streams<'_, S>) -> Result<Option<Geometry>> {
    let Some(buffers) = streams.buffers(lod)? else { return Ok(None) };
    let vertices = buffers.vertex_count();
    ensure!(vertices <= MESH_VERTICES, "This mesh is too large to preview.");
    let mut positions = Vec::with_capacity(vertices as usize);
    let mut normals = Vec::with_capacity(vertices as usize);
    for vertex in 0..vertices {
        let position = buffers.position(vertex).context("Incomplete vertices")?;
        ensure!(position.iter().all(|v| v.is_finite()), "Invalid position");
        positions.push(position);
        normals.push(buffers.normal(vertex).unwrap_or_default().map(|v| (v * 127.).round() as i8));
    }
    let mut indices = Vec::new();
    for section in &lod.sections {
        for index in buffers.section_indices(section) {
            ensure!(index < vertices && indices.len() < MESH_INDICES, "Invalid or oversized index buffer");
            indices.push(index);
        }
    }
    if indices.is_empty() {
        return Ok(None);
    }
    let unreal = Space { up: Axis::PlusZ, facing: Axis::PlusX, left_handed: true, clockwise: true };
    let mut mesh = Mesh::new(unreal, &positions, &indices);
    mesh.normals = Some(&normals);
    let mut payload = Payload::new();
    payload.mesh("asset", &mesh)?;
    Ok(Some(Geometry { vertices, triangles: indices.len() / 3, payload: payload.finish()? }))
}
