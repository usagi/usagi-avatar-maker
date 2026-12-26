//! The Unity importer and the in-browser fur comparison share the same mesh writer.
//! Version 6 carries the wool fraction for long coats in either stance.
//! Blend lighting normals across the folded axilla and share its connected patch with the coat bake.
//! Version 5 adds optional prop measurements after each version 4 clip.
//! Partial ears append flex joints without renumbering the original rig.
//! Writing a rabbit as a .unitypackage.
//!
//! The importer builds prefabs from baked textures and rig data. Only opted-in
//! packages carry the extra shader, editor code and per-rig selection marker.
use crate::{bake, export::{ExportModel, Textures}};
use glam::Vec3;

const IMPORTER: &str = include_str!("unity/LagomorphRigImporter.cs");
const VRCHAT_BUILDER: &str = include_str!("unity/UAMVRChatBuilder.cs");
/// The script is shared by every rabbit in a project, so its identity is fixed.
const IMPORTER_GUID: &str = "5a9e1d4c7b3f4e02a6c8d1f0b2e47391";
const VRCHAT_BUILDER_GUID: &str = "5a9e1d4c7b3f4e02a6c8d1f0b2e47394";
const EDITOR_FOLDER_GUID: &str = "5a9e1d4c7b3f4e02a6c8d1f0b2e47392";
const ROOT_FOLDER_GUID: &str = "5a9e1d4c7b3f4e02a6c8d1f0b2e47393";

/// Metres per model unit of a rabbit of scale 1. An estimate from the skull
/// length of the mountain hare (0.47 units for about 94 mm); not yet checked
/// against body measurements.
pub const METRES_PER_UNIT: f32 = 0.2;

/// Names of the 37 bones in the order of `Skeleton::new`.
pub fn bone_names() -> Vec<String> {
    let mut names: Vec<String> = ["Hips", "Chest", "Neck", "Head", "Ear.L", "Ear.R"].map(String::from).to_vec();
    for side in ["L", "R"] {
        for bone in ["Thigh", "Shin", "Foot", "UpperArm", "Forearm", "Hand"] { names.push(format!("{bone}.{side}")); }
    }
    names.push("Tail".into());
    for side in ["L", "R"] {
        for limb in ["HindToe", "ForeToe"] {
            for digit in 2..=5 { names.push(format!("{limb}{digit}.{side}")); }
        }
        names.push(format!("ForeToe1.{side}"));
    }
    names
}

// In the seated pose the inner arm faces the breast. When lifted, the
// two rest normals rotate apart much faster than the intervening skin.
fn shoulder_normals(body: &crate::export::Part) -> Vec<Vec3> {
    let crate::export::ShoulderPatch { root, links, moving } = crate::export::shoulder_patch(body);
    let original: Vec<_> = body.vertices.iter().map(|v| Vec3::from_array(v.n)).collect();
    let mut normals = original.clone();
    let mut next = normals.clone();
    // A half step per pass spreads the normal over approximately
    // five to six edge lengths across the sliding patch.
    for _ in 0..64 {
        for &(i, _) in &moving {
            let mean = links[i].iter().map(|&j| normals[j]).sum::<Vec3>() / links[i].len() as f32;
            next[i] = (normals[i] + mean).normalize_or(original[i]);
        }
        std::mem::swap(&mut normals, &mut next);
    }
    for (i, t) in moving {
        // Keep at least half the outward component even on a pinched fold.
        let along = original[i].dot(normals[i]);
        let across = normals[i] - along * original[i];
        let safe = original[i] * along.max(across.length() / 3f32.sqrt()) + across;
        normals[i] = original[i].lerp(safe.normalize_or(original[i]), t).normalize_or(original[i]);
    }
    root.iter().map(|&i| normals[i]).collect()
}

