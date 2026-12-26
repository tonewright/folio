use crate::library::{package, stopped, Library};
use anyhow::{ensure, Context, Result};
use scena_wire::{Axis, Mesh, Payload, Space};
use serde_json::{json, Value};
use urtext_unreal::{
    files::{Ranges, Reader},
    Material, Reference, SkeletalMesh, StaticMesh, Texture, Worker,
};

fn packet(meta: Value, bytes: &[u8]) -> Result<Vec<u8>> {
    let mut header = serde_json::to_vec(&meta)?;
    while header.len() % 8 != 4 {
        header.push(b' ')
    }
    let mut out = Vec::with_capacity(4 + header.len() + bytes.len());
    out.extend_from_slice(&(header.len() as u32).to_le_bytes());
    out.extend_from_slice(&header);
    out.extend_from_slice(bytes);
    Ok(out)
}

impl Library {
    pub fn preview(&self, path: &str) -> Result<Vec<u8>> {
        stopped(&self.process)?;
        self.read_asset(path, false)
    }
    pub fn thumbnail(&self, path: &str) -> Result<Vec<u8>> {
        ensure!(package(path), "Select a package");
        self.read_asset(path, true)
    }
    fn read_asset(&self, path: &str, small: bool) -> Result<Vec<u8>> {
        let game = &self.game;
        let files = game.files();
        ensure!(files.holds(path), "This file is not mounted.");
        if !package(path) {
            let mut reader = Reader::default();
            let mut member = files.member(path, &mut reader)?.context("No readable member")?;
            let mut buf = vec![];
            let size = member.len();
            member.range(0, size.min(2048) as usize, &mut buf)?;
            return packet(json!({"kind":"File","bytes":size}), &buf);
        }
        let mut work = Worker::default();
        let opened = game.package(path, &mut work)?.context("Package not found")?;
        if small && opened.header.exported(Texture::CLASSES).is_none() {
            let h = &opened.header;
            let name = h.exports().iter().find_map(|e| h.class(e)).unwrap_or("Package");
            return packet(json!({"kind":name}), &[]);
        }
        let mut loaded = opened.load()?;
        let mut links = Vec::new();
        let mut add = |label: &str, name: &str| {
            if links.len() < 256 {
                let target = files.package_named(name);
                links.push(json!({"label":label,"name":name,"path":target}));
            }
        };
        let mut meta = json!({"kind":"Package","objects":loaded.package.objects().take(80).map(|o|format!("{} · {}",o.name(),o.class().unwrap_or("?"))).collect::<Vec<_>>()});
        if let Some(texture) = loaded.package.find(Texture::read)? {
            let fmt = texture
                .dxgi()
                .and_then(tessitura::Format::from_dxgi)
                .context("Texture format not supported by Tessitura")?;
            let level = texture.levels.first().context("No texture levels")?;
            for mip in &texture.levels {
                if mip.width.max(mip.height) > (if small { 256 } else { 4096 }) || mip.width.min(mip.height) == 0 {
                    continue;
                }
                let Some(bytes) = loaded.streams.pixels(mip)? else { continue };
                let img = fmt.decode(bytes, mip.width, mip.height)?;
                meta["kind"] = json!("Texture");
                meta["info"] = json!({"Dimensions":format!("{} × {}",level.width,level.height),"Format":texture.format,"Mip levels":texture.levels.len(),"sRGB":texture.srgb});
                meta["width"] = json!(mip.width);
                meta["height"] = json!(mip.height);
                return packet(meta, &img.rgba);
            }
            if small {
                return packet(json!({"kind":"Texture2D"}), &[]);
            }
            anyhow::bail!("No installed mip at or below 4096 pixels.")
        }
        let mesh = if let Some(m) = loaded.package.find(SkeletalMesh::read)? {
            Some(("Skeletal mesh", m.slots, m.lods))
        } else {
            loaded
                .package
                .find(StaticMesh::read)?
                .map(|m| ("Static mesh", m.slots, m.lods))
        };
        if let Some((kind, slots, lods)) = mesh {
            for slot in &slots {
                if let Some(name) = &slot.material {
                    add(&slot.name, name)
                }
            }
            for (level, lod) in lods.iter().enumerate() {
                let Some(buf) = loaded.streams.buffers(lod)? else { continue };
                let n = buf.vertex_count();
                ensure!(n <= 3_000_000, "Mesh exceeds prototype preview budget.");
                let mut pos = Vec::with_capacity(n as usize);
                let mut normals = Vec::with_capacity(n as usize);
                for i in 0..n {
                    let p = buf.position(i).context("Incomplete vertices")?;
                    ensure!(p.iter().all(|v| v.is_finite()), "Invalid position");
                    pos.push(p);
                    normals.push(buf.normal(i).unwrap_or_default().map(|v| (v * 127.).round() as i8));
                }
                let mut idx = Vec::new();
                for s in &lod.sections {
                    for i in buf.section_indices(s) {
                        ensure!(i < n && idx.len() < 12_000_000, "Invalid or oversized index buffer");
                        idx.push(i);
                    }
                }
                if idx.is_empty() {
                    continue;
                }
                let mut payload = Payload::new();
                let mut mesh = Mesh::new(
                    Space {
                        up: Axis::PlusZ,
                        facing: Axis::PlusX,
                        left_handed: true,
                        clockwise: true,
                    },
                    &pos,
                    &idx,
                );
                mesh.normals = Some(&normals);
                payload.mesh("asset", &mesh)?;
                meta["kind"] = json!(kind);
                meta["links"] = json!(links);
                meta["info"] =
                    json!({"Vertices":n,"Triangles":idx.len()/3,"LOD":level,"LODs":lods.len(),"Slots":slots.len()});
                return packet(meta, &payload.finish()?);
            }
            anyhow::bail!("No installed geometry for this mesh.")
        }
        if let Some(material) = loaded.package.find(Material::read)? {
            meta["kind"] = json!(if material.master { "Material" } else { "Material instance" });
            if let Some(Reference::Imported { package, .. }) = material.parent {
                add("Parent", &package)
            }
            for t in material.textures {
                if let Some(Reference::Imported { package, .. }) = t.texture {
                    add(&t.name, &package)
                }
            }
        } else {
            for r in loaded.package.header().imports().take(256) {
                if let Reference::Imported { package, name, .. } = r {
                    add(&name, &package)
                }
            }
        }
        meta["links"] = json!(links);
        packet(meta, &[])
    }
}
