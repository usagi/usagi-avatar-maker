//! For local edits, reuse the exact first-phase solution outside the graph dependency radius.
//! Relax neighbouring bone columns together on WebAssembly SIMD, without reassociating sums.
//! Diffuse only influences that can reach each vertex, retaining the full pass sequence.
//! Let the last smoothing steps cross the narrow edge of a tucked wrist.
//! Ease the shoulder transition into the breast and throat without moving rigid anchors.
//! Diffuse skin weights by mean value coordinates along the triangulated surface.
//! Standing and thumping share a forward-bending knee solver.
//! Near each ankle, hand thigh influence from the folded pose to the shin.
//! Spread the transition from breast to forearm along the welded axillary fold.
//! Forearm skin clears the chest before the wrist turns down.
//! Skin between joints shares four influences, fading each at the fifth closest pull.
//! A compact forequarter keeps the chin ahead of the folding shoulder.
//! The resting tail rotates about its pelvic attachment with the folded haunch.
//! The skeleton: 37 bones that carry the skin, the coat and the exported rig.
//! In a crouch, plant the wrist under the chest and solve the elbow
//! back from the paw, with room for the longest hind toe.
//! Raising a hanging ear swings it outward first so it clears the cheek.
//!
//! The rabbit sits with its head up, seen from its right side with the nose
//! toward +x and the ground at y = 0. Spine, head, ears and tail are placed
//! by hand. The limbs are laid out from bone lengths (`Limbs`).
//!
//! - Hind limb: a sitting hare lowers its pelvis and carries its tail along
//!   the rump. The hip bone slopes back and down from the crest of the ilium
//!   to the ischium, and the hip joint lies behind the heel and low: half a
//!   femur behind the hock and a little over half a femur above it. The
//!   stifle (knee) goes where a femur and a tibia of the given lengths meet,
//!   which is forward and up, against the flank. Fur hides the knee, so its
//!   place follows from the bones and is not read from photographs.
//!   The slope of the hip bone (56 degrees) and the place of the hip joint
//!   on it are read from a mounted rabbit skeleton; the place of the joint
//!   over the heel from the outline of a sitting mountain hare. Neither is
//!   a measurement of a living, sitting animal.
//! - Fore limb: the shoulder joint is not on the spine. The scapula lies on
//!   the side of the chest and has no joint with the trunk, which hangs
//!   between the two scapulae in muscle. It slopes down and slightly forward
//!   to the shoulder joint beneath the cervicothoracic junction. From there
//!   the humerus runs back and down along the side of the chest to the elbow
//!   (~55 degrees below horizontal in upright sitting, folding toward ~20
//!   degrees in crouch), and the forearm tilts slightly forward (~12.5 degrees)
//!   to the wrist on the ground. So the limb sets the height of both the
//!   shoulder joint and the anterior shoulder tip on short-forelimbed builds.
//!
//! The lengths are whole bones, used as the distances between joint centres;
//! the few millimetres by which the two differ are not modelled.
use crate::model::{vertex, Morphology, Vertex};
use glam::{vec2, vec3, Mat4, Vec3};

/// Where a joint lies between `from` and `to`, at `first` from one and
/// `second` from the other, in the sagittal plane. `bend` picks the side:
/// +1 puts it ahead of a limb that runs downward, -1 behind. Ends too far
/// apart for the bones leave the limb straight; ends too close fold it flat.
pub(crate) fn joint(from: Vec3, to: Vec3, first: f32, second: f32, bend: f32, z: f32) -> Vec3 {
    let line = (to - from).truncate();
    let apart = line.length().clamp((first - second).abs(), first + second);
    let along = (first * first - second * second + apart * apart) / (2. * apart);
    let out = (first * first - along * along).max(0.).sqrt();
    let dir = line.normalize();
    let p = from.truncate() + dir * along + vec2(-dir.y, dir.x) * (bend * out);
    p.extend(z)
}

pub struct Bone {
    pub base: Vec3,
    pub tip: Vec3,
    pub parent: usize,
}
pub struct Skeleton {
    pub bones: Vec<Bone>,
    pub(crate) stretch_sole_lift: f32,
    pub ear_spread: f32,
    pub ear_forward: f32,
    /// How far the ears hang (`Morphology::ear_carriage`). Spreading a hanging ear lifts it
    /// away from the cheek, and it swivels less than a standing ear.
    pub ear_carriage: f32,
    /// The two ends of the hip bone on the midline: the muscles of the rump
    /// and the thigh start along the line between them.
    pub ilium: Vec3,
    pub ischium: Vec3,
}
pub(crate) const CROUCHED_HIP_Y: f32 = 0.28;

pub(crate) fn spread_quadruped(p: Vec3, bones: impl Iterator<Item = (usize, Vec3, Vec3, f32)>) -> [(u16, f32); 4] {
    let mut pulls = [(0u16, 0f32); 5];
    for (bone, base, tip, side) in bones {
        let axis = tip - base;
        let len2 = axis.length_squared();
        if len2 < 1e-8 { continue; }
        if side != 0. && p.z * side < -0.02 { continue; }
        let extra = if side != 0. {
            let ref_z = base.z.abs().max(tip.z.abs()).max(0.06);
            let inward = (1. - (p.z * side).max(0.) / ref_z).max(0.);
            1.15 * inward * inward
        } else {
            0.
        };
        let distal = if bone >= 19 {
            let above = (p.y - base.y.max(tip.y) - 0.04).max(0.);
            12.0 * above * above
        } else if matches!(bone, 8 | 11 | 14 | 17) {
            let above = (p.y - base.y.max(tip.y) - 0.04).max(0.);
            4.0 * above * above
        } else if side != 0. {
            let above = (p.y - base.y.max(tip.y) - 0.14).max(0.);
            2.5 * above * above
        } else {
            0.
        };
        let d = p.distance_squared(base + axis * ((p - base).dot(axis) / len2).clamp(0., 1.)) + 0.002 + extra + distal;
        let pull = 1. / (d * d);
        if let Some(k) = pulls.iter().position(|q| pull > q.1) {
            pulls.copy_within(k..4, k + 1);
            pulls[k] = (bone as u16, pull);
        }
    }
    let total: f32 = pulls[..4].iter().map(|q| q.1 - pulls[4].1).sum();
    if total <= 0. { return [(0, 1.), (0, 0.), (0, 0.), (0, 0.)]; }
    [0, 1, 2, 3].map(|k| { let w = (pulls[k].1 - pulls[4].1) / total; (if w > 0. { pulls[k].0 } else { 0 }, w) })
}

/// Average along the surface, never across the gap between a paw and the belly.
pub(crate) fn diffuse(skin: &mut [[(u16, f32); 4]], indices: &[u32], fixed: &[bool],
                      rig: &Skeleton, point: impl Fn(usize) -> Vec3) {
    diffuse_edit(skin, indices, fixed, rig, point, None);
}

pub(crate) const BASE_PASSES: usize = 36;
pub(crate) struct RelaxEdit {
    pub distance: Vec<u8>,
    pub checkpoint: Vec<f32>,
}

