//! Retain local skull samples and weld indices as one bounded, pose-keyed edit buffer.
//! One bounded frame table follows the exact compact field across face edits only.
//! Compare the complete welded graph before reusing an edit checkpoint.
//! Ear edits keep the original fitted body and weights. Refit ear contact and gestures from scratch.
//! Cache only the undeformed field for identical bases, dewlap and seated transforms.
//! The generation worker keeps the full vertex records. Only the welded
//! positions, authored attachments and topology travel to the weight worker.
//! All Jacobi rounds use private memory; the final four influences return once.
use super::*;
use wasm_bindgen::prelude::wasm_bindgen;

#[wasm_bindgen]
pub struct SkinJob {
    morph: model::Morphology,
    rig: skeleton::Skeleton,
    to: Vec<Mat4>,
    posed: skeleton::Skeleton,
    mesh: Vec<model::Vertex>,
    skin_count: usize,
    pinna_start: usize,
    carried: Vec<u8>,
    frame: export::CoatFrame,
    map: BodyMap,
    surface: Vec<u32>,
    records: Vec<u32>,
    frame_key: Vec<u32>,
    patch: Vec<u32>,
    frames: Vec<u32>,
    reused_head: usize,
    reused_weld: bool,
    contact: Vec<u32>,
}

#[wasm_bindgen]
impl SkinJob {
    #[wasm_bindgen(constructor)]
    pub fn new(row: &[u32]) -> Result<SkinJob, JsValue> {
        Self::create(row, None, Vec::new(), None)
    }

    pub fn editing(row: &[u32], cached: &[u32]) -> Result<SkinJob, JsValue> {
        Self::create(row, Some(cached), Vec::new(), None)
    }

    pub fn take_surface(&mut self) -> Vec<u32> {
        std::mem::take(&mut self.surface)
    }

    pub fn resume(row: &[u32], cached: &[u32], frames: Vec<u32>, patch: &[u32]) -> Result<SkinJob, JsValue> {
        Self::create(row, Some(cached), frames, Some(patch))
    }

    pub fn take_patch(&mut self) -> Vec<u32> { std::mem::take(&mut self.patch) }
    pub fn reused_head(&self) -> usize { self.reused_head }
    pub fn reused_weld(&self) -> bool { self.reused_weld }
    pub fn groom_resumed(&mut self) -> Vec<u32> {
        let frames = std::mem::take(&mut self.frames);
        self.groom_cached(frames)
    }

