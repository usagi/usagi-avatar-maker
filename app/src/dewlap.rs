//! When the chest turns upright, the free edge hangs from its attachment.
//! The dewlap stays rooted to the breast. The lower fold yields to the
//! jaw and lags the moving torso. Filter the actual rig pose rather than
//! a named clip or an idle oscillator. Units are model lengths and seconds.
use crate::{model::Morphology, skeleton::Skeleton};
use glam::{vec3, Mat4, Vec3};

pub const TILT: f32 = 0.14;

pub struct Fold {
    pub center: Vec3,
    pub radii: Vec3,
    pub rise: f32,
}

impl Fold {
    pub fn new(m: &Morphology, rig: &Skeleton) -> Option<Self> {
        if m.dewlap <= 0. {
            return None;
        }
        // Much of a small ellipsoid is buried in the breast. Grow its
        // radius faster at first so midrange settings show.
        let t = m.dewlap.sqrt();
        let shoulder = rig.bones[1].tip;
        Some(Self {
            center: vec3(
                shoulder.x - 0.09 + 0.13 * t,
                shoulder.y - 0.035 - 0.045 * t,
                0.,
            ),
            radii: vec3(
                0.118 + 0.075 * t,
                0.063 + 0.115 * t,
                m.chest_width * (0.52 + 0.69 * t),
            ),
            rise: 0.080 * t,
        })
    }

    // The base follows the sternum slightly behind and below the
    // shoulder. The free edge keeps its downward direction as it rises.
    pub fn pivot(rig: &Skeleton) -> Vec3 {
        rig.bones[1].tip - vec3(0.12, 0.105, 0.)
    }

    // Only counter-rotate the breast contribution. A point on the jaw
    // or foreleg can pass through the same ellipsoid in a low crouch.
    pub fn support(&self, v: &crate::model::Vertex, back: glam::Mat4) -> f32 {
        let mask = self.weight(back.transform_point3(Vec3::from_array(v.p)));
        if mask == 0. {
            return 0.;
        }
        let [a, b, t] = v.bind;
        let [c, d, u, w] = v.extra_skin;
        let chest: f32 = [(a, 1. - t - u - w), (b, t), (c, u), (d, w)]
            .into_iter()
            .filter(|&(bone, _)| bone == 1.)
            .map(|(_, weight)| weight)
            .sum();
        mask * chest
    }

    pub fn weight(&self, p: Vec3) -> f32 {
        let mut d = p - self.center;
        d.y -= self.rise * (d.z / self.radii.z).clamp(-1., 1.).powi(2);
        let (s, c) = TILT.sin_cos();
        let q = vec3(c * d.x + s * d.y, -s * d.x + c * d.y, d.z) / self.radii;
        let smooth = |v: f32| {
            let t = v.clamp(0., 1.);
            t * t * (3. - 2. * t)
        };
        // Fade into the sternum, sides and jaw. Avoid a hard mask at the
        // boundary of the implicit volume, which would split adjacent faces.
        smooth((1.85 - q.length_squared()) / 0.8)
            * smooth((q.x + 0.55) / 1.05)
            * smooth((0.85 - q.y) / 1.05)
    }
}

#[derive(Default)]
pub struct Motion {
    previous: Option<Vec3>,
    position: Vec3,
    velocity: Vec3,
}

