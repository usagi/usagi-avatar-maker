//! The preview and exported child joints share a pivot and lengthwise falloff. The ordinary ear bone
//! still holds the cuff. Blend a second rotation along the blade, using
//! its original length coordinate even when the tip hangs below the root.
//! Evaluate from action time alone so scrubbing cannot change the result.
use crate::{skeleton::Skeleton, wash, BodyAction};
use glam::{Mat4, Vec3};

pub(crate) const NAMES: [&str; 2] = ["EarFlex.L", "EarFlex.R"];

pub(crate) fn pivot(base: Vec3, tip: Vec3) -> Vec3 {
    base.lerp(tip, 0.4)
}

// Keep in step with smoothstep(0.30, 1., ocular.y) in the vertex shader.
pub(crate) fn weight(u: f32) -> f32 {
    let x = ((u - 0.30) / 0.70).clamp(0., 1.);
    x * x * (3. - 2. * x)
}

fn pulse(t: f32, a: f32, b: f32, c: f32) -> f32 {
    let ramp = |x: f32| {
        let u = x.clamp(0., 1.);
        u * u * (3. - 2. * u)
    };
    ramp((t - a) / (b - a)) - ramp((t - b) / (c - b))
}

pub(crate) fn offsets(rig: &Skeleton, pose: &[Mat4; 37], action: BodyAction, t: f32) -> [Mat4; 2] {
    let h = rig.ear_carriage;
    let partial = 4. * h * (1. - h);
    if partial == 0. || !matches!(action, BodyAction::Rear | BodyAction::Wash) {
        return [Mat4::ZERO; 2];
    }
    std::array::from_fn(|j| {
        let ear = &rig.bones[4 + j];
        let scale = (ear.base.distance(ear.tip) / 0.65).clamp(0.5, 1.25);
        let bend = if matches!(action, BodyAction::Rear) {
            // The tip trails the rise and descent, then follows the nose.
            0.13 * pulse(t, 0.14, 0.68, 0.99) - 0.055 * pulse(t, 0.99, 1.10, 1.42)
                + 0.065 * pulse(t, 1.47, 1.89, 2.31)
                - 0.11 * pulse(t, 2.65, 3.15, 3.6)
        } else {
            // While grasped, keep the fitted palm and blade together.
            // The distal part catches up after the base springs back.
            let free = t - wash::START[j] - 1.30;
            0.15 * pulse(free, 0., 0.085, 0.18) - 0.07 * pulse(free, 0.18, 0.255, 0.38)
        };
        if bend == 0. {
            return Mat4::ZERO;
        }
        let root = pose[4 + j];
        let pivot = root.transform_point3(pivot(ear.base, ear.tip));
        let angle = bend * partial * scale * ear.base.z.signum();
        Mat4::from_translation(pivot)
            * Mat4::from_rotation_x(angle)
            * Mat4::from_translation(-pivot)
            * root
            - root
    })
}

#[cfg(test)]
pub(crate) fn point(v: &crate::model::Vertex, pose: &[Mat4], offsets: &[Mat4; 2]) -> glam::Vec3 {
    let p = crate::skinned(v, pose);
    let [a, b, _] = v.bind;
    let [_, u, tag] = v.eye_uv_side;
    if a != 3. || !matches!(b, 4. | 5.) || tag > 0. || u <= 0.30 {
        return p;
    }
    let delta = offsets[b as usize - 4] * glam::Vec3::from_array(v.p).extend(1.);
    p + delta.truncate() * weight(u)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{export::ExportModel, species};

    #[test]
    fn exported_blades_follow_preview_without_remapping_shoulders_or_digits() {
        let n = species::all().len();
        // Each body stands alone, so they are checked side by side.
        let check = |body: usize| {
            let mut rows = vec![0; n * 3];
            rows[body] = 100;
            let pct = [25, 40, 50, 60, 75, 50, 40, 60, 50, 40, 50, 60, 50, 50, 60][body];
            rows[n + 1] = 100 - pct;
            rows[n + 7] = pct;
            rows[2 * n + if body % 2 == 0 { 1 } else { 7 }] = 100;
            let m = species::design(&rows).unwrap();
            let rig = Skeleton::new(&m);
            let settled = rig.settled(&rig.crouch(&m, m.crouch));
            for standing in [false, true] {
                let model = if standing {
                    ExportModel::build_standing(&m, 8000)
                } else {
                    ExportModel::build(&m, 8000)
                };
                let first = rig.bones.len();
                assert_eq!(model.bones.len(), first + 2);
                if let Some(s) = &model.stance {
                    let back = s.back();
                    assert_eq!(s.index.len(), first + 2);
                    for i in 0..first {
                        assert_eq!(s.index[i] as usize, i + 1);
                    }
                    for (j, name) in NAMES.iter().enumerate() {
                        let parent = s.index[4 + j] as usize;
                        let child = s.index[first + j] as usize;
                        assert_eq!(s.bones[child].0, *name);
                        assert_eq!(s.bones[child].1, parent as i32);
                        assert_eq!(s.bones[child].2, s.bones[parent].3);
                        assert_eq!(back[parent], back[child]);
                        assert!(!s.human.iter().any(|(_, b)| b == name));
                    }
                }
                let ears = model.parts.iter().find(|p| p.name == "ears").unwrap();
                let mut count = [0; 2];
                for part in &model.parts {
                    for weights in &part.skin {
                        assert!((weights.iter().map(|x| x.1).sum::<f32>() - 1.).abs() < 1e-5);
                        for &(id, w) in weights {
                            assert!(w >= 0. && (id as usize) < model.bones.len());
                            if id as usize >= first && w > 0. {
                                assert_eq!(part.name, "ears");
                                count[id as usize - first] += 1;
                            }
                        }
                    }
                }
                assert!(count.iter().all(|&x| x > 5));
                if standing {
                    continue;
                }
                for (action, t) in [
                    (BodyAction::Rear, 0.68),
                    (BodyAction::Wash, 1.81),
                    (BodyAction::Wash, 2.66),
                    (BodyAction::Wash, 4.18),
                    (BodyAction::Rest, 0.),
                ] {
                    let mut p = settled.pose(0., 0., 0., 0., false);
                    match action {
                        BodyAction::Rear => {
                            settled.rear(&mut p, t);
                        }
                        BodyAction::Wash => {
                            settled.wash(&mut p, t, m.ear_disc);
                        }
                        _ => {}
                    }
                    let flex = offsets(&settled, &p, action, t);
                    let mut matrices = p.to_vec();
                    for j in 0..2 {
                        let (parent, base, _) = model.bones[first + j];
                        assert_eq!(parent, 4 + j);
                        let child = p[parent] + flex[j];
                        assert!(
                            child
                                .transform_point3(base)
                                .distance(p[parent].transform_point3(base))
                                < 1e-5
                        );
                        matrices.push(child);
                    }
                    for (v, skin) in ears.vertices.iter().zip(&ears.skin) {
                        let actual: Vec3 = skin
                            .iter()
                            .map(|&(i, w)| {
                                matrices[i as usize].transform_point3(Vec3::from(v.p)) * w
                            })
                            .sum();
                        assert!(
                            actual.distance(point(v, &p, &flex)) < 1e-5,
                            "body {body} at {t}"
                        );
                    }
                }
            }
        };
        std::thread::scope(|s| { for body in 0..n { s.spawn(move || check(body)); } });
    }
}