pub(crate) fn diffuse_edit(skin: &mut [[(u16, f32); 4]], indices: &[u32], fixed: &[bool],
                      rig: &Skeleton, point: impl Fn(usize) -> Vec3, mut edit: Option<&mut RelaxEdit>) {
    let bones = rig.bones.len();
    let hocks = [7, 13].map(|i| {
        let shin = &rig.bones[i];
        let radius = (0.5 * shin.tip.distance(shin.base)).min(4. * crate::model::INSTEP_RADIUS);
        (i, shin.tip, radius)
    });
    let count = skin.len();
    // A level-set cut can put two vertices almost on top of one another.
    // Equal neighbour votes give these short edges the same displacement
    // jump as a whole cell. Weight each outgoing edge by the half-angle
    // tangents on its two sides divided by its length (mean value weights).
    let mut links = vec![Vec::<(usize, f32)>::new(); count];
    for t in indices.chunks_exact(3) {
        let [a, b, c] = [t[0] as usize, t[1] as usize, t[2] as usize];
        for (i, j, k) in [(a,b,c), (b,c,a), (c,a,b)] {
            if fixed[i] || i == j || i == k || j == k { continue; }
            let u = point(j) - point(i);
            let v = point(k) - point(i);
            let (x,y) = (u.length(), v.length());
            if x.min(y) < 1e-6 { continue; }
            // Bound the influence of nearly flat triangles. A degenerate
            // triangle alone carries no information about surface area.
            let tangent = u.cross(v).length() / (x*y + u.dot(v)).max(1e-4*x*y);
            if tangent == 0. { continue; }
            for (id, length) in [(j,x), (k,y)] {
                let w = tangent / length;
                if let Some(edge) = links[i].iter_mut().find(|e| e.0 == id) {
                    edge.1 += w;
                } else {
                    links[i].push((id,w));
                }
            }
        }
    }
    for edges in &mut links {
        if edges.is_empty() { continue; }
        let total: f32 = edges.iter().map(|e| e.1).sum();
        // Keep a uniform share so a very short edge cannot isolate a
        // vertex pair from the rest of a crease. Retain 3/8 at the centre.
        let uniform = 0.25 / edges.len() as f32;
        for e in edges { e.1 = uniform + 0.375 * (e.1 / total); }
    }
    let mut dense = vec![0f32; count * bones];
    for (i, s) in skin.iter().enumerate() {
        for &(bone, w) in s { dense[i * bones + bone as usize] += w; }
    }
    let active: Vec<usize> = (0..count).filter(|&i| !fixed[i] && !links[i].is_empty()).collect();
    // A zero bone column shared by a vertex and every neighbour stays
    // exactly zero this pass. Carry the union of possible influences one
    // edge per pass, updating it only after all rows have been evaluated.
    // Use the same neighbour order and operations even for tiny weights.
    assert!(bones <= 64);
    let mut masks: Vec<u64> = dense.chunks_exact(bones).map(|row| {
        row.iter().enumerate().fold(0, |bits,(b,w)| bits | (u64::from(*w != 0.) << b))
    }).collect();
    let mut dirty = masks.clone();
    let mut upcoming = vec![0u64; active.len()];
    let mut scaled = Vec::new();
    let mut next = vec![0f32; active.len() * bones];
    // The long lever from elbow to palm magnifies even a small change
    // of weight at a folded armpit. Continue relaxing only that transition,
    // with the surrounding chest and arm acting as fixed boundaries.
    let mut moving = active.clone();
    // One Jacobi pass reads only the preceding ring. A changed corner
    // can also alter either outgoing edge coefficient in its triangle.
    // Keep a second radius as input to the affected region, then restore
    // untouched rows before the nonlinear shoulder and throat stages.
    if let Some(e) = edit.as_ref().filter(|e| !e.distance.is_empty()) {
        moving.retain(|&i| usize::from(e.distance[i]) <= 2 * BASE_PASSES);
    }
    // Fade the extra relaxation across the edge of the fold. A binary
    // membership test leaves neighbouring throat vertices with very
    // different head weights as the ear is washed or the chin reaches out.
    // Below the shoulder the breast hangs free of the jaw. Preserve
    // the original sternum boundary there, tapering into the throat.
    let shoulder_y = rig.bones[9].base.y;
    let throat_height = (rig.bones[1].tip.y - shoulder_y).max(crate::model::SKIN_STEP);
    let throat_at = |p: Vec3| ((p.y - shoulder_y) / throat_height).clamp(0., 1.);
    // In front of the upper arm keep the free breast separate. Move
    // into the axilla over the middle half of the shoulder-elbow span.
    let shoulder_x = rig.bones[9].base.x;
    let reach = (shoulder_x - rig.bones[10].base.x).max(crate::model::SKIN_STEP);
    let axilla = |p: Vec3| (2. * (shoulder_x - p.x) / reach - 0.5).clamp(0., 1.);
    let mut share = vec![1.; count];
    for pass in 0..9 * BASE_PASSES {
        if pass == BASE_PASSES {
            if let Some(e) = edit.as_mut() {
                if e.distance.is_empty() {
                    e.checkpoint.clone_from(&dense);
                } else {
                    for (i, row) in dense.chunks_exact_mut(bones).enumerate() {
                        if usize::from(e.distance[i]) <= BASE_PASSES { continue; }
                        row.copy_from_slice(&e.checkpoint[i*bones..(i+1)*bones]);
                        masks[i] = row.iter().enumerate().fold(0, |bits,(b,w)| bits | (u64::from(*w != 0.) << b));
                    }
                    moving.clone_from(&active);
                    e.checkpoint.clone_from(&dense);
                }
            }
            moving.retain(|&i| {
                let w = &dense[i * bones..(i + 1) * bones];
                let hind = w[6..9].iter().chain(&w[12..15]).sum::<f32>();
                let arm = w[10] + w[16];
                let side = (point(i).z.abs() / crate::model::SKIN_STEP - 2.).clamp(0., 1.);
                let shoulder = side * ((arm - 0.01 * (1. - axilla(point(i)))) / 0.005).clamp(0., 1.);
                let throat = throat_at(point(i)) * (w[3] * 4.).min(1.);
                share[i] = shoulder.max(throat) * (w[1] / 0.005).min(1.)
                    * (1. - hind * 5.).max(0.);
                share[i] > 0.
            });
        }
        // Let the boundary follow the blend that developed since the
        // initial pass, rather than pinning it to the seated crease.
        if pass >= 5 * BASE_PASSES && pass % BASE_PASSES == 0 {
            moving = active.iter().copied().filter(|&i| {
                let w = &dense[i * bones..(i + 1) * bones];
                let arm = w[10] + w[16];
                let lateral = (point(i).z.abs() / crate::model::SKIN_STEP - 1.).clamp(0., 1.);
                share[i] = lateral * axilla(point(i))
                    * (w[1] * 10.).min(1.) * (arm * 10.).min(1.);
                share[i] > 0.
            }).collect();
        }
        // The arm/chest product above freezes the last few percent of
        // influence. That rim becomes a ridge when the wrist lifts. Let
        // the last steps reach one more ring along the skin on both sides,
        // keeping the paw, midline and unrelated limbs anchored.
        if pass == 9 * BASE_PASSES - 12 {
            moving = active.iter().copied().filter(|&i| {
                let p = point(i);
                let arm = if p.z < 0. { 10 } else { 16 };
                let wrist = rig.bones[arm + 1].base;
                let center = wrist + vec3(0., 0.08, -0.35 * wrist.z);
                let radii = vec3(0.21, 0.16, wrist.z.abs().max(crate::model::SKIN_STEP));
                let f = 1. - ((p - center) / radii).length_squared();
                if f > 0. {
                    let blend = |j: usize| {
                        let w = &dense[j * bones..];
                        w[1].min(w[arm])
                    };
                    let nearby = links[i].iter().map(|&(j, _)| blend(j)).fold(blend(i), f32::max);
                    let free = (1. - 4. * dense[i * bones + arm + 1]).max(0.);
                    let side = (p.z.abs() / crate::model::SKIN_STEP - 1.).clamp(0., 1.);
                    share[i] = share[i].max(f * free * side * (nearby / 0.02).min(1.));
                }
                share[i] > 0.
            }).collect();
        }
        // Recompute the edge coefficients only when the boundary moves.
        // Within a phase, a column whose complete stencil has not changed
        // cannot change on this pass. Reset at each boundary change, since
        // even identical inputs can then produce a different result.
        if pass == 0 || pass == BASE_PASSES ||
            (pass >= 5 * BASE_PASSES && pass % BASE_PASSES == 0) ||
            pass == 9 * BASE_PASSES - 12 {
            dirty.clone_from(&masks);
            scaled.clear();
            for &i in &moving {
                scaled.extend(links[i].iter().map(|&(j, scale)| (j * bones, scale * share[i])));
            }
        }
        relax_pass(&moving, &links, &scaled, bones, &mut dense, &mut next,
            &mut dirty, &mut masks, &mut upcoming);
    }
    // Keep this frequently repeated kernel separate from phase setup so
    // the WebAssembly engine can tier it up while building the first mesh.
    #[inline(never)]
    #[cfg_attr(target_arch = "wasm32", target_feature(enable = "simd128"))]
    fn relax_pass(moving: &[usize], links: &[Vec<(usize, f32)>], scaled: &[(usize, f32)],
                  bones: usize, dense: &mut [f32], next: &mut [f32], dirty: &mut [u64],
                  masks: &mut [u64], upcoming: &mut [u64]) {
        let mut cursor = 0;
        for (k, &i) in moving.iter().enumerate() {
            let mask = links[i].iter().fold(dirty[i], |bits, &(j, _)| bits | dirty[j]);
            let end = cursor + links[i].len();
            let edges = &scaled[cursor..end];
            cursor = end;
            let mut changed = 0;
            let mut bits = mask;
            while bits != 0 {
                let b = bits.trailing_zeros() as usize;
                // Four independent columns share one edge traversal. Every
                // lane follows the original neighbour order. Never commit
                // a clean lane or read past the final bone in a row.
                #[cfg(target_arch = "wasm32")]
                if b + 4 <= bones && (bits >> b) & 14 != 0 {
                    use core::arch::wasm32::*;
                    let lanes = (bits >> b) & 15;
                    bits &= !(15u64 << b);
                    // Each load/store spans exactly the four checked floats.
                    let load = |at: usize| unsafe {
                        v128_load(dense[at..at+4].as_ptr().cast())
                    };
                    let base = load(i*bones+b);
                    let mut value = base;
                    for &(offset, scale) in edges {
                        let delta = f32x4_sub(load(offset+b), base);
                        value = f32x4_add(value, f32x4_mul(delta, f32x4_splat(scale)));
                    }
                    let diff = u64::from(i32x4_bitmask(i32x4_ne(value, base))) & lanes;
                    if diff != 0 {
                        let at = k*bones+b;
                        unsafe { v128_store(next[at..at+4].as_mut_ptr().cast(), value) };
                        changed |= diff << b;
                    }
                    continue;
                }
                bits &= bits - 1;
                let base = dense[i * bones + b];
                let mut value = base;
                for &(offset, scale) in edges {
                    value += (dense[offset + b] - base) * scale;
                }
                if value.to_bits() != base.to_bits() {
                    next[k * bones + b] = value;
                    changed |= 1u64 << b;
                }
            }
            upcoming[k] = changed;
        }
        for (k, &i) in moving.iter().enumerate() {
            let mut bits = upcoming[k];
            dirty[i] = bits;
            masks[i] |= bits;
            while bits != 0 {
                let b = bits.trailing_zeros() as usize;
                bits &= bits - 1;
                dense[i * bones + b] = next[k * bones + b];
            }
        }
    }
    for &i in &active {
        let mut pulls = [(0u16, 0f32); 5];
        let weights = &mut dense[i * bones..(i + 1) * bones];
        // The seated thigh touches the ankle, but it travels away as the
        // leg opens. Keep the paw's share and pass the local thigh pull to
        // its child before choosing the four strongest influences.
        for (shin, ankle, radius) in hocks {
            // Distance alone also picks up the belly-facing thigh. Only
            // extend a blend already present along the welded surface.
            let distal = weights[shin] + weights[shin + 1];
            if distal <= 0. || weights[shin - 1] == 0. || radius <= 0. { continue; }
            let distance = point(i).distance(ankle);
            if distance < radius {
                let transfer = weights[shin - 1] * distal.min(1.).sqrt() * (1. - distance / radius);
                weights[shin - 1] -= transfer;
                weights[shin] += transfer;
            }
        }
        // Where a folded foot meets the leg, several small toe weights
        // compete with the shin for four slots. Transfer their common
        // motion to the parent instead of abruptly dropping the whole foot.
        for (foot, digits) in [(8, 19..23), (11, 23..28), (14, 28..32), (17, 32..37)] {
            let toes: f32 = weights[digits.clone()].iter().sum();
            let other = (1. - weights[foot] - toes).max(0.);
            if toes > 0. && other > 0. {
                let transfer = (other / 0.25).min(1.);
                weights[foot] += toes * transfer;
                for w in &mut weights[digits] { *w *= 1. - transfer; }
            }
        }
        for (bone, &pull) in weights.iter().enumerate() {
            if let Some(k) = pulls.iter().position(|q| pull > q.1) {
                pulls.copy_within(k..4, k + 1);
                pulls[k] = (bone as u16, pull);
            }
        }
        let sub = pulls[4].1;
        let total: f32 = pulls[..4].iter().map(|q| (q.1 - sub).max(0.)).sum();
        if total > 0. {
            skin[i] = [0, 1, 2, 3].map(|k| { let w = (pulls[k].1 - sub).max(0.) / total; (if w > 0. { pulls[k].0 } else { 0 }, w) });
        }
    }
}

