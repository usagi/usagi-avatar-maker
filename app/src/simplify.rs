//! Optionally keep every edge under a given length.
//! Keep weld candidates in compact spatial buckets with deterministic tie breaking.
//! Welding and triangle reduction for the export mesh.
//!
//! Reduction collapses edges onto one of their two ends, cheapest first by
//! quadric error. No vertex is moved or invented, so every surviving vertex
//! keeps the attributes it was generated with (colour, bone weights, coat).
use glam::Vec3;
use std::{cmp::Ordering, collections::{BinaryHeap, HashMap}};

/// Merge corners that lie within `tolerance` of each other and have the same `key`.
/// The generator computes a shared point once per triangle, so copies differ by rounding.
/// Returns the first corner of each merged vertex and the index buffer.
pub fn weld(points: &[Vec3], tolerance: f32, key: impl Fn(usize) -> u64) -> (Vec<usize>, Vec<u32>) {
    let cell = tolerance.max(1e-12);
    // Only the 27 neighbouring cells matter. A fixed bucket array stores
    // their chains without allocating a vector for each occupied cell.
    // Check the complete cell and key; a hash collision cannot weld points.
    let size = (points.len()/2).max(16).next_power_of_two();
    let mut heads = vec![u32::MAX; size];
    let mut entries = Vec::<([i32; 3], u64, u32)>::new();
    let hash = |x: i32,y: i32,z: i32| {
        ((x as u32).wrapping_mul(73856093) ^ (y as u32).wrapping_mul(19349663)
            ^ (z as u32).wrapping_mul(83492791)) as usize & (size-1)
    };
    let mut firsts: Vec<usize> = Vec::new();
    let mut indices = Vec::with_capacity(points.len());
    for (i, p) in points.iter().enumerate() {
        let k = key(i);
        let c = (*p / cell).floor().as_ivec3();
        let mut found = None;
        'cells: for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    let at = [c.x + dx, c.y + dy, c.z + dz];
                    let mut id = heads[hash(at[0], at[1], at[2])];
                    while id != u32::MAX {
                        let (cell, tag, next) = entries[id as usize];
                        if cell == at && tag == k && points[firsts[id as usize]].distance(*p) <= tolerance {
                            // Newest first in a chain; keep the earliest match
                            // in this cell before advancing to the next one.
                            found = Some(id);
                        }
                        id = next;
                    }
                    if found.is_some() { break 'cells; }
                }
            }
        }
        let id = found.unwrap_or_else(|| {
            firsts.push(i);
            let id = firsts.len() as u32 - 1;
            let slot = hash(c.x,c.y,c.z);
            entries.push((c.to_array(),k,heads[slot]));
            heads[slot] = id;
            id
        });
        indices.push(id);
    }
    (firsts, indices)
}

/// Symmetric 4x4 quadric, upper triangle.
#[derive(Clone, Copy, Default)]
struct Quadric([f64; 10]);

impl Quadric {
    fn plane(n: Vec3, p: Vec3, weight: f64) -> Self {
        let (a, b, c) = (n.x as f64, n.y as f64, n.z as f64);
        let d = -(a * p.x as f64 + b * p.y as f64 + c * p.z as f64);
        Self([a * a, a * b, a * c, a * d, b * b, b * c, b * d, c * c, c * d, d * d].map(|v| v * weight))
    }
    fn add(&mut self, other: &Self) {
        for (a, b) in self.0.iter_mut().zip(other.0) { *a += b; }
    }
    fn error(&self, p: Vec3) -> f64 {
        let (x, y, z) = (p.x as f64, p.y as f64, p.z as f64);
        let q = &self.0;
        q[0] * x * x + 2. * q[1] * x * y + 2. * q[2] * x * z + 2. * q[3] * x
            + q[4] * y * y + 2. * q[5] * y * z + 2. * q[6] * y
            + q[7] * z * z + 2. * q[8] * z + q[9]
    }
}