// Only the bind weights are unnecessary for the static inspection surface.
fn write_mesh(out: &mut Vec<u8>, model: &ExportModel, skin: bool) {
    let point = |out: &mut Vec<u8>, p: [f32; 3]| for c in p { out.extend(c.to_le_bytes()); };
    let count: usize = model.parts.iter().map(|p| p.vertices.len()).sum();
    out.extend((count as u32).to_le_bytes());
    let vertices = || model.parts.iter().flat_map(|p| p.vertices.iter().enumerate().map(move |(i, v)| (p, i, v)));
    for (_, _, v) in vertices() { point(out, v.p); }
    let shoulder = model.parts.iter().find(|p| model.stance.is_none() && p.name == "body")
        .map(shoulder_normals);
    let normal = |p: &crate::export::Part, i: usize| match &shoulder {
        Some(n) if p.name == "body" => n[i],
        _ => Vec3::from_array(p.vertices[i].n),
    };
    for (p, i, _) in vertices() { point(out, normal(p, i).to_array()); }
    for (p, i, _) in vertices() {
        // The direction of +u on the surface: what the baked lay of the hair is measured against.
        let (u, n) = (model.atlases[p.atlas].frames[p.chart[i] as usize][0], normal(p, i));
        point(out, (u - n * n.dot(u)).normalize_or(Vec3::X).to_array());
    }
    for (p, i, _) in vertices() {
        // Unity's v runs up from the bottom of the image.
        let size = model.atlases[p.atlas].size as f32;
        out.extend((p.uv[i][0] / size).to_le_bytes());
        out.extend((1. - p.uv[i][1] / size).to_le_bytes());
    }
    if skin {
        for (p, i, _) in vertices() {
            // Four bones and their weights. The Humanoid rig numbers its bones in its own order.
            let index = |bone: u16| model.stance.as_ref().map_or(bone as f32, |s| s.index[bone as usize] as f32);
            for (bone, _) in p.skin[i] { out.extend(index(bone).to_le_bytes()); }
            for (_, w) in p.skin[i] { out.extend(w.to_le_bytes()); }
        }

    }
    out.extend((model.atlases.len() as u32).to_le_bytes());
    for atlas in 0..model.atlases.len() {
        let mut base = 0u32;
        let mut indices = Vec::new();
        for p in &model.parts {
            if p.atlas == atlas { indices.extend(p.indices.iter().map(|i| i + base)); }
            base += p.vertices.len() as u32;
        }
        out.extend((indices.len() as u32).to_le_bytes());
        for i in indices { out.extend(i.to_le_bytes()); }
    }
}

pub(crate) fn coat_preview(model: &ExportModel, textures: &Textures) -> Vec<u8> {
    let mut out = Vec::new();
    // Stay in model units. Only the noise repeat is specified per metre.
    let atlas = &model.atlases[0];
    let edge = atlas.size as f32 / atlas.texels_per_unit * METRES_PER_UNIT * model.scale;
    for value in [textures.longest, model.wool_fraction(), edge] {
        out.extend(value.to_le_bytes());
    }
    write_mesh(&mut out, model, false);
    for map in [&textures.coat, &textures.length, &textures.lay, &textures.parts] {
        out.extend(map.size.to_le_bytes());
        out.extend_from_slice(&map.rgba);
    }
    out
}

/// The rabbit as one mesh with a sub-mesh per material, for the importer script.
pub fn rig(model: &ExportModel, textures: &Textures, name: &str) -> Vec<u8> {
    let mut out = Vec::new();
    let text = |out: &mut Vec<u8>, s: &str| { out.push(s.len() as u8); out.extend(s.as_bytes()); };
    let point = |out: &mut Vec<u8>, p: [f32; 3]| for c in p { out.extend(c.to_le_bytes()); };
    out.extend(b"USAGIRIG");
    let wool = model.wool_fraction();
    let version = if wool > 0. { 6u32 } else if model.stance.is_some() { 3 } else { 5 };
    out.extend(version.to_le_bytes());
    text(&mut out, &name.chars().take(60).collect::<String>());
    out.extend((METRES_PER_UNIT * model.scale).to_le_bytes());
    out.extend(textures.longest.to_le_bytes());
    // Edge of the coat atlas on the skin, for the density of the fur noise.
    out.extend((model.atlases[0].size as f32 / model.atlases[0].texels_per_unit).to_le_bytes());
    if version == 6 { out.extend(wool.to_le_bytes()); }

    // Bones, then for a Humanoid rig which bone plays which of Unity's human bones.
    let mut names = bone_names();
    names.extend(crate::pinna_motion::NAMES.map(String::from));
    match &model.stance {
        Some(stance) => {
            out.extend((stance.bones.len() as u32).to_le_bytes());
            for (name, parent, base, tip) in &stance.bones {
                text(&mut out, name);
                out.extend(parent.to_le_bytes());
                point(&mut out, base.to_array());
                point(&mut out, tip.to_array());
            }
            out.extend((stance.human.len() as u32).to_le_bytes());
            for (human, bone) in &stance.human { text(&mut out, human); text(&mut out, bone); }
            // The rabbit was generated crouching on four feet and stood up for the T-pose. How each
            // bone turns to go back is kept, so that the importer can make the rabbit's own sitting
            // pose as a Humanoid clip: Unity reads the turned bones as its muscles there.
            let back = stance.back();
            out.extend((back.len() as u32).to_le_bytes());
            for q in back { for c in q.to_array() { out.extend(c.to_le_bytes()); } }
        }
        None => {
            out.extend((model.bones.len() as u32).to_le_bytes());
            for (i, &(parent, base, tip)) in model.bones.iter().enumerate() {
                text(&mut out, names.get(i).map_or("Bone", String::as_str));
                out.extend((if parent == i { -1 } else { parent as i32 }).to_le_bytes());
                point(&mut out, base.to_array());
                point(&mut out, tip.to_array());
            }
            out.extend(0u32.to_le_bytes());
            out.extend(0u32.to_le_bytes());
        }
    }

    write_mesh(&mut out, model, true);

    let mut shapes: Vec<&str> = Vec::new();
    for p in &model.parts {
        for s in &p.shapes { if !shapes.contains(&s.0) { shapes.push(s.0); } }
    }
    out.extend((shapes.len() as u32).to_le_bytes());
    for shape in shapes {
        text(&mut out, shape);
        for p in &model.parts {
            match p.shapes.iter().find(|s| s.0 == shape) {
                Some(s) => for d in &s.1 { point(&mut out, *d); },
                None => out.extend(std::iter::repeat(0u8).take(12 * p.vertices.len())),
            }
        }
    }
    if model.stance.is_none() { crate::gestures::write_clips(model, &mut out); }
    out
}