pub(crate) fn angle(v: Vec3) -> f32 {
    v.y.atan2(v.x)
}

pub(crate) fn carry(base: Vec3, to: Vec3, turn: f32) -> Mat4 {
    Mat4::from_translation(to) * Mat4::from_rotation_z(turn) * Mat4::from_translation(-base)
}

impl Skeleton {
    /// Pitch the rib cage about the seated waist while the elbows fold
    /// behind the wrists. Used by both resting and scent-marking motions.
    pub(crate) fn lower_chest(&self, p: &mut [Mat4; 37], pitch: f32) {
        let b = &self.bones;
        let waist = b[1].base;
        p[1] = carry(waist, waist, pitch);
        for i in [9, 15] {
            let arm = b[i].base;
            let elbow = b[i + 1].base;
            let wrist = b[i + 2].base;
            let socket = p[1].transform_point3(arm);
            let upper = elbow - arm;
            let fore = wrist - elbow;
            // The optional folded-feet preview blends back to weight bearing.
            // Follow its moving wrist until it touches down.
            let wrist = p[i + 2].transform_point3(wrist);
            let hinge = joint(
                socket,
                wrist,
                upper.truncate().length(),
                fore.truncate().length(),
                -1.,
                elbow.z,
            );
            p[i] = carry(arm, socket, angle(hinge - socket) - angle(upper));
            p[i + 1] = carry(elbow, hinge, angle(wrist - hinge) - angle(fore));
        }
    }

