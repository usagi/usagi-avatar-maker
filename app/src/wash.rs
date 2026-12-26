//! Stop the slide where a short arm runs out, before the pad is dragged into the ear.
//! Let a partly supported ear settle once after the paw lets go.
//! Round a partially supported ear earlier and keep the fingers curled along its bow.
//! Ear washing from a seated rise. The chin dips before the paws meet;
//! the back rounds over the seated pelvis as each paw draws an ear down.
//! The head presents one ear at a time. Eyelids follow the paw across the cheek.
//! Round the free rim of a hanging ear with the wrist behind the fingers.
//! Guide the pad along the moving ear, then clear its curved outer surface
//! with a second arm solve from sampled skin on the fitted rabbit, keeping
//! the wrist within reach of the two individual arm segments. Alternate
//! short muzzle rubs with wrist rotation and flexion around each knuckle.
use crate::skeleton::Skeleton;
use glam::{vec3, Mat4, Quat, Vec3};

fn ease(t: f32, a: f32, b: f32) -> f32 {
    let u = ((t - a) / (b - a)).clamp(0., 1.);
    u * u * (3. - 2. * u)
}

fn turn(p: Vec3, q: Vec3, r: Quat) -> Mat4 {
    Mat4::from_translation(q) * Mat4::from_quat(r) * Mat4::from_translation(-p)
}

#[derive(Default)]
struct Stroke {
    lid: f32,
    lean: f32,
    catch: f32,
    slide: f32,
}

impl Stroke {
    fn at(t: f32) -> Self {
        Self {
            // Narrow the eye as the paw crosses the cheek. Let it open
            // as the paw slides off, before the head finishes straightening.
            lid: ease(t, 0.14, 0.44) - ease(t, 0.76, 1.18),
            lean: ease(t, 0., 0.43) - ease(t, 0.85, 1.38),
            catch: ease(t, 0.04, 0.48) - ease(t, 0.96, 1.30),
            slide: ease(t, 0.48, 0.97),
        }
    }
}

// Sample the settled surfaces once. Retain the actual bind weights, including
// the ear hinge and curled toes. No contact state passes between frames.
struct Samples {
    sides: [(Vec<crate::model::Vertex>, Vec<crate::model::Vertex>); 2],
}
impl Samples {
    pub fn new(body: &[crate::model::Vertex], ears: &[crate::model::Vertex]) -> Self {
        fn sample(
            input: &[crate::model::Vertex],
            keep: impl Fn(&crate::model::Vertex) -> bool,
        ) -> Vec<crate::model::Vertex> {
            let mut seen = std::collections::HashSet::new();
            input
                .iter()
                .filter(|v| keep(v) && seen.insert(v.p.map(|x| (x * 32.).round() as i32)))
                .copied()
                .collect()
        }
        Self {
            sides: std::array::from_fn(|j| {
                let wrist = (10 + 6 * j) as u8;
                let digit = (23 + 9 * j) as u8;
                let paw = sample(body, |v| {
                    v.bind[..2].iter().any(|&k| {
                        let k = k as u8;
                        (wrist..=wrist + 1).contains(&k) || (digit..digit + 5).contains(&k)
                    })
                });
                let ear = sample(ears, |v| v.bind[1] == (4 + j) as f32);
                (paw, ear)
            }),
        }
    }