struct Candidate { cost: f64, from: u32, to: u32, stamps: (u32, u32) }
impl PartialEq for Candidate { fn eq(&self, o: &Self) -> bool { self.cost == o.cost } }
impl Eq for Candidate {}
impl PartialOrd for Candidate { fn partial_cmp(&self, o: &Self) -> Option<Ordering> { Some(self.cmp(o)) } }
impl Ord for Candidate {
    // Min-heap on cost; ties broken by index so the result is reproducible.
    fn cmp(&self, o: &Self) -> Ordering {
        o.cost.total_cmp(&self.cost).then_with(|| (o.from, o.to).cmp(&(self.from, self.to)))
    }
}

/// Reduce `triangles` over `points` to at most `target` triangles.
/// `weight` scales the error of the surface around a vertex: larger keeps more detail there.
/// Returns the remaining triangles, indexing the original points.
pub fn reduce(points: &[Vec3], triangles: &[[u32; 3]], target: usize, weight: impl Fn(usize) -> f32) -> Vec<[u32; 3]> {
    reduce_poses(&[points], triangles, target, f32::INFINITY, weight)
}

/// `reduce` for a surface that is also shown deformed: each pose lists every
/// vertex, the error is summed over the poses and no face may turn over in any.
/// No edge grows past `reach` in the first pose: short hair is grown from the edges, and a flat
/// blade left with a few long slivers would show it as stripes.
pub fn reduce_poses(poses: &[&[Vec3]], triangles: &[[u32; 3]], target: usize, reach: f32, weight: impl Fn(usize) -> f32) -> Vec<[u32; 3]> {
    let count = poses[0].len();
    let mut tris: Vec<[u32; 3]> = triangles.iter().copied().filter(|t| t[0] != t[1] && t[1] != t[2] && t[0] != t[2]).collect();
    let mut alive = vec![true; tris.len()];
    let mut live = tris.len();
    let mut around: Vec<Vec<u32>> = vec![Vec::new(); count];
    for (i, t) in tris.iter().enumerate() {
        for &v in t { around[v as usize].push(i as u32); }
    }
    let normal = |points: &[Vec3], t: [u32; 3]| (points[t[1] as usize] - points[t[0] as usize]).cross(points[t[2] as usize] - points[t[0] as usize]);

    // One quadric per pose and vertex.
    let at = |pose: usize, v: u32| pose * count + v as usize;
    let mut quadrics = vec![Quadric::default(); count * poses.len()];
    let mut edge_uses: HashMap<(u32, u32), u32> = HashMap::new();
    for t in &tris {
        let w = t.iter().map(|&v| weight(v as usize)).fold(0., f32::max);
        for (k, points) in poses.iter().enumerate() {
            let n = normal(points, *t);
            let area = n.length();
            if area > 0. {
                let q = Quadric::plane(n / area, points[t[0] as usize], (area * w) as f64);
                for &v in t { quadrics[at(k, v)].add(&q); }
            }
        }
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            *edge_uses.entry((a.min(b), a.max(b))).or_insert(0) += 1;
        }
    }
    // Open edges get a plane through the edge, square to the face, so borders hold their line.
    let mut border = vec![false; count];
    for t in &tris {
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            if edge_uses[&(a.min(b), a.max(b))] == 1 {
                for (pose, points) in poses.iter().enumerate() {
                    let n = normal(points, *t).normalize_or_zero();
                    let (pa, pb) = (points[a as usize], points[b as usize]);
                    let side = (pb - pa).cross(n).normalize_or_zero();
                    let q = Quadric::plane(side, pa, ((pb - pa).length_squared() * 10.) as f64);
                    quadrics[at(pose, a)].add(&q);
                    quadrics[at(pose, b)].add(&q);
                }
                border[a as usize] = true;
                border[b as usize] = true;
            }
        }
    }
    drop(edge_uses);

    let mut stamp = vec![0u32; count];
    let mut heap = BinaryHeap::new();
    let push = |heap: &mut BinaryHeap<Candidate>, quadrics: &[Quadric], stamp: &[u32], a: u32, b: u32| {
        // Moving `from` onto `to`: the error of both surfaces at the point that stays.
        for (from, to) in [(a, b), (b, a)] {
            let cost = poses.iter().enumerate().map(|(k, points)| {
                let mut q = quadrics[at(k, from)];
                q.add(&quadrics[at(k, to)]);
                q.error(points[to as usize]).max(0.)
            }).sum();
            heap.push(Candidate { cost, from, to, stamps: (stamp[from as usize], stamp[to as usize]) });
        }
    };
    for t in &tris {
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            // Each interior edge is seen from both faces; push it once.
            if a < b || border[a as usize] && border[b as usize] { push(&mut heap, &quadrics, &stamp, a, b); }
        }
    }

    let mut neighbours = Vec::new();
    while live > target {
        let Some(c) = heap.pop() else { break };
        let (u, v) = (c.from as usize, c.to as usize);
        if c.stamps != (stamp[u], stamp[v]) { continue; }
        // The faces on the edge, and the vertices opposite it.
        let mut shared = 0;
        let mut opposite = [u32::MAX; 2];
        for &i in &around[u] {
            let t = tris[i as usize];
            if alive[i as usize] && t.contains(&c.to) {
                if shared < 2 { opposite[shared] = t.into_iter().find(|&w| w != c.from && w != c.to).unwrap(); }
                shared += 1;
            }
        }
        if shared == 0 || shared > 2 { continue; }
        // A border vertex may only slide along its border.
        if border[u] && !(border[v] && shared == 1) { continue; }
        // Link condition: the two ends may share only the opposite vertices,
        // otherwise the collapse pinches the surface.
        neighbours.clear();
        for &i in &around[u] {
            if alive[i as usize] { neighbours.extend(tris[i as usize].into_iter().filter(|&w| w != c.from && w != c.to)); }
        }
        neighbours.sort_unstable();
        neighbours.dedup();
        let pinch = around[v].iter().filter(|&&i| alive[i as usize])
            .flat_map(|&i| tris[i as usize])
            .any(|w| w != c.from && w != c.to && !opposite[..shared].contains(&w) && neighbours.binary_search(&w).is_ok());
        if pinch { continue; }
        let kept = poses[0][v];
        if neighbours.iter().any(|&w| {
            let end = poses[0][w as usize];
            end.distance(kept) > reach.max(end.distance(poses[0][u]))
        }) { continue; }
        // No face may turn over or vanish.
        let flips = around[u].iter().any(|&i| {
            let t = tris[i as usize];
            if !alive[i as usize] || t.contains(&c.to) { return false; }
            poses.iter().any(|points| {
                let before = normal(points, t);
                let after = normal(points, t.map(|w| if w == c.from { c.to } else { w }));
                // A face that is already a sliver in this pose has no side to keep.
                before.length_squared() >= 1e-18 && (after.length_squared() < 1e-18 || before.normalize_or_zero().dot(after.normalize_or_zero()) < 0.2)
            })
        });
        if flips { continue; }

        let moved = std::mem::take(&mut around[u]);
        for i in moved {
            if !alive[i as usize] { continue; }
            let t = &mut tris[i as usize];
            if t.contains(&c.to) {
                alive[i as usize] = false;
                live -= 1;
            } else {
                for w in t.iter_mut() { if *w == c.from { *w = c.to; } }
                around[v].push(i);
            }
        }
        around[v].retain(|&i| alive[i as usize]);
        for k in 0..poses.len() {
            let q = quadrics[at(k, c.from)];
            quadrics[at(k, c.to)].add(&q);
        }
        stamp[u] += 1;
        stamp[v] += 1;
        neighbours.clear();
        for &i in &around[v] { neighbours.extend(tris[i as usize].into_iter().filter(|&w| w != c.to)); }
        neighbours.sort_unstable();
        neighbours.dedup();
        for &w in &neighbours { push(&mut heap, &quadrics, &stamp, c.to, w); }
    }
    tris.into_iter().zip(alive).filter_map(|(t, keep)| keep.then_some(t)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec3;

    fn sphere(n: usize) -> (Vec<Vec3>, Vec<[u32; 3]>) {
        // Latitude-longitude sphere as a triangle soup, then welded.
        let at = |i: usize, j: usize| {
            let (theta, phi) = (std::f32::consts::PI * i as f32 / n as f32, std::f32::consts::TAU * (j % (2 * n)) as f32 / (2 * n) as f32);
            vec3(theta.sin() * phi.cos(), theta.cos(), theta.sin() * phi.sin())
        };
        let mut soup = Vec::new();
        for i in 0..n {
            for j in 0..2 * n {
                soup.extend([at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j), at(i + 1, j + 1), at(i, j + 1)]);
            }
        }
        // The poles and the seam repeat the same point with rounding differences; snap them.
        let soup: Vec<Vec3> = soup.into_iter().map(|p| (p * 4096.).round() / 4096.).collect();
        let (firsts, indices) = weld(&soup, 0., |_| 0);
        (firsts.iter().map(|&i| soup[i]).collect(), indices.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).filter(|t| t[0] != t[1] && t[1] != t[2] && t[0] != t[2]).collect())
    }

    fn open_edges(tris: &[[u32; 3]]) -> usize {
        let mut uses = HashMap::new();
        for t in tris {
            for k in 0..3 {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                *uses.entry((a.min(b), a.max(b))).or_insert(0) += 1;
            }
        }
        uses.values().filter(|&&n| n != 2).count()
    }

    #[test]
    fn weld_preserves_tags_and_earliest_cell_match() {
        let points = [Vec3::ZERO, Vec3::splat(0.9), Vec3::splat(0.45), Vec3::ZERO, Vec3::X * -0.01];
        let (first, ids) = weld(&points, 1., |i| u64::from(i == 3));
        assert_eq!(first, [0, 1, 3]);
        assert_eq!(ids, [0, 1, 0, 2, 0]);
    }

    #[test]
    fn welding_shares_the_corners_of_a_soup() {
        let (points, tris) = sphere(16);
        assert_eq!(points.len(), 2 + 15 * 32);
        assert_eq!(open_edges(&tris), 0);
    }

    #[test]
    fn reduction_keeps_a_closed_surface_closed_and_near_the_original() {
        let (points, tris) = sphere(32);
        let out = reduce(&points, &tris, 400, |_| 1.);
        assert!(out.len() <= 400 && out.len() > 300, "{}", out.len());
        assert_eq!(open_edges(&out), 0);
        // Every face keeps the side it faced and its centre stays near the unit sphere.
        let facing = |t: &[u32; 3]| { let [a, b, c] = t.map(|i| points[i as usize]); (b - a).cross(c - a).dot(a + b + c).signum() };
        let side = facing(&tris[tris.len() / 2]);
        for t in &out {
            assert_eq!(facing(t), side);
            let [a, b, c] = t.map(|i| points[i as usize]);
            let centre = (a + b + c) / 3.;
            assert!(centre.length() > 0.93, "{}", centre.length());
        }
    }

    #[test]
    fn reduction_keeps_an_open_border_on_its_line() {
        // A flat square grid: the outline must stay a square.
        let n = 20;
        let points: Vec<Vec3> = (0..=n).flat_map(|i| (0..=n).map(move |j| vec3(i as f32, 0., j as f32))).collect();
        let id = |i: usize, j: usize| (i * (n + 1) + j) as u32;
        let tris: Vec<[u32; 3]> = (0..n).flat_map(|i| (0..n).flat_map(move |j| [[id(i, j), id(i, j + 1), id(i + 1, j + 1)], [id(i, j), id(i + 1, j + 1), id(i + 1, j)]])).collect();
        let out = reduce(&points, &tris, 40, |_| 1.);
        assert!(out.len() <= 40);
        let area: f32 = out.iter().map(|t| { let [a, b, c] = t.map(|i| points[i as usize]); 0.5 * (b - a).cross(c - a).length() }).sum();
        assert!((area - (n * n) as f32).abs() < 1e-3, "{area}");
    }

    #[test]
    fn weights_keep_detail_where_asked() {
        let (points, tris) = sphere(32);
        let out = reduce(&points, &tris, 600, |i| if points[i].y > 0. { 50. } else { 1. });
        let upper = out.iter().filter(|t| t.iter().all(|&i| points[i as usize].y > 0.)).count();
        assert!(upper * 2 > out.len() * 1 + out.len() / 4, "{upper} of {}", out.len());
    }
}
