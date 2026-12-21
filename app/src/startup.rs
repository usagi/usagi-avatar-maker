//! Indexed access lets the live renderer expand only changed spans.
//! The renderer compares indexed records byte for byte before inheriting a GPU range.
//! Index by position, comparing full vertex bytes to preserve split seams.
//! Saved designs and the first visit share the exact same builder and snapshot format.
//! A lossless indexed snapshot of the initial seated skin, before guard hairs.
//! Built offline by the very same WebAssembly module as the interactive view.
//! Header, unique vertex records and indices are little endian. No GPU state,
//! user recipes or mutable animation data belong in this asset.
use super::{export::CoatFrame, model::Vertex};

pub(super) struct Skin {
    pub gestures: super::gestures::Fit,
    pub mesh: Vec<Vertex>,
    pub skin_count: usize,
    pub pinna_start: usize,
    pub coat_frame: CoatFrame,
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn bake_initial_skin() -> Vec<u8> {
    use super::*;
    let m = species::mix(&species::only("mountain").unwrap()).unwrap();
    bake(m)
}

pub(super) fn design(row: &[u32]) -> Option<super::ExportState> {
    let (weights, controls) = row.split_at(row.len().checked_sub(6)?);
    let &[ear_percent, rounded, eye, muzzle, cheek, dewlap_percent] = controls else {
        return None;
    };
    Some(super::ExportState {
        weights: weights.to_vec(),
        ear_percent,
        rounded: rounded != 0,
        face: [
            eye.clamp(70, 130),
            muzzle.clamp(85, 115),
            cheek.clamp(85, 115),
        ],
        dewlap_percent: dewlap_percent.min(100),
        coat: Default::default(),
    })
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn bake_design(row: &[u32]) -> Option<Vec<u8>> {
    Some(bake(design(row)?.morph()?))
}

#[cfg(target_arch = "wasm32")]
fn bake(m: super::model::Morphology) -> Vec<u8> {
    use super::*;
    let rig = skeleton::Skeleton::new(&m);
    let to = rig.crouch(&m, m.crouch);
    let (mut mesh, skin_count, pinna_start, carried) =
        model::generate_posed(&m, &rig, Some(&to), false);
    let frame = export::coat_frame(&mesh, &rig);
    let mut posed = rig.settled(&to);
    let settled = Settled {
        to: &to,
        carried: &carried,
        pinna_start,
        rig: &posed,
    };
    prepare_skin(
        &mut mesh,
        skin_count,
        &rig,
        &m,
        false,
        pinna_start,
        Some(&settled),
    );
    posed.fit_stretch_sole(&mesh[..skin_count]);
    let fit = gestures::Fit::new(&posed, &m, &mesh[..skin_count], pinna_start);
    let bytes = encode(&mesh, skin_count, pinna_start, frame, fit);
    let restored = decode(&bytes).expect("invalid baked skin");
    assert_eq!(
        bytemuck::cast_slice::<_, u8>(&mesh),
        bytemuck::cast_slice::<_, u8>(&restored.mesh)
    );
    bytes
}

pub(super) fn encode(
    mesh: &[Vertex],
    skin_count: usize,
    pinna_start: usize,
    frame: CoatFrame,
    fit: super::gestures::Fit,
) -> Vec<u8> {
    encode_with(mesh, skin_count, pinna_start, frame, fit, &mut Vec::new())
}

// Retain only corner IDs, never another full mesh. They are hints:
// a split seam must still pass the full byte check or enter the normal
// interner. Canonical first appearances and saved bytes stay identical.
#[cfg(target_arch = "wasm32")]
pub(super) fn encode_edit(
    mesh: &[Vertex],
    skin_count: usize,
    pinna_start: usize,
    frame: CoatFrame,
    fit: super::gestures::Fit,
) -> Vec<u8> {
    thread_local! {
        static IDS: std::cell::RefCell<Vec<u32>> = const { std::cell::RefCell::new(Vec::new()) };
    }
    IDS.with(|ids| encode_with(mesh, skin_count, pinna_start, frame, fit, &mut ids.borrow_mut()))
}

fn encode_with(
    mesh: &[Vertex],
    skin_count: usize,
    pinna_start: usize,
    frame: CoatFrame,
    fit: super::gestures::Fit,
    indices: &mut Vec<u32>,
) -> Vec<u8> {
    let mut bytes = b"UAM2".to_vec();
    bytes.extend_from_slice(bytemuck::cast_slice(&[
        skin_count as u32,
        pinna_start as u32,
        mesh.len() as u32,
    ]));
    bytes.extend_from_slice(bytemuck::cast_slice(&frame.toes));
    bytes.extend_from_slice(bytemuck::cast_slice(&frame.axis));
    bytes.extend_from_slice(bytemuck::bytes_of(&fit));
    // Typically six triangle corners share a vertex. Hash the position
    // once per corner, then compare against the packed records in place.
    let start = bytes.len();
    let stride = std::mem::size_of::<Vertex>();
    let buckets = (mesh.len() / 2).next_power_of_two();
    let mut heads = vec![u32::MAX; buckets];
    let mut links = Vec::with_capacity(mesh.len() / 4);
    let reuse = indices.len() == mesh.len();
    if !reuse { *indices = vec![0; mesh.len()]; }
    let mut remap = if reuse {
        let slots = indices.iter().copied().max().unwrap_or(0) as usize + 1;
        bytes.reserve(slots * stride + mesh.len() * 4);
        vec![u32::MAX; slots]
    } else { Vec::new() };
    for (v, index) in mesh.iter().zip(indices.iter_mut()) {
        let key = bytemuck::bytes_of(v);
        if reuse {
            let hint = remap[*index as usize];
            if hint != u32::MAX {
                let offset = start + hint as usize * stride;
                if &bytes[offset..offset + stride] == key {
                    *index = hint;
                    continue;
                }
            }
        }
        let [x, y, z] = v.p.map(f32::to_bits);
        let hash = (x ^ y.rotate_left(13) ^ z.rotate_left(24)).wrapping_mul(0x9e3779b9);
        let head = &mut heads[(hash ^ (hash >> 16)) as usize & (buckets - 1)];
        let mut id = *head;
        while id != u32::MAX {
            let offset = start + id as usize * stride;
            if &bytes[offset..offset + stride] == key { break; }
            id = links[id as usize];
        }
        if id == u32::MAX {
            id = links.len() as u32;
            links.push(*head);
            *head = id;
            bytes.extend_from_slice(key);
        }
        if reuse { remap[*index as usize] = id; }
        *index = id;
    }
    bytes.extend_from_slice(bytemuck::cast_slice(indices));
    bytes
}

#[derive(Clone, Copy)]
pub(super) struct Indexed<'a> {
    pub vertices: &'a [Vertex],
    pub ids: &'a [u32],
}
impl<'a> Indexed<'a> {
    pub fn at(self, i: usize) -> &'a Vertex { &self.vertices[self.ids[i] as usize] }
}
pub(super) fn indexed(bytes: &[u8]) -> Option<(Skin, Indexed<'_>)> {
    if bytes.get(..4)? != b"UAM2" {
        return None;
    }
    let [skin, pinna, count]: [u32; 3] = bytemuck::pod_read_unaligned(bytes.get(4..16)?);
    if pinna == 0
        || pinna > skin
        || skin > count
        || count > 1_500_000
        || [skin, pinna, count].iter().any(|n| n % 3 != 0)
    {
        return None;
    }
    let coat_frame = CoatFrame {
        toes: bytemuck::pod_read_unaligned(bytes.get(16..24)?),
        axis: bytemuck::pod_read_unaligned(bytes.get(24..40)?),
    };
    let start = bytes.len().checked_sub(4 * count as usize)?;
    let end = 40 + std::mem::size_of::<super::gestures::Fit>();
    let gestures = bytemuck::pod_read_unaligned(bytes.get(40..end)?);
    let vertices = bytes.get(end..start)?;
    let stride = std::mem::size_of::<Vertex>();
    if vertices.len() % stride != 0 {
        return None;
    }
    let vertices: &[Vertex] = bytemuck::try_cast_slice(vertices).ok()?;
    let ids: &[u32] = bytemuck::try_cast_slice(&bytes[start..]).ok()?;
    if ids.iter().any(|&i| i as usize >= vertices.len()) { return None; }
    Some((Skin { gestures, mesh: Vec::new(), skin_count: skin as usize,
                 pinna_start: pinna as usize, coat_frame }, Indexed { vertices, ids }))
}

pub(super) fn decode(bytes: &[u8]) -> Option<Skin> {
    let (mut skin, indexed) = indexed(bytes)?;
    skin.mesh = indexed.ids.iter().map(|&i| indexed.vertices[i as usize]).collect();
    Some(skin)
}

// Only use a snapshot already validated by decode. Comparing expanded
// corners preserves seams even when the new dictionary has different IDs.
// Merge short gaps: a queue operation per isolated triangle is too costly.
#[cfg(test)]
fn unchanged(bytes: &[u8], mesh: &[Vertex], body: usize) -> Vec<std::ops::Range<usize>> {
    matching_runs(bytes, body, |i| &mesh[i])
}

pub(super) fn matching_runs<'a>(bytes: &[u8], body: usize, vertex: impl Fn(usize) -> &'a Vertex) -> Vec<std::ops::Range<usize>> {
    const BLOCK: usize = 64;
    const MIN_RUN: usize = 1024;
    let mut runs = Vec::new();
    if bytes.is_empty() { return runs; }
    let count = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
    if count != body { return runs; }
    let start = 40 + std::mem::size_of::<super::gestures::Fit>();
    let ids = &bytes[bytes.len() - count * 4..];
    let stride = std::mem::size_of::<Vertex>();
    let mut begin = 0;
    for at in (0..body).step_by(BLOCK) {
        let end = (at + BLOCK).min(body);
        let same = (at..end).zip(ids[at * 4..].chunks_exact(4)).all(|(i, index)| {
            let v = vertex(i);
            let id = u32::from_le_bytes(index.try_into().unwrap()) as usize;
            let offset = start + id * stride;
            bytemuck::bytes_of(v) == &bytes[offset..offset + stride]
        });
        if !same {
            if at - begin >= MIN_RUN { runs.push(begin..at); }
            begin = end;
        }
    }
    if body - begin >= MIN_RUN { runs.push(begin..body); }
    runs
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn initial_shape_tracks_the_catalogue_and_part_rows() {
        use crate::species;
        let n = species::all().len();
        for i in 0..n {
            let mut row = vec![0; n];
            row[i] = 1;
            let expected = species::mix(&row).unwrap();
            row.extend([100, 0, 100, 100, 100, 0]);
            assert!(design(&row).unwrap().morph().unwrap() == expected);
            let mut parts = vec![0; 3 * n];
            parts[i] = 1;
            parts[n + (i + 1) % n] = 2;
            parts[2 * n + (i + 2) % n] = 3;
            let base = species::design(&parts).unwrap();
            parts.extend([108, 1, 95, 102, 104, 60]);
            let restored = design(&parts).unwrap().morph().unwrap();
            assert_eq!(restored.ear_width, base.ear_width * 1.08);
            assert_eq!(restored.ear_tip_round, 1.);
            assert_eq!(restored.eye_scale, base.eye_scale * 0.95);
            assert_eq!(restored.dewlap, 0.60);
        }
    }

    #[test]
    fn coincident_vertices_keep_distinct_coats() {
        use bytemuck::Zeroable;
        let a = Vertex::zeroed();
        let mut b = a;
        b.groom[0] = 0.125;
        let mesh = [a, b, a, b, b, a];
        let frame = CoatFrame { toes: [0.; 2], axis: [0.; 4] };
        let bytes = encode(&mesh, 6, 3, frame, super::super::gestures::Fit::zeroed());
        let skin = decode(&bytes).unwrap();
        assert_eq!(bytemuck::cast_slice::<_, u8>(&skin.mesh), bytemuck::cast_slice::<_, u8>(&mesh));
        assert_eq!(&bytes[bytes.len()-24..], bytemuck::cast_slice::<_, u8>(&[0u32,1,0,1,1,0]));
    }

    #[test]
    fn reuse_preserves_only_bit_identical_ranges() {
        use bytemuck::Zeroable;
        let mut mesh = vec![Vertex::zeroed(); 6144];
        for (i, v) in mesh.iter_mut().enumerate() { v.p[0] = (i % 127) as f32; }
        let frame = CoatFrame { toes: [0.; 2], axis: [0.; 4] };
        let bytes = encode(&mesh, 6144, 6000, frame, super::super::gestures::Fit::zeroed());
        assert_eq!(unchanged(&bytes, &mesh, mesh.len()), vec![0..6144]);
        assert!(unchanged(&bytes, &mesh, 6141).is_empty());
        mesh[0].groom[0] = -0.;
        mesh[3000].extra_skin[2] = 0.25;
        mesh[3040].n[0] = 1.;
        mesh[6143].twitch[1] = 0.02;
        let runs = unchanged(&bytes, &mesh, mesh.len());
        assert_eq!(runs, vec![64..2944, 3072..6080]);
        let old = decode(&bytes).unwrap();
        for r in runs {
            assert_eq!(bytemuck::cast_slice::<_, u8>(&mesh[r.clone()]),
                       bytemuck::cast_slice::<_, u8>(&old.mesh[r]));
        }
    }

    #[test]
    fn indexed_hints_survive_seam_splits_and_merges() {
        use bytemuck::Zeroable;
        let frame = CoatFrame { toes: [0.; 2], axis: [0.; 4] };
        let fit = super::super::gestures::Fit::zeroed();
        let mut ids = Vec::new();
        let mut mesh = vec![Vertex::zeroed(); 600];
        for split in [0, 17, 3, 0] {
            for (i,v) in mesh.iter_mut().enumerate() {
                v.tip = (i % (split+1)) as f32;
                v.p = [[0.,0.,0.],[0.02,0.,0.],[0.,0.02,0.]][i%3];
                v.n = [0.,0.,1.];
                v.groom = [0.,0.01,0.01];
            }
            let bytes = encode_with(&mesh, 600, 300, frame, fit, &mut ids);
            assert_eq!(bytes, encode(&mesh, 600, 300, frame, fit));
            let (_, body) = indexed(&bytes).unwrap();
            let hair = crate::coat::guard_samples(600, |i| body.at(i));
            assert!(!hair.is_empty());
            assert_eq!(bytemuck::cast_slice::<_,u8>(&hair), bytemuck::cast_slice::<_,u8>(&crate::coat::guard_hairs(&mesh)));
        }
    }

    #[test]
    fn snapshot_checks_ranges_before_upload() {
        let mut data = b"UAM2".to_vec();
        data.extend_from_slice(bytemuck::cast_slice(&[3u32, 3, 3]));
        data.resize(
            40 + std::mem::size_of::<super::super::gestures::Fit>()
                + std::mem::size_of::<Vertex>()
                + 12,
            0,
        );
        assert_eq!(decode(&data).unwrap().mesh.len(), 3);
        assert!(decode(&data[..data.len() - 1]).is_none());
        *data.last_mut().unwrap() = 1;
        assert!(decode(&data).is_none());
        data[4] = 2;
        assert!(decode(&data).is_none());
        assert!(decode(b"UAM1").is_none());
    }
}