    fn create(row: &[u32], cached: Option<&[u32]>, frames: Vec<u32>, prior: Option<&[u32]>) -> Result<SkinJob, JsValue> {
        let morph = startup::design(row)
            .and_then(|s| s.morph())
            .ok_or("Invalid design")?;
        let rig = skeleton::Skeleton::new(&morph);
        let to = rig.crouch(&morph, morph.crouch);
        let posed = rig.settled(&to);
        // All three sets of base weights matter. A longer muzzle may move
        // the entire head. Independent pinna transforms never carry the field.
        let mut key = vec![row.len() as u32, row[row.len()-1]];
        key.extend_from_slice(&row[..row.len()-6]);
        for (i, t) in to.iter().enumerate() {
            if !matches!(i, 4 | 5) { key.extend(t.to_cols_array().map(f32::to_bits)); }
        }
        let n = row.len();
        let mut patch = key.clone();
        patch.extend_from_slice(&row[n-6..n-4]);
        let mut previous = &[][..];
        let mut indices = &[][..];
        let mut changed = 0;
        let scale = morph.eye_scale;
        if let Some(prev) = prior.and_then(|p| p.strip_prefix(patch.as_slice())).filter(|p| p.len() >= 4) {
            let old = f32::from_bits(prev[0]);
            // At unit scale the eye map bypasses a subtract/add. Even
            // outside the lids that round trip can change the last bit.
            if let Some((head, ids)) = prev[4..].split_at_checked(prev[3] as usize) {
                indices = ids;
                if prev[2] == row[n-2] && (old == 1.) == (scale == 1.)
                    && old + (1. - old) == scale + (1. - scale) {
                    previous = head;
                    changed = u32::from(old != scale) | (u32::from(prev[1] != row[n-3]) << 1);
                }
            }
        }
        let mut surface = cached.map(|words| model::Surface {
            head: prior.filter(|_| words.starts_with(&key)).map(|_| model::HeadEdit {
                previous, changed, output: Vec::with_capacity(previous.len()), reused: 0,
            }),
            input: words.strip_prefix(key.as_slice()).unwrap_or_default(),
            output: Vec::new(),
        });
        let (mesh, skin_count, pinna_start, carried) =
            model::generate_surface(&morph, &rig, Some(&to), false, surface.as_mut(), None);
        // IDs are offsets into the raw ten-word surface records, before
        // any change in the eyes, cheeks, muzzle or pressure under the ears.
        let mut records = Vec::new();
        let mut frame_key = Vec::new();
        if let Some(data) = &surface {
            let field = if data.output.is_empty() { data.input } else { &data.output };
            let split = field.len() - pinna_start;
            let count = (split - 1) / 10;
            if count <= (16 << 20) / (4 * FRAME_WORDS) {
                frame_key.clone_from(&key);
                frame_key.extend_from_slice(&row[row.len()-6..row.len()-4]);
                frame_key.push(count as u32);
                records.extend(field[split..].iter().map(|offset| (offset-1)/10));
            }
        }
        let head = surface.as_mut().and_then(|s| s.head.take());
        let surface = match surface {
            Some(data) if !data.output.is_empty() => { key.extend(data.output); key }
            _ => Vec::new(),
        };
        crate::timed("coat-frame");
        let frame = export::coat_frame(&mesh, &rig);
        // A nearest-bone assignment always picks two distinct non-ear
        // bones, so it cannot create a rigid skull or ear exclusion.
        crate::timed("weld");
        let corners = body_corners(&mesh, &carried[..pinna_start]);
        // The old frame stores the exact input position per compact
        // record. Check every corner, including epsilon-welded seams.
        let same = !records.is_empty() && indices.len() == corners.len()
            && frames.starts_with(&frame_key)
            && frames.len() == frame_key.len() + *frame_key.last().unwrap() as usize * FRAME_WORDS
            && corners.iter().all(|&i| {
                let at = frame_key.len() + records[i] as usize * FRAME_WORDS;
                frames[at..at+3] == mesh[i].p.map(f32::to_bits)
            });
        let mut first = Vec::new();
        let reused_weld = same && corners.iter().zip(indices).all(|(&i, &id)| {
            if id as usize == first.len() { first.push(i); }
            (id as usize) < first.len()
        });
        let map = if reused_weld {
            BodyMap { corners, first, indices: indices.to_vec() }
        } else {
            weld_body(corners, |i| to[carried[i] as usize].transform_point3(Vec3::from_array(mesh[i].p)))
        };
        let mut reused_head = 0;
        if prior.is_some() && !records.is_empty() {
            let samples = head.map_or_else(Vec::new, |h| { reused_head = h.reused; h.output });
            patch.extend([scale.to_bits(), row[n-3], row[n-2], samples.len() as u32]);
            if patch.len() + samples.len() + map.indices.len() <= (8 << 20) / 4 {
                patch.extend(samples);
                patch.extend_from_slice(&map.indices);
            } else { patch.clear(); }
        } else { patch.clear(); }
        crate::timed("shaped");
        Ok(Self {
            morph,
            rig,
            to,
            posed,
            mesh,
            skin_count,
            pinna_start,
            carried,
            frame,
            map,
            surface,
            records,
            frame_key,
            frames, patch, reused_head, reused_weld,
            contact: Vec::new(),
        })
    }

