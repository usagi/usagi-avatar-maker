//! Offline modelling diagnostic. Coordinates are X rostral, Y dorsal, Z lateral.
use crate::{
    model::{self, Morphology, Vertex},
    skeleton::Skeleton,
};
use glam::{vec3, Vec3};
use std::{collections::HashMap, fs, path::Path};

fn specimen(path: &Path) -> Result<Vec<Vec3>, String> {
    let bytes = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if bytes.len() < 84 {
        return Err("truncated binary STL".into());
    }
    let count = u32::from_le_bytes(bytes[80..84].try_into().unwrap()) as u64;
    if count == 0 || 84 + 50 * count != bytes.len() as u64 {
        return Err("invalid binary STL size".into());
    }
    let mut points = Vec::new();
    for tri in bytes[84..].chunks_exact(50) {
        for v in tri[12..48].chunks_exact(12) {
            let component = |i| f32::from_le_bytes(v[i..i + 4].try_into().unwrap());
            let p = vec3(component(0), component(4), component(8));
            if !p.is_finite() {
                return Err("nonfinite bone vertex".into());
            }
            points.push(p);
        }
    }
    points.sort_unstable_by(|a, b| {
        a.x.total_cmp(&b.x)
            .then(a.y.total_cmp(&b.y))
            .then(a.z.total_cmp(&b.z))
    });
    points.dedup();
    Ok(points)
}

fn bounds(points: &[Vec3]) -> (Vec3, Vec3) {
    points.iter().fold(
        (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)),
        |(lo, hi), &p| (lo.min(p), hi.max(p)),
    )
}

fn severity(observed: f64, reference: f64) -> &'static str {
    if !observed.is_finite() || !reference.is_finite() || reference <= 0. {
        return "ERROR";
    }
    let difference = (observed - reference).abs();
    if difference + 1e-12 * reference >= 0.20 * reference {
        "ERROR"
    } else if difference + 1e-12 * reference >= 0.10 * reference {
        "WARN"
    } else {
        "OK"
    }
}

