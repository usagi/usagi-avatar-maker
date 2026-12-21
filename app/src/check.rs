//! Does a rabbit hold together? Measures of one rabbit, and the limits they must keep.
//!
//! This is the acceptance check of a species file (`species.rs`), run by the
//! example `species_check`. It does not ask whether the rabbit looks like its
//! species; a person decides that from pictures. It asks whether the rabbit
//! made from the file, alone, at the ends of the maker's sliders and mixed
//! with the other species, is still one whole animal: every number finite,
//! the skin in one piece, the body resting on the ground and not under it,
//! the eyes neither bulging out of their lids nor sunk behind them, the ears
//! attached to the scalp.
//!
//! The rabbit is measured as it is exported, sitting (`ExportModel::build`):
//! that is the mesh a user receives. Lengths are in model units (about 200 mm
//! to a unit before the animal's scale).
//!
//! The limits (`failures`) are not derived from anatomy. Each is the range
//! that the six species the maker began with measure, across all 138 rabbits
//! this check makes from them, widened by half its width on either side. So
//! they say "no worse held together than those", and nothing more.
//!
//! What this does not catch: a head whose table of sections has a hump in it,
//! a skull far too narrow, limbs far too long. Such rabbits are whole, and
//! every measure here stays where it was. Only looking at the rabbit finds
//! them.
use crate::export::{ExportModel, Part};
use crate::species;
use glam::Vec3;

/// One rabbit to make: weights of the catalogue's entries and the maker's four sliders.
#[derive(Clone, Debug)]
pub struct Individual {
    pub label: String,
    pub weights: Vec<u32>,
    /// Width of the ear, size of the eye, length of the muzzle and breadth of the cheek, in percent.
    pub ear: u32,
    pub face: [u32; 3],
}

/// The ends of the maker's sliders: ear width, eye, muzzle, cheek.
pub const SLIDERS: [[u32; 2]; 4] = [[65, 145], [70, 130], [85, 115], [85, 115]];

/// The rabbits a species has to hold together in: itself, itself at every combination of the
/// sliders' ends, an equal mix with each other species, and a mix of three across families
/// if the catalogue has a species of another family.
pub fn individuals(key: &str) -> Option<Vec<Individual>> {
    let all = species::all();
    let at = species::by_key(key)?;
    let alone = species::only(key)?;
    let plain = |label: String, weights: Vec<u32>| Individual { label, weights, ear: 100, face: [100; 3] };
    let mut out = vec![plain("alone".into(), alone.clone())];
    for ends in 0..16 {
        let end = |slider: usize| SLIDERS[slider][ends >> slider & 1];
        out.push(Individual { label: format!("ear {} eye {} muzzle {} cheek {}", end(0), end(1), end(2), end(3)),
            weights: alone.clone(), ear: end(0), face: [end(1), end(2), end(3)] });
    }
    for (other, s) in all.iter().enumerate() {
        if other == at { continue; }
        let mut weights = alone.clone();
        weights[other] = 1;
        out.push(plain(format!("1:1 with {}", s.key), weights));
    }
    // Three to one to two with the first species of another family and the first of its own.
    let family = |i: usize| (0..crate::family::COUNT).max_by(|&a, &b| all[i].shape.head_weights[a].total_cmp(&all[i].shape.head_weights[b])).unwrap();
    let foreign = (0..all.len()).find(|&i| family(i) != family(at));
    let kin = (0..all.len()).find(|&i| i != at && family(i) == family(at));
    if let (Some(foreign), Some(kin)) = (foreign, kin) {
        let mut weights = vec![0; all.len()];
        (weights[at], weights[foreign], weights[kin]) = (3, 1, 2);
        out.push(plain(format!("3:1:2 with {} and {}", all[foreign].key, all[kin].key), weights));
    }
    Some(out)
}

/// What is measured of one rabbit.
#[derive(Clone, Debug, Default)]
pub struct Measures {
    /// Positions or normals that are not finite numbers.
    pub not_finite: usize,
    /// Share of the body's triangles outside its largest connected piece.
    pub loose_body: f32,
    /// Share of the edges of the body's skin where it turns by more than a right angle.
    pub creased: f32,
    /// Lowest point of the body and of anything else, above the ground (negative: under it).
    pub lowest_body: f32,
    pub lowest_any: f32,
    /// How far the outermost point of the cornea stands out sideways beyond the lids over the eye
    /// and at its edge (negative: behind them, the eye is buried), the worse side.
    pub cornea_out: [f32; 2],
    /// Distance from that point to the nearest lid.
    pub cornea_to_lid: f32,
    /// Distance between an ear and the skin of the head where they come nearest, the worse side.
    /// Vertex to vertex, so an ear that is attached still measures about the spacing of the mesh.
    pub ear_gap: f32,
    /// How deep the free blade of an ear lies under the skin of the body where it is deepest
    /// (0: nowhere). Against the nearest vertex of the skin and its normal, so it is only as
    /// fine as the mesh. A hanging ear must not pass through the cheek or the shoulder.
    pub ear_sunk: f32,
}

