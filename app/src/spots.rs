//! Where a finger on the picture touches the coat, and where each movable patch lies on the picture.
//! Both work on the skin as it is posed on screen, a little along the hair, where the colour is seen.
//! The answer is given in the two coordinates a patch is stored in, so nothing new is saved.
use crate::{export, model::Vertex};
use glam::{Mat4, Vec2, Vec3};
use std::collections::HashMap;

/// Along the body and around it, both -1..1: what a patch keeps besides its size.
pub(crate) type Place = [f32; 2];

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Touch {
    Miss,
    /// On the rabbit, but where no movable patch goes: the head, the ears, the tail or the feet.
    Elsewhere,
    Coat(Place),
}

struct Point {
    at: Vec3,
    normal: Vec3,
    chart: Vec3,
    bind: [f32; 3],
    extra: [f32; 4],
}

impl Point {
    fn new(v: &Vertex) -> Self {
        Self {
            // The hair carries its colour backward: hardly on a short coat, visibly on a fleece.
            at: Vec3::from_array(v.p) + 0.2 * Vec3::from_array(v.groom),
            normal: Vec3::from_array(v.n),
            chart: Vec3::from_array(v.chart), bind: v.bind, extra: v.extra_skin,
        }
    }
    /// Which way the skin turns, by the bone that carries most of it.
    fn turned(&self, pose: &[Mat4]) -> Vec3 {
        let bone = if self.bind[2] > 0.5 { self.bind[1] } else { self.bind[0] };
        pose[bone as usize].transform_vector3(self.normal)
    }
    /// On the picture (-1..1, up is positive), and how far in front of the camera.
    fn seen(&self, pose: &[Mat4], view: Mat4) -> Vec3 {
        let [a, b, t] = self.bind;
        let [c, d, u, w] = self.extra;
        let on = |bone: f32, share: f32| if share == 0. { Vec3::ZERO } else { pose[bone as usize].transform_point3(self.at) * share };
        let q = view * (on(a, 1. - t - u - w) + on(b, t) + on(c, u) + on(d, w)).extend(1.);
        if q.w > 1e-4 { Vec3::new(q.x / q.w, q.y / q.w, q.w) } else { Vec3::NAN }
    }
}

struct Face {
    corners: [u32; 3],
    coat: bool,
}

#[derive(Clone, Copy)]
struct Anchor {
    face: usize,
    share: Vec3,
}

pub(crate) struct Surface {
    points: Vec<Point>,
    faces: Vec<Face>,
    axis: [f32; 4],
    /// The patches the anchors were found for.
    anchored: Option<([f32; 16], [Option<Anchor>; 4])>,
}

/// Shares of the corners at `p`, or none outside the triangle.
fn within([a, b, c]: [Vec2; 3], p: Vec2) -> Option<Vec3> {
    let area = (b - a).perp_dot(c - a);
    let s = Vec3::new((b - p).perp_dot(c - p), (c - p).perp_dot(a - p), (a - p).perp_dot(b - p)) / area;
    // Folded skin leaves slivers. Rounding gives those shares that do not add up.
    (s.is_finite() && s.min_element() >= 0. && (s.element_sum() - 1.).abs() < 1e-3).then_some(s)
}