    fn clearance(&self, j: usize, pose: &[Mat4; 37], outward: Vec3, hang: f32) -> f32 {
        let (paw, ear) = &self.sides[j];
        let blade: Vec<_> = ear.iter().map(|v| crate::skinned(v, pose)).collect();
        let mut push = 0_f32;
        let mut palm = 0_f32;
        // The rounded arch can fall between samples in both tangent
        // directions. Reserve the paraboloid drop at half a grid cell
        // along each, fading out at the two established ear postures.
        let arch = 4. * hang * (1. - hang);
        let clearance = 0.018 + arch * 12. * 2. / (64. * 64.);
        for v in paw {
            // Limit how much the forearm can pull the palm off a pendant ear.
            let proximal = v.bind[0] < (11 + 6 * j) as f32;
            let point = crate::skinned(v, pose);
            for &surface in &blade {
                let d = surface - point;
                let depth = d.dot(outward);
                // A local paraboloid interpolates between samples. Distant
                // points off the approach line cannot lift the hand.
                let lateral = d - outward * depth;
                let gap = depth + clearance - 12. * lateral.length_squared();
                push = push.max(gap);
                if !proximal {
                    palm = palm.max(gap);
                }
            }
        }
        let margin = 0.100 + (0.23 - 0.100) * (1. - hang);
        push.min(palm + margin).min(0.23)
    }
}

// Anticipate a sweeping ear instead of snapping the wrist out at the
// first crossing. Fit once per geometry. Playback and scrubbing read the
// same short curves and never scan vertices in the animation loop.
pub(crate) const START: [f32; 2] = [2.79, 1.27];
const HZ: f32 = 30.;
const N: usize = 40;
// Stored losslessly in the initial skin asset.
#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct Fit([[f32; N]; 2]);

impl Fit {
    pub fn new(
        rig: &Skeleton,
        disc: f32,
        body: &[crate::model::Vertex],
        ears: &[crate::model::Vertex],
    ) -> Self {
        let samples = Samples::new(body, ears);
        Self(std::array::from_fn(|j| {
            let mut curve = [0f32; N];
            for (i, value) in curve.iter_mut().enumerate() {
                let t = START[j] + i as f32 / HZ;
                let mut pose = rig.pose(0., 0., 0., 0., false);
                rig.solve_wash(&mut pose, t, disc, true, |side, trial, normal| {
                    *value = samples.clearance(side, trial, normal, rig.ear_carriage);
                    0.
                });
            }
            // Bound the approach speed in both directions, keeping the
            // peak clearance. Never carry displacement beyond the stroke.
            for i in 1..N {
                curve[i] = curve[i].max(curve[i - 1] - 0.038);
            }
            for i in (0..N - 1).rev() {
                curve[i] = curve[i].max(curve[i + 1] - 0.038);
            }
            curve
        }))
    }
    fn at(&self, j: usize, t: f32) -> f32 {
        let u = ((t - START[j]) * HZ).clamp(0., (N - 1) as f32);
        let i = (u as usize).min(N - 2);
        self.0[j][i] + (self.0[j][i + 1] - self.0[j][i]) * (u - i as f32)
    }
}

impl Skeleton {
    #[cfg(test)]
    pub(crate) fn wash(&self, p: &mut [Mat4; 37], t: f32, disc: f32) -> (f32, f32) {
        self.solve_wash(p, t, disc, false, |_, _, _| 0.)
    }

    pub(crate) fn wash_fitted(
        &self,
        p: &mut [Mat4; 37],
        t: f32,
        disc: f32,
        fit: &Fit,
    ) -> (f32, f32) {
        self.solve_wash(p, t, disc, true, |j, _, _| fit.at(j, t))
    }

