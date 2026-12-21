//! Partly supported ears trail each look about their moving roots.
//! Follow a scent with the muzzle first, then the chest, while upright.
//! A rear and a seated grooming lift share the same leg and neck solver.
//! Balance the upper body at the waist, leaving the pelvis and planted feet alone.
//! Timing is in seconds. Solve both legs against the planted
//! hocks in the individual resting rig. The neck unwinds independently and
//! the wrists turn down only after the forepaws leave the floor. The throat
//! follows the head reach, which starts earlier and ends later than trunk lift.
use crate::skeleton::{angle, carry, Skeleton};
use glam::{vec3, Mat4, Quat};

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}

fn reach(t: f32) -> f32 {
    smooth(t / 0.48) - smooth((t - 2.94) / (3.6 - 2.94))
}

pub(crate) fn throat_support(t: f32) -> f32 {
    smooth(reach(t))
}

impl Skeleton {
    pub(crate) fn rear(&self, p: &mut [Mat4; 37], t: f32) -> f32 {
        if !(0.0..3.6).contains(&t) {
            return 0.;
        }
        let rise = self.lift_chest(p, t, false);
        // Reach forward, settle back, then lead the descent with the chest.
        let pitch = -0.063 * (smooth((t - 0.84) / 0.48) - smooth((t - 1.32) / 0.65))
            - 0.045 * (smooth((t - 2.02) / 0.58) - smooth((t - 2.60) / 0.55));
        self.balance(p, Quat::from_rotation_z(pitch));

        // Two different reaches. Lift the nose before the chest rocks
        // forward, then turn a little to inspect the nearer side.
        let pulse = |t: f32, a, b, c| smooth((t - a) / (b - a)) - smooth((t - b) / (c - b));
        let high = pulse(t, 0.42, 0.99, 1.65);
        let near = pulse(t, 1.47, 2.15, 2.91);
        let lift = 0.21 * high + 0.12 * near;
        let yaw = 0.06 * high - 0.19 * near;
        // Carry the skull and both ear roots through the neck rotation
        // before evaluating the second pivot in its new position.
        for (i, share) in [(2, 0.36), (3, 0.64)] {
            let pivot = p[i].transform_point3(self.bones[i].base);
            let turn = Mat4::from_translation(pivot)
                * Mat4::from_rotation_y(yaw * share)
                * Mat4::from_rotation_z(lift * share)
                * Mat4::from_translation(-pivot);
            for m in &mut p[i..6] {
                *m = turn * *m;
            }
        }
        // Evaluate a delayed copy analytically so seeking in the studio
        // gives the same pose as playback. Longer blades trail further.
        let h = self.ear_carriage;
        let partial = 4. * h * (1. - h);
        if partial > 0. {
            for i in [4, 5] {
                let ear = &self.bones[i];
                let lag = (0.16 * ear.tip.distance(ear.base)).clamp(0.06, 0.16);
                let early = pulse(t - lag, 0.42, 0.99, 1.65) - high;
                let late = pulse(t - lag, 1.47, 2.15, 2.91) - near;
                let base = p[i].transform_point3(ear.base);
                let trail = Mat4::from_rotation_y(partial * (0.06 * early - 0.19 * late))
                    * Mat4::from_rotation_z(partial * (0.21 * early + 0.12 * late));
                p[i] = Mat4::from_translation(base) * trail * Mat4::from_translation(-base) * p[i];
            }
        }
        rise
    }

    pub(crate) fn balance(&self, p: &mut [Mat4; 37], rotation: Quat) {
        let waist = p[0].transform_point3(self.bones[1].base);
        let turn = Mat4::from_translation(waist)
            * Mat4::from_quat(rotation)
            * Mat4::from_translation(-waist);
        // Apply the same transform to both forelimb chains down to the claws.
        for range in [1..6, 9..12, 15..18, 23..28, 32..37] {
            for m in &mut p[range] {
                *m = turn * *m;
            }
        }
    }

