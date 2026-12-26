//! Mounting a rounded cushion. Keep toes planted and solve each elbow
//! to a stationary wrist while the pelvis moves under the thorax.
use crate::skeleton::{angle, carry, joint, Skeleton};
use glam::{vec3, Mat4};
impl Skeleton {
    pub(crate) fn mount(&self, p: &mut [Mat4; 37], t: f32, dewlap: f32) -> [f32; 4] {
        let b = &self.bones;
        let hip = b[0].base;
        let shoulder = b[9].base;
        let wrist = b[11].base;
        let span = shoulder.x - hip.x;
        let axis = |i: usize| b[i].tip - b[i].base;
        let length = |i| axis(i).truncate().length();
        let ramp = |a: f32, c: f32| {
            let x = ((t - a) / (c - a)).clamp(0., 1.);
            x * x * (3. - 2. * x)
        };
        let load = ramp(0.18, 0.92) - ramp(2.52, 3.28);
        let wave =
            (ramp(0.91, 1.17) - ramp(2.15, 2.49)) * ((t - 1.) * std::f32::consts::TAU * 3.6).sin();
        let shift = vec3(
            (hip.y - b[8].base.y) * (0.40 * load + 0.15 * wave),
            length(6) * (0.46 * load + 0.095 * wave),
            0.,
        );
        let rotation = -0.055 * load - 0.049 * wave;
        p[0] = carry(hip, hip + shift, rotation);
        p[1] = p[0] * p[1];
        let neck = b[2].base;
        let skull = p[2].transform_point3(b[3].base);
        let bridge = carry(
            neck,
            p[1].transform_point3(neck),
            (-0.79 + dewlap * 0.11) * load,
        );
        p[2] = bridge * p[2];
        let head = carry(
            skull,
            bridge.transform_point3(skull),
            -0.31 * load + 0.017 * wave,
        );
        for m in &mut p[3..6] {
            *m = head * *m
        }
        p[18] = p[0] * p[18];
        let radius = 0.34 * span;
        let height = 0.50 * (shoulder.y - wrist.y) + 0.08;
        let reach = radius + length(11) * 0.65;
        for (leg, first) in [(6, 23), (12, 32)] {
            self.place_hind_leg(p, leg, b[leg + 2].base);
            let arm = leg + 3;
            let from = p[1].transform_point3(b[arm].base);
            let base = b[arm + 2].base;
            let lift = ramp(0.09, 0.65) - ramp(2.73, 3.32);
            let point = base
                + vec3(
                    reach * load,
                    height * lift + 0.055 * (4. * lift * (1. - lift)),
                    0.,
                );
            let elbow = joint(from, point, length(arm), length(arm + 1), -1., b[arm].tip.z);
            p[arm] = carry(b[arm].base, from, angle(elbow - from) - angle(axis(arm)));
            p[arm + 1] = carry(
                b[arm + 1].base,
                elbow,
                angle(point - elbow) - angle(axis(arm + 1)),
            );
            let paw = Mat4::from_translation(point - base);
            p[arm + 2] = paw;
            for m in &mut p[first..first + 5] {
                *m = paw * *m
            }
        }
        [
            wrist.x + reach + 0.55 * length(11),
            height,
            -radius,
            ramp(0., 0.16) - ramp(3.24, 3.4),
        ]
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chest_drives_fold() {
        for s in crate::species::all() {
            for amount in [0., 0.5, 1.] {
                let mut m = s.shape.clone();
                m.dewlap = amount;
                let r = Skeleton::new(&m);
                let r = r.settled(&r.crouch(&m, m.crouch));
                let mut fold = crate::dewlap::Motion::default();
                let mut travel = 0.;
                let mut previous = glam::Vec3::ZERO;
                for f in 0..=204 {
                    let t = f as f32 / 60.;
                    let mut p = r.pose(t, 0., 0., 0., false);
                    r.mount(&mut p, t, amount);
                    let (shift, _) = fold.step(&r, &p, amount, 1. / 60.);
                    assert!(shift.length() <= 0.03501 * amount);
                    if (70..130).contains(&f) {
                        travel += previous.distance(shift);
                    }
                    previous = shift;
                }
                assert_eq!(travel > 0.001, amount > 0.);
            }
        }
    }
    #[test]
    fn planted() {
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
            for f in 0..=408 {
                let t = f as f32 / 120.;
                let idle = r.pose(t, 0., 0., 0., false);
                let mut p = idle;
                r.mount(&mut p, t, m.dewlap);
                for (i, b) in r.bones.iter().enumerate() {
                    let tip = p[i].transform_point3(b.tip);
                    let gap = p[i]
                        .transform_point3(b.base)
                        .distance(p[b.parent].transform_point3(b.base));
                    assert!(gap < 1e-4, "{key} frame {f} bone {i} joint {gap}");
                    if i == 6 {
                        assert!(
                            tip.y >= b.tip.y.min(0.16) - 0.015,
                            "{key} knee {} at {f} initial {}",
                            tip.y,
                            b.tip.y
                        );
                    }
                    let step = tip.distance(last[i].transform_point3(b.tip));
                    assert!(step < 0.18, "{key} frame {f} bone {i} step {step}");
                    if f == 0 || f == 408 {
                        assert!(p[i].abs_diff_eq(idle[i], 1e-4), "{key} {f} {i}")
                    }

                    if (19..23).contains(&i) || (28..32).contains(&i) {
                        assert!(p[i].abs_diff_eq(idle[i], 1e-4));
                    }
                    if (i == 11 || i == 17) && (115..295).contains(&f) {
                        assert!(p[i].abs_diff_eq(last[i], 1e-4));
                    }
                }
                last = p;
            }
        }
    }
}