    pub fn graph(&self) -> Vec<u32> {
        let mut words = Vec::with_capacity(1 + self.map.first.len() * 5 + self.map.indices.len());
        words.push(self.map.first.len() as u32);
        for &i in &self.map.first {
            let by = self.carried[i];
            let p = self.to[by as usize].transform_point3(Vec3::from_array(self.mesh[i].p));
            let mut bind = self.mesh[i].bind;
            if by == 3 && bind[1] == 0. {
                bind = self.posed.bind(p);
            }
            words.extend(p.to_array().map(f32::to_bits));
            words.push(by as u32 | (bind[0] as u32) << 8 | (bind[1] as u32) << 16);
            words.push(bind[2].to_bits());
        }
        words.extend_from_slice(&self.map.indices);
        words
    }

    pub fn groom(&mut self) {
        self.records.clear();
        self.groom_with(&mut []);
    }

    pub fn groom_cached(&mut self, mut table: Vec<u32>) -> Vec<u32> {
        let Some(&count) = self.frame_key.last() else {
            self.groom();
            return Vec::new();
        };
        let offset = self.frame_key.len();
        let len = offset + count as usize * FRAME_WORDS;
        if table.len() != len || !table.starts_with(&self.frame_key) {
            table.clear();
            table.extend_from_slice(&self.frame_key);
            table.resize(len, f32::NAN.to_bits());
        }
        self.groom_with(&mut table[offset..]);
        table
    }
}

impl SkinJob {
    fn groom_with(&mut self, table: &mut [u32]) {
        if self.morph.ear_carriage > 0. {
            self.contact.push(0);
            for tri in model::cheek_triangles(&self.mesh[..self.pinna_start], &self.carried) {
                for p in tri { self.contact.extend(p.to_array().map(f32::to_bits)); }
            }
            self.contact[0] = self.contact.len() as u32;
        }
        let settled = Settled {
            to: &self.to,
            carried: &self.carried,
            pinna_start: self.pinna_start,
            rig: &self.posed,
        };
        groom_indexed(
            &mut self.mesh,
            self.skin_count,
            &self.rig,
            &self.morph,
            false,
            Some(&settled),
            &self.records, table,
        );
        // The axilla can only move down below AXILLA_TOP. The instep
        // changes even lower. Above it neither position nor hair changes.
        if self.morph.ear_carriage > 0. {
            let (body, rest) = self.mesh.split_at_mut(self.pinna_start);
            coat::press_band(
                body,
                &rest[..self.skin_count - self.pinna_start],
                AXILLA_TOP..f32::INFINITY, Some(&mut self.contact),
            );
        }
    }

}

#[wasm_bindgen]
impl SkinJob {
    pub fn finish(self, words: &[u32]) -> Result<Vec<u8>, JsValue> {
        self.finish_edit(words, &mut EarContact::new())
    }

    pub fn finish_edit(mut self, words: &[u32], contact: &mut EarContact) -> Result<Vec<u8>, JsValue> {
        if words.len() != self.map.first.len() * 5 {
            return Err("Wrong weight count".into());
        }
        let weights: Vec<Weights> = words
            .chunks_exact(5)
            .map(|w| {
                let ids = w[0].to_le_bytes();
                std::array::from_fn(|k| (ids[k] as u16, f32::from_bits(w[k + 1])))
            })
            .collect();
        crate::timed("apply");
        apply_body(&mut self.mesh, self.map, &weights, CoatFrame::Surface);
        let settled = Settled {
            to: &self.to,
            carried: &self.carried,
            pinna_start: self.pinna_start,
            rig: &self.posed,
        };
        crate::timed("folds");
        finish_skin(
            &mut self.mesh,
            self.skin_count,
            &self.rig,
            &self.morph,
            self.pinna_start,
            Some(&settled),
            AXILLA_TOP, Some(&mut self.contact),
        );
        contact.0 = self.contact;
        crate::timed("sole");
        self.posed.fit_stretch_sole(&self.mesh[..self.skin_count]);
        let fit = gestures::Fit::new(
            &self.posed,
            &self.morph,
            &self.mesh[..self.skin_count],
            self.pinna_start,
        );
        crate::timed("encode");
        Ok(startup::encode_edit(
            &self.mesh,
            self.skin_count,
            self.pinna_start,
            self.frame,
            fit,
        ))
    }
}