    pub(crate) fn lift_chest(&self, p: &mut [Mat4; 37], t: f32, seated: bool) -> f32 {
        let ramp = |a: f32, b: f32| smooth((t - a) / (b - a));
        let reach = reach(t);
        let rise = ramp(0.14, 0.89) - ramp(2.65, 3.42);
        let paws = ramp(0.32, 0.94) - ramp(2.58, 3.24);
        let look = ramp(0.97, 1.6) - ramp(2.02, 2.62);
        let b = &self.bones;
        let hip = b[0].base;
        let heel = b[8].base;
        let length = |i: usize| (b[i].tip - b[i].base).truncate().length();
        let lift = if seated { 0.015 } else { 0.14 };
        let height = (hip.y - heel.y + lift).min(0.84 * (length(6) + length(7)));
        let up = hip.lerp(vec3(heel.x + 0.055, heel.y + height, 0.), rise);
        // A deeply folded elbow can start just above the shoulder, across
        // the atan2 cut. Interpolate its short arc through the lower half.
        let turn = |i: usize, target: f32| {
            let delta = target - angle(b[i].tip - b[i].base);
            delta.sin().atan2(delta.cos())
        };
        // Share extension across both segments. Straightening a folded
        // back entirely at the waist doubles the skin over the spine.
        let spine = 1.23 - angle(b[1].tip - hip);
        p[0] = carry(hip, up, spine * rise);
        // The seated neck is fitted between independent landmarks. Its
        // actual root can be offset from the end of the thoracic segment.
        let neck = b[2].base;
        let waist = b[1].base;
        p[1] = carry(
            waist,
            p[0].transform_point3(waist),
            (spine + 0.31) * rise + 0.09 * (reach - rise),
        );
        let skull = b[3].base;
        // Aim from the fitted joint toward the desired head position.
        // Preserve cervical length even when the resting neck is folded.
        let chest = b[1].tip;
        let target = carry(
            chest,
            p[1].transform_point3(chest),
            (1.12 - angle(skull - chest)) * rise,
        )
        .transform_point3(skull);
        let root = p[1].transform_point3(neck);
        let live_skull = p[2].transform_point3(skull);
        p[2] = carry(neck, root, angle(target - root) - angle(skull - neck)) * p[2];
        let head = carry(
            live_skull,
            p[2].transform_point3(skull),
            if seated {
                -0.13 * reach
            } else {
                0.32 * reach - 0.13 * rise - 0.08 * look
            },
        );
        for m in &mut p[3..6] {
            *m = head * *m;
        }
        let tail = b[18].base;
        p[18] = carry(tail, p[0].transform_point3(tail), 0.3 * rise);
        for i in [6, 12] {
            self.place_hind_leg(p, i, b[i + 1].tip);
            // The elbow folds behind the wrist. Preserve the same bend
            // for short radii, letting bone length determine the reach.
            let upper = -1.65;
            let flexion = 1.23;
            for (j, target, blend) in [
                (i + 3, upper, rise),
                (i + 4, upper + flexion, rise),
                (i + 5, -1.55, paws),
            ] {
                let base = b[j].base;
                p[j] = carry(
                    base,
                    p[b[j].parent].transform_point3(base),
                    turn(j, target) * blend,
                );
            }
            let first = if i == 6 { 23 } else { 32 };
            for j in first..first + 5 {
                p[j] = p[i + 5] * p[j];
            }
        }
        rise
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn muzzle_leads_chest_and_turns_on_second_reach() {
        for sample in crate::species::all() {
            let m = &sample.shape;
            let rig = Skeleton::new(m);
            let r = rig.settled(&rig.crouch(m, m.crouch));
            let heading = |t, bone: usize| {
                let mut p = r.pose(0., 0., 0., 0., false);
                r.rear(&mut p, t);
                p[bone].transform_vector3(glam::Vec3::X)
            };
            assert!(heading(0.99, 3).y > heading(1.32, 3).y);
            assert!(heading(0.99, 1).y > heading(1.32, 1).y);
            assert!(heading(2.15, 3).z > heading(0.99, 3).z + 0.15);
        }
    }

    #[test]
    fn planted_return_and_joint_continuity() {
        for s in crate::species::all() {
            let m = &s.shape;
            let rig = Skeleton::new(m);
            for crouch in [0., m.crouch, 1.] {
                let r = rig.settled(&rig.crouch(m, crouch));
                let b = &r.bones;
                let mut motion = crate::dewlap::Motion::default();
                let mut peak = 0_f32;
                for frame in 0..=150 {
                    let mut p = r.pose(0., 0., 0., 0., false);
                    let rest = p;
                    r.rear(&mut p, frame as f32 / 30.);
                    let (shift, moving) = motion.step(&r, &p, 1., 1. / 30.);
                    peak = peak.max(shift.length());
                    assert!(shift.length() <= 0.03501);
                    if frame == 150 {
                        assert!(peak > 0.01 && !moving);
                        assert_eq!(shift, glam::Vec3::ZERO);
                    }
                    for i in [23, 24, 25, 26, 32, 33, 34, 35] {
                        let toe = p[i].transform_point3(b[i].tip);
                        assert!(
                            toe.y >= b[i].tip.y - 0.0001,
                            "frame {frame} toe {} rest {}",
                            toe.y,
                            b[i].tip.y
                        );
                        if frame == 45 {
                            assert!(toe.y > 0.45);
                        }
                    }
                    for i in [8, 14, 19, 20, 21, 22, 28, 29, 30, 31] {
                        assert_eq!(p[i], rest[i]);
                    }
                    for i in 1..b.len() {
                        let j = b[i].parent;
                        let x = b[i].base;
                        let gap = p[i].transform_point3(x).distance(p[j].transform_point3(x));
                        assert!(gap < 0.0001, "{i} frame {frame} gap {gap}");
                    }
                    if frame == 45 {
                        for arm in [9, 15] {
                            let direction = |i: usize| p[i].transform_vector3(b[i].tip - b[i].base);
                            let bend = direction(arm).angle_between(direction(arm + 1));
                            assert!((1.20..1.26).contains(&bend));
                            assert!(direction(arm).x < 0. && direction(arm + 1).x > 0.);
                            assert!(direction(arm + 2).y < 0.);
                        }
                    }
                    if frame == 0 || frame == 108 {
                        for i in 0..37 {
                            assert!(p[i].abs_diff_eq(rest[i], 0.0001), "{i}");
                        }
                    }
                }
            }
        }
    }
}