/// 32 hex digits from a seed and a role: the same rabbit exported again
/// replaces its own assets, another rabbit never collides with it.
pub fn guid(seed: &str, role: &str) -> String {
    let hash = |offset: u64| {
        let mut h = offset;
        for b in seed.bytes().chain([0]).chain(role.bytes()) { h = (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3); }
        // Spread the last bytes over the whole word.
        h ^= h >> 32;
        h = h.wrapping_mul(0xd6e8_feb8_6659_fd93);
        h ^ (h >> 32)
    };
    format!("{:016x}{:016x}", hash(0xcbf2_9ce4_8422_2325), hash(0x8422_2325_cbf2_9ce4))
}

pub struct Rabbit<'a> {
    /// Shown as the prefab's name; also names the folder.
    pub name: &'a str,
    /// Identifies this rabbit and rig: seeds the asset GUIDs and the folder suffix.
    pub identity: &'a str,
    /// Share code of the avatar data, and the terms of use, as plain text.
    pub code: &'a str,
    pub terms: &'a str,
}

/// Single rig for native callers. The browser can also include a seated
/// companion, with a separate skin, atlas and independent asset GUIDs.
pub fn unitypackage(model: &ExportModel, textures: &Textures, rabbit: &Rabbit) -> Vec<u8> {
    bundle(model, textures, rabbit, None, false)
}