impl Motion {
    /// The pose already carries the chest, so return only the residual
    /// displacement. A held turn keeps a small compression under the chin.
    pub fn step(&mut self, rig: &Skeleton, pose: &[Mat4], amount: f32, dt: f32) -> (Vec3, bool) {
        if amount <= 0. {
            *self = Self::default();
            return (Vec3::ZERO, false);
        }
        let root = rig.bones[1].tip;
        let jaw = rig.bones[3].base + vec3(0.18, -0.14, 0.);
        let chest = pose[1].transform_point3(root) - root;
        let relative = pose[3].transform_point3(jaw) - pose[1].transform_point3(jaw);
        let target = chest + relative * vec3(0.07, 0.19, 0.12);
        let previous = self.previous.unwrap_or(target);
        if self.previous.is_none() || dt > 0.25 {
            self.position = target;
            self.velocity = Vec3::ZERO;
        } else if dt > 0. {
            // Interpolate the drive across long frames. A fuller fold has
            // greater travel and a lower natural frequency.
            let omega = 32. - 15. * amount;
            let steps = (dt * 180.).ceil() as u32;
            let h = dt / steps as f32;
            for step in 1..=steps {
                let drive = previous.lerp(target, step as f32 / steps as f32);
                self.velocity +=
                    ((drive - self.position) * omega * omega - self.velocity * (1.5 * omega)) * h;
                self.position += self.velocity * h;
            }
        }
        self.previous = Some(target);
        let moving =
            self.position.distance_squared(target) > 1e-10 || self.velocity.length_squared() > 1e-8;
        if !moving {
            self.position = target;
            self.velocity = Vec3::ZERO;
        }
        (
            (self.position - chest).clamp_length_max(0.035) * amount,
            moving,
        )
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn turn(hz: usize, amount: f32, side: f32) -> Vec<Vec3> {
        let m = crate::species::shape("lop").unwrap();
        let rest = Skeleton::new(&m);
        let rig = rest.settled(&rest.crouch(&m, m.crouch));
        let mut motion = Motion::default();
        let mut samples = Vec::new();
        for i in 0..=3 * hz {
            let seconds = i as f32 / hz as f32;
            let x = ((seconds - 0.5) * 2.).clamp(0., 1.) - ((seconds - 1.5) * 2.).clamp(0., 1.);
            let face = side * x * x * (3. - 2. * x);
            let pose = rig.pose(0., 0., face, 1., false);
            let (shift, moving) = motion.step(&rig, &pose, amount, 1. / hz as f32);
            assert!(shift.is_finite() && shift.length() <= 0.03501 * amount);
            if i == 3 * hz {
                assert!(!moving);
                assert_eq!(shift, Vec3::ZERO);
            }
            if i % (hz / 10) == 0 {
                samples.push(shift);
            }
        }
        samples
    }

    #[test]
    fn turns_lag_and_settle_across_frame_rates() {
        let full = turn(60, 1., 1.);
        let half = turn(60, 0.5, 1.);
        let left = turn(60, 1., -1.);
        assert!(turn(60, 0., 1.).iter().all(|x| *x == Vec3::ZERO));
        assert!(full[10].z > half[10].z && half[10].z > 0.);
        assert!(full[11].z > full[10].z && full[20].z > 0.);
        for hz in [20, 30, 120] {
            for (i, p) in turn(hz, 1., 1.).iter().enumerate() {
                assert!(p.distance(full[i]) < 0.001);
                assert!((left[i].z + full[i].z).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn chest_translation_and_restarting() {
        let rig = Skeleton::new(&crate::species::shape("lop").unwrap());
        let mut motion = Motion::default();
        let mut pose = [Mat4::IDENTITY; 37];
        motion.step(&rig, &pose, 1., 0.);
        pose.fill(Mat4::from_translation(Vec3::Y * 0.06));
        let (shift, active) = motion.step(&rig, &pose, 1., 0.016);
        assert!(active && shift.y < 0.);
        assert_eq!(motion.step(&rig, &pose, 1., 1.), (Vec3::ZERO, false));
    }

    #[test]
    fn mask_is_local_in_every_base() {
        for sample in crate::species::all() {
            let mut m = sample.shape.clone();
            let rig = Skeleton::new(&m);
            assert!(Fold::new(&m, &rig).is_none());
            m.dewlap = 1.;
            let f = Fold::new(&m, &rig).unwrap();
            assert!(f.weight(f.center + vec3(0.14, -0.04, 0.)) > 0.85);
            for i in [0, 3, 4, 5, 8, 11, 14, 17, 18] {
                assert_eq!(f.weight(rig.bones[i].tip), 0.);
            }
        }
    }
}
