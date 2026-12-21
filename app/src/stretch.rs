//! Ground clearance uses the same skin samples for indexed and flat meshes.
//! Keep the short folded hock outside the thigh while the paw turns.
//! The fitted trunk drop lowers the waist more than the shoulders.
//! Fit neck flexion to chin clearance independently of the trunk. Stagger
//! the forepaws, look up during extension and wake before drawing the legs in.
//! Fit the final hip travel to planted wrists. As the pelvis lowers, solve
//! the shoulder between waist and elbow so straightening the spine cannot
//! push the rump backwards. Then fit both arms to the floor contacts.
//! Belly-down stretch. Advance the shoulders first, then let the knees
//! open outwards while the hocks slide back. Roll each hind foot over
//! its long axis, tipping the toes down so the hock travels over them.
//! The pelvis stays supported until the long hind feet start to unfold.
//! On return let the chest lead. Keep the pelvis low through the outward
//! turn, then unpitch the long foot as its toes pass under the knee.
//! Shorten the folded skin over the hock as the paw rolls onto its toes.
//! Only the extended heel pad needs extra shortening and instep relief.
//! On a compact heel that motion folds the shin skin back into the foot.
//! Share axial rotation with the shin during the turn, keeping both joints fixed.
//! Long legs release the ankle sideways before raising the heel. Keep
//! the toe-down peak narrow so the inner foot clears the rear thigh.
//! For mixed builds, retain extra clearance while either part of the
//! folded leg is long. The heel padding still follows the physical blend.
use crate::skeleton::{angle, carry, joint, Skeleton};
use glam::{vec3, Mat4, Quat};

impl Skeleton {
    // The foot nearly reverses relative to the shin. Linear blending
    // collapses the hock at equal weights. Fit a quadratic through the
    // rigid midpoint about the shared ankle, leaving both ends unchanged.
    pub(crate) fn hock_delta(&self, p: &[Mat4; 37], foot: usize) -> Mat4 {
        let ankle = self.bones[foot].base;
        let shin = p[foot - 1];
        let mid = Quat::from_mat4(&shin).slerp(Quat::from_mat4(&p[foot]), 0.5);
        let rigid = Mat4::from_translation(shin.transform_point3(ankle))
            * Mat4::from_quat(mid)
            * Mat4::from_translation(-ankle);
        rigid - (shin + p[foot]) * 0.5
    }

    // In the folded pose, skin shared by the shin and foot extends
    // forward along both bones. Its full longitudinal offset is not
    // the radius of the heel when the foot turns back. Shorten only
    // that component and recover thickness toward the instep.
    pub(crate) fn hock_skin(&self, p: &[Mat4; 37], foot: usize, long_leg: f32) -> Mat4 {
        let mut delta = self.hock_delta(p, foot);
        let compression = 0.39 * (1. - p[foot].x_axis.x);
        // While the toes point down, the linear part also carries the
        // folded length over the crest. Taper it out at both flat poses.
        let pitch = (-p[foot].x_axis.y).max(0.);
        let linear = (p[foot - 1].x_axis + p[foot].x_axis) * 0.5;
        // Follow the same blend as the pad behind the seated ankle.
        // Keep the rotational midpoint for every build.
        let shorten = 0.65 * pitch * pitch * long_leg;
        let shift = delta.x_axis * compression + linear * shorten;
        delta.x_axis -= shift;
        // Estimate radial relief from axial shortening. Displace the shared
        // fold along the rotated dorsal axis, leaving the sole and the
        // local frame of the hair roots unchanged.
        let relief = crate::model::INSTEP_RADIUS * ((1. - shorten).sqrt().recip() - 1.);
        let dorsal = (p[foot - 1].y_axis + p[foot].y_axis) * 0.5 + delta.y_axis;
        delta.w_axis += shift * self.bones[foot].base.x + dorsal * relief;
        delta
    }