    // Both rearing and stamping keep the knee on the forward branch.
    pub(crate) fn place_hind_leg(&self, p: &mut [Mat4; 37], i: usize, ankle: Vec3) {
        let b = &self.bones;
        let socket = p[0].transform_point3(b[i].base);
        let axis = |j: usize| b[j].tip - b[j].base;
        let knee = joint(socket, ankle, axis(i).truncate().length(),
            axis(i + 1).truncate().length(), 1., b[i].tip.z);
        p[i] = carry(b[i].base, socket, angle(knee - socket) - angle(axis(i)));
        p[i + 1] = carry(b[i + 1].base, knee, angle(ankle - knee) - angle(axis(i + 1)));
    }

    /// The humerus lies under the pectoral sling. Over the elbow the
    /// skin moves with the rib cage, then follows the exposed forearm.
    pub(crate) fn foreleg_weights(&self, p: Vec3, bone: usize) -> [(u16, f32); 4] {
        let upper = if bone < 12 { 9 } else { 15 };
        let elbow = self.bones[upper].tip;
        let wrist = self.bones[upper + 1].tip;
        // Projecting onto the inclined forearm would also catch the
        // front of the breast. Use height below the elbow, keeping the
        // upper arm in the blend around the hinge.
        let height = (elbow.y - wrist.y).max(1e-5);
        let t = (elbow.y - p.y) / height;
        let smooth = |x: f32| { let x = x.clamp(0., 1.); x * x * (3. - 2. * x) };
        // At the elbow share rotation with the upper arm, then let the
        // radius carry its shaft. Keeping breast weight to the carpus
        // stretches the short visible segment into a continuous arc.
        let arm = smooth((t + 0.40) / 0.78);
        let fore = arm * smooth((t + 0.14) / 0.60);
        let mut weights = [(1, 1. - arm), (upper as u16, arm - fore), ((upper + 1) as u16, fore), (0, 0.)];
        weights[..3].sort_unstable_by(|a, b| b.1.total_cmp(&a.1));
        for (id, weight) in &mut weights {
            if *weight == 0. { *id = 0; }
        }
        weights
    }

    /// At close contact the sole can be nearer the trunk than its own
    /// metatarsals. Only the foot and its digits seed the distal surface.
    pub(crate) fn paw_weights(&self, p: Vec3, foot: usize) -> [(u16, f32); 4] {
        debug_assert!(matches!(foot, 8 | 11 | 14 | 17));
        spread_quadruped(p, self.bones.iter().enumerate()
            .filter(|(i, b)| *i == foot || b.parent == foot)
            .map(|(i, b)| (i, b.base, b.tip, 0.)))
    }

