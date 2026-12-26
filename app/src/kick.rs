//! A hanging ear rebounds against the cheek after the outward swing.
//! A compact hopping kick. Rock up over the planted hind feet, then
//! pitch forward onto the forefeet. Swing the hocks behind the pelvis
//! and turn both soles back during flight, with one side leading slightly.
//! The centre follows a short arc so the preview returns to its mark.
use crate::skeleton::{carry, Skeleton};
use glam::{vec3, Mat4};

fn ease(t: f32, a: f32, b: f32) -> f32 {
    let u = ((t - a) / (b - a)).clamp(0., 1.);
    u * u * (3. - 2. * u)
}
// Ease into and out of a constant angular speed. Each end takes a
// fifth of the stroke, reducing peak toe speed on long feet.
fn sweep(t: f32, a: f32, b: f32) -> f32 {
    let u = ((t - a) / (b - a)).clamp(0., 1.);
    if u < 0.2 {
        3.125 * u * u
    } else if u > 0.8 {
        1. - 3.125 * (1. - u).powi(2)
    } else {
        1.25 * (u - 0.1)
    }
}

pub(super) fn flight(t: f32) -> f32 {
    let u = ((t - 0.48) / 0.46).clamp(0., 1.);
    4. * u * (1. - u)
}

impl Skeleton {
    pub(crate) fn kick(&self, p: &mut [Mat4; 37], t: f32, disc: f32) {
        if !(0.0..1.85).contains(&t) {
            return;
        }
        let pulse = |a, b, c| ease(t, a, b) - ease(t, b, c);
        let b = &self.bones;
        let hip = b[0].base;
        let shoulder = b[9].base;
        let span = shoulder.x - hip.x;
        let leg = (b[6].tip - b[6].base).length();
        let air = flight(t);
        let load = pulse(0., 0.22, 0.32);
        let up = pulse(0.32, 0.51, 0.73);
        let down = pulse(0.58, 0.88, 1.05);
        let land = pulse(1.05, 1.18, 1.68);
        self.lower_chest(p, -0.105 * (load + 0.86 * land));
        let rise = carry(hip, hip, 0.19 * up);
        let pivot = rise.transform_point3(shoulder);
        let dive = carry(pivot, pivot, -0.22 * down);
        p[0] = dive * rise;
        p[1] = p[0] * p[1];
        let tail = b[18].base;
        p[18] = carry(
            tail,
            p[0].transform_point3(tail),
            0.64 * pulse(0.32, 0.69, 1.21),
        );
        let neck = b[2].base;
        let skull = p[2].transform_point3(b[3].base);
        let bridge = carry(
            neck,
            p[1].transform_point3(neck),
            0.12 * up - 0.18 * down - 0.13 * (load + land),
        );
        p[2] = bridge * p[2];
        let head = carry(
            skull,
            bridge.transform_point3(skull),
            0.16 * up - 0.16 * down - 0.12 * (load + land),
        );
        for m in &mut p[3..6] {
            *m = head * *m
        }
        for (i, first) in [(6, 19), (12, 28)] {
            let side = b[i].base.z.signum();
            let ear = if i == 6 { 4 } else { 5 };
            let base = p[ear].transform_point3(b[ear].base);
            let lag = t - 0.024 * side;
            let wave =
                ease(lag, 0.36, 0.68) - 1.43 * ease(lag, 0.68, 1.04) + 0.43 * ease(lag, 1.04, 1.54);
            let hang = self.ear_carriage;
            // The cheek stops the inward rebound of a hanging ear after
            // landing. Preserve the fore-aft swing and the outward stroke.
            let rebound = hang * ease(-wave, 0., 0.14);
            let turn = Mat4::from_rotation_x(side * 0.31 * wave * (1. - 2. * hang) * (1. - rebound))
                * Mat4::from_rotation_z((0.42 - 0.88 * hang) * (1. - 0.82 * disc) * wave);
            p[ear] = Mat4::from_translation(base) * turn * Mat4::from_translation(-base) * p[ear];

            // The glenoids stay on the pitch axis when the forefeet touch.
            let arm = i + 3;
            let wrist = b[arm + 2].base;
            let fold = pulse(0.39, 0.58, 0.86);
            let tuck = carry(b[arm].base, b[arm].base, -0.24 * fold);
            let front = rise * tuck;
            for j in arm..arm + 2 {
                p[j] = front * p[j]
            }
            let palm = front * carry(wrist, wrist, -0.67 * fold);
            p[arm + 2] = palm * p[arm + 2];
            for m in &mut p[first + 4..first + 9] {
                *m = palm * *m
            }

            let ankle = b[i + 2].base;
            // Fold the toes before drawing the hocks under the pelvis.
            // Stagger the two rotations so their maximum speeds don't add.
            let peak = 0.70 + side * 0.012;
            let kick = sweep(t, 0.49, peak) - sweep(t, peak, 0.93);
            let swing =
                (pulse(0.46, 0.65 + side * 0.018, 1.04) * std::f32::consts::FRAC_PI_2).sin();
            let angle = -(2.40 + 0.12 * side) * kick;
            let rot = Mat4::from_rotation_z(angle);
            // Rotate the ankle around the hip instead of crossing the knee
            // solver's singularity on a straight chord.
            let v = ankle - b[i].base;
            let theta = v.y.atan2(v.x);
            let a = theta + (-2.95 - theta) * swing;
            let radius = v.truncate().length() * (1. - swing) + 1.16 * leg * swing;
            let mut offset = vec3(radius * a.cos() - v.x, radius * a.sin() - v.y, 0.);
            // Pass the toes under the ankle without driving a wide fan into the floor.
            let clearance = b[first..first + 4]
                .iter()
                .map(|d| {
                    let tip = d.tip - ankle;
                    tip.y - rot.transform_vector3(tip).y
                })
                .fold(0., f32::max);
            let socket = p[0].transform_point3(b[i].base);
            let shift = socket - b[i].base;
            offset.y = offset.y.max(clearance - 0.44 * air - shift.y);
            let target = ankle + offset + shift;
            self.place_hind_leg(p, i, target);
            let foot = carry(ankle, target, angle);
            p[i + 2] = foot;
            for m in &mut p[first..first + 4] {
                *m = foot * *m
            }
        }
        // Yaw the whole connected chain and roll about the spine only in air.
        let centre = hip.lerp(shoulder, 0.5);
        let twist = pulse(0.48, 0.69, 0.94);
        let height = (0.48 + 0.15 * leg) * air;
        let world = Mat4::from_translation(centre + vec3(0.09 * span * twist, height, 0.))
            * Mat4::from_rotation_y(0.28 * twist)
            * Mat4::from_rotation_x(-0.24 * twist)
            * Mat4::from_translation(-centre);
        for m in p {
            *m = world * *m
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flight_and_landing() {
        let all = crate::species::all();
        let mut cases: Vec<_> = all
            .iter()
            .map(|s| (s.key.to_string(), s.shape.clone()))
            .collect();
        let n = crate::species::all().len();
        for i in 0..n {
            for j in 0..i {
                for weight in 1..4 {
                    let mut w = vec![0; n];
                    w[i] = weight;
                    w[j] = 4 - weight;
                    cases.push((
                        format!("{i}:{j}:{weight}"),
                        crate::species::mix(&w).unwrap(),
                    ));
                }
            }
        }
        cases.push(("all".into(), crate::species::mix(&vec![1; n]).unwrap()));
        for (key, m) in cases {
            let r = Skeleton::new(&m);
            let r = r.settled(&r.crouch(&m, m.crouch));
            let mut last = r.pose(0., 0., 0., 0., false);
            for f in 0..=222 {
                let t = f as f32 / 120.;
                let idle = r.pose(t, 0., 0., 0., false);
                let mut p = idle;
                r.kick(&mut p, t, m.ear_disc);
                for (i, b) in r.bones.iter().enumerate() {
                    let tip = p[i].transform_point3(b.tip);
                    let gap = p[i]
                        .transform_point3(b.base)
                        .distance(p[b.parent].transform_point3(b.base));
                    assert!(gap < 1e-4, "{key} frame {f} bone {i} joint {gap}");
                    let step = tip.distance(last[i].transform_point3(b.tip));
                    assert!(step < 0.14, "{key} frame {f} bone {i} step {step}");
                    if f == 0 || f == 222 {
                        assert!(p[i].abs_diff_eq(idle[i], 1e-4), "{key} {f} {i}")
                    }
                    if i >= 19 {
                        assert!(tip.y > 0., "{key} frame {f} toe {i} y {}", tip.y);
                        if f == 84 {
                            assert!(tip.y > 0.09, "{key} toe {i} airborne {}", tip.y)
                        }
                        if f < 38 || f > 137 {
                            assert!(
                                tip.distance(idle[i].transform_point3(b.tip)) < 1e-4,
                                "{key} {f} toe {i} planted"
                            )
                        }
                    }
                }
                if f == 84 {
                    for j in [8, 14] {
                        assert!(p[j].x_axis.x < -0.4, "{key} foot {j} must kick back");
                    }
                }
                last = p;
            }
        }
    }
}