// Intersect a lateral line with triangles of the actual resting skin, before
// pinnae, eyeballs, rolled lids or fur are appended. Bin in XY for full-STL queries.
type Triangle = [Vec3; 3];
type Bins = HashMap<(i32, i32), Vec<Triangle>>;
fn bin(x: f32) -> i32 {
    (x * 50.).floor() as i32
}
fn skin_bins(mesh: &[Vertex]) -> Bins {
    let mut bins = Bins::new();
    for tri in mesh.chunks_exact(3) {
        let t = [tri[0], tri[1], tri[2]].map(|v| Vec3::from_array(v.p));
        let (lo, hi) = bounds(&t);
        for x in bin(lo.x)..=bin(hi.x) {
            for y in bin(lo.y)..=bin(hi.y) {
                bins.entry((x, y)).or_default().push(t);
            }
        }
    }
    bins
}
fn lateral_envelope(bins: &Bins, p: Vec3) -> Option<(f32, f32)> {
    let mut lo = f32::INFINITY;
    let mut hi = f32::NEG_INFINITY;
    for &[a, b, c] in bins.get(&(bin(p.x), bin(p.y)))? {
        let ab = b - a;
        let ac = c - a;
        let ap = p - a;
        let det = ab.x * ac.y - ab.y * ac.x;
        if det.abs() < 1e-12 {
            continue;
        }
        let u = (ap.x * ac.y - ap.y * ac.x) / det;
        let v = (ab.x * ap.y - ab.y * ap.x) / det;
        if u >= -1e-6 && v >= -1e-6 && u + v <= 1.000001 {
            let z = a.z + u * ab.z + v * ac.z;
            lo = lo.min(z);
            hi = hi.max(z);
        }
    }
    (lo <= hi).then_some((lo, hi))
}
// Euclidean surface distance for a reported peak. Near a silhouette the
// lateral-ray distance can be much larger than the shortest distance.
fn triangle_distance_sq(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> f32 {
    let n = (b - a).cross(c - a);
    let mut best = f32::INFINITY;
    let mut in_face = n.length_squared() > 1e-18;
    for (v, w) in [(a, b), (b, c), (c, a)] {
        let edge = w - v;
        in_face &= edge.cross(p - v).dot(n) >= 0.;
        let t = ((p - v).dot(edge) / edge.length_squared().max(1e-20)).clamp(0., 1.);
        best = best.min(p.distance_squared(v + t * edge));
    }
    if in_face {
        (p - a).dot(n).powi(2) / n.length_squared()
    } else {
        best
    }
}
fn check(
    name: &str,
    m: Morphology,
    length: f32,
    width: f32,
    points: &[Vec3],
    registered_skin_check: bool,
) -> bool {
    let (lo, hi) = bounds(points);
    let span = hi - lo;
    let centered = |p: Vec3| p - vec3(lo.x, (hi.y + lo.y) * 0.5, (hi.z + lo.z) * 0.5);
    // Reconstruct the canonical 142 x 61 mm bone proxy used by cranial_transform.
    // Its mounting height and caudal station are provisional modelling landmarks.
    let mount = vec3(0.63, 1.25, 0.);
    let mut markers: Vec<Vertex> = points
        .iter()
        .map(|&p| {
            let mut v: Vertex = bytemuck::Zeroable::zeroed();
            v.p = (mount + centered(p) * vec3(142. / span.x, 142. / span.x, 61. / span.z) / 200.)
                .to_array();
            v.n = Vec3::Y.to_array();
            v
        })
        .collect();
    model::deform_head(&mut markers, &m, false);
    let warped: Vec<_> = markers.iter().map(|v| Vec3::from_array(v.p)).collect();
    let (low, high) = bounds(&warped);
    let axis = (high - low) * 200.;
    let mut error = false;
    for (label, value, target) in [
        ("length_mm", axis.x, length),
        ("width_mm", axis.z, width),
        ("width/length", axis.z / axis.x, width / length),
    ] {
        let level = severity(value as f64, target as f64);
        println!(
            "{name} {label}: {value:.4} vs {target:.4}, {:+.2}% {level}",
            100. * (value / target - 1.)
        );
        error |= level == "ERROR";
    }
    if !registered_skin_check {
        return error;
    }
    let (mesh, _, body_end) = model::generate_with_skin_range(&m, &Skeleton::new(&m));
    let bins = skin_bins(&mesh[..body_end]);
    let mut origin: Vertex = bytemuck::Zeroable::zeroed();
    origin.p = mount.to_array();
    origin.n = Vec3::Y.to_array();
    model::deform_head(std::slice::from_mut(&mut origin), &m, false);
    // Independently seat a rigid specimen at the same caudal anchor, using
    // length only. Never squash the specimen to make it fit the skin.
    let mut persistent = vec![true; points.len()];
    let mut base_count = 0;
    let mut baseline_peak = None;
    let origin = Vec3::from_array(origin.p);
    // Vary one mounting coordinate at a time. Pitch is about the caudal
    // mount, around the lateral axis. Keep original specimen IDs throughout.
    for (label, dx, dy, pitch) in [
        ("base", 0., 0., 0.),
        ("rostral+2mm", 2., 0., 0.),
        ("rostral-2mm", -2., 0., 0.),
        ("dorsal+2mm", 0., 2., 0.),
        ("dorsal-2mm", 0., -2., 0.),
        ("pitch+2deg", 0., 0., 2.),
        ("pitch-2deg", 0., 0., -2.),
    ] {
        let rotation = glam::Mat3::from_rotation_z(f32::to_radians(pitch));
        let translation = origin + vec3(dx, dy, 0.) / 200.;
        let mut outside = 0;
        let mut misses = 0;
        let mut worst = 0.;
        let mut peak = None;
        let mut previous = "within-envelope";
        for (i, &p) in points.iter().enumerate() {
            let bone = translation + rotation * centered(p) * (length / span.x / 200.);
            let status = match lateral_envelope(&bins, bone) {
                None => {
                    misses += 1;
                    "no-XY"
                }
                Some((l, r)) => {
                    let excess = (l - bone.z).max(bone.z - r) * 200.;
                    if excess > 0.25 {
                        outside += 1;
                        if excess > worst {
                            worst = excess;
                            peak = Some((i, p));
                        }
                        "lateral"
                    } else {
                        "within-envelope"
                    }
                }
            };
            if Some(i) == baseline_peak {
                previous = status;
            }
            persistent[i] &= status != "within-envelope";
        }
        if label == "base" {
            base_count = outside + misses;
            baseline_peak = peak.map(|(i, _)| i);
            previous = if peak.is_some() { "lateral" } else { "none" };
        }
        println!("{name} {label}: lateral={outside} max={worst:.2}mm no-XY={misses} baseline-peak={previous} [{}]",
            if outside+misses>0 {"WARN"} else {"OK"});
        if let Some((_, p)) = peak {
            let bone = translation + rotation * centered(p) * (length / span.x / 200.);
            let clearance = mesh[..body_end]
                .chunks_exact(3)
                .map(|t| triangle_distance_sq(bone, t[0].p.into(), t[1].p.into(), t[2].p.into()))
                .fold(f32::INFINITY, f32::min)
                .sqrt()
                * 200.;
            // A lateral envelope can falsely classify a point when a ray falls
            // through a gap. Cross-check the peak using oriented solid angles.
            let winding = mesh[..body_end]
                .chunks_exact(3)
                .map(|t| {
                    let [a, b, c] =
                        [t[0], t[1], t[2]].map(|v| (Vec3::from_array(v.p) - bone).as_dvec3());
                    let (la, lb, lc) = (a.length(), b.length(), c.length());
                    2. * a
                        .dot(b.cross(c))
                        .atan2(la * lb * lc + a.dot(b) * lc + b.dot(c) * la + c.dot(a) * lb)
                })
                .sum::<f64>()
                / (4. * std::f64::consts::PI);
            println!("  oriented winding at lateral peak: {winding:.3}");
            println!("  nearest skin at lateral peak: {clearance:.3}mm");
            println!(
                "  peak specimen XYZ mm {p:.2}; {:.1}% of skull length from caudal end",
                100. * (p.x - lo.x) / span.x
            );
        }
    }
    let survivors = persistent.iter().filter(|&&v| v).count();
    println!("{name}: {survivors}/{base_count} baseline flagged vertices flagged in every sampled placement ({} total vertices)", points.len());
    error
}

/// Specimen 6352 skull-only, in its documented millimetre frame.
pub fn run(path: &Path) -> Result<bool, String> {
    let points = specimen(path)?;
    let (lo, hi) = bounds(&points);
    let span = hi - lo;
    if (span - vec3(100.3343, 44.5466, 49.2653))
        .abs()
        .max_element()
        > 0.02
    {
        return Err("expected specimen 6352 skull-only in its native axis frame (mm)".into());
    }
    let a = check(
        "mountain",
        crate::species::shape("mountain").unwrap(),
        92.9,
        41.8,
        &points,
        true,
    );
    let b = check(
        "arctic (cross-specimen template)",
        crate::species::shape("arctic").unwrap(),
        100.9,
        50.2,
        &points,
        true,
    );
    println!("Netherland dwarf: UNASSESSED (80/56 are design values, no matched breed reference configured)");
    let design = check(
        "dwarf DESIGN ONLY (rig mm)",
        crate::species::shape("dwarf").unwrap(),
        80.,
        56.,
        &points,
        false,
    );
    Ok(a || b || design)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nearest_distance_handles_face_edge_and_collapsed_triangle() {
        let p = vec3(0.2, 0.2, 1.);
        assert!((triangle_distance_sq(p, Vec3::ZERO, Vec3::X, Vec3::Y) - 1.).abs() < 1e-6);
        assert_eq!(
            triangle_distance_sq(Vec3::X * 2., Vec3::ZERO, Vec3::X, Vec3::Y),
            1.
        );
        assert_eq!(
            triangle_distance_sq(Vec3::Y, Vec3::ZERO, Vec3::ZERO, Vec3::ZERO),
            1.
        );
    }
    #[test]
    fn inclusive_thresholds() {
        for (v, s) in [
            (79.9, "ERROR"),
            (80., "ERROR"),
            (80.01, "WARN"),
            (90., "WARN"),
            (90.01, "OK"),
            (100., "OK"),
            (109.99, "OK"),
            (110., "WARN"),
            (119.99, "WARN"),
            (120., "ERROR"),
        ] {
            assert_eq!(severity(v, 100.), s);
        }
    }
    #[test]
    fn skin_intersection() {
        let mut bins = Bins::new();
        for z in [-0.1, 0.1] {
            bins.entry((0, 0)).or_default().push([
                vec3(0., 0., z),
                vec3(1., 0., z),
                vec3(0., 1., z),
            ]);
        }
        assert_eq!(
            lateral_envelope(&bins, vec3(0.01, 0.01, 0.2)),
            Some((-0.1, 0.1))
        );
        assert_eq!(lateral_envelope(&bins, vec3(2., 2., 0.)), None);
    }
}