    pub fn new(m: &Morphology) -> Self {
        let mut bones = Vec::new();
        let mut add = |parent, base, tip| {
            bones.push(Bone { base, tip, parent });
            bones.len() - 1
        };
        let heel = vec3(-0.55 * m.trunk, 0.13, 0.);
        let hip = heel + vec3(-0.14, 0.62, 0.) * m.limbs.femur;
        let (slope_sin, slope_cos) = 54_f32.to_radians().sin_cos();
        let along = vec3(slope_cos, slope_sin, 0.);
        let ilium = hip + 0.56 * m.limbs.coxa * along;
        let ischium = hip - 0.36 * m.limbs.coxa * along;
        let ground = 0.12;
        let (fore_sin, fore_cos) = 12.5_f32.to_radians().sin_cos();
        let (hum_sin, hum_cos) = 55_f32.to_radians().sin_cos();
        let ref_glenoid_y = ground + m.limbs.radius * fore_cos + m.limbs.humerus * hum_sin;
        let shoulder_y = (ref_glenoid_y + 0.035).clamp(0.75, 0.87);
        let waist = vec3(0.04 * (m.trunk - 1.), 0.76, 0.);
        let shoulder = vec3(0.42 + 0.14 * m.trunk, shoulder_y, 0.);
        add(0, hip, waist);
        add(0, waist, shoulder);
        let neck = add(1, shoulder, vec3(0.71, 1.16, 0.));
        let skull = add(neck, vec3(0.71, 1.16, 0.), vec3(1.17, 1.11, 0.));
        for side in [-1., 1.] {
            // Auricular control is coaxial with the ear mesh along its anatomical caudodorsal axis.
            let (base, tip) = crate::model::ear_bone(m, side);
            add(skull, base, tip);
        }
        for side in [-1., 1.] {
            // The hip joints are as far apart as the pelvis holds them. The
            // knee lies outside the flank and the foot under it; the bones
            // lean outward, so they are shorter seen from the side.
            let hip_joint = hip + side * Vec3::Z * (0.5 * m.limbs.pelvis);
            let hock_out = (0.5 * m.limbs.pelvis + 0.11).max(0.76 * m.chest_width + 0.035);
            let knee_out = (hock_out + 0.048).max(0.86 * m.chest_width + 0.055);
            let hock = heel + side * Vec3::Z * hock_out;
            let seen = |length: f32, across: f32| (length * length - across * across).max(0.01).sqrt();
            let stifle = joint(
                hip_joint,
                hock,
                seen(m.limbs.femur, knee_out - 0.5 * m.limbs.pelvis),
                seen(m.limbs.tibia, 0.04),
                1.,
                side * knee_out,
            );
            let thigh = add(0, hip_joint, stifle);
            let shin = add(thigh, stifle, hock);
            add(shin, hock, hock + vec3(2. * m.hindfoot, -0.05, 0.));
            let glenoid_z = (0.56 * m.chest_width).max(0.130);
            let elbow_z = (0.60 * m.chest_width).max(0.138);
            let wrist_z = (0.58 * m.chest_width).max(0.134);
            let hum_xy = (m.limbs.humerus * m.limbs.humerus - (elbow_z - glenoid_z).powi(2)).max(0.01).sqrt();
            let rad_xy = (m.limbs.radius * m.limbs.radius - (wrist_z - elbow_z).powi(2)).max(0.01).sqrt();
            let elbow_height = ground + rad_xy * fore_cos;
            let glenoid = vec3(
                shoulder.x + 0.025,
                elbow_height + hum_xy * hum_sin,
                side * glenoid_z,
            );
            let elbow = vec3(glenoid.x - hum_xy * hum_cos, elbow_height, side * elbow_z);
            let wrist = vec3(elbow.x + rad_xy * fore_sin, ground, side * wrist_z);
            let arm = add(1, glenoid, elbow);
            let forearm = add(arm, elbow, wrist);
            add(forearm, wrist, wrist + vec3(0.27 - 0.055 * m.mitten, -0.05, 0.));
        }
        // The tail's bone starts on the posterior curve of the lower rump above the ischium
        // and curves gently upward behind it, so only the tail's own skin follows it.
        let tail_root = ischium + vec3(-0.07, 0.15, 0.);
        add(0, tail_root, tail_root + (2. * m.tail) * vec3(-0.80, 0.60, 0.));
        // II–V form the distal fan. Fore digit I sits proximally on the medial side.
        for (start, side) in [(6, -1.), (12, 1.)] {
            for (hind, parent) in [(true, start + 2), (false, start + 5)] {
                let foot = &bones[parent];
                let end = foot.tip;
                let length = end.x - foot.base.x;
                let knuckle = foot.base.lerp(end, if hind { 0.70 } else { 0.54 });
                bones[parent].tip = knuckle;
                for digit in 0..4 {
                    let offset = digit as f32 - 1.5;
                    let spacing = if hind { m.hind_toe_spacing } else { 0.036 - 0.004 * m.mitten };
                    let base = knuckle + vec3(0., 0., side * offset * spacing * 0.66);
                    let tip = vec3(
                        end.x - length * [0.066, 0.0, 0.021, 0.105][digit],
                        if hind { 0.052 } else { 0.047 },
                        end.z + side * offset * spacing,
                    );
                    bones.push(Bone { base, tip, parent });
                }
                if !hind {
                    let base = knuckle + vec3(-0.090, 0.040, -side * 0.045);
                    bones.push(Bone {
                        base,
                        tip: base + vec3(0.063, -0.027, -side * 0.031),
                        parent,
                    });
                }
            }
        }
        Self { bones, stretch_sole_lift: 0., ear_spread: 0., ear_forward: 0., ear_carriage: m.ear_carriage.clamp(0., 1.), ilium, ischium }
    }
    /// The skeleton as it stands once every bone has gone where `to` takes it.
    pub fn settled(&self, to: &[Mat4]) -> Self {
        let bones = self.bones.iter().zip(to).map(|(b, to)| Bone { base: to.transform_point3(b.base), tip: to.transform_point3(b.tip), parent: b.parent }).collect();
        Self { bones, stretch_sole_lift: 0., ear_spread: self.ear_spread, ear_forward: self.ear_forward, ear_carriage: self.ear_carriage, ilium: to[0].transform_point3(self.ilium), ischium: to[0].transform_point3(self.ischium) }
    }
    pub fn limbs(&self, side: f32) -> &[Bone] {
        let start = if side < 0. { 6 } else { 12 };
        &self.bones[start..start + 6]
    }
    pub fn digits(&self, side: f32, hind: bool) -> &[Bone] {
        let start = if side < 0. { 19 } else { 28 };
        if hind {
            &self.bones[start..start + 4]
        } else {
            &self.bones[start + 4..start + 9]
        }
    }
    pub fn bind(&self, p: Vec3) -> [f32; 3] {
        let mut closest = [(1e6, 0usize); 2];
        for (i, b) in self.bones.iter().enumerate() {
            let axis = b.tip - b.base;
            let len2 = axis.length_squared();
            // Auricles and tail have explicit weights; zero-length bones (such as an absent tail) carry no skin.
            if matches!(i, 4 | 5 | 18) || len2 < 1e-8 {
                continue;
            }
            let t = ((p - b.base).dot(axis) / len2).clamp(0., 1.);
            let mut d = p.distance_squared(b.base + axis * t) + 0.002;
            // The upper arm lies inside the wall of the chest. Skin toward the
            // midline stays with the breastbone when the arm moves.
            if matches!(i, 9 | 15) {
                let inward = (1. - p.z.abs() / b.base.z.abs()).max(0.);
                d += 0.18 * inward * inward;
            }
            if d < closest[0].0 {
                closest[1] = closest[0];
                closest[0] = (d, i)
            } else if d < closest[1].0 {
                closest[1] = (d, i)
            }
        }
        let [(a, i), (b, j)] = closest;
        [i as f32, j as f32, a * a / (a * a + b * b)]
    }
    pub fn pose(&self, t: f32, lead: f32, face: f32, attention: f32, folded: bool) -> [Mat4; 37] {
        self.pose_with_fold(t, lead, face, attention, if folded { 1. } else { 0. })
    }

