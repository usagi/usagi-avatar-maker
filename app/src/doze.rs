//! Face-down sleep. Leave the seated haunches and forefeet planted,
//! lowering the rib cage between the elbows. Measure the turned muzzle
//! once per mesh so short faces and deep dewlaps need no breed switches.
use crate::{
    model::{Morphology, Vertex},
    skeleton::{angle, carry, Skeleton},
};
use glam::{Mat4, Vec3};

// Stored losslessly in the initial skin asset.
#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
pub(super) struct Fit {
    chest: f32,
    neck: f32,
    head: f32,
    disc: f32,
}

fn ease(t: f32, a: f32, b: f32) -> f32 {
    let u = ((t - a) / (b - a)).clamp(0., 1.);
    u * u * (3. - 2. * u)
}

pub(super) fn quiet(t: f32) -> f32 {
    ease(t, 0., 1.8) - ease(t, 5.05, 6.8)
}

impl Fit {
    pub fn new(rig: &Skeleton, skin: &[Vertex], m: &Morphology) -> Self {
        let b = &rig.bones;
        let waist = b[1].base;
        let shoulder = b[2].base;
        let skull = b[3].base;
        let head = -1.13 + 0.14 * m.dewlap;
        let rot = Mat4::from_rotation_z(head);
        let depth = skin
            .iter()
            .filter(|v| v.bind[0] == 3. && v.p[0] > skull.x)
            .map(|v| -rot.transform_vector3(Vec3::from_array(v.p) - skull).y)
            .fold(0., f32::max);
        let spine = shoulder - waist;
        let chord = skull - shoulder;
        let height = depth + 0.036 + 0.055 * m.dewlap;
        let target = (height - 0.025).clamp(0.38 + 0.05 * m.dewlap, shoulder.y.max(0.44));
        let chest = ((target.min(shoulder.y) - waist.y) / spine.length())
            .clamp(-1., 1.)
            .asin()
            - angle(spine);
        let pivot = carry(waist, waist, chest).transform_point3(shoulder);
        let neck = ((height - pivot.y) / chord.length())
            .clamp(-0.96, 0.96)
            .asin()
            - angle(chord);
        Self {
            chest,
            neck,
            head,
            disc: m.ear_disc,
        }
    }