pub(crate) fn bundle(model: &ExportModel, textures: &Textures, rabbit: &Rabbit,
                     companion: Option<(&ExportModel, &Textures)>, fleece: bool) -> Vec<u8> {
    let safe: String = rabbit.name.chars().filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '-' || *c == '_').take(40).collect();
    let safe = if safe.trim().is_empty() { "Rabbit".to_string() } else { safe.trim().to_string() };
    let folder = format!("Assets/Lagomorphs/{safe}-{}", &guid(rabbit.identity, "folder")[..8]);
    let mut tar = Vec::new();
    let mut add = |guid: &str, path: &str, data: Option<&[u8]>| {
        let meta = format!("fileFormatVersion: 2\nguid: {guid}\n{}", if data.is_none() { "folderAsset: yes\n" } else { "" });
        if let Some(data) = data { entry(&mut tar, &format!("{guid}/asset"), data); }
        entry(&mut tar, &format!("{guid}/asset.meta"), meta.as_bytes());
        entry(&mut tar, &format!("{guid}/pathname"), path.as_bytes());
    };
    add(ROOT_FOLDER_GUID, "Assets/Lagomorphs", None);
    add(EDITOR_FOLDER_GUID, "Assets/Lagomorphs/Editor", None);
    add(IMPORTER_GUID, "Assets/Lagomorphs/Editor/LagomorphRigImporter.cs", Some(IMPORTER.as_bytes()));
    if model.stance.is_some() {
        add(VRCHAT_BUILDER_GUID, "Assets/Lagomorphs/Editor/UAMVRChatBuilder.cs", Some(VRCHAT_BUILDER.as_bytes()));
    }
    if fleece {
        add("3b09ca2c6baa4cb4797a56de783ae993", "Assets/UAMFleece.shader", Some(include_bytes!("unity/UAMFleece.shader")));
        add("7c1e4b5d92a84f36b0d3e8a6f2719c54", "Assets/UAMLightVolumes.cginc", Some(include_bytes!("unity/UAMLightVolumes.cginc")));
        add("028c61c9e47c46dc92736c57de54cfec", "Assets/Lagomorphs/Editor/UAMCoatBuilder.cs", Some(include_bytes!("unity/UAMCoatBuilder.cs")));
    }
    add(&guid(rabbit.identity, "folder"), &folder, None);
    let readme = format!("{}\n\nUsagi Avatar Maker\n\nIncluded Unity editor scripts and UAM Fleece shader (when present): MIT License, Copyright (c) 2026 usagi / USAGI.NETWORK. See each source file for the full notice. The avatar is covered by the separate terms below.\nInstall lilToon separately before importing: https://github.com/lilxyzw/lilToon\n\nUnity: RabbitRig/Rabbit.prefab plays the Rabbit clips. For the fitted bowl and cushion, use RabbitRig/Studio.prefab with Studio Chin Rub and Studio Mount.\n\nAvatar data (open this in the maker to meet the same rabbit):\n{}\n\n{}\n", rabbit.name, rabbit.code, rabbit.terms);
    let readme = if model.stance.is_some() {
        format!("{readme}\nHumanoidRig/Rabbit.prefab: in Play mode, toggle Sit in Animator Parameters to sit or stand. Keep Foot IK off for these clips. For other Humanoid motions replace the Animator Controller.\nHumanoidRig/VRChat.prefab: created automatically when VRChat Avatars SDK 3 is installed.\n")
    } else { readme };
    let readme = if fleece { format!("{readme}\nUAM Fleece (Built-in): included for long coats in RabbitRig and HumanoidRig (within VRChat PC Good budget).\nUAMLightVolumes.cginc: VRC Light Volumes, MIT License, Copyright (c) 2025 RED_SIM. See the file for the full notice.\n") } else { readme };
    add(&guid(rabbit.identity, "avatar"), &format!("{folder}/UsagiAvatar.txt"), Some(readme.as_bytes()));
    let mut add_rig = |model: &ExportModel, textures: &Textures, identity: &str| {
        let rig_folder = format!("{folder}/{}", if model.stance.is_some() { "HumanoidRig" } else { "RabbitRig" });
        add(&guid(identity, "rig folder"), &rig_folder, None);
        if model.stance.is_some() {
            // Only a re-export requests a posture controller for a pre-existing rig.
            // Raise when the standing rig or its VRChat settings change, so that a rabbit exported again is built again.
            add(&guid(identity, "seat"), &format!("{rig_folder}/UAMSeat.txt"), Some(b"9"));
        }
        if fleece {
            // Increment when the generated ribbon mesh changes without a rig format change.
            add(&guid(identity, "fleece"), &format!("{rig_folder}/UAMFleece.txt"), Some(b"3"));
        }
        add(&guid(identity, "rig"), &format!("{rig_folder}/Rabbit.usagirig.bytes"), Some(&rig(model, textures, rabbit.name)));
        for (file, image) in [("Coat.png", &textures.coat), ("FurLength.png", &textures.length), ("FurLay.png", &textures.lay), ("Parts.png", &textures.parts)] {
            add(&guid(identity, file), &format!("{rig_folder}/{file}"), Some(&bake::png(image)));
        }
    };
    add_rig(model, textures, rabbit.identity);
    if let Some((seated, coat)) = companion {
        add_rig(seated, coat, &guid(rabbit.identity, "gesture rig"));
    }
    tar.extend([0u8; 1024]);
    gzip(&tar)
}

