//! Test each distinct jaw attachment once per trial angle, keeping the full contact search.
//! Scent marking. Set a fixed rim ahead of the forefeet. Fit the chest
//! angle to the underside of the actual muzzle as the neck reaches over
//! the rim. The ceramic bowl is preview scenery and never enters the mesh.
use crate::{
    model::{Morphology, Vertex},
    skeleton::{angle, carry, Skeleton},
};
use glam::Mat4;

// Twelve strips around a 64-sided surface of revolution in study.wgsl.
pub(super) const BOWL_VERTICES: u32 = 12 * 64 * 6;
const R: f32 = 0.305;
const STEPS: usize = 20;
fn ease(t: f32, a: f32, b: f32) -> f32 {
    let u = ((t - a) / (b - a)).clamp(0., 1.);
    u * u * (3. - 2. * u)
}
pub(super) fn quiet(t: f32) -> f32 {
    ease(t, 0., 0.7) - ease(t, 2.85, 3.8)
}

// Stored losslessly in the initial skin asset.
#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
pub(super) struct Fit {
    x: f32,
    height: f32,
    chest: [f32; STEPS + 1],
    reach: f32,
    ear: f32,
}

// Lift the nose a little as the contact moves back along the jaw.
fn orientation(u: f32) -> Mat4 {
    Mat4::from_rotation_y(0.18 - 0.36 * u) * Mat4::from_rotation_z(-0.12 + 0.32 * u)
}
impl Fit {
    pub fn new(rig: &Skeleton, skin: &[Vertex], m: &Morphology) -> Self {
        let b = &rig.bones;
        let waist = b[1].base;
        let shoulder = b[2].base;
        let skull = b[3].base;
        let spine = shoulder - waist;
        let neck = skull - shoulder;
        // Each of the 211 rim tests needs only a minimum. Duplicates
        // cannot change it. Rigid skull points need one transform; for a
        // blended seam, compare all influences as well as position.
        let mut rigid = Vec::new();
        let mut blended = Vec::new();
        let mut positions = std::collections::HashSet::new();
        let mut attachments = std::collections::HashSet::new();
        let mut length = 0.0_f32;
        for v in skin.iter().filter(|v| v.bind[0] == 3. && v.p[1] < skull.y) {
            length = length.max(v.p[0] - skull.x);
            let key = v.p.map(f32::to_bits);
            if v.bind[2] == 0. && v.extra_skin[2] == 0. && v.extra_skin[3] == 0. {
                if positions.insert(key) { rigid.push(glam::Vec3::from_array(v.p)); }
            } else if attachments.insert((key, v.bind.map(f32::to_bits), v.extra_skin.map(f32::to_bits))) {
                blended.push(v);
            }
        }
        let reach = angle(neck) - 1.10;
        let delta = |u: f32| Mat4::from_rotation_z(-reach - 0.96 * u).transform_vector3(neck);
        let target = (0.455 + 0.045 * m.dewlap).min(shoulder.y);
        let initial = ((target - waist.y) / spine.length())
            .clamp(-0.98, 0.98)
            .asin()
            - angle(spine);
        let origin = |a: f32| waist + Mat4::from_rotation_z(a).transform_vector3(spine);
        let x = (origin(initial).x + delta(0.).x + 0.66 * length).max(b[11].tip.x + 0.07) + R;
        let bottom = |u: f32, a: f32| {
            let mut pose = [Mat4::IDENTITY; 37];
            pose[1] = carry(waist, waist, a);
            pose[2] = carry(shoulder, origin(a), -reach - 0.96 * u);
            pose[3] = Mat4::from_translation(origin(a) + delta(u))
                * orientation(u)
                * Mat4::from_translation(-skull);
            let mut low = 1.;
            let points = rigid.iter().map(|&p| pose[3].transform_point3(p))
                .chain(blended.iter().map(|v| crate::skinned(v, &pose)));
            for q in points {
                let rr = (q.x - x) * (q.x - x) + q.z * q.z;
                if rr > (R - 0.019) * (R - 0.019) && rr < (R + 0.019) * (R + 0.019) && q.y < low {
                    low = q.y;
                }
            }
            low
        };
        let height = (bottom(0., initial) - 0.012).clamp(0.21, 0.435);
        let mut chest = [initial; STEPS + 1];
        for (i, a) in chest.iter_mut().enumerate() {
            let u = i as f32 / STEPS as f32;
            let (mut lo, mut hi) = (initial - 0.14, initial + 0.52);
            for _ in 0..10 {
                let mid = (lo + hi) * 0.5;
                if bottom(u, mid) > height + 0.012 {
                    hi = mid;
                } else {
                    lo = mid;
                }
            }
            *a = (lo + hi) * 0.5;
        }
        Self {
            x,
            height,
            chest,
            reach,
            ear: (1. - 0.85 * m.ear_disc) * (1. - 1.45 * rig.ear_carriage),
        }
    }

