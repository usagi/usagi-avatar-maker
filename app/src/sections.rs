//! Sectional description of a head: homologous stations from the occiput to
//! the nose, each with its dorsal and ventral outline and the half-width at
//! five heights. Tables hold dimensions in model units, never corrections,
//! so two heads blend station by station. A full share keeps the original
//! table exactly, avoiding rounding in the subtraction and addition.
use glam::{vec3, Vec3};

pub const STATIONS: usize = 12;
/// Heights within a section, as fractions from the ventral to the dorsal outline.
pub const HEIGHTS: [f32; 5] = [0.1, 0.3, 0.5, 0.7, 0.9];
/// Stations behind the jaw have no ventral outline of their own; the throat
/// is closed at this height when a head is measured.
pub const THROAT_FLOOR: f32 = 0.94;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeadSections {
    /// Rostral position of each station. The reference table is evenly spaced.
    pub x: [f32; STATIONS],
    pub top: [f32; STATIONS],
    pub bottom: [f32; STATIONS],
    pub half_width: [[f32; 5]; STATIONS],
}

fn smooth(x: f32) -> f32 {
    let t = x.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// Catmull-Rom through values at integer stations, held constant past the ends.
fn along(values: impl Fn(usize) -> f32, t: f32) -> f32 {
    let last = STATIONS - 1;
    let t = t.clamp(0., last as f32);
    let i = (t.floor() as usize).min(last - 1);
    let t = t - i as f32;
    let at = |k: isize| values(k.clamp(0, last as isize) as usize);
    let (a, b, c, d) = (at(i as isize - 1), at(i as isize), at(i as isize + 1), at(i as isize + 2));
    b + 0.5 * t * (c - a + t * (2. * a - 5. * b + 4. * c - d + t * (3. * (b - c) + d - a)))
}

/// Distance from the midline after a flank at `from` moves to `to`. The outer
/// part of the flank, which holds the globe and lids, translates rigidly; the
/// rest of the change is taken up between there and the midline, so narrowing
/// compresses the forehead instead of folding it across the midline.
/// `even` (0 to 1) spreads the change evenly across the half-width instead:
/// away from the orbit there is no globe to keep, and taking the change up
/// near the midline cuts grooves beside the nasal bridge and a keel along the crown.
fn narrowed(a: f32, from: f32, to: f32, even: f32) -> f32 {
    let rigid = 0.04_f32.min(0.4 * from);
    let reach = (from - rigid).max(1e-4);
    // Largest inward shift that keeps the map monotonic, with a margin.
    let shift = (from - to).min(0.72 * reach);
    // Linear to 60% of the reach, then a parabola that meets the rigid part flat.
    let slope = 1.25 / reach;
    let knee = 0.6 * reach;
    let share = if a <= knee {
        slope * a
    } else if a < reach {
        let rest = reach - a;
        1. - 0.5 * slope * rest * rest / (reach - knee)
    } else {
        1.
    };
    let share = share + even * ((a / from.max(1e-4)).min(1.) - share);
    a - shift * share
}

impl HeadSections {
    /// Station-wise interpolation; `t = 0` returns `self`, `t = 1` returns `other`.
    pub fn blend(&self, other: &Self, t: f32) -> Self {
        if t == 1. { return *other; }
        let mix = |a: f32, b: f32| a + t * (b - a);
        let mut out = *self;
        for k in 0..STATIONS {
            out.x[k] = mix(self.x[k], other.x[k]);
            out.top[k] = mix(self.top[k], other.top[k]);
            out.bottom[k] = mix(self.bottom[k], other.bottom[k]);
            for h in 0..5 {
                out.half_width[k][h] = mix(self.half_width[k][h], other.half_width[k][h]);
            }
        }
        out
    }

    /// The same head at other proportions: `length` along the axis from the
    /// occiput, `depth` about the throat, and breadth set separately for the
    /// cranium (zygomatic level) and the muzzle (nasal level).
    pub fn resized(&self, length: f32, depth: f32, cranium: f32, muzzle: f32) -> Self {
        let mut out = *self;
        for k in 0..STATIONS {
            out.x[k] = self.x[0] + (self.x[k] - self.x[0]) * length;
            out.top[k] = THROAT_FLOOR + (self.top[k] - THROAT_FLOOR) * depth;
            out.bottom[k] = THROAT_FLOOR + (self.bottom[k] - THROAT_FLOOR) * depth;
            let breadth = cranium + (muzzle - cranium) * smooth((k as f32 - 6.) / 3.);
            for h in 0..5 {
                out.half_width[k][h] = self.half_width[k][h] * breadth;
            }
        }
        out
    }

    /// Fractional station index of a rostral position, clamped to the table.
    fn station(&self, x: f32) -> f32 {
        let last = STATIONS - 1;
        if x <= self.x[0] { return 0.; }
        if x >= self.x[last] { return last as f32; }
        let i = (0..last).find(|&i| x < self.x[i + 1]).unwrap();
        i as f32 + (x - self.x[i]) / (self.x[i + 1] - self.x[i])
    }

    /// The same head with a deeper or shallower muzzle: the dorsal outline
    /// rises by `dorsal` and the ventral outline drops by `ventral` ahead of
    /// the orbit, easing in over three stations.
    pub fn with_muzzle_depth(&self, dorsal: f32, ventral: f32) -> Self {
        let mut out = *self;
        for k in 0..STATIONS {
            let ramp = smooth((k as f32 - 6.) / 3.);
            out.top[k] += dorsal * ramp;
            out.bottom[k] -= ventral * ramp;
        }
        out
    }

    /// The same head with a longer or shorter muzzle: the stations ahead of
    /// the orbit spread by `scale`, the way the measured tables differ.
    pub fn with_muzzle_length(&self, scale: f32) -> Self {
        let mut out = *self;
        for k in 8..STATIONS {
            out.x[k] = self.x[7] + (self.x[k] - self.x[7]) * scale;
        }
        out
    }

    /// Carry a point of the head described by `self` to the head described by
    /// `target`. Outlines land on the target outlines; the outer flank moves
    /// rigidly, so the globe and lids keep their shape.
    pub fn map(&self, target: &Self, p: Vec3) -> Vec3 {
        let t = self.station(p.x);
        let dx = along(|k| target.x[k] - self.x[k], t);
        let top = along(|k| self.top[k], t);
        let bottom = along(|k| self.bottom[k], t);
        let v = (p.y - bottom) / (top - bottom);
        let d_top = along(|k| target.top[k] - self.top[k], t);
        let d_bottom = along(|k| target.bottom[k] - self.bottom[k], t);
        let width = |table: &Self, h: usize| along(|k| table.half_width[k][h], t);
        let at_height = |table: &Self| {
            if v <= HEIGHTS[0] {
                width(table, 0)
            } else if v >= HEIGHTS[4] {
                width(table, 4)
            } else {
                let h = (0..4).find(|&h| v < HEIGHTS[h + 1]).unwrap();
                let u = smooth((v - HEIGHTS[h]) / (HEIGHTS[h + 1] - HEIGHTS[h]));
                width(table, h) + u * (width(table, h + 1) - width(table, h))
            }
        };
        // Leave the chest and forelimbs below the throat where they are, and
        // let an outline shift die out a quarter of a section below the outline.
        let head = smooth((p.y - 0.88) / 0.12);
        let below = smooth(1. + v / 0.25);
        let dy = d_bottom * below + (d_top - d_bottom) * smooth(v);
        // The flank moves rigidly only where the globe and lids are: from the third station to
        // the eighth and over the middle heights of the section (the orbit of every head made so
        // far lies there). Over the crown, behind the ears and under the cheek the change is
        // spread evenly, as it is ahead of the orbit: taken up beside the midline, a narrower
        // head is pinched into a keel along the crown and the nape.
        let orbit = smooth((t - 2.) / 1.5) * (1. - smooth((t - 7.) / 2.)) * smooth((v - 0.3) / 0.15) * (1. - smooth((v - 0.85) / 0.12));
        let z = p.z.signum() * narrowed(p.z.abs(), at_height(self), at_height(target), 1. - orbit);
        vec3(p.x + dx * head, p.y + dy * head, p.z + (z - p.z) * head)
    }

    /// Read a table off skin points at the given stations.
    pub fn measure(points: &[Vec3], x: [f32; STATIONS]) -> Self {
        let mut out = Self { x, top: [0.; STATIONS], bottom: [0.; STATIONS], half_width: [[0.; 5]; STATIONS] };
        for k in 0..STATIONS {
            let slab: Vec<Vec3> = points.iter().copied()
                .filter(|p| (p.x - x[k]).abs() < 0.012 && p.y > 0.80).collect();
            if slab.is_empty() { continue; }
            let top = slab.iter().map(|p| p.y).fold(f32::NEG_INFINITY, f32::max);
            let bottom = slab.iter().map(|p| p.y).fold(f32::INFINITY, f32::min).max(THROAT_FLOOR);
            out.top[k] = top;
            out.bottom[k] = bottom;
            for (h, v) in HEIGHTS.iter().enumerate() {
                let y = bottom + v * (top - bottom);
                out.half_width[k][h] = slab.iter().filter(|p| (p.y - y).abs() < 0.015)
                    .map(|p| p.z.abs()).fold(0., f32::max);
            }
        }
        out
    }

    /// Rust literal for pasting a measured table into this file.
    pub fn literal(&self, name: &str) -> String {
        let row = |v: &[f32]| v.iter().map(|f| format!("{f:.3}")).collect::<Vec<_>>().join(", ");
        let widths = self.half_width.iter().map(|w| format!("        [{}],", row(w))).collect::<Vec<_>>().join("\n");
        format!("pub const {name}: HeadSections = HeadSections {{\n    x: [{}],\n    top: [{}],\n    bottom: [{}],\n    half_width: [\n{widths}\n    ],\n}};",
            row(&self.x), row(&self.top), row(&self.bottom))
    }
}

/// The sculpted head every other head is described against, measured from
/// the implicit surface (head_dump sections). Tested against the mesh.
pub const REFERENCE: HeadSections = HeadSections {
    x: [0.600, 0.650, 0.700, 0.750, 0.800, 0.850, 0.900, 0.950, 1.000, 1.050, 1.100, 1.150],
    top: [1.425, 1.449, 1.462, 1.466, 1.460, 1.442, 1.412, 1.373, 1.303, 1.241, 1.214, 1.180],
    bottom: [0.940, 0.940, 0.940, 0.940, 0.940, 0.940, 0.944, 0.970, 0.991, 1.002, 1.024, 1.052],
    half_width: [
        [0.144, 0.139, 0.131, 0.128, 0.099],
        [0.147, 0.147, 0.157, 0.156, 0.118],
        [0.142, 0.166, 0.189, 0.175, 0.123],
        [0.126, 0.196, 0.217, 0.191, 0.121],
        [0.123, 0.213, 0.231, 0.197, 0.138],
        [0.129, 0.212, 0.231, 0.201, 0.147],
        [0.120, 0.200, 0.216, 0.187, 0.148],
        [0.131, 0.180, 0.189, 0.166, 0.129],
        [0.133, 0.156, 0.156, 0.130, 0.096],
        [0.119, 0.132, 0.133, 0.118, 0.078],
        [0.110, 0.115, 0.114, 0.102, 0.070],
        [0.083, 0.087, 0.086, 0.079, 0.055],
    ],
};

/// Coat coordinates on the hare family head (`FAMILIES[0].chart`), kept fixed so
/// facial coat regions (`v.chart`) stay invariant across head proportion edits.
pub const HARE_CHART: HeadSections = HeadSections {
    x: [0.600, 0.650, 0.700, 0.750, 0.800, 0.850, 0.900, 0.950, 1.006, 1.069, 1.136, 1.199],
    top: [1.417, 1.435, 1.438, 1.437, 1.430, 1.407, 1.387, 1.364, 1.322, 1.268, 1.216, 1.168],
    bottom: [0.940, 0.940, 0.940, 0.940, 0.940, 0.940, 0.945, 0.973, 0.992, 1.001, 1.017, 1.048],
    half_width: [
        [0.122, 0.111, 0.105, 0.103, 0.083],
        [0.118, 0.110, 0.118, 0.125, 0.085],
        [0.110, 0.109, 0.140, 0.142, 0.085],
        [0.088, 0.123, 0.158, 0.154, 0.092],
        [0.074, 0.134, 0.174, 0.162, 0.108],
        [0.070, 0.138, 0.174, 0.163, 0.124],
        [0.068, 0.134, 0.160, 0.149, 0.122],
        [0.091, 0.131, 0.141, 0.127, 0.108],
        [0.104, 0.121, 0.120, 0.101, 0.080],
        [0.099, 0.109, 0.108, 0.089, 0.064],
        [0.094, 0.099, 0.097, 0.079, 0.051],
        [0.074, 0.078, 0.078, 0.066, 0.042],
    ],
};

/// Mountain hare. Narrow face, convex Roman nasal bridge, compact rounded muzzle.
/// Breadth: across the eyes the head is about two thirds as wide as the ear
/// is long (a hare in summer coat facing the camera), and little wider than
/// the skull, whose greatest breadth is 0.45 to 0.50 of its length.
pub const MOUNTAIN: HeadSections = HeadSections {
    x: [0.600, 0.650, 0.700, 0.750, 0.800, 0.850, 0.900, 0.942, 0.982, 1.020, 1.057, 1.093],
    top: [1.417, 1.435, 1.438, 1.437, 1.430, 1.407, 1.387, 1.366, 1.335, 1.298, 1.258, 1.214],
    bottom: [0.940, 0.940, 0.940, 0.940, 0.940, 0.940, 0.945, 0.968, 0.985, 0.996, 1.009, 1.034],
    half_width: [
        [0.122, 0.111, 0.105, 0.103, 0.083],
        [0.118, 0.110, 0.118, 0.125, 0.085],
        [0.110, 0.109, 0.140, 0.142, 0.085],
        [0.088, 0.123, 0.158, 0.154, 0.092],
        [0.074, 0.134, 0.174, 0.162, 0.108],
        [0.070, 0.138, 0.174, 0.163, 0.124],
        [0.068, 0.134, 0.160, 0.149, 0.122],
        [0.091, 0.131, 0.141, 0.127, 0.108],
        [0.104, 0.123, 0.122, 0.103, 0.082],
        [0.100, 0.113, 0.112, 0.094, 0.070],
        [0.095, 0.103, 0.101, 0.084, 0.058],
        [0.080, 0.086, 0.085, 0.072, 0.047],
    ],
};

/// The sculpted dwarf head (domestic rabbit family), measured at the stations
/// homologous to `REFERENCE` (head_dump dwarf-stations). Tested against the mesh.
pub const DWARF_REFERENCE: HeadSections = HeadSections {
    x: [0.603, 0.656, 0.714, 0.771, 0.824, 0.872, 0.914, 0.953, 0.990, 1.025, 1.050, 1.071],
    top: [1.402, 1.444, 1.487, 1.506, 1.506, 1.488, 1.452, 1.401, 1.360, 1.326, 1.294, 1.256],
    bottom: [0.940, 0.940, 0.940, 0.940, 0.940, 0.940, 0.940, 0.945, 0.962, 0.965, 0.969, 0.981],
    half_width: [
        [0.161, 0.158, 0.149, 0.142, 0.111],
        [0.167, 0.170, 0.182, 0.178, 0.131],
        [0.165, 0.193, 0.218, 0.202, 0.129],
        [0.150, 0.221, 0.241, 0.214, 0.130],
        [0.153, 0.234, 0.247, 0.218, 0.153],
        [0.164, 0.237, 0.247, 0.214, 0.164],
        [0.164, 0.233, 0.243, 0.203, 0.166],
        [0.169, 0.227, 0.233, 0.189, 0.151],
        [0.184, 0.224, 0.223, 0.163, 0.094],
        [0.177, 0.218, 0.216, 0.169, 0.083],
        [0.160, 0.209, 0.208, 0.166, 0.076],
        [0.149, 0.191, 0.193, 0.167, 0.076],
    ],
};

/// Netherland Dwarf. Un-squashed horizontal-oval apple head matching
/// profile and front photographs (rounded forehead curving into projecting muzzle).
pub const DWARF: HeadSections = HeadSections {
    x: [0.603, 0.658, 0.717, 0.776, 0.831, 0.882, 0.929, 0.973, 1.015, 1.053, 1.086, 1.114],
    top: [1.386, 1.418, 1.442, 1.452, 1.450, 1.436, 1.408, 1.368, 1.326, 1.282, 1.238, 1.196],
    bottom: [0.940, 0.940, 0.940, 0.940, 0.940, 0.940, 0.942, 0.950, 0.966, 0.974, 0.984, 1.002],
    half_width: [
        [0.158, 0.158, 0.136, 0.122, 0.098],
        [0.165, 0.168, 0.158, 0.146, 0.114],
        [0.165, 0.184, 0.178, 0.162, 0.120],
        [0.154, 0.208, 0.190, 0.166, 0.124],
        [0.156, 0.222, 0.196, 0.170, 0.138],
        [0.164, 0.224, 0.194, 0.164, 0.140],
        [0.166, 0.222, 0.188, 0.154, 0.136],
        [0.170, 0.220, 0.186, 0.146, 0.120],
        [0.174, 0.214, 0.184, 0.142, 0.102],
        [0.162, 0.198, 0.174, 0.134, 0.090],
        [0.144, 0.176, 0.158, 0.122, 0.078],
        [0.120, 0.148, 0.136, 0.106, 0.066],
    ],
};

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    fn worst(a: &HeadSections, b: &HeadSections) -> f32 {
        let mut worst = 0f32;
        for k in 0..STATIONS {
            worst = worst.max((a.top[k] - b.top[k]).abs()).max((a.bottom[k] - b.bottom[k]).abs());
            for h in 0..5 {
                worst = worst.max((a.half_width[k][h] - b.half_width[k][h]).abs());
            }
        }
        worst
    }

    #[test]
    fn reference_table_matches_the_sculpted_head() {
        let measured = crate::head_export::sections("mountain", false, REFERENCE.x);
        assert!(worst(&measured, &REFERENCE) < 0.001, "{}", worst(&measured, &REFERENCE));
    }

    #[test]
    fn mapped_head_lands_on_the_target_table() {
        let measured = crate::head_export::sections("mountain", true, MOUNTAIN.x);
        println!("{}", measured.literal("MEASURED"));
        // Where the bridge of the nose is steep, a slab of the mesh reads its
        // height 2 mm off, depending on where the lattice falls.
        assert!(worst(&measured, &MOUNTAIN) < 0.012, "{}", worst(&measured, &MOUNTAIN));
    }

    #[test]
    fn dwarf_reference_table_matches_the_sculpted_head() {
        let measured = crate::head_export::sections("dwarf", false, DWARF_REFERENCE.x);
        assert!(worst(&measured, &DWARF_REFERENCE) < 0.005, "{}", worst(&measured, &DWARF_REFERENCE));
    }

    #[test]
    fn mapped_dwarf_lands_on_its_table() {
        // The table the species file gives the dwarf (the second family is the domestic rabbit's).
        let table = crate::head_export::preset("dwarf").heads[1];
        let measured = crate::head_export::sections("dwarf", true, table.x);
        println!("{}", measured.literal("MEASURED"));
        for k in 0..STATIONS { for h in 0..5 { let d = measured.half_width[k][h] - table.half_width[k][h]; if d.abs() > 0.006 { println!("off {k} {h}: table {} measured {} ({d:+.3})", table.half_width[k][h], measured.half_width[k][h]); } } }
        assert!(worst(&measured, &table) < 0.015, "{}", worst(&measured, &table));
    }

    #[test]
    fn blend_reproduces_both_ends() {
        assert_eq!(REFERENCE.blend(&MOUNTAIN, 0.), REFERENCE);
        assert_eq!(REFERENCE.blend(&MOUNTAIN, 1.), MOUNTAIN);
        for species in crate::species::all() {
            let weights = crate::species::only(&species.key).unwrap();
            assert_eq!(crate::species::mix(&weights).unwrap().heads, species.shape.heads, "{}", species.key);
        }
    }

    #[test]
    fn resizing_by_one_changes_nothing() {
        assert!(worst(&MOUNTAIN.resized(1., 1., 1., 1.), &MOUNTAIN) < 1e-6);
    }

    #[test]
    fn muzzle_length_moves_only_the_stations_ahead_of_the_orbit() {
        for table in [MOUNTAIN, DWARF] {
            for scale in [0.85, 1.15] {
                let out = table.with_muzzle_length(scale);
                assert_eq!(out.x[..8], table.x[..8]);
                assert_eq!((out.top, out.bottom, out.half_width), (table.top, table.bottom, table.half_width));
                assert!(out.x.windows(2).all(|pair| pair[1] > pair[0]));
                let muzzle = |t: &HeadSections| t.x[STATIONS - 1] - t.x[7];
                assert!((muzzle(&out) / muzzle(&table) - scale).abs() < 1e-5);
            }
        }
    }

    #[test]
    fn identity_map_leaves_points_in_place() {
        let p = vec3(0.93, 1.21, 0.17);
        assert!((REFERENCE.map(&REFERENCE, p) - p).length() < 1e-6);
    }
}
