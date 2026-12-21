//! Automatic UV layout for the export mesh.
//!
//! Faces are gathered into charts whose normals stay within a cone, each chart
//! is laid flat by projecting it along its mean normal, and the charts are
//! packed at one scale. Projection keeps the texel density within 1/cos(cone)
//! of uniform everywhere, which is what the fur noise of the target shader
//! needs; the price is more seams than a relaxing unwrap would leave.
use glam::{vec2, Vec2, Vec3};
use std::collections::{HashMap, VecDeque};

pub struct Layout {
    /// Texture coordinates of each triangle's corners, in texels, origin at the top left.
    pub corners: Vec<[Vec2; 3]>,
    /// Chart of each triangle.
    pub chart: Vec<u32>,
    /// Per chart: the directions of +u and +v in space, and the projection axis.
    pub frames: Vec<[Vec3; 3]>,
    pub texels_per_unit: f32,
}

const NONE: u32 = u32::MAX;
/// Least cosine between a face and the axis of its chart: the face keeps at least this share of the texel density.
const FLOOR: f32 = 0.5;

/// Lay `triangles` out in a square of `size` texels with `pad` texels around every chart.
/// `cone` is the cosine of the widest angle between a face and its chart's axis while growing.
pub fn unwrap(points: &[Vec3], triangles: &[[u32; 3]], size: u32, pad: u32, cone: f32) -> Layout {
    let normals: Vec<Vec3> = triangles.iter().map(|t| {
        let [a, b, c] = t.map(|i| points[i as usize]);
        (b - a).cross(c - a)
    }).collect();
    let unit: Vec<Vec3> = normals.iter().map(|n| n.normalize_or_zero()).collect();
    let mut edges: HashMap<(u32, u32), [u32; 2]> = HashMap::new();
    for (f, t) in triangles.iter().enumerate() {
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            let slot = edges.entry((a.min(b), a.max(b))).or_insert([NONE; 2]);
            if slot[0] == NONE { slot[0] = f as u32 } else if slot[1] == NONE { slot[1] = f as u32 }
        }
    }
    let edges = &edges;
    let neighbours = |f: usize| {
        let t = triangles[f];
        (0..3).filter_map(move |k| {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            edges[&(a.min(b), a.max(b))].into_iter().find(|&g| g != NONE && g != f as u32)
        })
    };

    // Grow charts breadth first from the lowest unclaimed face.
    let mut chart = vec![NONE; triangles.len()];
    let mut sums: Vec<Vec3> = Vec::new();
    let grow = |chart: &mut Vec<u32>, sums: &mut Vec<Vec3>| {
        let mut queue = VecDeque::new();
        for seed in 0..triangles.len() {
            if chart[seed] != NONE { continue; }
            let id = sums.len() as u32;
            let mut sum = normals[seed];
            chart[seed] = id;
            queue.push_back(seed);
            while let Some(f) = queue.pop_front() {
                let axis = sum.normalize_or_zero();
                for g in neighbours(f) {
                    let g = g as usize;
                    // Near the running axis, and never far from the seed, so the axis cannot wander.
                    if chart[g] == NONE && unit[g].dot(axis) >= cone && unit[g].dot(unit[seed]) >= FLOOR {
                        chart[g] = id;
                        sum += normals[g];
                        queue.push_back(g);
                    }
                }
            }
            sums.push(sum);
        }
    };
    grow(&mut chart, &mut sums);
    // Hand the faces of crumbs to a neighbouring chart that can still show them.
    let mut sizes = vec![0u32; sums.len()];
    for &c in &chart { sizes[c as usize] += 1; }
    for _ in 0..3 {
        for f in 0..triangles.len() {
            let own = chart[f] as usize;
            if sizes[own] >= 12 { continue; }
            let best = neighbours(f).map(|g| chart[g as usize] as usize)
                .filter(|&c| c != own && sizes[c] >= sizes[own])
                .map(|c| (unit[f].dot(sums[c].normalize_or_zero()), c))
                .filter(|&(d, _)| d >= FLOOR + 0.1)
                .max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)));
            if let Some((_, c)) = best {
                sizes[own] -= 1;
                sizes[c] += 1;
                sums[own] -= normals[f];
                sums[c] += normals[f];
                chart[f] = c as u32;
            }
        }
    }
    // A chart must show every face from its front, at no less than FLOOR of
    // the full texel density, and must not fold over itself. Faces that fail
    // leave their chart and form new ones.
    let total: f32 = normals.iter().map(|n| n.length() / 2.).sum();
    let grid = (size as f32 * size as f32 * 0.3 / total.max(1e-12)).sqrt();
    for _ in 0..4 {
        let mut cells: HashMap<(u32, i32, i32), u32> = HashMap::new();
        let mut out = Vec::new();
        for (f, t) in triangles.iter().enumerate() {
            let c = chart[f];
            let n = sums[c as usize].normalize_or(Vec3::Y);
            if unit[f].dot(n) < FLOOR { out.push(f); continue; }
            let u = n.cross(if n.y.abs() < 0.9 { Vec3::Y } else { Vec3::X }).normalize();
            let v = u.cross(n);
            let [a, b, d] = t.map(|i| vec2(points[i as usize].dot(u), points[i as usize].dot(v)) * grid);
            let area = (b - a).perp_dot(d - a);
            if area.abs() < 1e-9 { continue; }
            let (low, high) = (a.min(b).min(d).floor(), a.max(b).max(d).ceil());
            let mut folded = false;
            let mut mine = Vec::new();
            for y in low.y as i32..=high.y as i32 {
                for x in low.x as i32..=high.x as i32 {
                    let q = vec2(x as f32 + 0.5, y as f32 + 0.5);
                    let w = [(b - q).perp_dot(d - q) / area, (d - q).perp_dot(a - q) / area, (a - q).perp_dot(b - q) / area];
                    if w.iter().any(|&v| v < 0.05) { continue; }
                    if cells.contains_key(&(c, x, y)) { folded = true; } else { mine.push((c, x, y)); }
                }
            }
            if folded { out.push(f); } else { for cell in mine { cells.insert(cell, f as u32); } }
        }
        if out.is_empty() { break; }
        for f in out {
            sums[chart[f] as usize] -= normals[f];
            chart[f] = NONE;
        }
        grow(&mut chart, &mut sums);
    }
    // Renumber the charts that still have faces.
    let mut renumber = vec![NONE; sums.len()];
    let mut axes = Vec::new();
    for c in chart.iter_mut() {
        if renumber[*c as usize] == NONE {
            renumber[*c as usize] = axes.len() as u32;
            axes.push(sums[*c as usize].normalize_or(Vec3::Y));
        }
        *c = renumber[*c as usize];
    }

    // Project every chart along its axis, the longer side along u.
    let mut frames = Vec::with_capacity(axes.len());
    let mut boxes = vec![(Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)); axes.len()];
    for &n in &axes {
        let t = n.cross(if n.y.abs() < 0.9 { Vec3::Y } else { Vec3::X }).normalize();
        frames.push([t, t.cross(n), n]);
    }
    let project = |frames: &[[Vec3; 3]], c: usize, p: Vec3| vec2(p.dot(frames[c][0]), p.dot(frames[c][1]));
    for pass in 0..2 {
        for b in boxes.iter_mut() { *b = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)); }
        for (f, t) in triangles.iter().enumerate() {
            let c = chart[f] as usize;
            for &i in t {
                let q = project(&frames, c, points[i as usize]);
                boxes[c] = (boxes[c].0.min(q), boxes[c].1.max(q));
            }
        }
        if pass == 0 {
            for (frame, b) in frames.iter_mut().zip(&boxes) {
                let extent = b.1 - b.0;
                if extent.y > extent.x { *frame = [frame[1], -frame[0], frame[2]]; }
            }
        }
    }

    // Shelf packing, tallest first; shrink the scale until everything fits.
    let mut order: Vec<usize> = (0..axes.len()).collect();
    order.sort_by(|&a, &b| (boxes[b].1.y - boxes[b].0.y).total_cmp(&(boxes[a].1.y - boxes[a].0.y)).then(a.cmp(&b)));
    let area: f32 = boxes.iter().map(|b| (b.1.x - b.0.x) * (b.1.y - b.0.y)).sum();
    let mut scale = (size as f32 * size as f32 / area.max(1e-12)).sqrt();
    let mut origins = vec![Vec2::ZERO; axes.len()];
    loop {
        let (mut x, mut y, mut shelf) = (0u32, 0u32, 0u32);
        let mut fits = true;
        for &c in &order {
            let extent = (boxes[c].1 - boxes[c].0) * scale;
            let (w, h) = (extent.x.ceil() as u32 + 2 * pad + 1, extent.y.ceil() as u32 + 2 * pad + 1);
            if w > size { fits = false; break; }
            if x + w > size { x = 0; y += shelf; shelf = 0; }
            if y + h > size { fits = false; break; }
            origins[c] = vec2((x + pad) as f32 + 0.5, (y + pad) as f32 + 0.5);
            x += w;
            shelf = shelf.max(h);
        }
        if fits { break; }
        scale *= 0.97;
    }
    let corners = triangles.iter().enumerate().map(|(f, t)| {
        let c = chart[f] as usize;
        t.map(|i| origins[c] + (project(&frames, c, points[i as usize]) - boxes[c].0) * scale)
    }).collect();
    Layout { corners, chart, frames, texels_per_unit: scale }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec3;

    #[test]
    fn a_cube_unwraps_into_six_charts_that_do_not_touch() {
        // Two triangles per face, subdivided once so that charts have interior edges.
        let corners = |axis: usize, sign: f32| {
            let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
            let at = |a: f32, b: f32| { let mut p = [0.; 3]; p[axis] = sign; p[u] = a; p[v] = b; Vec3::from_array(p) };
            let quad = [at(-1., -1.), at(1., -1.), at(1., 1.), at(-1., 1.)];
            if sign > 0. { quad } else { [quad[0], quad[3], quad[2], quad[1]] }
        };
        let mut soup = Vec::new();
        for axis in 0..3 {
            for sign in [-1., 1.] {
                let q = corners(axis, sign);
                soup.extend([q[0], q[1], q[2], q[0], q[2], q[3]]);
            }
        }
        let (firsts, indices) = crate::simplify::weld(&soup, 1e-6, |_| 0);
        let points: Vec<Vec3> = firsts.iter().map(|&i| soup[i]).collect();
        let triangles: Vec<[u32; 3]> = indices.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect();
        let layout = unwrap(&points, &triangles, 256, 4, 0.7);
        assert_eq!(layout.frames.len(), 6);
        // Every face keeps its shape and scale, and stays inside the square.
        for (t, uv) in triangles.iter().zip(&layout.corners) {
            let [a, b, c] = t.map(|i| points[i as usize]);
            let area = (b - a).cross(c - a).length() * layout.texels_per_unit.powi(2);
            let flat = (uv[1] - uv[0]).perp_dot(uv[2] - uv[0]).abs();
            assert!((area - flat).abs() < 1e-2 * area, "{area} {flat}");
            assert!(uv.iter().all(|p| p.min_element() >= 4. && p.max_element() <= 252.));
        }
        // Charts are apart by twice the padding.
        let boxes: Vec<(Vec2, Vec2)> = (0..6).map(|c| {
            let of = layout.corners.iter().zip(&layout.chart).filter(|x| *x.1 == c).flat_map(|x| x.0);
            (of.clone().fold(Vec2::MAX, |m, p| m.min(*p)), of.fold(Vec2::MIN, |m, p| m.max(*p)))
        }).collect();
        for a in 0..6 {
            for b in 0..a {
                let gap = (boxes[a].0 - boxes[b].1).max(boxes[b].0 - boxes[a].1).max_element();
                assert!(gap >= 8., "{gap}");
            }
        }
        let _ = vec3(0., 0., 0.);
    }
}