    pub fn pose(&self, rig: &Skeleton, p: &mut [Mat4; 37], t: f32) -> [f32; 4] {
        let visible = ease(t, 0., 0.33) - ease(t, 3.45, 3.8);
        let prop = [self.x, self.height, R, visible];
        if !(0.0..3.8).contains(&t) {
            return prop;
        }
        let approach = ease(t, 0.33, 1.25) - ease(t, 2.5, 3.64);
        let u = ease(t, 1.25, 2.17) - ease(t, 2.52, 3.54);
        let f = u * STEPS as f32;
        let i = (f as usize).min(STEPS - 1);
        let pitch = self.chest[i] + (self.chest[i + 1] - self.chest[i]) * (f - i as f32);
        // Lift away with the neck. Extra shoulder lift here can exceed
        // the reach of a compact forearm while its wrist is still planted.
        rig.lower_chest(p, pitch * approach);
        let release = 0.43 * (ease(t, 2.17, 2.5) - ease(t, 2.5, 3.48));
        let shoulder = rig.bones[2].base;
        let skull = rig.bones[3].base;
        let neck = carry(
            shoulder,
            p[1].transform_point3(shoulder),
            -self.reach * approach - 0.96 * u + release,
        );
        let pivot = p[2].transform_point3(skull);
        p[2] = neck * p[2];
        let tilt = 0.18 * (ease(t, 0.3, 0.87) - ease(t, 0.87, 1.25));
        let turn = Mat4::from_rotation_y(0.18 * approach - 0.36 * u)
            * Mat4::from_rotation_z(-0.12 * approach + 0.32 * u - tilt);
        let head = Mat4::from_translation(neck.transform_point3(pivot))
            * turn
            * Mat4::from_translation(-pivot);
        p[3] = head * p[3];
        for j in [4, 5] {
            let side = rig.bones[j].base.z.signum();
            let base = p[j].transform_point3(rig.bones[j].base);
            let lag = 0.08 * side;
            let listen = ease(t, 0.49 + lag, 1.18 + lag) - ease(t, 1.55 + lag, 2.42 + lag);
            let rotation = Mat4::from_rotation_z(self.ear * (0.22 * u - 0.14 * listen));
            p[j] = head
                * Mat4::from_translation(base)
                * rotation
                * Mat4::from_translation(-base)
                * p[j];
        }
        prop
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chin_crosses_rim_with_feet_planted() {
        for s in crate::species::all() {
            check(&s.key, &s.shape);
        }
    }

    #[test]
    fn mixed_faces_and_dewlaps_reach_the_rim() {
        for (weights, fold) in [
            (crate::species::row(&[0, 0, 0, 0, 0, 1, 0, 0, 1]), 0.5),
            (crate::species::row(&[0, 0, 0, 0, 1, 0, 0, 0, 1]), 1.0),
            (vec![1; crate::species::all().len()], 0.5),
            (crate::species::row(&[0, 0, 0, 0, 0, 0, 0, 1, 0]), 1.0),
        ] {
            let mut m = crate::species::mix(&weights).unwrap();
            m.dewlap = fold;
            check(&format!("{weights:?} {fold}"), &m);
        }
    }

    fn check(key: &str, m: &Morphology) {
        let rest = Skeleton::new(m);
        let to = rest.crouch(m, m.crouch);
        let rig = rest.settled(&to);
        let (mut mesh, count, end, carried) =
            crate::model::generate_posed(m, &rest, Some(&to), false);
        let settled = crate::Settled {
            to: &to,
            carried: &carried,
            pinna_start: end,
            rig: &rig,
        };
        crate::groom_geometry(&mut mesh, count, &rest, m, false, end, Some(&settled));
        let fit = Fit::new(&rig, &mesh[..end], m);
        let jaw: Vec<_> = mesh[..end]
            .iter()
            .filter(|v| v.bind[0] == 3. && v.p[1] < rig.bones[3].base.y)
            .collect();
        let mut low = 1f32;
        let mut high = -1f32;
        for f in 0..=228 {
            let t = f as f32 / 60.;
            let idle = rig.pose(t, 0., 0., quiet(t), false);
            let mut p = idle;
            fit.pose(&rig, &mut p, t);
            for (i, b) in rig.bones.iter().enumerate() {
                assert!(p[i].is_finite());
                if f == 0 || f == 228 || matches!(i,0|6..=8|11..=14|17..=36) {
                    assert!(p[i].abs_diff_eq(idle[i], 1e-4), "{} {f} {i}", key);
                }
                assert!(
                    p[i].transform_point3(b.base)
                        .distance(p[b.parent].transform_point3(b.base))
                        < 1e-4,
                    "{} {f} {i}",
                    key
                );
            }
            if (75..=130).contains(&f) {
                let gap = jaw
                    .iter()
                    .map(|v| crate::skinned(v, &p))
                    .filter(|v| ((v.x - fit.x).hypot(v.z) - R).abs() < 0.019)
                    .map(|v| v.y - fit.height)
                    .fold(1., f32::min);
                low = low.min(gap);
                high = high.max(gap);
            }
        }
        assert!(low > -0.01 && high < 0.04, "{key} rim gap {low}..{high}");
    }
}
