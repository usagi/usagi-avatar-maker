//! One hind-foot strike. The forepaws bear the weight while the hips rise.
//! Keep the landing separate from the slower compression of the haunches.
//! Distances are in the settled rig, time in seconds.
use crate::skeleton::{carry, Skeleton};
use glam::{vec3, Mat4};

impl Skeleton {
    pub(crate) fn thump(&self, p: &mut [Mat4; 37], t: f32) {
        if !(0.0..1.45).contains(&t) {
            return;
        }
        let ramp = |a: f32, b: f32| {
            let x = ((t - a) / (b - a)).clamp(0., 1.);
            x * x * (3. - 2. * x)
        };
        let alert = ramp(0., 0.24) - ramp(0.92, 1.45);
        let load = ramp(0.14, 0.34) - ramp(0.34, 0.49);
        let thrust = ramp(0.34, 0.58) - ramp(0.58, 0.76);
        // Accelerate into contact, then stop without a second bounce.
        let drop = ((t - 0.58) / 0.105).clamp(0., 1.);
        let lift = ramp(0.40, 0.58) - drop * drop;
        let absorb = ramp(0.685, 0.765) - ramp(0.765, 1.04);
        let flick =
            ramp(0.40, 0.63) - ramp(0.63, 0.77) - 0.45 * (ramp(0.70, 0.81) - ramp(0.81, 1.06));
        let b = &self.bones;
        let shoulder = b[9].base;
        let waist = b[1].base;
        let hip = b[0].base;
        let span = (shoulder.x - hip.x).max(0.5);
        let leg = (b[6].tip - b[6].base).length();
        let travel = (0.44 * leg).min(0.18 * span);
        let pitch = travel / span * (0.13 * load - thrust + 0.16 * absorb);
        // Rotate about the line through both glenoids. Neither forelimb
        // needs to move, even if the resting elbows are already flexed.
        p[1] = carry(shoulder, shoulder, pitch * 0.84);
        p[0] = carry(waist, p[1].transform_point3(waist), pitch * 1.16);
        let tail = b[18].base;
        p[18] = carry(tail, p[0].transform_point3(tail), pitch * 0.55);
        for (i, first) in [(6, 19), (12, 28)] {
            let ankle = b[i + 2].base;
            let raised = ankle + vec3(-0.14, 1., 0.) * (travel * lift);
            self.place_hind_leg(p, i, raised);
            let foot = carry(ankle, raised, 0.09 * lift);
            p[i + 2] = foot;
            for toe in &mut p[first..first + 4] {
                *toe = foot * *toe;
            }
        }
        let neck = b[2].base;
        let skull = p[2].transform_point3(b[3].base);
        let bridge = carry(
            neck,
            p[1].transform_point3(neck),
            -0.08 * alert + 0.06 * absorb,
        );
        p[2] = bridge * p[2];
        let head = carry(
            skull,
            bridge.transform_point3(skull),
            0.12 * alert - 0.09 * absorb,
        );
        // Idle head and ears already inherit the neck. Apply only the
        // additional displacement, not the idle rotation a second time.
        for m in &mut p[3..6] {
            *m = head * *m;
        }
        for i in [4, 5] {
            let base = p[i].transform_point3(b[i].base);
            let side = b[i].base.z.signum();
            let spread = side * (0.10 * alert + 0.15 * flick) * (1. - 2. * self.ear_carriage);
            p[i] = Mat4::from_translation(base)
                * Mat4::from_rotation_x(spread)
                * Mat4::from_rotation_z(0.17 * flick)
                * Mat4::from_translation(-base)
                * p[i];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_strike_with_planted_forepaws() {
        for sample in crate::species::all() {
            let m = &sample.shape;
            let rest = Skeleton::new(m);
            for crouch in [0., m.crouch, 1.] {
                let r = rest.settled(&rest.crouch(m, crouch));
                let mut motion = crate::dewlap::Motion::default();
                let mut peak = 0.0_f32;
                let mut contacts = 0;
                let mut lifted = false;
                for frame in 0..=135 {
                    let t = frame as f32 / 60.;
                    let idle = r.pose(0.73, 0., 0., 0., false);
                    let mut p = idle;
                    r.thump(&mut p, t);
                    for i in [
                        9, 10, 11, 15, 16, 17, 23, 24, 25, 26, 27, 32, 33, 34, 35, 36,
                    ] {
                        assert_eq!(p[i], idle[i]);
                    }
                    for i in 1..37 {
                        let b = &r.bones[i];
                        let at = |j: usize| p[j].transform_point3(b.base);
                        let gap = at(i).distance(at(b.parent));
                        assert!(gap < 1e-4, "{} {crouch} {t} {i} {gap}", sample.key);
                    }
                    for i in [8, 14, 19, 20, 21, 22, 28, 29, 30, 31] {
                        let tip = r.bones[i].tip;
                        let d = p[i].transform_point3(tip) - idle[i].transform_point3(tip);
                        assert!(d.y >= -1e-5);
                        if t >= 0.685 || t <= 0.4 {
                            assert!(d.length() < 1e-5);
                        }
                        if frame == 35 {
                            assert!(d.y > 0.08);
                        }
                    }
                    let up = (p[8].transform_point3(r.bones[8].base) - r.bones[8].base).y > 0.001;
                    if lifted && !up {
                        contacts += 1;
                    }
                    lifted = up;
                    let (shift, active) = motion.step(&r, &p, 1., 1. / 60.);
                    peak = peak.max(shift.length());
                    if frame == 135 {
                        assert!(!active);
                    }
                    if frame == 0 || t >= 1.45 {
                        for i in 0..37 {
                            assert!(p[i].abs_diff_eq(idle[i], 1e-5));
                        }
                    }
                }
                assert_eq!(contacts, 1);
                assert!(peak > 0. && peak <= 0.03501);
            }
        }
    }
}