fn body(model: &ExportModel) -> &Part {
    model.parts.iter().find(|p| p.name == "body").expect("an export has a body")
}
fn points<'a>(model: &'a ExportModel, name: &str) -> impl Iterator<Item = Vec3> + 'a {
    let name = name.to_string();
    model.parts.iter().filter(move |p| p.name == name).flat_map(|p| p.vertices.iter().map(|v| Vec3::from_array(v.p)))
}

/// Share of a part's triangles that are not in its largest connected piece.
fn loose(part: &Part) -> f32 {
    let mut group: Vec<u32> = (0..part.vertices.len() as u32).collect();
    fn find(group: &mut [u32], mut i: u32) -> u32 {
        while group[i as usize] != i {
            group[i as usize] = group[group[i as usize] as usize];
            i = group[i as usize];
        }
        i
    }
    // Vertices at one place are one: seams of the texture split them.
    let mut at = std::collections::HashMap::new();
    for (i, v) in part.vertices.iter().enumerate() {
        let first = *at.entry(v.p.map(f32::to_bits)).or_insert(i as u32);
        let (a, b) = (find(&mut group, first), find(&mut group, i as u32));
        group[a as usize] = b;
    }
    for t in part.indices.chunks_exact(3) {
        for k in 1..3 {
            let (a, b) = (find(&mut group, t[0]), find(&mut group, t[k]));
            group[a as usize] = b;
        }
    }
    let mut sizes = std::collections::HashMap::new();
    for t in part.indices.chunks_exact(3) {
        *sizes.entry(find(&mut group, t[0])).or_insert(0usize) += 1;
    }
    let total: usize = sizes.values().sum();
    1. - sizes.values().copied().max().unwrap_or(0) as f32 / total.max(1) as f32
}