fn entry(tar: &mut Vec<u8>, name: &str, data: &[u8]) {
    let mut header = [0u8; 512];
    header[..name.len()].copy_from_slice(name.as_bytes());
    header[100..108].copy_from_slice(b"0000644\0");
    header[108..116].copy_from_slice(b"0000000\0");
    header[116..124].copy_from_slice(b"0000000\0");
    header[124..136].copy_from_slice(format!("{:011o}\0", data.len()).as_bytes());
    // Unity can skip changed scripts when the extracted file keeps the same
    // modification time. Advance this UTC revision when bundled assets change.
    const ASSET_REVISION: u64 = 1_798_290_000; // 2026-12-26 22:00 JST
    header[136..148].copy_from_slice(format!("{ASSET_REVISION:011o}\0").as_bytes());
    header[148..156].copy_from_slice(b"        ");
    header[156] = b'0';
    header[257..263].copy_from_slice(b"ustar\0");
    header[263..265].copy_from_slice(b"00");
    let sum: u32 = header.iter().map(|&b| b as u32).sum();
    header[148..156].copy_from_slice(format!("{sum:06o}\0 ").as_bytes());
    tar.extend(header);
    tar.extend(data);
    tar.extend(std::iter::repeat(0u8).take((512 - data.len() % 512) % 512));
}

/// A gzip file with the data stored uncompressed. The browser compresses the
/// download itself; this keeps the native path free of a compressor.
fn gzip(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 0xff];
    let mut blocks = data.chunks(65535).peekable();
    while let Some(block) = blocks.next() {
        out.push(blocks.peek().is_none() as u8);
        out.extend((block.len() as u16).to_le_bytes());
        out.extend((!(block.len() as u16)).to_le_bytes());
        out.extend(block);
    }
    out.extend(bake::crc(data).to_le_bytes());
    out.extend((data.len() as u32).to_le_bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shoulder_lighting_is_local_and_continuous_across_charts() {
        let n = crate::species::all().len();
        let mut rows = vec![0; 3 * n];
        rows[8] = 60;
        rows[5] = 40;
        rows[n + 1] = 60;
        rows[n + 7] = 40;
        rows[2 * n + 1] = 100;
        let m = crate::species::design(&rows).unwrap();
        let model = ExportModel::build(&m, crate::EXPORT_TRIANGLES);
        let body = model.parts.iter().find(|p| p.name == "body").unwrap();
        let mut seen = std::collections::HashMap::new();
        let mut changed = 0;
        let mut seams = 0;
        for ((v, weights), normal) in body.vertices.iter().zip(&body.skin).zip(shoulder_normals(body)) {
            let original = Vec3::from_array(v.n);
            if normal != original {
                assert!(weights.iter().any(|&(b, w)| b == 1 && w > 0.));
                assert!(weights.iter().any(|&(b, w)| matches!(b, 9 | 10 | 15 | 16) && w > 0.));
                assert!(normal.is_normalized() && normal.dot(original) > 0.);
                changed += 1;
            }
            if let Some(other) = seen.insert(v.p.map(f32::to_bits), normal) {
                assert_eq!(other, normal);
                seams += 1;
            }
        }
        assert!(changed > 100 && seams > 0);
    }

    #[test]
    fn guids_are_stable_and_distinct() {
        let a = guid("rabbit one", "rig");
        assert_eq!(a, guid("rabbit one", "rig"));
        assert_eq!(a.len(), 32);
        assert!(a.bytes().all(|b| b.is_ascii_hexdigit()));
        let all = [a, guid("rabbit one", "Coat.png"), guid("rabbit two", "rig"), guid("rabbit on", "erig")];
        for i in 0..all.len() { for j in 0..i { assert_ne!(all[i], all[j]); } }
    }

    #[test]
    fn bones_have_37_unique_names() {
        let names = bone_names();
        assert_eq!(names.len(), 37);
        assert_eq!(names[18], "Tail");
        assert_eq!((names[19].as_str(), names[28].as_str()), ("HindToe2.L", "HindToe2.R"));
        let mut sorted = names.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), 37);
    }

    #[test]
    fn tar_entries_are_padded_and_checksummed() {
        let mut tar = Vec::new();
        entry(&mut tar, "abc/pathname", b"Assets/x");
        assert_eq!(tar.len(), 1024);
        assert_eq!(&tar[124..135], b"00000000010");
        assert_ne!(&tar[136..147], b"00000000000");
        let mut header = tar[..512].to_vec();
        let stored = u32::from_str_radix(std::str::from_utf8(&header[148..154]).unwrap(), 8).unwrap();
        header[148..156].copy_from_slice(b"        ");
        assert_eq!(stored, header.iter().map(|&b| b as u32).sum::<u32>());
        let packed = gzip(&tar);
        assert_eq!(packed.len(), 10 + 5 + 1024 + 8);
        assert_eq!(&packed[packed.len() - 4..], &1024u32.to_le_bytes());
    }
}