    // On the rolled paw the lowest skin can be on the side of a digit.
    // Measure once per build, then solve the shin to the corrected ankle.
    pub(crate) fn fit_stretch_sole(&mut self, skin: &[crate::model::Vertex]) {
        self.fit_sole_samples(skin.iter());
    }

    pub(crate) fn fit_sole_samples<'a>(&mut self, skin: impl Iterator<Item=&'a crate::model::Vertex>) {
        self.stretch_sole_lift = 0.;
        let mut pose = self.pose(0., 0., 0., 0., false);
        self.stretch(&mut pose, 3., 0., 0., 0.);
        let floor = skin
            .filter(|v| matches!(v.bind[0] as usize, 19..=22 | 28..=31))
            .map(|v| crate::skinned(v, &pose).y)
            .fold(f32::INFINITY, f32::min);
        self.stretch_sole_lift = (0.0025 - floor).max(0.);
    }

    pub(crate) fn stretch_open(t: f32) -> f32 {
        let ease = |u: f32| {
            let x = u.clamp(0., 1.);
            x * x * (3. - 2. * x)
        };
        ease((t - 0.48) / (1.85 - 0.48)) - ease((t - 4.55) / (5.93 - 4.55))
    }

    pub(crate) fn stretch(
        &self,
        p: &mut [Mat4; 37],
        t: f32,
        drop: f32,
        long_leg: f32,
        tuck: f32,
    ) -> f32 {
        if !(0.0..6.4).contains(&t) {
            return 0.;
        }
        let ramp = |a: f32, b: f32| {
            let u = ((t - a) / (b - a)).clamp(0., 1.);
            u * u * (3. - 2. * u)
        };
        let reach = ramp(0., 1.12) - ramp(5.24, 6.4);
        let settle = ramp(0.55, 1.96) - ramp(4.54, 5.84);
        let relax = ramp(1.78, 2.75) - ramp(4.30, 4.99);
        // Keep watching ahead until the heels have unfolded. Let the chin
        // settle after the rump, without changing the final sleeping pose.
        let look = ramp(0.76, 1.39) - ramp(1.84, 2.55);
        let wake = ramp(4.29, 4.98) - ramp(5.0, 6.06);
        let lift = ramp(0.74, 1.22) - ramp(1.22, 1.96);
        let b = &self.bones;
        let axis = |i: usize| b[i].tip - b[i].base;
        let hip = b[0].base;
        let waist = b[1].base;
        let open = Self::stretch_open(t);
        let sweep = (std::f32::consts::PI * open).sin().max(0.);
        // Ease the motion toward the long-leg arc. A linear blend pulls
        // a half-length mix inward while the thigh still covers the heel.
        // Keep pitch, lateral travel and shin twist on the same arc.
        let clearance_arc = long_leg * (2. - long_leg);
        // Keep the rump above the passing hock. A longer metatarsus
        // needs more clearance even for the same crouch and foot angle.
        let returning = long_leg * ramp(4.30, 4.54);
        let sink = ramp(0.99, 1.96) - ramp(4.54 + 0.12 * returning, 5.40 + 0.20 * returning);
        let foot_length = b[20].tip.distance(b[8].base);
        let rise = 0.14 * foot_length * sweep * (1. - sink) * (1. - 0.65 * returning);
        let shoulder = b[9].base;
        let line = shoulder - waist;
        let back = axis(0).truncate().length();
        let chest = line.truncate().length();
        let upper = axis(9).truncate().length();
        let fore = axis(10).truncate().length();
        let ground = b[11].base.y;
        let horizontal = |length: f32, dy: f32| (length * length - dy * dy).max(0.).sqrt();
        let landing = shoulder.x + 0.48 * fore + horizontal(fore, 0.16 - ground)
            - horizontal(upper, 0.38 - 0.16);
        // Follow the chain from wrist to hip in the final prone pose.
        let resting_elbow = 0.15 + 0.20 * fore;
        let resting_shoulder = 0.38 - 0.70 * drop;
        let waist_drop = 1.30 * drop;
        let travel = landing - horizontal(fore, resting_elbow - ground)
            + horizontal(upper, resting_shoulder - resting_elbow)
            - horizontal(chest, resting_shoulder - (0.39 - waist_drop))
            - horizontal(back, waist_drop)
            - hip.x;
        let advance = travel * (0.65 * reach + 0.35 * settle);
        let root = hip + vec3(advance, (0.39 - hip.y) * sink + rise, 0.);
        let turn = -angle(axis(0)) * sink - (waist_drop * settle / back).asin();
        p[0] = carry(hip, root, turn);
        let mid = p[0].transform_point3(waist);
        let first_touch = 0.39;
        let both_down = 0.74;
        let grip = ramp(0.04, first_touch) - ramp(5.93, 6.28);
        let load = ramp(both_down, 1.55) - ramp(4.85, 5.58);
        let height = shoulder.y * (1. - reach)
            + (0.38 + (0.07 + rise) * lift - 0.70 * drop * settle) * reach;
        let elbow_height = 0.15 + 0.20 * fore * load + 0.5 * (height - 0.38).max(0.);
        let elbow = vec3(
            landing - horizontal(fore, elbow_height - ground),
            elbow_height,
            shoulder.z,
        );
        let socket = joint(mid, elbow, chest, upper, 1., shoulder.z);
        let free = ((height - mid.y) / chest).clamp(-0.97, 0.97).asin();
        let pitch = free + grip * (angle(socket - mid) - free) - angle(line);
        p[1] = carry(waist, mid, pitch);
        let tail = b[18].base;
        p[18] = carry(tail, p[0].transform_point3(tail), turn * 0.5);
        let neck = b[2].base;
        let skull = p[2].transform_point3(b[3].base);
        let bridge = carry(
            neck,
            p[1].transform_point3(neck),
            -0.53 * reach + 0.34 * look - 0.19 * settle - (0.43 + tuck) * relax + 0.22 * wake,
        );
        p[2] = bridge * p[2];
        let head = carry(
            skull,
            bridge.transform_point3(skull),
            -0.12 * reach + 0.44 * look - 0.08 * relax + 0.23 * wake,
        );
        for m in &mut p[3..6] {
            *m = head * *m;
        }
        for (i, first) in [(6, 19), (12, 28)] {
            let side = b[i].base.z.signum();
            let ear = if i == 6 { 4 } else { 5 };
            let base = p[ear].transform_point3(b[ear].base);
            // Slightly delay the ears as the head lifts and settles.
            let listen = ramp(0.90, 1.53) - ramp(1.53, 2.26);
            let flick = ramp(4.05, 4.35) - ramp(4.35, 4.83);
            let tilt = 0.27 * settle
                + 0.20 * relax
                + 0.26 * (listen - look)
                + (0.11 + 0.05 * side) * flick;
            p[ear] = carry(base, base, tilt) * p[ear];
            let socket = p[0].transform_point3(b[i].base);
            let knee_y = b[i].tip.y * (1. - open) + 0.20 * open + 0.18 * sweep;
            let thigh = axis(i);
            let dy = (knee_y - socket.y).clamp(-0.95 * thigh.length(), 0.95 * thigh.length());
            let yaw = thigh.z.atan2(thigh.x);
            // Fold the knee up as the shin passes behind the rump.
            // Take the extra width back at the ankle to keep the paw close.
            let spread = yaw + (side * 1.02 - yaw) * open + side * 0.29 * sweep;
            let radial = (thigh.length_squared() - dy * dy).sqrt();
            let upper = vec3(radial * spread.cos(), dy, radial * spread.sin());
            let knee = socket + upper;
            let shin = axis(i + 1);
            let ankle = b[i + 2].base;
            // A horizontal yaw would sweep out the full foot length.
            // Pitch about the transverse axis before turning outwards.
            // Solve the vertical travel from all four toe tips, including
            // the outer digit that becomes lowest as the sole rolls.
            let along = (b[first + 1].tip - ankle).truncate().normalize().extend(0.);
            let roll_angle = -side * 2.93;
            let roll = Quat::from_axis_angle(along, roll_angle);
            // The outward half still needs full pitch to limit lateral reach.
            // As the paw turns forward, lower the hock and draw it in together.
            let release = returning * ramp(5.24, 5.53);
            let tip_down = sweep * (1. - clearance_arc * (1. - sweep * sweep))
                * (1. - 0.48 * release);
            // Start bringing the toes forward while the ankle is high.
            // Rejoin the seated heading before the forepaws step back.
            let draw_in = returning * (ramp(5.08, 5.34) - ramp(5.34, 5.76));
            let swing = Quat::from_rotation_y(-side * (2.84 * open - 0.29 * draw_in))
                * Quat::from_rotation_z(-0.72 * tip_down)
                * Quat::from_axis_angle(along, roll_angle * open);
            let mut clearance = 0_f32;
            for digit in &b[first..first + 4] {
                let tip = digit.tip - ankle;
                clearance = clearance.max(tip.lerp(roll * tip, open).y - (swing * tip).y);
            }
            let y = ankle.y + clearance + self.stretch_sole_lift * open - knee.y;
            // Let the ankle follow the knee by one shin diameter mid-turn.
            // A short folded leg has little rearward reach. Keep the
            // ankle beside the thigh until the instep has passed it.
            let bypass = (1. - (long_leg / 0.4).clamp(0., 1.))
                * ankle.z.abs() * 0.72 * sweep * (1. - open);
            let z = side * bypass + (ankle.z - knee.z) * (1. - open)
                - side * (0.15 * open + (0.11 - 0.20 * clearance_arc) * sweep);
            let lower = vec3(
                -(shin.length_squared() - y * y - z * z).max(0.).sqrt(),
                y,
                z,
            );
            for (j, d) in [(i, upper), (i + 1, lower)] {
                let from = p[b[j].parent].transform_point3(b[j].base);
                let mut q = Quat::from_rotation_arc(axis(j).normalize(), d.normalize());
                if j == i + 1 {
                    // Project the relative rotation onto this shin's axis.
                    // sin(angle) fades through a half-turn without choosing
                    // a twist direction when the axes are opposed.
                    let relative = swing * q.conjugate();
                    let shaft = d.normalize();
                    let twist = 2. * relative.w * relative.xyz().dot(shaft);
                    let share = 0.5 * (1. + clearance_arc);
                    q = Quat::from_axis_angle(shaft, share * sweep * twist) * q;
                }
                p[j] = Mat4::from_translation(from)
                    * Mat4::from_quat(q)
                    * Mat4::from_translation(-b[j].base);
            }
            let hock = p[i + 1].transform_point3(ankle);
            let foot = Mat4::from_translation(hock)
                * Mat4::from_quat(swing)
                * Mat4::from_translation(-ankle);
            p[i + 2] = foot;
            for m in &mut p[first..first + 4] {
                *m = foot * *m;
            }
            let arm = i + 3;
            let shoulder = p[1].transform_point3(b[arm].base);
            let wrist = b[arm + 2].base;
            // One paw supports the chest while the other clears the floor.
            // Reverse the order as the shoulders return to sitting.
            let stride = if side > 0. {
                grip
            } else {
                ramp(first_touch, both_down) - ramp(5.58, 5.93)
            };
            let step = 4. * stride * (1. - stride);
            let target = wrist + vec3((landing - wrist.x) * stride, 0.13 * fore * step, 0.);
            let elbow = joint(
                shoulder,
                target,
                axis(arm).truncate().length(),
                axis(arm + 1).truncate().length(),
                -1.,
                b[arm].tip.z,
            );
            p[arm] = carry(
                b[arm].base,
                shoulder,
                angle(elbow - shoulder) - angle(axis(arm)),
            );
            p[arm + 1] = carry(
                b[arm + 1].base,
                elbow,
                angle(target - elbow) - angle(axis(arm + 1)),
            );
            let paw = Mat4::from_translation(target - wrist);
            p[arm + 2] = paw;
            for m in &mut p[first + 4..first + 9] {
                *m = paw * *m;
            }
        }
        ramp(2.30, 2.91) - ramp(4.05, 4.47)
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stretch_steps_one_paw_at_a_time_and_wakes_before_rising() {
        for s in crate::species::all() {
            let m = &s.shape;
            let rig = Skeleton::new(m);
            let r = rig.settled(&rig.crouch(m, m.crouch));
            let pose = |time| {
                let mut p = r.pose(0., 0., 0., 0., false);
                let closed = r.stretch(&mut p, time, 0., m.limbs.long_leg, 0.);
                (p, closed)
            };
            for (time, raised) in [(0.24, 17), (0.62, 11), (5.70, 11), (6.08, 17)] {
                let (p, _) = pose(time);
                for i in [11, 17] {
                    let wrist = r.bones[i].base;
                    let dy = p[i].transform_point3(wrist).y - wrist.y;
                    if raised == i {
                        assert!(dy > 0.02, "{} {time} wrist {i}", s.key);
                    } else {
                        assert!(dy.abs() < 0.002, "{} {time} support {i}", s.key);
                    }
                }
            }
            let (sleep, _) = pose(3.);
            let (awake, closed) = pose(4.5);
            assert_eq!(closed, 0.);
            assert!(sleep[0].abs_diff_eq(awake[0], 1e-5));
            let nose = r.bones[3].tip;
            assert!(awake[3].transform_point3(nose).y > sleep[3].transform_point3(nose).y);
        }
    }

    #[test]
    fn long_feet_turn_forward_before_the_pelvis_settles() {
        for s in crate::species::all() {
            let m = &s.shape;
            if m.limbs.long_leg < 1. {
                continue;
            }
            let rig = Skeleton::new(m);
            let r = rig.settled(&rig.crouch(m, m.crouch));
            let pose = |t| {
                let mut p = r.pose(0., 0., 0., 0., false);
                r.stretch(&mut p, t, 0., m.limbs.long_leg, 0.);
                p
            };
            let turn = pose(5.20);
            let fold = pose(5.40);
            let hip = r.bones[0].base;
            // A deep crouch can put the hip below its prone height.
            // Check direction against the actual rest pose, and bound the
            // transient lift above both endpoints by the foot length.
            let height = |t| pose(t)[0].transform_point3(hip).y;
            let prone = height(4.3);
            let leg = r.bones[20].tip.distance(r.bones[8].base);
            let direction = (hip.y - prone).signum();
            assert!((height(5.4) - height(5.2)) * direction > 0., "{}", s.key);
            for frame in 273..=356 {
                let y = height(frame as f32 / 60.);
                assert!(y >= prone.min(hip.y) - 1e-5, "{} {frame}", s.key);
                assert!(y <= prone.max(hip.y) + 0.05 * leg, "{} {frame}", s.key);
            }
            for i in [8, 14] {
                let ankle = r.bones[i].base;
                let high = turn[i].transform_point3(ankle).y - ankle.y;
                let low = fold[i].transform_point3(ankle).y - ankle.y;
                assert!(low > 0. && low < 0.70 * high, "{} heel {i}", s.key);
                // Forward component dominates both the lateral and downward axes.
                let axis = fold[i].x_axis;
                assert!(axis.x > axis.z.abs().max(axis.y.abs()), "{} paw {i}", s.key);
            }
        }
    }

    #[test]
    fn long_hocks_clear_the_thigh_before_lifting_on_both_passes() {
        for s in crate::species::all() {
            let m = &s.shape;
            let rig = Skeleton::new(m);
            let r = rig.settled(&rig.crouch(m, m.crouch));
            for frame in [15, 21, 74, 82] {
                for foot in [8, 14] {
                    let ankle = r.bones[foot].base;
                    let at = |build| {
                        let mut p = r.pose(0., 0., 0., 0., false);
                        r.stretch(&mut p, frame as f32 / 15., 0., build, 0.);
                        p[foot].transform_point3(ankle)
                    };
                    let [compact, mixed, long] = [0., 0.5, 1.].map(at);
                    assert!(compact.z.abs() < mixed.z.abs() && mixed.z.abs() < long.z.abs());
                    assert!(compact.y > mixed.y && mixed.y > long.y);
                }
            }
        }
    }

    #[test]
    fn short_hocks_stay_outside_the_hip_during_release_and_refold() {
        for s in crate::species::all() {
            let m = &s.shape;
            if m.limbs.long_leg != 0. { continue; }
            let rig = Skeleton::new(m);
            let r = rig.settled(&rig.crouch(m, m.crouch));
            for frame in (54..=66).chain(318..=330) {
                let mut p = r.pose(0., 0., 0., 0., false);
                r.stretch(&mut p, frame as f32 / 60., 0., m.limbs.long_leg, 0.);
                for foot in [8, 14] {
                    let hip = r.bones[foot - 2].base;
                    let ankle = p[foot].transform_point3(r.bones[foot].base);
                    assert!(ankle.z * hip.z.signum() >= hip.z.abs(),
                        "{} frame {frame} ankle {ankle:?} hip {hip:?}", s.key);
                }
            }
        }
    }

    #[test]
    fn stretch_keeps_contact_and_returns() {
        for s in crate::species::all() {
            check_stretch(&s.shape, &s.key);
        }
    }

    #[test]
    fn mixed_limbs_keep_contact_and_return() {
        let all = crate::species::all();
        let mut weights = vec![0; all.len()];
        for i in 0..all.len() {
            for j in 0..i {
                for left in 1..=3 {
                    weights[i] = left;
                    weights[j] = 4 - left;
                    let m = crate::species::mix(&weights).unwrap();
                    check_stretch(
                        &m,
                        &format!("{}:{} {left}:{}", all[i].key, all[j].key, 4 - left),
                    );
                    weights[j] = 0;
                }
            }
            weights[i] = 0;
        }
        weights.fill(1);
        check_stretch(&crate::species::mix(&weights).unwrap(), "equal mix");
    }

    fn check_stretch(m: &crate::model::Morphology, key: &str) {
        let rig = Skeleton::new(m);
        for c in [0., m.crouch, 1.] {
            let r = rig.settled(&rig.crouch(m, c));
            let idle = r.pose(0., 0., 0., 0., false);
            for drop in [0., 0.08] {
                let mut last = idle;
                let mut planted = idle;
                r.stretch(&mut planted, 3., drop, m.limbs.long_leg, 0.);
                for frame in 0..=384 {
                    let mut p = idle;
                    let sleep = r.stretch(&mut p, frame as f32 / 60., drop, m.limbs.long_leg, 0.);
                    assert!((0.0..=1.).contains(&sleep));
                    // Measure in floor space, independently of camera tracking.
                    // Both wrists are planted throughout the descent.
                    if (45..=120).contains(&frame) {
                        let hip = r.bones[0].base;
                        let dx = p[0].transform_point3(hip).x - last[0].transform_point3(hip).x;
                        assert!(dx >= -1e-6, "{} crouch {c} frame {frame} hip {dx}", key);
                    }
                    for (paw, digits, down, up) in
                        [(11, 23..28, 0.74, 5.58), (17, 32..37, 0.39, 5.93)]
                    {
                        let time = frame as f32 / 60.;
                        let expected = if (down..=up).contains(&time) {
                            &planted
                        } else if time <= down - 0.35 || time >= up + 0.35 {
                            &idle
                        } else {
                            continue;
                        };
                        for j in std::iter::once(paw).chain(digits) {
                            assert!(
                                p[j].abs_diff_eq(expected[j], 1e-5),
                                "{} {frame} paw {j}",
                                key
                            );
                        }
                    }
                    for i in [8, 14] {
                        let mid = |q: &[Mat4; 37]| (q[i - 1] + q[i]) * 0.5 + r.hock_delta(q, i);
                        let m = mid(&p);
                        assert!((m.determinant() - 1.).abs() < 0.0001);
                        assert!(
                            m.abs_diff_eq(mid(&last), 0.20),
                            "{} {c} {frame} hock {i}",
                            key
                        );
                        let ankle = r.bones[i].base;
                        // At equal shin and foot weights, a compact heel
                        // must not be pushed through the opposite skin.
                        let shift = |build| (r.hock_skin(&p, i, build) * ankle.extend(1.)).length();
                        assert!(shift(0.) < 1e-5);
                        assert!(shift(0.5) <= shift(1.) + 1e-5);
                        let toe = r.bones[if i == 8 { 20 } else { 29 }].tip;
                        let direction = p[i].transform_vector3(toe - ankle);
                        let length = toe.distance(ankle);
                        assert!(
                            direction.z.abs() < 0.86 * length,
                            "{} {c} frame {frame} foot {i} lateral reach {}",
                            key,
                            direction.z.abs() / length
                        );
                        if matches!(frame, 70 | 314) {
                            assert!(direction.y < -0.70 * length);
                            let shaft = ankle - r.bones[i - 1].base;
                            let posed = p[i - 1].transform_vector3(shaft);
                            let swing =
                                Quat::from_rotation_arc(shaft.normalize(), posed.normalize());
                            let shin = Quat::from_mat4(&p[i - 1]);
                            let foot = Quat::from_mat4(&p[i]);
                            assert!(
                                shin.dot(foot).abs() > swing.dot(foot).abs(),
                                "{} {c} frame {frame} foot {i} twist",
                                key
                            );
                        }
                        assert!(
                            m.transform_point3(ankle)
                                .distance(p[i].transform_point3(ankle))
                                < 0.0001
                        );
                    }
                    if frame == 180 {
                        assert_eq!(sleep, 1.);
                        for i in [8, 14] {
                            let foot = &r.bones[i];
                            let dir = p[i].transform_vector3(foot.tip - foot.base);
                            assert!(dir.x < 0. && dir.z * foot.base.z > 0.);
                            assert!(p[i].y_axis.y < 0., "sole faces down: {} {i}", key);
                        }
                        for i in [8, 11, 14, 17] {
                            let a = r.bones[i].base;
                            assert!(
                                (p[i].transform_point3(a).y - a.y).abs() < 0.002,
                                "{} {c} {i}",
                                key
                            );
                        }
                    }
                    for (i, b) in r.bones.iter().enumerate() {
                        let tip = p[i].transform_point3(b.tip);
                        let step = tip.distance(last[i].transform_point3(b.tip));
                        assert!(step < 0.13, "{} c{c} f{frame} bone{i} step{step}", key);
                        if i != 2 {
                            assert!(
                                p[i].transform_point3(b.base)
                                    .distance(p[b.parent].transform_point3(b.base))
                                    < 0.0001,
                                "{} {i}",
                                key
                            );
                        }
                        if i >= 19 {
                            assert!(tip.y > 0., "{} {i} {frame} {tip:?}", key);
                        }
                        if frame == 0 || frame == 384 {
                            assert!(p[i].abs_diff_eq(idle[i], 0.0001), "{} {i}", key);
                        }
                        if frame == 180 && matches!(i, 19..=22 | 28..=31) {
                            assert!(tip.x < p[0].transform_point3(r.bones[0].base).x);
                        }
                    }
                    last = p;
                }
            }
        }
    }
}