pub fn measure(model: &ExportModel) -> Measures {
    let mut m = Measures::default();
    for part in &model.parts {
        m.not_finite += part.vertices.iter().filter(|v| !Vec3::from_array(v.p).is_finite() || !Vec3::from_array(v.n).is_finite()).count();
    }
    let skin = body(model);
    m.loose_body = loose(skin);
    {
        // Faces on either side of every edge, with vertices at one place taken as one.
        let mut place = std::collections::HashMap::new();
        let ids: Vec<u32> = skin.vertices.iter().map(|v| { let next = place.len() as u32; *place.entry(v.p.map(f32::to_bits)).or_insert(next) }).collect();
        let normal = |t: &[u32]| {
            let [a, b, c] = [0, 1, 2].map(|k| Vec3::from_array(skin.vertices[t[k] as usize].p));
            (b - a).cross(c - a).normalize_or_zero()
        };
        let mut sides: std::collections::HashMap<(u32, u32), Vec<Vec3>> = std::collections::HashMap::new();
        for t in skin.indices.chunks_exact(3) {
            let n = normal(t);
            for k in 0..3 {
                let (a, b) = (ids[t[k] as usize], ids[t[(k + 1) % 3] as usize]);
                sides.entry((a.min(b), a.max(b))).or_default().push(n);
            }
        }
        let pairs: Vec<f32> = sides.values().filter(|s| s.len() == 2).map(|s| s[0].dot(s[1])).collect();
        let share = |below: f32| pairs.iter().filter(|&&d| d < below).count() as f32 / pairs.len().max(1) as f32;
        m.creased = share(0.);
    }
    m.lowest_body = points(model, "body").map(|p| p.y).fold(f32::INFINITY, f32::min);
    m.lowest_any = model.parts.iter().flat_map(|p| p.vertices.iter().map(|v| v.p[1])).fold(f32::INFINITY, f32::min);
    let lids: Vec<Vec3> = points(model, "lids").collect();
    m.cornea_out = [f32::INFINITY, f32::NEG_INFINITY];
    m.cornea_to_lid = 0.;
    for side in [-1., 1.] {
        let Some(apex) = points(model, "eyes").filter(|p| p.z * side > 0.).max_by(|a, b| a.z.abs().total_cmp(&b.z.abs())) else { continue };
        // The lids over the eye and at its edge: within `EYE_RIM` of the eye's own outline seen from
        // the side. Farther out is the cheek and the brow, which on some animals (a pika's cheekbone)
        // stand farther out than the eye without covering it.
        let eye: Vec<Vec3> = points(model, "eyes").filter(|p| p.z * side > 0.).collect();
        let (low, high) = eye.iter().fold((Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)), |(l, h), p| (l.min(*p), h.max(*p)));
        let (middle, half) = ((low + high) / 2., (high - low) / 2.);
        let around = lids.iter().filter(|p| p.z * side > 0. && ((p.x - middle.x) / half.x).powi(2) + ((p.y - middle.y) / half.y).powi(2) < EYE_RIM * EYE_RIM);
        let rim = around.map(|p| p.z.abs()).fold(0., f32::max);
        let out = apex.z.abs() - rim;
        m.cornea_out = [m.cornea_out[0].min(out), m.cornea_out[1].max(out)];
        m.cornea_to_lid = m.cornea_to_lid.max(lids.iter().map(|p| p.distance(apex)).fold(f32::INFINITY, f32::min));
    }
    let scalp: Vec<Vec3> = skin.vertices.iter().filter(|v| v.chart[1] > 1.1).map(|v| Vec3::from_array(v.p)).collect();
    for side in [-1., 1.] {
        let ear: Vec<Vec3> = points(model, "ears").filter(|p| p.z * side > 0.).collect();
        let nearest = ear.iter().flat_map(|p| scalp.iter().map(move |q| q.distance_squared(*p))).fold(f32::INFINITY, f32::min);
        m.ear_gap = m.ear_gap.max(nearest.sqrt());
    }
    let hide: Vec<(Vec3, Vec3)> = skin.vertices.iter().map(|v| (Vec3::from_array(v.p), Vec3::from_array(v.n))).collect();
    for part in model.parts.iter().filter(|p| p.name == "ears") {
        for side in [-1., 1.] {
            // The root is seated in the scalp and lies under it by design, and so does the fold
            // of a hanging ear, whose soft wall closes on the head: the blade beyond them counts.
            let seated: Vec<Vec3> = part.vertices.iter().filter(|v| v.p[2] * side > 0. && v.bind[2] < 0.5).map(|v| Vec3::from_array(v.p)).collect();
            if seated.is_empty() { continue; }
            let root = seated.iter().sum::<Vec3>() / seated.len() as f32;
            for v in part.vertices.iter().filter(|v| v.p[2] * side > 0. && v.bind[2] >= 0.999) {
                let p = Vec3::from_array(v.p);
                if p.distance(root) < EAR_FOLD { continue; }
                let Some((q, n)) = hide.iter().min_by(|a, b| a.0.distance_squared(p).total_cmp(&b.0.distance_squared(p))) else { continue };
                if q.distance(p) < 0.06 { m.ear_sunk = m.ear_sunk.max(-(p - *q).dot(*n)); }
            }
        }
    }
    m
}

/// The shape of an individual, as the maker arrives at it.
pub fn shape(of: &Individual) -> Option<crate::model::Morphology> {
    crate::ExportState { weights: of.weights.clone(), ear_percent: of.ear, rounded: false, face: of.face, dewlap_percent: 0, coat: Default::default() }.morph()
}

/// How far round an eye its lids are measured against the cornea, in the half-extents of the eye's mesh.
const EYE_RIM: f32 = 1.2;
/// How far from the middle of an ear's root its fold reaches.
const EAR_FOLD: f32 = 0.17;
/// The deepest an ear may lie under the skin.
const EAR_SUNK: f32 = 0.002;

/// The limits a sitting rabbit must keep, and what it broke if it did not.
pub fn failures(m: &Measures) -> Vec<String> {
    let mut out = Vec::new();
    let mut limit = |what: &str, value: f32, low: f32, high: f32| {
        if !(value >= low && value <= high) { out.push(format!("{what} {value:+.4} is outside {low:+.4} to {high:+.4}")); }
    };
    limit("numbers that are not finite:", m.not_finite as f32, 0., 0.);
    limit("share of the body outside its largest piece", m.loose_body, 0., 0.001);
    limit("share of sharply creased skin", m.creased, 0., 0.0061);
    limit("lowest point of the body over the ground", m.lowest_body, 0., 0.02);
    limit("lowest point of anything over the ground", m.lowest_any, 0., 0.02);
    limit("cornea beyond the lids (least)", m.cornea_out[0], -0.0040, 0.0076);
    limit("cornea beyond the lids (most)", m.cornea_out[1], -0.0040, 0.0076);
    limit("cornea to the nearest lid", m.cornea_to_lid, 0., 0.042);
    // The widest found among the species and their slider ends: the Angora with its head at its
    // narrowest (0.0081), whose ears and scalp are carried a little apart as the head narrows.
    limit("ear to the scalp", m.ear_gap, 0., 0.0085);
    limit("ear under the skin", m.ear_sunk, 0., EAR_SUNK);
    out
}