    pub fn pose(&self, rig: &Skeleton, p: &mut [Mat4; 37], t: f32) -> f32 {
        if !(0.0..6.8).contains(&t) {
            return 0.;
        }
        let ramp = |a, b| ease(t, a, b);
        let lower = ramp(0.34, 2.06) - ramp(5.48, 6.8);
        let nod = 0.30 * (ramp(0., 0.86) - ramp(0.86, 1.29));
        let sleep = ramp(1.24, 2.42) - ramp(5.18, 6.54);
        let dip = nod + sleep;
        let b = &rig.bones;
        rig.lower_chest(p, self.chest * lower);
        let shoulder = b[2].base;
        let skull = b[3].base;
        let turn = self.neck * (0.58 * lower + 0.42 * dip);
        let neck = carry(shoulder, p[1].transform_point3(shoulder), turn);
        let anchor = p[2].transform_point3(skull);
        p[2] = neck * p[2];
        let head = carry(anchor, neck.transform_point3(anchor), self.head * dip);
        p[3] = head * p[3];
        for i in [4, 5] {
            let side = b[i].base.z.signum();
            let hanging = rig.ear_carriage;
            let lag = 0.09 * side;
            let ease = ramp(1.38 + lag, 2.75 + lag) - ramp(5.04 + lag, 6.48 + lag);
            let tip = (1. - hanging) * (1. - self.disc) * 0.59 - hanging * 0.65;
            let base = p[i].transform_point3(b[i].base);
            p[i] = carry(base, head.transform_point3(base), tip * ease)
                * Mat4::from_translation(base)
                * Mat4::from_rotation_x(side * (0.14 - 0.65 * hanging) * ease)
                * Mat4::from_translation(-base)
                * p[i];
        }
        0.75 * (ramp(0.12, 0.82) - ramp(0.91, 1.32)) + ramp(1.32, 2.12) - ramp(5.10, 5.83)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sleeping_muzzle_clears_the_floor() {
        for s in crate::species::all() {
            let mut m = s.shape.clone();
            for fold in [0., 1.] {
                m.dewlap = fold;
                let rest = Skeleton::new(&m);
                let to = rest.crouch(&m, m.crouch);
                let r = rest.settled(&to);
                let (mut mesh, count, end, carried) =
                    crate::model::generate_posed(&m, &rest, Some(&to), false);
                let settled = crate::Settled {
                    to: &to,
                    carried: &carried,
                    pinna_start: end,
                    rig: &r,
                };
                crate::groom_geometry(&mut mesh, count, &rest, &m, false, end, Some(&settled));
                let skin = &mesh[..count];
                let fit = Fit::new(&r, skin, &m);
                let mut p = r.pose(0., 0., 0., 0., false);
                fit.pose(&r, &mut p, 3.);
                let mut low = [10_f32; 3];
                for (i, v) in skin.iter().enumerate() {
                    let k = if i >= end {
                        1
                    } else {
                        match v.bind[0] as usize {
                            3 => 0,
                            4 | 5 => 1,
                            1 | 2 => 2,
                            _ => continue,
                        }
                    };
                    low[k] = low[k].min(crate::skinned(v, &p).y);
                }
                eprintln!("{} {} {:?}", s.key, fold, low);
                assert!((0.015..0.115).contains(&low[0]), "{} {fold} {low:?}", s.key);
                assert!(low[1] > 0. && low[1] < 3., "{} {fold} ear {low:?}", s.key);
                assert!(
                    low[2] > 0. && low[2] < 1.,
                    "{} {fold} breast {low:?}",
                    s.key
                );
            }
        }
    }

    #[test]
    fn nap_keeps_feet_planted_and_wakes_in_the_live_pose() {
        let mixed = [
            crate::species::mix(&crate::species::row(&[0, 0, 0, 0, 0, 1, 0, 0, 1])).unwrap(),
            crate::species::mix(&crate::species::row(&[0, 0, 0, 0, 0, 0, 0, 1, 1])).unwrap(),
            crate::species::mix(&vec![1; crate::species::all().len()]).unwrap(),
        ];
        let all = crate::species::all();
        for m in all.iter().map(|s| &s.shape).chain(mixed.iter()) {
            let rest = Skeleton::new(m);
            let r = rest.settled(&rest.crouch(m, m.crouch));
            // Stress the kinematic chain independently of the mesh fitting.
            let fit = Fit {
                chest: -0.33,
                neck: -1.4,
                head: -1.0,
                disc: m.ear_disc,
            };
            for folded in [false, true] {
                for f in 0..=408 {
                    let t = f as f32 / 60.;
                    let idle = r.pose_with_fold(
                        t,
                        0.,
                        0.,
                        quiet(t),
                        if folded { 1. - quiet(t) } else { 0. },
                    );
                    let mut p = idle;
                    let shut = fit.pose(&r, &mut p, t);
                    assert!((0.0..=1.).contains(&shut));
                    if (2.5..5.).contains(&t) {
                        assert_eq!(shut, 1.)
                    }
                    for (i, b) in r.bones.iter().enumerate() {
                        assert!(p[i].is_finite());
                        if f == 0 || f == 408 || matches!(i,0|6..=8|11..=14|17..=36) {
                            assert!(p[i].abs_diff_eq(idle[i], 1e-4), "{f} {i}");
                        }
                        let gap = p[i]
                            .transform_point3(b.base)
                            .distance(p[b.parent].transform_point3(b.base));
                        assert!(gap < 1e-4, "frame {f}, bone {i}, gap {gap}");
                    }
                }
            }
        }
    }
}
