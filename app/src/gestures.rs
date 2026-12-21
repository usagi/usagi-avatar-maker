//! With generation-timing, record each contact fit separately in the worker.
//! Fit gestures to the seated skin, before triangle reduction or Humanoid
//! conversion. Playback and Unity sampling share contacts, prop dimensions and timing.
use crate::{
    chin, doze,
    model::{Morphology, Vertex},
    skeleton::Skeleton,
    wash, BodyAction,
};
use glam::Mat4;

// Stored losslessly in the initial skin asset.
#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct Fit {
    stretch_drop: f32,
    wash: wash::Fit,
    chin: chin::Fit,
    doze: doze::Fit,
    stretch_tuck: f32,
}

impl Fit {
    pub fn new(rig: &Skeleton, m: &Morphology, mesh: &[Vertex], pinna: usize) -> Self {
        crate::timed("drop");
        let stretch_drop = crate::stretch_drop(rig, mesh);
        crate::timed("stretch_tuck");
        let stretch_tuck = crate::stretch_tuck(rig, mesh, stretch_drop);
        crate::timed("wash");
        let wash = wash::Fit::new(rig, m.ear_disc, &mesh[..pinna], &mesh[pinna..]);
        crate::timed("chin");
        let chin = chin::Fit::new(rig, &mesh[..pinna], m);
        crate::timed("doze");
        let doze = doze::Fit::new(rig, mesh, m);
        Self { stretch_drop, stretch_tuck, wash, chin, doze }
    }
    pub fn apply(
        &self,
        rig: &Skeleton,
        m: &Morphology,
        pose: &mut [Mat4; 37],
        action: BodyAction,
        action_time: f32,
    ) -> (f32, f32, Option<[f32; 4]>) {
        let mut prop = None;
        let (rise, squint) = match action {
            BodyAction::Rear => (rig.rear(pose, action_time), 0.),
            BodyAction::Thump => {
                rig.thump(pose, action_time);
                (0., 0.)
            }
            BodyAction::Wash => rig.wash_fitted(pose, action_time, m.ear_disc, &self.wash),
            BodyAction::Stretch => (
                0.,
                rig.stretch(
                    pose,
                    action_time,
                    self.stretch_drop,
                    m.limbs.long_leg,
                    self.stretch_tuck,
                ),
            ),
            BodyAction::Doze => (0., self.doze.pose(rig, pose, action_time)),
            BodyAction::Chin => {
                let bowl = self.chin.pose(rig, pose, action_time);
                prop = Some(bowl);
                (0., 0.)
            }
            BodyAction::Kick => {
                rig.kick(pose, action_time, m.ear_disc);
                (0., 0.)
            }
            BodyAction::Mount => {
                let cushion = rig.mount(pose, action_time, m.dewlap);
                prop = Some(cushion);
                (0., 0.)
            }
            BodyAction::Rest => (0., 0.),
        };
        (rise, squint, prop)
    }
}

// Frame counts exclude the last sample. Preserve short impulses and the
// release of each ear at 60 Hz, without accumulating a floating clock.
const FPS: u32 = 60;
const CLIPS: [(BodyAction, &str, u32); 8] = [
    (BodyAction::Rear, "Rabbit Rear", 216),
    (BodyAction::Wash, "Rabbit Wash", 336),
    (BodyAction::Thump, "Rabbit Thump", 87),
    (BodyAction::Stretch, "Rabbit Stretch", 384),
    (BodyAction::Doze, "Rabbit Doze", 408),
    (BodyAction::Chin, "Rabbit Chin Rub", 228),
    (BodyAction::Kick, "Rabbit Kick", 111),
    (BodyAction::Mount, "Rabbit Mount", 204),
];

fn seated(m: &Morphology) -> (Skeleton, Fit) {
    let rest = Skeleton::new(m);
    let to = rest.crouch(m, m.crouch);
    let mut rig = rest.settled(&to);
    let (mut mesh, end, start, carried) = crate::model::generate_posed(m, &rest, Some(&to), false);
    let placement = crate::Settled {
        to: &to,
        carried: &carried,
        pinna_start: start,
        rig: &rig,
    };
    crate::prepare_skin(
        &mut mesh[..end],
        end,
        &rest,
        m,
        false,
        start,
        Some(&placement),
    );
    rig.fit_stretch_sole(&mesh[..end]);
    let fit = Fit::new(&rig, m, &mesh[..end], start);
    (rig, fit)
}