    fn solve_wash(
        &self,
        p: &mut [Mat4; 37],
        t: f32,
        disc: f32,
        fitted: bool,
        mut clearance: impl FnMut(usize, &[Mat4; 37], Vec3) -> f32,
    ) -> (f32, f32) {
        // Stay seated on the haunches. Stop partway up and retrace the
        // same path after both strokes, before the forepaws take weight.
        let lift = 0.66 * (ease(t, 0., 1.02) - ease(t, 4.58, 5.6));
        let rise = self.lift_chest(p, lift, true);
        let gather = ease(t, 0.54, 1.09) - ease(t, 4.42, 5.02);
        if gather == 0. {
            return (rise, 0.);
        }
        let strokes = START.map(|start| Stroke::at(t - start));
        let lean = strokes[1].lean - strokes[0].lean;
        let b = &self.bones;
        let neck = p[2].transform_point3(b[2].base);
        let bow = turn(neck, neck, Quat::from_rotation_z(-0.48 * gather));
        for m in &mut p[2..6] {
            *m = bow * *m;
        }
        let skull = p[3].transform_point3(b[3].base);
        let nod = Quat::from_rotation_x(0.64 * lean)
            * Quat::from_rotation_y(0.24 * lean)
            * Quat::from_rotation_z(-0.08 * gather + 0.18 * lean.abs());
        let tilt = turn(skull, skull, nod);
        for m in &mut p[3..6] {
            *m = tilt * *m;
        }
        for (j, stroke) in strokes.iter().enumerate() {
            let side = if j == 0 { -1. } else { 1. };
            let ear = 4 + j;
            let base = p[ear].transform_point3(b[ear].base);
            let axis = p[ear].transform_vector3(b[ear].tip - b[ear].base);
            let down = self.ear_carriage;
            let guide = vec3(
                0.92 - 0.50 * down,
                -0.58 - 0.21 * stroke.slide - 0.24 * down,
                side * (0.46 - 0.24 * stroke.slide),
            )
            .normalize();
            let arc = Quat::from_rotation_arc(axis.normalize_or(Vec3::Y), guide);
            // Only the released blade recoils, opposite the pull. Ease both
            // ends to leave the contact interval and the next stroke intact.
            let free = t - START[j] - 1.30;
            let recoil = ease(free, 0., 0.10) - ease(free, 0.10, 0.29);
            let amount = stroke.catch - 0.06 * recoil * 4. * down * (1. - down);
            let bend = Quat::IDENTITY.slerp(arc, amount);
            p[ear] = turn(base, base, bend) * p[ear];

            // Approach from outside the cheek. On release return to the
            // mouth instead of following the ear as it springs upright.
            let other = strokes[1 - j].catch;
            let beat = (t - 1.28) * std::f32::consts::TAU / 0.38;
            let rub = side * beat.sin() * (1. - other) * (1. - stroke.catch);
            let tuck = other * (1. - strokes[1 - j].slide);
            let pad = skull
                + vec3(
                    0.31 + 0.026 * rub - 0.055 * tuck,
                    -0.39 + 0.046 * rub - 0.078 * tuck,
                    side * (0.081 + 0.026 * other),
                );
            let stroke_dir = arc * axis;
            let along = 0.30 + 0.54 * stroke.slide;
            // A pendant blade bows out beyond the straight bone axis;
            // a short round pinna sits closer to the scalp.
            let offset = vec3(0.055, 0., side * 0.065) * (1. + 0.52 * down - 0.20 * disc);
            // Follow the taper toward the end of a hanging ear, after
            // clearing the wider fold near the cheek.
            let taper = 0.014 * down * ease(stroke.slide, 0.55, 0.90);
            let contact = base + stroke_dir * along + offset - vec3(1., 0., side) * taper;
            // On approach first round the free edge, then raise the
            // palm. A straight lift crosses the lower rim before contact.
            let arch = 4. * down * (1. - down);
            let around = if fitted {
                // The arch also widens the path needed to pass the rim.
                (down + arch) * (1. - stroke.slide)
            } else {
                0.
            };
            let arc_out =
                (0.31 + axis.length().min(0.55) * around) * stroke.catch * (1. - stroke.catch);
            let aim = pad.lerp(contact, stroke.catch) + Vec3::Z * (side * arc_out);
            let cup = vec3(-0.65 + 0.18 * rub, 0.70 - 0.42 * tuck, -side * 0.14);
            let sweep = vec3(
                -0.36 - 0.37 * stroke.slide,
                0.89 - 0.20 * stroke.slide,
                -side * 0.49,
            );
            let contact_weight = if fitted {
                ease(stroke.catch, 0., 0.8)
            } else {
                0.
            };
            // Open the elbow around a pendant blade instead of levering the
            // palm away. Present the side of the fingers during catch/release.
            let open = down * contact_weight;
            let edge = 4. * stroke.catch * (1. - stroke.catch);
            // Curl the fingers over the outside of the blade. This puts
            // the wrist outboard without shifting the contact up the face.
            // A bowed blade projects farther out at the middle. Keep the
            // fingers hooked as they slide, so the wrist stays within reach.
            let hook = open * (1. - stroke.slide) * down
                + arch * contact_weight * (0.36 + 0.54 * stroke.slide);
            let finger = (cup.lerp(sweep, stroke.catch)
                + vec3(1.03, -0.29, -side * 0.17) * hook
                + Vec3::Z * side * contact_weight * (0.28 * edge + 0.22 * stroke.slide))
                .normalize();
            let grip = stroke.catch * (1. - stroke.slide);
            let roll = side * (0.46 + 0.34 * stroke.catch + 0.12 * rub);
            let curl = 0.23 + 0.16 * rub + 0.21 * grip + 0.15 * tuck;
            let wrist = aim - finger * 0.17;
            let mut target = wrist;
            if fitted && stroke.catch > 0. {
                let mut trial = *p;
                self.wash_arm(&mut trial, j, wrist, finger, gather, roll, curl, open);
                // A hanging blade faces the flank. Clear it sideways;
                // pushing forward here would straighten the arm again.
                let outward = vec3(0.42 * (1. - down), 0., side).normalize();
                let push = clearance(j, &trial, outward);
                // Clear the lower rim before the palm turns onto a hanging
                // ear. At half catch the fingers are already alongside it.
                let approach = (down + 0.5 * arch).min(1.) * (1. - stroke.slide);
                let clearance_weight = ease(stroke.catch, 0., 0.8 - 0.3 * approach);
                target += outward * push * clearance_weight;
            }
            // A short arm runs out before the tip of a long ear. Stop the slide
            // there: a straightened arm would drag the pad into the blade.
            if stroke.catch > 0. {
                let arm = 9 + 6 * j;
                let shoulder = p[1].transform_point3(b[arm].base);
                let reach = b[arm..arm + 2]
                    .iter()
                    .map(|bone| bone.base.distance(bone.tip))
                    .sum::<f32>()
                    - 0.002;
                let over = (target.distance(shoulder) - reach).max(0.);
                target -= stroke_dir.normalize_or_zero() * over * ease(stroke.catch, 0., 0.8);
            }
            self.wash_arm(p, j, target, finger, gather, roll, curl, open);
        }
        // Shift the shoulders with the caught ear, then follow it down.
        // Rotating after the arm solve preserves paw-to-ear distances.
        // Use forelimb length as a proxy for stature. Limit the bend
        // in compact builds and keep some flexion between strokes.
        let reach = b[9].base.distance(b[9].tip) + b[10].base.distance(b[10].tip);
        let stature = ((reach - 0.60) / 0.40).clamp(0., 1.);
        let catch = strokes.iter().map(|s| s.catch).sum::<f32>();
        let fold = (0.36 * gather + 0.64 * catch) * (0.50 + 0.50 * stature);
        let sweep = strokes.iter().map(|s| s.catch * s.slide).sum::<f32>();
        self.balance(
            p,
            Quat::from_rotation_x(0.068 * lean)
                * Quat::from_rotation_z(-0.046 * gather - 0.26 * fold - 0.068 * sweep),
        );
        let lid = strokes[0].lid.max(strokes[1].lid);
        (rise, 0.12 * gather + 0.88 * lid)
    }