impl Surface {
    pub fn new<'a>(skin: impl Iterator<Item = &'a Vertex>, axis: [f32; 4]) -> Self {
        let (mut points, mut faces, mut seen) = (Vec::new(), Vec::new(), HashMap::new());
        let (mut corners, mut coat, mut n) = ([0; 3], true, 0);
        for v in skin {
            corners[n] = *seen.entry(v.p.map(f32::to_bits)).or_insert_with(|| {
                points.push(Point::new(v));
                points.len() as u32 - 1
            });
            let on_tail = v.bind[0] == 18. && v.bind[2] < 0.5 || v.bind[1] == 18. && v.bind[2] >= 0.5;
            coat &= !on_tail && v.eye_uv_side[2] != -1.5 && v.eye_uv_side[2] != -1.25;
            n += 1;
            if n == 3 {
                faces.push(Face { corners, coat });
                (coat, n) = (true, 0);
            }
        }
        Self { points, faces, axis, anchored: None }
    }

    fn charts(&self, f: &Face) -> [Vec3; 3] {
        f.corners.map(|i| self.points[i as usize].chart)
    }

    /// The front-most skin under a point of the picture.
    pub fn touch(&self, pose: &[Mat4], view: Mat4, at: Vec2) -> Touch {
        let seen: Vec<_> = self.points.iter().map(|p| p.seen(pose, view)).collect();
        let mut hit: Option<(f32, &Face, Vec3)> = None;
        for f in &self.faces {
            let q = f.corners.map(|i| seen[i as usize]);
            let Some(s) = within(q.map(Vec3::truncate), at) else { continue };
            // Shares on the picture, undone for perspective.
            let s = s / Vec3::from_array(q.map(|q| q.z));
            let depth = 1. / s.element_sum();
            if hit.as_ref().is_none_or(|h| depth < h.0) { hit = Some((depth, f, s * depth)); }
        }
        let Some((_, face, s)) = hit else { return Touch::Miss };
        let [a, b, c] = self.charts(face);
        match export::spot_place(a * s.x + b * s.y + c * s.z, self.axis) {
            Some(place) if face.coat => Touch::Coat(place),
            _ => Touch::Elsewhere,
        }
    }

    /// The outermost skin over a patch's centre. Under it may lie a folded leg or arm.
    fn anchor(&self, [position, arc]: Place) -> Option<Anchor> {
        let target = export::spot_centre(position, arc);
        let mut best: Option<(f32, Anchor)> = None;
        let mut near: Option<(f32, Anchor)> = None;
        for (i, f) in self.faces.iter().enumerate().filter(|(_, f)| f.coat) {
            let charts = self.charts(f);
            if charts.iter().any(|p| p.y < 0.30) { continue; }
            let q = charts.map(|p| export::spot_frame(p, self.axis));
            if (q[0].y - q[1].y).abs().max((q[1].y - q[2].y).abs()).max((q[2].y - q[0].y).abs()) > 1. { continue; }
            if let Some(share) = within(q, target) {
                let p = charts[0] * share.x + charts[1] * share.y + charts[2] * share.z;
                let out = Vec2::new(p.z, p.y - export::SPOT_AXIS).length();
                if best.as_ref().is_none_or(|b| out > b.0) { best = Some((out, Anchor { face: i, share })); }
            }
            let away = ((q[0] + q[1] + q[2]) / 3. - target).length();
            if near.as_ref().is_none_or(|b| away < b.0) { near = Some((away, Anchor { face: i, share: Vec3::splat(1. / 3.) })); }
        }
        // The ends of the range reach past the rump. The patch then sits on the last of the skin.
        best.or(near).map(|(_, a)| a)
    }

    /// For each patch: its place on the picture (0..1 from the top left), its radius against the
    /// picture's height, and whether its side faces us. The radius of an unused patch is 0.
    pub fn rings(&mut self, pose: &[Mat4], view: Mat4, spots: &[f32; 16]) -> [f32; 16] {
        if self.anchored.as_ref().is_none_or(|(of, _)| of != spots) {
            let old = self.anchored.take();
            let found = std::array::from_fn(|i| {
                let s = &spots[4 * i..4 * i + 4];
                if s[2] == 0. { return None; }
                // Only the patch under the finger moves.
                match &old {
                    Some((of, anchors)) if of[4 * i..4 * i + 2] == s[..2] && anchors[i].is_some() => anchors[i],
                    _ => self.anchor([s[0], s[1]]),
                }
            });
            self.anchored = Some((*spots, found));
        }
        let mut out = [0.; 16];
        let magnify = view.row(1).truncate().length() * 0.5;
        for (i, anchor) in self.anchored.as_ref().unwrap().1.iter().enumerate() {
            let Some(Anchor { face, share }) = *anchor else { continue };
            let q = self.faces[face].corners.map(|c| self.points[c as usize].seen(pose, view));
            let p = q[0] * share.x + q[1] * share.y + q[2] * share.z;
            if !p.is_finite() { continue; }
            let normal: Vec3 = self.faces[face].corners.iter().map(|&c| self.points[c as usize].turned(pose)).sum();
            // The last row of the view grows away from the camera. Keep a ring on the very edge.
            let facing = normal.normalize_or_zero().dot(view.row(3).truncate()) < 0.2;
            let radius = export::spot_radius(spots[4 * i + 2], self.axis) * magnify / p.z;
            out[4 * i..4 * i + 4].copy_from_slice(&[0.5 + 0.5 * p.x, 0.5 - 0.5 * p.y, radius, f32::from(facing)]);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{model, skeleton::Skeleton, species};

    /// The skin of a sample as it sits, seen from its left or right side.
    fn seated(m: &model::Morphology) -> (Surface, [Mat4; 37], [f32; 4]) {
        let base = Skeleton::new(m);
        let to = base.crouch(m, m.crouch);
        let (mut mesh, count, pinna, carried) = model::generate_posed(m, &base, Some(&to), false);
        let axis = export::coat_frame(&mesh, &base).axis;
        let rig = base.settled(&to);
        let settled = crate::Settled { to: &to, carried: &carried, pinna_start: pinna, rig: &rig };
        crate::prepare_skin(&mut mesh, count, &base, m, false, pinna, Some(&settled));
        (Surface::new(mesh[..count].iter(), axis), rig.pose(0., 0., 0., 0., false), axis)
    }
    fn from_side(side: f32) -> Mat4 {
        Mat4::perspective_rh(0.64, 1.4, 0.03, 60.) * Mat4::look_at_rh(Vec3::new(0., 0.9, side * 5.), Vec3::new(0., 0.7, 0.), Vec3::Y)
    }

    #[test]
    fn a_touch_and_the_ring_of_the_patch_it_makes_agree() {
        let samples = species::all();
        std::thread::scope(|threads| for s in samples {
            threads.spawn(move || {
                let (mut skin, pose, axis) = seated(&s.shape);
                for side in [-1., 1.] {
                    let view = from_side(side);
                    let (mut placed, mut beside) = (0, 0);
                    for (x, y) in (-6..=6).flat_map(|x| (-5..=5).map(move |y| (x as f32 * 0.07, y as f32 * 0.07))) {
                        let Touch::Coat([position, arc]) = skin.touch(&pose, view, Vec2::new(x, y)) else { continue };
                        placed += 1;
                        assert!(position.abs() <= 1. && arc.abs() <= 1., "{} {position} {arc}", s.key);
                        assert!(arc * side > -0.25, "{}: touched the far side, {arc}", s.key);
                        let mut spots = [0.; 16];
                        spots[4..8].copy_from_slice(&[position, arc, -0.3, 0.]);
                        let ring = skin.rings(&pose, view, &spots);
                        assert!(ring[2] == 0. && ring[6] > 0.01 && ring[6] < 0.2 && ring[7] == 1., "{} {ring:?}", s.key);
                        // A limb over the trunk lies on the same line outwards: the ring takes the outer skin.
                        let miss = Vec2::new(ring[4] * 2. - 1. - x, 1. - ring[5] * 2. - y).length();
                        assert!(miss < 0.17, "{} touched {x:.2} {y:.2}, ring off by {miss:.3}", s.key);
                        beside += usize::from(miss > 0.05);
                    }
                    assert!(placed > 12 && beside * 8 <= placed, "{}: {placed} places, {beside} off", s.key);
                    assert_eq!(skin.touch(&pose, view, Vec2::new(0.95, 0.95)), Touch::Miss);
                }
                // The paint is where the ring says.
                let mut layout = [0.; 20];
                layout[4..8].copy_from_slice(&[-0.4, 0.5, -0.3, 0.]);
                let a = skin.anchor([-0.4, 0.5]).unwrap();
                let [p, q, r] = skin.charts(&skin.faces[a.face]);
                assert_eq!(export::layout_mask(&layout, p * a.share.x + q * a.share.y + r * a.share.z, axis), -1., "{}", s.key);
            });
        });
    }

    #[test]
    fn a_ring_turns_away_with_its_side() {
        let (mut skin, pose, _) = seated(&species::all()[0].shape);
        let mut spots = [0.; 16];
        spots[..4].copy_from_slice(&[-0.4, 0.6, 0.3, 0.]);
        assert_eq!(skin.rings(&pose, from_side(1.), &spots)[3], 1.);
        assert_eq!(skin.rings(&pose, from_side(-1.), &spots)[3], 0.);
    }
}