/// Measures and failures of one individual as exported sitting.
pub fn sitting(of: &Individual) -> (Measures, Vec<String>) {
    let measures = measure(&ExportModel::build(&shape(of).expect("weights of the catalogue"), 64_000));
    let failures = failures(&measures);
    (measures, failures)
}

/// A species alone must also come back from a mix as exactly itself, and stand up as the
/// Humanoid rig: finite, in one piece, within the triangle budget, feet on the ground.
/// Returns the lowest point of the standing rabbit and what failed.
pub fn alone(key: &str) -> (f32, Vec<String>) {
    let mut out = Vec::new();
    let Some(shape) = species::shape(key) else { return (0., vec![format!("no species {key}")]) };
    if species::only(key).and_then(|weights| species::mix(&weights)) != Some(shape.clone()) {
        out.push("a mix of this species alone is not the species".into());
    }
    let standing = ExportModel::build_standing(&shape, 64_000);
    let m = measure(&standing);
    if standing.stance.is_none() { out.push("standing: no Humanoid stance".into()); }
    if standing.triangles() > 64_000 { out.push(format!("standing: {} triangles", standing.triangles())); }
    if m.not_finite > 0 { out.push(format!("standing: {} numbers that are not finite", m.not_finite)); }
    if m.loose_body > 0.001 { out.push(format!("standing: {:.4} of the body outside its largest piece", m.loose_body)); }
    if !(m.lowest_any >= STANDING_GROUND[0] && m.lowest_any <= STANDING_GROUND[1]) { out.push(format!("standing: lowest point {:+.4} over the ground", m.lowest_any)); }
    (m.lowest_any, out)
}
/// Where the lowest point of a standing rabbit may be: it is set down on the ground when it is made.
pub const STANDING_GROUND: [f32; 2] = [-0.001, 0.001];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_species_is_checked_alone_at_the_ends_and_mixed() {
        let made = individuals("mountain").unwrap();
        assert_eq!(made.len(), 1 + 16 + (species::all().len() - 1) + 1);
        assert!(made.iter().all(|of| shape(of).is_some()));
        assert!(individuals("nobody").is_none());
    }

    #[test]
    fn a_sound_rabbit_passes_and_a_bulging_eye_does_not() {
        let mut of = individuals("mountain").unwrap().remove(0);
        assert_eq!(sitting(&of).1, Vec::<String>::new());
        let mut bulging = shape(&of).unwrap();
        bulging.eye_scale = 2.;
        assert!(!failures(&measure(&ExportModel::build(&bulging, 64_000))).is_empty());
        of.weights.iter_mut().for_each(|w| *w = 0);
        assert!(shape(&of).is_none());
    }

    /// An eye behind its lids fails, however the cheek stands; a cheek that stands out beyond the
    /// eye without covering it does not.
    #[test]
    fn a_buried_eye_fails_and_a_broad_cheek_does_not() {
        let sound = ExportModel::build(&species::shape("mountain").unwrap(), 64_000);
        let moved = |name: &str, by: f32, from: f32| {
            let mut model = ExportModel::build(&species::shape("mountain").unwrap(), 64_000);
            let eye = points(&model, "eyes").filter(|p| p.z > 0.).fold(Vec3::ZERO, |sum, p| sum + p) / points(&model, "eyes").filter(|p| p.z > 0.).count() as f32;
            for part in model.parts.iter_mut().filter(|p| p.name == name) {
                for v in &mut part.vertices {
                    let p = Vec3::from_array(v.p);
                    if (p.truncate() - eye.truncate()).length() >= from { v.p[2] += by * p.z.signum(); }
                }
            }
            failures(&measure(&model))
        };
        assert!(failures(&measure(&sound)).is_empty());
        assert!(moved("eyes", -0.012, 0.).iter().any(|f| f.starts_with("cornea beyond the lids")));
        // The skin from a tenth of a unit round the eye outwards, pushed out past the cornea.
        assert!(!moved("lids", 0.02, 0.1).iter().any(|f| f.starts_with("cornea beyond the lids")));
    }

    /// The hare's head as built has its lower lid and cheek outside the cornea; its table
    /// draws them in. An eye carried as one piece must keep that, on a head of either family.
    #[test]
    fn an_eye_carried_as_one_piece_stands_out_of_its_lids() {
        for key in ["mountain", "pika", "dwarf"] {
            let whole = crate::model::Morphology { eye_whole: 1., ..species::shape(key).unwrap() };
            assert_eq!(failures(&measure(&ExportModel::build(&whole, 64_000))), Vec::<String>::new(), "{key}");
        }
    }
}
