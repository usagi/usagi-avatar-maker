//! Offline mesh dump for shape review. Writes little-endian f32 records
//! (position, normal) after a header of three u32 counts.
use crate::{model::{self, Morphology}, skeleton::Skeleton};
use std::{fs, io::Write, path::Path};

/// An entry of the catalogue by its short name (`species::Species::key`), or
/// "mix": an equal mix across the two sculpt families.
pub fn preset(id: &str) -> Morphology {
    if id == "mix" {
        return Morphology::weighted(&[(crate::species::shape("mountain").unwrap(), 1), (crate::species::shape("dwarf").unwrap(), 1)]).unwrap();
    }
    let at = crate::species::by_key(id).unwrap_or_else(|| panic!("unknown preset {id}"));
    crate::species::all()[at].shape.clone()
}

pub fn run(path: &Path, own_table: bool, id: &str) -> std::io::Result<()> {
    let mut m = preset(id);
    // Without its own table the head is the bare sculpt of its family.
    // (The eye carried as one piece is the species' doing, not the family's.)
    if !own_table { m.heads = crate::family::references(); m.eye_whole = 0.; }
    let (mesh, skin_end, pinna_start) = model::generate_with_skin_range(&m, &Skeleton::new(&m));
    let mut out = fs::File::create(path)?;
    for n in [mesh.len() as u32, pinna_start as u32, skin_end as u32] {
        out.write_all(&n.to_le_bytes())?;
    }
    let mut bytes = Vec::with_capacity(mesh.len() * 24);
    for v in &mesh {
        for f in v.p.iter().chain(v.n.iter()) {
            bytes.extend_from_slice(&f.to_le_bytes());
        }
    }
    out.write_all(&bytes)
}

/// Measure the head sections of a preset, with its own table or as the bare sculpt.
pub fn sections(id: &str, own_table: bool, x: [f32; crate::sections::STATIONS]) -> crate::sections::HeadSections {
    let mut m = preset(id);
    // Without its own table the head is the bare sculpt of its family.
    // (The eye carried as one piece is the species' doing, not the family's.)
    if !own_table { m.heads = crate::family::references(); m.eye_whole = 0.; }
    // The table describes the head before its eyes are set deeper or turned forward in it.
    (m.eye_depth, m.eye_forward) = (0., 0.);
    let (mesh, _, pinna_start) = model::generate_with_skin_range(&m, &Skeleton::new(&m));
    let points: Vec<_> = mesh[..pinna_start].iter().map(|v| glam::Vec3::from_array(v.p)).collect();
    crate::sections::HeadSections::measure(&points, x)
}

/// Stations of the dwarf head homologous to the hare reference stations.
pub fn dwarf_stations() -> [f32; crate::sections::STATIONS] {
    crate::sections::REFERENCE.x.map(|x| model::station(0, 1, x))
}