    /// Interpolate joint angles before composing the parent chain so the
    /// wrists and ankles keep their lengths throughout the fold.
    pub(crate) fn pose_with_fold(&self, t: f32, lead: f32, face: f32, attention: f32, fold: f32) -> [Mat4; 37] {
        let mut matrices = [Mat4::IDENTITY; 37];
        // A crouched humerus may already be almost horizontal. Rotating
        // it further raises the elbow through the ribs. Fold the wrist and
        // digits independently, leaving room under the chin.
        let arm = &self.bones[9];
        let slope = arm.base - arm.tip;
        let shoulder = slope.y.atan2(slope.x).clamp(0., 0.50);
        let idle = 1. - attention;
        let head_yaw = -0.50 * face;
        for (i, b) in self.bones.iter().enumerate() {
            let rot = match i {
                2 => {
                    Mat4::from_rotation_y(head_yaw * 0.55)
                        * Mat4::from_rotation_z(0.065 * (t * 1.4).sin() * idle)
                }
                3 => Mat4::from_rotation_y(head_yaw * 0.45 + 0.16 * (t * 1.4).sin() * idle),
                4 | 5 => {
                    let phase = if i == 4 { t * 1.4 } else { t * 1.03 };
                    let side = if i == 4 { -1. } else { 1. };
                    // The near ear keeps its world bearing as the skull catches up.
                    let swivel = if side * lead > 0. {
                        -0.58 * lead - head_yaw
                    } else {
                        0.
                    };
                    let axis = (b.tip - b.base).normalize_or(Vec3::Y);
                    let turn = (swivel + idle * 0.72 * phase.sin()) * (1. - 0.75 * self.ear_carriage);
                    // A negative spread raises an upright ear toward the midline.
                    // A pendant tip needs to travel out, not through the face.
                    let hanging = self.ear_carriage;
                    let open = self.ear_spread.max(0.);
                    let spread = self.ear_spread - hanging * (2. * open + self.ear_forward.max(0.));
                    // At half carriage the ear already points sideways. Sweep
                    // it back as the outward rotations above and below cancel.
                    let sweep = 4. * hanging * (1. - hanging) * open;
                    Mat4::from_rotation_y(-side * sweep)
                        * Mat4::from_rotation_x(side * spread)
                        * Mat4::from_rotation_z(-self.ear_forward + idle * 0.21 * (phase * 0.72).sin())
                        * Mat4::from_axis_angle(axis, turn)
                }
                7 | 13 => Mat4::from_rotation_z(-0.20 * fold),
                8 | 14 => Mat4::from_rotation_z(0.54 * fold),
                9 | 15 => Mat4::from_rotation_z(-shoulder * fold),
                10 | 16 => Mat4::from_rotation_z((shoulder + 0.28) * fold),
                11 | 17 => Mat4::from_rotation_z(-0.16 * fold),
                19..=36 => {
                    let digit = (i - 19) % 9;
                    let spread = if digit == 8 {
                        0.
                    } else {
                        (digit % 4) as f32 - 1.5
                    };
                    let side = if i < 28 { -1. } else { 1. };
                    Mat4::from_rotation_y(side * spread * (-0.11 + 0.20 * fold))
                        * Mat4::from_rotation_z(-0.47 * fold)
                }
                _ => Mat4::IDENTITY,
            };
            matrices[i] = matrices[b.parent]
                * Mat4::from_translation(b.base)
                * rot
                * Mat4::from_translation(-b.base);
        }
        matrices
    }
    /// Rigid-bone transforms bringing each bone from its upright sitting posture into a
    /// crouched resting posture (`amount`: 0 sitting, 1 settled low).
    ///
    /// Every segment keeps its 3D length (pure rotations and translations, no non-uniform scaling).
    /// The thoracic cage tilts down until the sternum rests near the floor, the lumbar spine
    /// carries the pelvis down over folded ankles so the femora lie nearly horizontal alongside
    /// the posterior abdomen, the forepaws tuck beneath the chest, and the
    /// head draws back and down onto the shoulders while translating rigidly.
    pub fn crouch(&self, m: &Morphology, amount: f32) -> Vec<Mat4> {
        let mut to = vec![Mat4::IDENTITY; self.bones.len()];
        let amount = amount.clamp(0., 1.);
        let flat = |v: Vec3| vec2(v.x, v.y);
        let carry2d = |a: Vec3, b: Vec3, a2: Vec3, b2: Vec3, aside: f32| {
            let (d, d2) = (flat(b - a), flat(b2 - a2));
            let rot = if d.length_squared() > 1e-10 && d2.length_squared() > 1e-10 {
                d2.y.atan2(d2.x) - d.y.atan2(d.x)
            } else {
                0.
            };
            Mat4::from_translation(vec3(a2.x, a2.y, a.z + aside))
                * Mat4::from_rotation_z(rot)
                * Mat4::from_translation(-a)
        };
        // Rigid 3D segment transform keeping local Z upright toward `Vec3::Z` (minimal twist).
        let carry3d = |a: Vec3, b: Vec3, a2: Vec3, b2: Vec3| {
            let (from, to) = ((b - a).normalize(), (b2 - a2).normalize());
            let swing = glam::Quat::from_rotation_arc(from, to);
            let across = |v: Vec3| (v - to * to.dot(v)).normalize_or_zero();
            let (now, want) = (across(swing * Vec3::Z), across(Vec3::Z));
            let twist = to.dot(now.cross(want)).atan2(now.dot(want));
            Mat4::from_translation(a2)
                * Mat4::from_quat(glam::Quat::from_axis_angle(to, twist) * swing)
                * Mat4::from_translation(-a)
        };
        let ground = 0.12;
        let waist = self.bones[1].base;
        let shoulder = self.bones[1].tip;
        let hip = self.bones[0].base;

        // 1. Ribcage (bone 1): pitch forward/down while keeping a rounded dorsal lumbar arch.
        let sh_drop = (0.87 - shoulder.y).max(0.);
        let sternal_y = (self.bones[9].tip.y - 0.035).clamp(0.375, 0.495);
        let want_drop = (sternal_y - (ground + 0.005)).max(0.12) * amount;
        let pitch_chest = (0.24 - 0.06 * (sh_drop / 0.12).clamp(0., 1.)) * amount;
        let drop_waist = (want_drop - 0.25 * pitch_chest).clamp(0.04 * amount, want_drop);
        let waist2 = vec3(waist.x + 0.035 * amount, waist.y - drop_waist, 0.);
        let spine1_len = flat(shoulder - waist).length();
        let ang1 = (shoulder.y - waist.y).atan2(shoulder.x - waist.x) - pitch_chest;
        let shoulder2 = waist2 + spine1_len * vec3(ang1.cos(), ang1.sin(), 0.);
        let trunk = carry2d(waist, shoulder, waist2, shoulder2, 0.);
        to[1] = trunk;

        // 2. Pelvis / loin (bone 0) and tail (bone 18): rigid rotation connected to waist2.
        let rest_hip_y = CROUCHED_HIP_Y;
        let hip2_y = hip.y + amount * (rest_hip_y - hip.y);
        let spine0_len = flat(waist - hip).length();
        let dy0 = (waist2.y - hip2_y).clamp(-spine0_len * 0.92, spine0_len * 0.92);
        let dx0 = (spine0_len * spine0_len - dy0 * dy0).max(0.01).sqrt();
        let hip2 = vec3(waist2.x - dx0, hip2_y, 0.);
        let loin = carry2d(hip, waist, hip2, waist2, 0.);
        to[0] = loin;
        // The resting tail follows the rump instead of projecting behind it.
        // Rotate about the pelvic attachment, retaining the whole tail length.
        let tail = self.bones[18].base;
        // Fold against the back of the haunch. Compensate for pelvic pitch
        // as the heel comes forward, without translating or scaling the tail.
        let rest_angle = -1.35 + m.limbs.tail_down * (3.36 + 0.12 * amount);
        to[18] = loin * Mat4::from_translation(tail)
            * Mat4::from_rotation_z(rest_angle)
            * Mat4::from_translation(-tail);

        // 3. Head (rigid translation only) and neck (rigid bridge from shoulder2 to occiput2).
        // Even in alert sitting (amount = 0), lagomorph cervical vertebrae fold in an S-curve
        // inside the scapular/pectoral contour rather than jutting straight ahead.
        let occiput = self.bones[2].tip;
        let head_span = (m.head_weights[0] * (m.heads[0].x[11] - m.heads[0].x[0])
            + m.head_weights[1] * (m.heads[1].x[11] - m.heads[1].x[0]))
            .clamp(0.40, 0.80);
        let extra_back = 0.22 * (head_span - 0.56).max(0.);
        let occiput_sit = vec3(shoulder.x + 0.035 - extra_back, shoulder.y + 0.175, 0.);
        let occiput_crouch = vec3(shoulder2.x - 0.080 - extra_back, shoulder2.y + 0.165, 0.);
        let occiput2 = occiput_sit.lerp(occiput_crouch, amount)
            + m.limbs.compact_front * vec3(0.056 * amount, -0.018, 0.);
        let head_shift = occiput2 - occiput;
        let head = Mat4::from_translation(head_shift);
        for i in [3, 4, 5] { to[i] = head; }
        to[2] = carry2d(self.bones[2].base.lerp(occiput, 0.5), occiput, shoulder2.lerp(occiput2, 0.5), occiput2, 0.);

        // 4. Forelimbs & Hindlimbs: pure rigid 3D bone placement.
        for start in [6, 12] {
            let (hip_j, stifle, hock) = (self.bones[start].base, self.bones[start].tip, self.bones[start + 1].tip);
            let side = stifle.z.signum();
            let hip_j2 = loin.transform_point3(hip_j);
            let femur_3d = (stifle - hip_j).length();
            let tibia_3d = (hock - stifle).length();

            // Tuck lateral spread snugly along the flank and under the rump in full crouch.
            let knee_z_target = side * (m.chest_width * 0.80 + 0.045).max(hip_j2.z.abs() + 0.07);
            let hock_z_target = side * (m.chest_width * 0.58 + 0.045).max(hip_j2.z.abs() + 0.05);
            let f_xy_t = (femur_3d * femur_3d - (knee_z_target - hip_j2.z).powi(2)).max(0.005).sqrt();
            let t_xy_t = (tibia_3d * tibia_3d - (hock_z_target - knee_z_target).powi(2)).max(0.005).sqrt();

            // Fold femur nearly horizontally forward (+11 deg craniodorsal) and pull hock under pelvis.
            let target_ang = 11_f32.to_radians();
            let max_dy = 0.88 * t_xy_t;
            let raw_stifle_y = (hip_j2.y + f_xy_t * target_ang.sin()).min(hock.y + max_dy);
            let dy_f = (raw_stifle_y - hip_j2.y).clamp(-f_xy_t * 0.9, f_xy_t * 0.9);
            let dx_f = (f_xy_t * f_xy_t - dy_f * dy_f).max(0.001).sqrt();
            let stifle_crouch = vec3(hip_j2.x + dx_f, hip_j2.y + dy_f, knee_z_target);
            let dy_t = (stifle_crouch.y - hock.y).clamp(0., max_dy);
            let dx_t = (t_xy_t * t_xy_t - dy_t * dy_t).max(0.001).sqrt();
            let hock_crouch = vec3(stifle_crouch.x - dx_t, hock.y, hock_z_target);

            let hock2 = hock.lerp(hock_crouch, amount);
            let knee_z = stifle.z + amount * (knee_z_target - stifle.z);
            let f_xy = (femur_3d * femur_3d - (knee_z - hip_j2.z).powi(2)).max(0.005).sqrt();
            let t_xy = (tibia_3d * tibia_3d - (hock2.z - knee_z).powi(2)).max(0.005).sqrt();
            let stifle2 = joint(hip_j2, hock2, f_xy, t_xy, 1., knee_z);
            to[start] = carry3d(hip_j, stifle, hip_j2, stifle2);
            to[start + 1] = carry3d(stifle, hock, stifle2, hock2);
            to[start + 2] = Mat4::from_translation(hock2 - hock);

            // Forelimb: elbow folds backward beside the lower ribcage.
            let (glenoid, elbow, wrist) = (self.bones[start + 3].base, self.bones[start + 3].tip, self.bones[start + 4].tip);
            let glenoid2 = trunk.transform_point3(glenoid);
            let upper_3d = (elbow - glenoid).length();
            let fore_3d = (wrist - elbow).length();
            let elbow_z2 = side * (elbow.z.abs() + 0.014 * amount);
            let wrist_z2 = side * (wrist.z.abs() + 0.010 * amount);
            let u_xy = (upper_3d * upper_3d - (elbow_z2 - glenoid2.z).powi(2)).max(0.005).sqrt();
            let r_xy = (fore_3d * fore_3d - (wrist_z2 - elbow_z2).powi(2)).max(0.005).sqrt();

            // Tuck the forepaw back as the chest descends. Use the toe
            // tips, not the metatarsal joint, for the rear limit.
            let toe = self.digits(side, true).iter()
                .map(|b| b.tip.x - hock.x + hock2.x)
                .fold(f32::NEG_INFINITY, f32::max);
            let tucked = glenoid2.x - 0.72 * u_xy;
            // At full flexion a long forearm must reach forward, otherwise
            // the elbow would rise above the shoulder as the chest descends.
            let reach = (r_xy * r_xy - (glenoid2.y - ground).powi(2)).max(0.).sqrt();
            let landing = (wrist.x + amount * (tucked - wrist.x))
                .max(toe + 0.10)
                .max(glenoid2.x - u_xy + reach);
            let wrist2 = vec3(landing, ground, wrist_z2);
            let elbow2 = joint(glenoid2, wrist2, u_xy, r_xy, -1., elbow_z2);
            to[start + 3] = carry3d(glenoid, elbow, glenoid2, elbow2);
            to[start + 4] = carry3d(elbow, wrist, elbow2, wrist2);
            to[start + 5] = Mat4::from_translation(wrist2 - wrist);
        }
        for i in 19..self.bones.len() { to[i] = to[self.bones[i].parent]; }
        to
    }
    pub fn diagram(&self) -> Vec<Vertex> {
        let mut out = Vec::new();
        for (i, b) in self.bones.iter().enumerate() {
            if i == 4 || i == 5 {
                continue;
            } // Ear cartilage is drawn as a lamina.
            let d = b.tip - b.base;
            let a = d.normalize().cross(Vec3::Z).normalize();
            let c = d.normalize().cross(a);
            let ring = |j: usize| {
                let t = j as f32 * std::f32::consts::TAU / 8.;
                a * t.cos() + c * t.sin()
            };
            for j in 0..8 {
                let u = ring(j);
                let v = ring(j + 1);
                let mid = b.base + d * 0.23;
                let width = d.length().min(0.6) * 0.095;
                for (p, n) in [
                    (b.base, -d.normalize()),
                    (mid + width * u, u),
                    (mid + width * v, v),
                    (mid + width * v, v),
                    (mid + width * u, u),
                    (b.tip, d.normalize()),
                ] {
                    let mut x = vertex(p, n, vec3(0.93, 0.80, 0.58));
                    x.bind = [i as f32, i as f32, 0.];
                    out.push(x)
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn short_skin_edges_share_more_motion_without_crossing_a_gap() {
        let rig = super::Skeleton::new(&crate::species::all()[0].shape);
        let points = [
            glam::Vec3::ZERO,
            glam::Vec3::X * 0.002,
            glam::Vec3::Y * 0.020,
            glam::Vec3::Z * 0.0001,
        ];
        let anchor = |bone| [(bone, 1.), (0, 0.), (0, 0.), (0, 0.)];
        let mut skin = [anchor(0), anchor(1), anchor(2), anchor(3)];
        // The closest surface in space is disconnected. A collapsed
        // triangle must neither couple it nor introduce a nonfinite weight.
        super::diffuse(&mut skin, &[0, 1, 2, 0, 0, 3], &[false, true, true, true],
            &rig, |i| points[i]);
        assert_eq!(skin[0][0].0, 1);
        assert!(skin[0][0].1 > 0.7 && skin[0][0].1 < 0.8);
        assert!(skin[0].iter().all(|&(b,w)| b != 3 && w >= 0.));
        assert!((skin[0].iter().map(|x| x.1).sum::<f32>() - 1.).abs() < 1e-6);
        assert_eq!(skin[1..], [anchor(1), anchor(2), anchor(3)]);
    }

    #[test]
    fn thigh_pull_fades_to_shin_at_each_ankle() {
        for s in crate::species::all() {
            let rig = super::Skeleton::new(&s.shape);
            let rig = rig.settled(&rig.crouch(&s.shape, s.shape.crouch));
            for shin in [7u16, 13] {
                let bone = &rig.bones[shin as usize];
                let points = [bone.tip, bone.tip.lerp(bone.base, 0.1), bone.base];
                let mut skin = [[(shin - 1, 0.5), (shin + 1, 0.5), (0, 0.), (0, 0.)]; 3];
                super::diffuse(&mut skin, &[0, 1, 2], &[false; 3], &rig, |i| points[i]);
                let weight = |i: usize, id| skin[i].iter().filter(|p| p.0 == id).map(|p| p.1).sum::<f32>();
                assert!(weight(0, shin) > weight(1, shin) && weight(1, shin) > 0.);
                assert_eq!(weight(2, shin - 1), 0.5);
                for i in 0..3 {
                    assert_eq!(weight(i, shin + 1), 0.5);
                    assert!((skin[i].iter().map(|p| p.1).sum::<f32>() - 1.).abs() < 1e-6);
                }
                let thigh = [(shin - 1, 1.), (0, 0.), (0, 0.), (0, 0.)];
                let mut isolated = [thigh; 3];
                super::diffuse(&mut isolated, &[0, 1, 2], &[false; 3], &rig, |i| points[i]);
                assert_eq!(isolated, [thigh; 3]);
            }
        }
    }

    #[test]
    fn tail_and_hind_feet_follow_the_pelvis_through_crouch() {
        use crate::model::Morphology;
        let hare = crate::species::shape("mountain").unwrap();
        for sample in crate::species::all() {
            for share in 0..=4 {
                let m = Morphology::weighted(&[(sample.shape.clone(), 4 - share), (hare.clone(), share)]).unwrap();
                let rig = super::Skeleton::new(&m);
                let mut previous = None;
                for step in 0..=20 {
                    let to = rig.crouch(&m, step as f32 / 20.);
                    let posed = rig.settled(&to);
                    let tail = &posed.bones[18];
                    assert!(tail.base.distance(to[0].transform_point3(rig.bones[18].base)) < 1e-5);
                    assert!((tail.base.distance(tail.tip) - 2. * m.tail).abs() < 1e-5);
                    if m.limbs.tail_down == 1. {
                        assert!(tail.tip.y < tail.base.y && tail.tip.y > 0. && tail.tip.x < tail.base.x);
                    }
                    if let Some(last) = previous {
                        assert!(tail.tip.distance(last) < 0.04);
                    }
                    previous = Some(tail.tip);
                    for side in [-1., 1.] {
                        let leg = posed.limbs(side);
                        assert!(leg[0].tip.distance(leg[1].base) < 1e-4);
                        assert!(leg[1].tip.distance(leg[2].base) < 1e-4);
                        assert!((leg[2].base.y - rig.limbs(side)[2].base.y).abs() < 1e-5);
                    }
                }
            }
        }
    }

    #[test]
    fn forepaws_stay_planted_and_clear_of_hind_toes_through_crouch() {
        for s in crate::species::all() {
            let rig = super::Skeleton::new(&s.shape);
            for step in 0..=20 {
                let pose = rig.settled(&rig.crouch(&s.shape, step as f32 / 20.));
                for side in [-1., 1.] {
                    let limb = pose.limbs(side);
                    let wrist = limb[5].base;
                    assert!(limb[3].tip.distance(limb[4].base) < 1e-5, "{} elbow", s.key);
                    assert!(limb[4].tip.distance(wrist) < 1e-5, "{} wrist", s.key);
                    assert!(limb[3].tip.y <= limb[3].base.y + 1e-5, "{} elbow height", s.key);
                    assert!((wrist.y - rig.limbs(side)[5].base.y).abs() < 1e-5, "{} contact", s.key);
                    for toe in pose.digits(side, true) {
                        assert!(wrist.x - toe.tip.x >= 0.10 - 1e-5, "{} toe clearance", s.key);
                    }
                }
            }
        }
    }

    #[test]
    fn crouch_keeps_bone_lengths_and_folds_hindlimbs_forward() {
        for s in crate::species::all() {
            let rig = super::Skeleton::new(&s.shape);
            for amount in [s.shape.crouch, 1.] {
                let to = rig.crouch(&s.shape, amount);
                let crouched = rig.settled(&to);
                for i in [0usize, 1, 3, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17] {
                    let before = (rig.bones[i].tip - rig.bones[i].base).length();
                    let after = (crouched.bones[i].tip - crouched.bones[i].base).length();
                    assert!((after - before).abs() < 1e-4, "{} ({amount}) bone {i}: {before} -> {after}", s.key);
                }
                assert!(
                    (crouched.bones[0].tip - crouched.bones[1].base).length() < 1e-4,
                    "{} ({amount}) spine disconnected at waist: {:?} vs {:?}",
                    s.key,
                    crouched.bones[0].tip,
                    crouched.bones[1].base
                );
                for start in [6, 12] {
                    let upper_3d = (rig.bones[start + 3].tip - rig.bones[start + 3].base).length();
                    assert!(
                        crouched.bones[start + 3].tip.x < crouched.bones[start + 3].base.x - 0.50 * upper_3d,
                        "{} ({amount}) humerus not folded backward: {:?} -> {:?}",
                        s.key,
                        crouched.bones[start + 3].base,
                        crouched.bones[start + 3].tip,
                    );
                }
                if amount == 1. {
                    for start in [6, 12] {
                        let femur = crouched.bones[start].tip - crouched.bones[start].base;
                        assert!(femur.x > 0., "{} femur folded backward: {femur:?}", s.key);
                        let pitch = femur.y.atan2(femur.x).to_degrees();
                        assert!((-10.0..=20.0).contains(&pitch), "{} femur pitch {pitch:.1}°", s.key);
                    }
                }
            }
        }
    }
}