    fn wash_arm(
        &self,
        p: &mut [Mat4; 37],
        j: usize,
        wrist: Vec3,
        finger: Vec3,
        blend: f32,
        roll: f32,
        curl: f32,
        open: f32,
    ) {
        let i = 9 + 6 * j;
        let side = if j == 0 { -1. } else { 1. };
        let b = &self.bones;
        let shoulder = p[1].transform_point3(b[i].base);
        let axis = |k: usize| b[k].tip - b[k].base;
        let (a, c) = (axis(i).length(), axis(i + 1).length());
        let dir = (wrist - shoulder).normalize_or(Vec3::X);
        let d = wrist
            .distance(shoulder)
            .clamp((a - c).abs() + 0.001, a + c - 0.001);
        let along = (a * a + d * d - c * c) / (2. * d);
        let pole = vec3(0., -1. + 0.73 * open, side * (0.57 + 0.70 * open));
        let out = (pole - dir * pole.dot(dir)).normalize_or(Vec3::X);
        let elbow = shoulder + dir * along + out * (a * a - along * along).max(0.).sqrt();
        let old_paw = p[i + 2];
        let mut start = shoulder;
        for (k, to) in [
            (i, elbow - shoulder),
            (i + 1, shoulder + dir * d - elbow),
            (i + 2, finger),
        ] {
            let from = Quat::from_mat4(&p[k]);
            // Flex in the sagittal plane before moving out to the side.
            // A shortest arc from a dangling to a raised forearm can
            // spin the skin about the radius as the paw passes the face.
            let project = |v: Vec3| v.y.atan2(v.x);
            let pitch = Quat::from_rotation_z(project(to) - project(axis(k)));
            let rot =
                Quat::from_rotation_arc((pitch * axis(k)).normalize(), to.normalize()) * pitch;
            let twist = [0., 0.32, 1.][k - i] * roll;
            let target = Quat::from_axis_angle(to.normalize(), twist) * rot;
            // Pass through a forward-facing paw to keep the same arc
            // when the dangling and cupped directions are antipodal.
            let q = if k == i + 2 {
                let mid = Quat::from_rotation_z(0.58);
                from.slerp(mid, blend)
                    .slerp(mid.slerp(target, blend), blend)
            } else {
                from.slerp(target, blend)
            };
            p[k] = turn(b[k].base, start, q);
            start += q * axis(k);
        }
        let first = 23 + j * 9;
        let delta = p[i + 2] * old_paw.inverse();
        for (n, toe) in p[first..first + 5].iter_mut().enumerate() {
            let joint = b[first + n].base;
            let flex = -blend * curl * [1.12, 0.94, 1., 1.16, 0.35][n];
            *toe = delta * *toe * turn(joint, joint, Quat::from_rotation_z(flex));
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn eye_reopens_before_head_straightens() {
        for sample in crate::species::all() {
            let r = Skeleton::new(&sample.shape);
            let lid = |t| {
                let mut p = r.pose(0., 0., 0., 0., false);
                r.wash(&mut p, t, sample.shape.ear_disc).1
            };
            for start in [1.27, 2.79] {
                assert!(lid(start + 0.48) > 0.99);
                assert!(lid(start + 1.18) < 0.15);
                assert!(Stroke::at(1.18).lean > 0.);
            }
            assert_eq!(lid(5.6), 0.);
        }
    }

    #[test]
    fn fingers_close_on_capture_and_relax_along_the_ear() {
        for sample in crate::species::all() {
            let m = &sample.shape;
            let r = Skeleton::new(m);
            for (paw, start) in [(17, 1.27), (11, 2.79)] {
                let flex = |time: f32| {
                    let mut p = r.pose(0., 0., 0., 0., false);
                    r.wash(&mut p, start + time, m.ear_disc);
                    let digit = if paw == 17 { 33 } else { 24 };
                    let bone = &r.bones[digit];
                    let axis = bone.tip - bone.base;
                    let local = (p[paw].inverse() * p[digit]).transform_vector3(axis);
                    assert!((axis.length() - local.length()).abs() < 1e-5);
                    local.y / local.length()
                };
                assert!(flex(0.48) + 0.10 < flex(0.96), "{}", sample.key);
            }
        }
    }
    #[test]
    fn strokes_reach_the_ear_without_losing_a_joint() {
        for sample in crate::species::all() {
            let m = &sample.shape;
            let rest = Skeleton::new(m);
            for crouch in [0., m.crouch, 1.] {
                let r = rest.settled(&rest.crouch(m, crouch));
                let b = &r.bones;
                // At each pull the shoulders descend relative to the
                // seated waist, then recover between ears.
                let height = |t| {
                    let mut pose = r.pose(0., 0., 0., 0., false);
                    r.wash(&mut pose, t, m.ear_disc);
                    pose[1].transform_vector3(b[1].tip - b[1].base).y
                };
                let between = height(2.70);
                for t in [2.07, 3.59] {
                    assert!(
                        height(t) + 0.02 < between,
                        "{} crouch {crouch} at {t}",
                        sample.key
                    );
                }
                let mut gap = 0_f32;
                let mut blade = Vec::new();
                crate::model::pinna(&mut blade, m, 1., false);
                crate::model::cranial_transform(&mut blade, m);
                let shift = rest.crouch(m, crouch)[3];
                let mut range = (1_f32, 0_f32);
                let mut prev = r.pose(0., 0., 0., 0., false);
                for n in 0..=336 {
                    let t = n as f32 / 60.;
                    let mut p = r.pose(0., 0., 0., 0., false);
                    let idle = p;
                    let (_, squint) = r.wash(&mut p, t, m.ear_disc);
                    assert!((0.0..=1.0).contains(&squint));
                    let hip = b[0].base;
                    assert!(p[0].transform_point3(hip).y <= hip.y + 0.016);
                    if n == 48 {
                        let mut upright = idle;
                        r.rear(&mut upright, t);
                        let nose = b[3].tip;
                        assert!(
                            p[3].transform_point3(nose).y < upright[3].transform_point3(nose).y
                        );
                    }
                    for (k, bone) in b.iter().enumerate() {
                        assert!(p[k].is_finite());
                        let q = p[k].transform_point3(bone.base);
                        assert!(
                            q.distance(p[bone.parent].transform_point3(bone.base)) < 0.0001,
                            "{} {k} {n}",
                            sample.key
                        );
                        if n == 0 || n == 336 {
                            assert!(p[k].abs_diff_eq(idle[k], 1e-4));
                        }
                        if matches!(k,8|14|19..=22|28..=31) {
                            assert_eq!(p[k], idle[k]);
                        }
                        let step = p[k]
                            .transform_point3(bone.tip)
                            .distance(prev[k].transform_point3(bone.tip));
                        assert!(
                            step < 0.11,
                            "{} crouch {crouch} bone {k} frame {n} {step} {q:?}",
                            sample.key
                        );
                    }
                    for (ear, paw, start) in [(5, 17, 1.27), (4, 11, 2.79)] {
                        let u = t - start;
                        if (0.48..=0.96).contains(&u) {
                            let ear_axis = b[ear].tip - b[ear].base;
                            let contact = p[ear].transform_point3(
                                b[ear].base + ear_axis * (0.30 + 0.54 * ease(u, 0.48, 0.97)),
                            );
                            let pad = p[paw].transform_point3(
                                b[paw].base + (b[paw].tip - b[paw].base).normalize() * 0.17,
                            );
                            gap = gap.max(contact.distance(pad));
                            {
                                // Mirror the positive blade for the other side.
                                let side = if ear == 4 { -1. } else { 1. };
                                let min = blade
                                    .iter()
                                    .map(|v| {
                                        let x = shift.transform_point3(Vec3::from_array(v.p))
                                            * vec3(1., 1., side);
                                        p[3].transform_point3(x)
                                            .lerp(p[ear].transform_point3(x), v.bind[2])
                                            .distance(pad)
                                    })
                                    .fold(2.0_f32, f32::min);
                                range.0 = range.0.min(min);
                                range.1 = range.1.max(min);
                            }
                        }
                    }
                    prev = p;
                }
                // Sampled distances in rig units, not a collision test.
                assert!(gap < 0.14, "{} misses the guide {gap}", sample.key);
                assert!(
                    range.0 > 0.01 && range.1 < 0.08,
                    "{} pad to pinna {range:?}",
                    sample.key
                );
            }
        }
    }
}
