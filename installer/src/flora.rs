//! Locally generated original-art scenery; no proprietary assets embedded.
use crate::{
    digest, ensure,
    files::{self, Change},
    Result,
};
use std::{collections::BTreeMap, fs, path::Path};
pub type Hashes = BTreeMap<String, String>;
const BACKUP: &str = "isles-original-backup/flora";
fn u32_at(b: &[u8], p: usize) -> Result<usize> {
    Ok(u32::from_le_bytes(b.get(p..p + 4).ok_or("Truncated model")?.try_into()?) as usize)
}
fn put(b: &mut [u8], p: usize, n: usize) {
    b[p..p + 4].copy_from_slice(&(n as u32).to_le_bytes());
}
fn model(b: &[u8]) -> Result<(String, [[f64; 2]; 3])> {
    ensure(b.len() >= 120 && &b[..4] == b"MDL7", "Not an MDL7 model")?;
    ensure(
        u32_at(b, 4)? == 0 && u32_at(b, 8)? == 0 && u32_at(b, 12)? == 1,
        "Not a static single-group model",
    )?;
    for (i, n) in [36u16, 28, 16, 68, 8, 26, 26, 26, 68, 24]
        .iter()
        .enumerate()
    {
        ensure(
            b[28 + 2 * i..30 + 2 * i] == n.to_le_bytes(),
            "Unknown MDL7 record size",
        )?;
    }
    ensure(
        u32_at(b, 72)? == 1 && u32_at(b, 88)? == 0 && b[92] == 7,
        "Unsupported model skin/animation",
    )?;
    let len = u32_at(b, 96)?;
    let skin = b.get(120..120 + len).ok_or("Truncated skin")?;
    ensure(skin.last() == Some(&0), "Unterminated texture")?;
    let texture = std::str::from_utf8(&skin[..skin.len() - 1])?.to_string();
    ensure(texture.is_ascii(), "Non-ASCII texture")?;
    let start = 120 + len + u32_at(b, 76)? * 8 + u32_at(b, 80)? * 26;
    let count = u32_at(b, 84)?;
    ensure(
        count > 0 && start + count * 26 == b.len(),
        "Unexpected model data",
    )?;
    let mut bounds = [[f64::INFINITY, f64::NEG_INFINITY]; 3];
    for i in 0..count {
        for (axis, range) in bounds.iter_mut().enumerate() {
            let at = start + i * 26 + axis * 4;
            let v = f32::from_le_bytes(b[at..at + 4].try_into()?) as f64;
            ensure(v.is_finite(), "Non-finite model vertex")?;
            range[0] = range[0].min(v);
            range[1] = range[1].max(v);
        }
    }
    Ok((texture, bounds))
}
fn variant(b: &[u8], skin: &str) -> Result<Vec<u8>> {
    let mut v = b[..120].to_vec();
    v.extend(skin.as_bytes());
    v.push(0);
    v.extend(&b[120 + u32_at(b, 96)?..]);
    let len = v.len();
    put(&mut v, 96, skin.len() + 1);
    put(&mut v, 16, len);
    put(&mut v, 52, len - 48);
    Ok(v)
}
fn star(b: &[u8], skin: &str) -> Result<Vec<u8>> {
    let (_, bounds) = model(b)?;
    let [[xmin, xmax], [ymin, ymax], [zmin, zmax]] = bounds;
    let (cx, cy, hx, hy) = (
        (xmin + xmax) / 2.,
        (ymin + ymax) / 2.,
        (xmax - xmin) / 2.,
        (ymax - ymin) / 2.,
    );
    ensure(hx > 0. && hy > 0. && zmax > zmin, "Not upright scenery")?;
    let mut vertices = Vec::new();
    let mut uv = Vec::new();
    let mut tris = Vec::new();
    for plane in 0..4 {
        let angle = plane as f64 * std::f64::consts::PI / 4.;
        let (dy, dx) = angle.sin_cos();
        let r = hy
            .min(hx / dx.abs().max(1e-12))
            .min(hy / dy.abs().max(1e-12));
        let corners = [
            [cx - dx * r, cy - dy * r, zmin],
            [cx + dx * r, cy + dy * r, zmin],
            [cx + dx * r, cy + dy * r, zmax],
            [cx - dx * r, cy - dy * r, zmax],
        ];
        for front in [true, false] {
            let k = (vertices.len() / 26) as u16;
            let t = (uv.len() / 8) as u16;
            let normal = if front { [dy, -dx, 0.] } else { [-dy, dx, 0.] };
            for c in corners {
                vertex(&mut vertices, c, normal);
            }
            for pair in [[0f32, 1.], [1., 1.], [1., 0.], [0., 0.]] {
                for f in pair {
                    uv.extend(f.to_le_bytes());
                }
            }
            for [a, mut b, mut c] in [[0, 1, 2], [0, 2, 3]] {
                if !front {
                    std::mem::swap(&mut b, &mut c);
                }
                for n in [k + a, k + b, k + c, t + a, t + b, t + c] {
                    tris.extend(n.to_le_bytes());
                }
                tris.extend(0i32.to_le_bytes());
                tris.extend([0; 6]);
                tris.extend((-1i32).to_le_bytes());
            }
        }
    }
    for x in bounds[0] {
        for y in bounds[1] {
            for z in bounds[2] {
                vertex(&mut vertices, [x, y, z], [0., 0., 1.]);
            }
        }
    }
    let mut data = b[..120].to_vec();
    data[48..92].fill(0);
    data[48] = 1;
    data[56..60].copy_from_slice(b"star");
    for (at, n) in [(72, 1), (76, 32), (80, 16), (84, 40), (96, skin.len() + 1)] {
        put(&mut data, at, n);
    }
    data.extend(skin.as_bytes());
    data.push(0);
    data.extend(uv);
    data.extend(tris);
    data.extend(vertices);
    let len = data.len();
    put(&mut data, 16, len);
    put(&mut data, 52, len - 48);
    Ok(data)
}
fn vertex(out: &mut Vec<u8>, pos: [f64; 3], normal: [f64; 3]) {
    for n in pos {
        out.extend((n as f32).to_le_bytes());
    }
    out.extend(65535u16.to_le_bytes());
    for n in normal {
        out.extend((n as f32).to_le_bytes());
    }
}
fn names() -> Vec<(String, Option<(&'static str, &'static str)>)> {
    let mut result = Vec::new();
    for (prefix, count) in [("tree", 7), ("rock", 8), ("bush", 3), ("cactus", 3)] {
        for i in 1..=count {
            result.push((format!("{prefix}_{i:03}.mdl"), None));
        }
    }
    for i in 1..=3 {
        result.push((format!("atol_tree_{i}.mdl"), None));
    }
    for n in [
        "atol_bush_1.mdl",
        "jungle_tree_001.mdl",
        "grass_001.mdl",
        "corn_001.mdl",
    ] {
        result.push((n.into(), None));
    }
    for (name, source, texture) in [
        ("grass_002.mdl", "grass_001.mdl", "grass_002.dds"),
        ("grass_003.mdl", "grass_001.mdl", "grass_003.png"),
        ("desert_tree_001.mdl", "tree_001.mdl", "Desert_tree_001.png"),
        ("tree$002.mdl", "tree_001.mdl", "tree_002.png"),
        ("tree$003.mdl", "tree_001.mdl", "tree_003.png"),
        ("grass$002.mdl", "grass_001.mdl", "grass_002.dds"),
        ("grass$003.mdl", "grass_001.mdl", "grass_003.png"),
        ("desert_tree$001.mdl", "tree_001.mdl", "Desert_tree_001.png"),
    ] {
        result.push((name.into(), Some((source, texture))));
    }
    result.sort_by(|a, b| a.0.cmp(&b.0));
    result
}
fn valid_name(name: &str) -> Result<()> {
    ensure(
        name.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_$@.".contains(&c))
            && name.to_ascii_lowercase().ends_with(".mdl"),
        "Invalid scenery metadata path",
    )
}
pub fn verify(root: &Path, hashes: &Hashes) -> Result<()> {
    for (name, hash) in hashes {
        valid_name(name)?;
        files::no_symlinks(root, name)?;
        ensure(
            digest(&fs::read(root.join(name))?) == *hash,
            &format!("Installed scenery changed: {name}"),
        )?;
    }
    Ok(())
}
pub fn prepare(root: &Path, hashes: &Hashes, restore: bool) -> Result<(Vec<Change>, Hashes)> {
    verify(root, hashes)?;
    files::no_symlinks(root, BACKUP)?;
    let saved_path = root.join(BACKUP).join("originals.json");
    let saved: Option<BTreeMap<String, Option<String>>> = files::optional(&saved_path)?
        .as_deref()
        .map(serde_json::from_slice)
        .transpose()?;
    let mut originals = BTreeMap::new();
    if let Some(saved) = &saved {
        for (name, hash) in saved {
            valid_name(name)?;
            files::no_symlinks(root, &format!("{BACKUP}/{name}"))?;
            let data = if let Some(hash) = hash {
                let data = fs::read(root.join(BACKUP).join(name))?;
                ensure(digest(&data) == *hash, "Changed scenery backup")?;
                Some(data)
            } else {
                None
            };
            originals.insert(name.clone(), data);
        }
    }
    let mut changes = Vec::new();
    if restore {
        for name in hashes.keys() {
            changes.push(Change {
                path: root.join(name),
                before: files::optional(&root.join(name))?,
                after: originals.get(name).ok_or("Missing scenery backup")?.clone(),
            });
        }
        return Ok((changes, Hashes::new()));
    }
    let mut files = BTreeMap::new();
    for entry in fs::read_dir(root)? {
        let p = entry?.path();
        if p.is_file() {
            let n = p
                .file_name()
                .ok_or("Missing filename")?
                .to_string_lossy()
                .into_owned();
            files.insert(n.to_ascii_lowercase(), n);
        }
    }
    let mut generated = BTreeMap::new();
    for (name, v) in names() {
        let source = v.map_or(name.as_str(), |v| v.0);
        let source = files
            .get(source)
            .ok_or(format!("Missing scenery model: {source}"))?;
        files::no_symlinks(root, source)?;
        let template = match originals.get(source) {
            Some(Some(b)) => b.clone(),
            _ => fs::read(root.join(source))?,
        };
        let (texture, _) = model(&template)?;
        let texture = v.map_or(texture.as_str(), |v| v.1).to_ascii_lowercase();
        let texture = files.get(&texture).ok_or("Missing scenery texture")?;
        let actual = files.get(&name).unwrap_or(&name).clone();
        let original = if v.is_some() {
            variant(&template, texture)?
        } else {
            template.clone()
        };
        generated.insert(
            format!("{}@.mdl", &actual[..actual.len() - 4]),
            star(&template, texture)?,
        );
        generated.insert(actual, original);
    }
    let mut hashes = Hashes::new();
    let mut original_hashes = BTreeMap::new();
    for (name, data) in generated {
        files::no_symlinks(root, &name)?;
        let before = files::optional(&root.join(&name))?;
        if saved.is_none() {
            ensure(
                (!name.contains('@') && !name.contains('$')) || before.is_none(),
                "Unmanaged star model",
            )?;
            original_hashes.insert(name.clone(), before.as_deref().map(digest));
            if before.is_some() {
                changes.push(Change {
                    path: root.join(BACKUP).join(&name),
                    before: None,
                    after: before.clone(),
                });
            }
        }
        hashes.insert(name.clone(), digest(&data));
        changes.push(Change {
            path: root.join(name),
            before,
            after: Some(data),
        });
    }
    if saved.is_none() {
        let mut json = serde_json::to_vec_pretty(&original_hashes)?;
        json.push(b'\n');
        changes.push(Change {
            path: saved_path,
            before: None,
            after: Some(json),
        });
    }
    Ok((changes, hashes))
}