#[wasm_bindgen]
pub fn solve_graph(row: &[u32], words: &[u32]) -> Option<Vec<u32>> {
    solve_cached(row, words, &[], None)
}

// Single worker-local checkpoint. Layout: rig, graph, final influences,
// then exact dense weights before the shoulder-specific relaxation.
#[wasm_bindgen]
#[derive(Default)]
pub struct WeightCache(Vec<u32>);

#[wasm_bindgen]
impl WeightCache {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self { Self::default() }
    pub fn take(self) -> Vec<u32> { self.0 }
    pub fn solve(&mut self, row: &[u32], words: &[u32], previous: &[u32]) -> Option<Vec<u32>> {
        solve_cached(row, words, previous, Some(&mut self.0))
    }
}

// Propagation uses triangle adjacency, even for edges skipped by the
// numerical solver (fixed corners or tiny edges). This overestimates reach.
fn influence(indices: &[u32], old: &[u32], new: &[u32]) -> Vec<u8> {
    let mut rings = vec![u8::MAX; new.len()/5];
    let mut queue = Vec::new();
    for (i,(a,b)) in old.chunks_exact(5).zip(new.chunks_exact(5)).enumerate() {
        if a != b { rings[i]=0; queue.push(i); }
    }
    let mut starts = vec![0; rings.len()+1];
    for &i in indices { starts[i as usize + 1] += 2; }
    for i in 1..starts.len() { starts[i] += starts[i-1]; }
    let mut cursor = starts.clone();
    let mut neighbors = vec![0u32; indices.len()*2];
    for t in indices.chunks_exact(3) {
        for k in 0..3 {
            let at = &mut cursor[t[k] as usize];
            neighbors[*at]=t[(k+1)%3];
            neighbors[*at+1]=t[(k+2)%3];
            *at+=2;
        }
    }
    let mut k=0;
    while k<queue.len() {
        let i=queue[k];
        k+=1;
        if usize::from(rings[i]) >= 2*skeleton::BASE_PASSES { break; }
        for &j in &neighbors[starts[i]..starts[i+1]] {
            let j=j as usize;
            if rings[j]==u8::MAX {
                rings[j]=rings[i]+1;
                queue.push(j);
            }
        }
    }
    rings
}

fn solve_cached(row: &[u32], words: &[u32], previous: &[u32], mut cache: Option<&mut Vec<u32>>) -> Option<Vec<u32>> {
    let morph = startup::design(row)?.morph()?;
    let rig = skeleton::Skeleton::new(&morph);
    let posed = rig.settled(&rig.crouch(&morph, morph.crouch));
    let (&count, data) = words.split_first()?;
    let (packed, indices) = data.split_at_checked((count as usize).checked_mul(5)?)?;
    if indices.len() % 3 != 0 || indices.iter().any(|&i| i >= count) {
        return None;
    }
    let mut edit = skeleton::RelaxEdit {distance: Vec::new(), checkpoint: Vec::new()};
    if let Some(out)=cache.as_mut() {
        out.clear();
        let mut key=vec![count,indices.len() as u32];
        for (i,b) in posed.bones.iter().enumerate() {
            if matches!(i,4|5) {continue}
            key.push(b.parent as u32);
            key.extend(b.base.to_array().map(f32::to_bits));
            key.extend(b.tip.to_array().map(f32::to_bits));
        }
        let expected=words.len()+packed.len()+count as usize*posed.bones.len();
        if let Some(body)=previous.strip_prefix(key.as_slice()).filter(|s|s.len()==expected) {
            let (old,rest)=body.split_at(words.len());
            let (final_weights,checkpoint)=rest.split_at(packed.len());
            if old==words {return Some(final_weights.to_vec())}
            if old[1+packed.len()..]==*indices {
                edit.distance=influence(indices,&old[1..1+packed.len()],packed);
                edit.checkpoint=checkpoint.iter().copied().map(f32::from_bits).collect();
            }
        }
        out.reserve(key.len()+expected);
        out.extend(key);
        out.extend_from_slice(words);
    }
    let mut seeds = Vec::with_capacity(count as usize);
    for w in packed.chunks_exact(5) {
        let [by, a, b, _] = w[3].to_le_bytes();
        if [by, a, b].iter().any(|&v| v as usize >= posed.bones.len()) {
            return None;
        }
        let p = Vec3::new(
            f32::from_bits(w[0]),
            f32::from_bits(w[1]),
            f32::from_bits(w[2]),
        );
        seeds.push((p, [a as f32, b as f32, f32::from_bits(w[4])], by));
    }
    let skin = solve_body(&seeds, indices, &posed, cache.as_ref().map(|_| &mut edit));
    let mut result = Vec::with_capacity(skin.len() * 5);
    for row in skin {
        result.push(u32::from_le_bytes(row.map(|(id, _)| id as u8)));
        result.extend(row.map(|(_, weight)| weight.to_bits()));
    }
    if let Some(out)=cache {
        out.extend_from_slice(&result);
        out.extend(edit.checkpoint.into_iter().map(f32::to_bits));
    }
    Some(result)
}