// Each frame contains blink and seated joint world positions and rotations.
// Human retargeting stays separate: only the quadruped mesh plays these clips.
pub(crate) fn write_clips(model: &crate::export::ExportModel, out: &mut Vec<u8>) {
    use glam::Quat;
    let m = &model.morphology;
    let (rig, fit) = seated(m);
    out.extend((CLIPS.len() as u32).to_le_bytes());
    for (action, name, steps) in CLIPS {
        out.push(name.len() as u8);
        out.extend(name.as_bytes());
        out.extend(FPS.to_le_bytes());
        out.extend((steps + 1).to_le_bytes());
        let mut prop_samples = Vec::new();
        for k in 0..=steps {
            let t = k as f32 / FPS as f32;
            // A stationary idle layer makes the endpoints interchangeable.
            let mut pose = rig.pose(0., 0., 0., 0., false);
            let (_, blink, prop) = fit.apply(&rig, m, &mut pose, action, t);
            if let Some([x, height, radius, scale]) = prop {
                // The support is stationary. Only its visibility changes.
                if k == 0 {
                    for value in [x, height, radius] { prop_samples.extend(value.to_le_bytes()); }
                }
                prop_samples.extend(scale.to_le_bytes());
            }
            let flex = crate::pinna_motion::offsets(&rig, &pose, action, t);
            out.extend(blink.clamp(0., 1.).to_le_bytes());
            for i in 0..model.bones.len() {
                let (base, motion) = if i < rig.bones.len() {
                    (rig.bones[i].base, pose[i])
                } else {
                    let j = i - rig.bones.len();
                    let ear = &rig.bones[4 + j];
                    (
                        crate::pinna_motion::pivot(ear.base, ear.tip),
                        pose[4 + j] + flex[j],
                    )
                };
                let p = motion.transform_point3(base);
                let q = Quat::from_mat4(&motion).normalize();
                for x in p.to_array().into_iter().chain(q.to_array()) {
                    out.extend(x.to_le_bytes());
                }
            }
        }
        out.push(u8::from(!prop_samples.is_empty()));
        out.extend(prop_samples);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::species;

    #[test]
    fn folded_forelegs_keep_preview_motion_after_reduction() {
        use glam::Vec3;
        let n = species::all().len();
        let mut rows = vec![0; 3 * n];
        rows[8] = 60;
        rows[5] = 40;
        rows[n + 1] = 60;
        rows[n + 7] = 40;
        rows[2 * n + 1] = 100;
        let m = species::design(&rows).unwrap();
        let model = crate::export::ExportModel::build(&m, crate::EXPORT_TRIANGLES);
        let body = model.parts.iter().find(|p| p.name == "body").unwrap();
        let (rig, fit) = seated(&m);
        assert!(model.triangles() <= crate::EXPORT_TRIANGLES);
        for (action, frame, limit) in [
            (BodyAction::Stretch, 192, 0.09),
            (BodyAction::Chin, 114, 0.09),
            (BodyAction::Wash, 109, 0.07),
            (BodyAction::Wash, 201, 0.07),
            (BodyAction::Rear, 110, 0.06),
        ] {
            let mut pose = rig.pose(0., 0., 0., 0., false);
            fit.apply(&rig, &m, &mut pose, action, frame as f32 / FPS as f32);
            // Sample the same surface region even if a collapse changes
            // the number of vertices. Compare the tail of the distribution.
            let arm = |k: usize| body.skin[k].iter().any(|&(b, w)| {
                matches!(b, 9..=11 | 15..=17) && w > 0.01
            });
            let p = |k: usize| Vec3::from_array(body.vertices[k].p);
            let q = |k: usize| body.skin[k].iter().map(|&(b, w)| {
                pose[b as usize].transform_point3(p(k)) * w
            }).sum::<Vec3>();
            let mut edges = std::collections::BTreeSet::new();
            for tri in body.indices.chunks_exact(3) {
                for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                    let (i, j) = (tri[a] as usize, tri[b] as usize);
                    if arm(i) || arm(j) { edges.insert((i.min(j), i.max(j))); }
                }
            }
            let mut growth: Vec<_> = edges.iter().map(|&(i, j)| {
                q(i).distance(q(j)) - p(i).distance(p(j))
            }).collect();
            growth.sort_by(f32::total_cmp);
            let p99 = growth[99 * growth.len() / 100];
            assert!(p99 < limit, "frame {frame} p99 {p99}");
            let mut checked = 0;
            for (v, skin) in body.vertices.iter().zip(&body.skin) {
                let fore = |b: u16| matches!(b, 9..=11 | 15..=17);
                if !fore(v.bind[0] as u16) && !skin.iter().any(|&(b, w)| fore(b) && w > 0.) {
                    continue;
                }
                let p = Vec3::from_array(v.p);
                let exported: Vec3 = skin.iter().map(|&(b, w)| {
                    pose[b as usize].transform_point3(p) * w
                }).sum();
                assert!(exported.distance(crate::skin_at(v, &pose, p)) < 1e-5);
                checked += 1;
            }
            assert!(checked > 100);
        }
    }

    #[test]
    fn sampled_actions_are_finite_and_return_on_all_bodies() {
        let n = species::all().len();
        for (body, sample) in species::all().iter().enumerate() {
            let mut rows = vec![0; 3 * n];
            rows[body] = 60;
            rows[(body + 1) % n] += 40;
            let pct = [25, 40, 50, 60, 75][body % 5];
            rows[n + 7] = pct;
            rows[n + 1] = 100 - pct;
            rows[2 * n + if body % 2 == 0 { 1 } else { 7 }] = 100;
            for m in [&sample.shape, &species::design(&rows).unwrap()] {
                let (rig, fit) = seated(m);
                let rest = rig.pose(0., 0., 0., 0., false);
                for (action, name, steps) in CLIPS {
                    let mut peak = 0f32;
                    for k in 0..=steps {
                        let t = k as f32 / FPS as f32;
                        let mut p = rest;
                        let (_, lid, _) = fit.apply(&rig, m, &mut p, action, t);
                        assert!(lid.is_finite() && p.iter().all(|x| x.is_finite()));
                        let delta = crate::pinna_motion::offsets(&rig, &p, action, t);
                        assert!(delta.iter().all(|x| x.is_finite()));
                        if k == 0 || k == steps {
                            assert!(
                                p.iter().zip(rest).all(|(a, b)| a.abs_diff_eq(b, 1e-4)),
                                "{name} {body} frame {k}"
                            );
                            assert_eq!(delta, [Mat4::ZERO; 2]);
                        }
                        for d in delta {
                            peak =
                                peak.max(d.x_axis.length() + d.y_axis.length() + d.z_axis.length());
                        }
                    }
                    assert_eq!(
                        peak > 0.,
                        matches!(action, BodyAction::Rear | BodyAction::Wash)
                            && m.ear_carriage > 0.
                            && m.ear_carriage < 1.
                    );
                }
            }
        }
    }
}