#[wasm_bindgen]
pub struct EarContact(Vec<u32>);

#[wasm_bindgen]
impl EarContact {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self { Self(Vec::new()) }
    pub fn take(self) -> Vec<u32> { self.0 }
}

// The two rows may differ only in width and tip. Eye attachments, face,
// body, carrier weights and coat coordinates all belong to the source row.
#[wasm_bindgen]
pub fn edit_ears(row: &[u32], source: &[u32], bytes: &[u8], contact: &[u32], next: &mut EarContact) -> Option<Vec<u8>> {
    let n = row.len().checked_sub(6)?;
    if source.len() != row.len() || row[..n] != source[..n] || row[n+2..] != source[n+2..] { return None; }
    let m = startup::design(row)?.morph()?;
    let (points, release) = if m.ear_carriage > 0. {
        let end = *contact.first()? as usize;
        if end <= 1 || (end-1)%9 != 0 { return None; }
        (contact.get(1..end)?, contact.get(end..)?)
    } else { (&[][..], &[][..]) };
    let rig = skeleton::Skeleton::new(&m);
    let to = rig.crouch(&m, m.crouch);
    let mut posed = rig.settled(&to);
    let mut skin = startup::decode(bytes)?;
    let (mut ears, count, _, _) = model::generate_surface(&m, &rig, Some(&to), false, None, Some(points));
    if skin.skin_count - skin.pinna_start != count || release.len()%4 != 0 { return None; }
    let settled = Settled { to: &to, carried: &[], pinna_start: 0, rig: &posed };
    groom_settled(&mut ears, count, &rig, &m, false, Some(&settled));
    for v in &mut ears { v.chart_n = [0.;3]; }
    let (body, rest) = skin.mesh.split_at_mut(skin.pinna_start);
    for r in release.chunks_exact(4) {
        body.get_mut(r[0] as usize)?.groom = std::array::from_fn(|i| f32::from_bits(r[i+1]));
    }
    // When this result is restored after a reload it needs its own pressure
    // undo list, not that of the previous (possibly wider) blade.
    next.0.clear();
    if m.ear_carriage > 0. {
        next.0.extend_from_slice(&contact[..1+points.len()]);
        coat::press_band(body, &ears, f32::NEG_INFINITY..f32::INFINITY, Some(&mut next.0));
    }
    rest[..count].copy_from_slice(&ears);
    let surface = &skin.mesh[..skin.skin_count];
    posed.fit_stretch_sole(surface);
    let fit = gestures::Fit::new(&posed, &m, surface, skin.pinna_start);
    Some(startup::encode(&skin.mesh, skin.skin_count, skin.pinna_start, skin.coat_frame, fit))
}
