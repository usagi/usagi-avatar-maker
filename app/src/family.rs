//! The sculpted heads a rabbit's head can be made from, one row each.
//!
//! A head is not made from measurements alone. Somebody shaped a head by
//! hand for one kind of animal (a hare; a small domestic rabbit), and a
//! species then takes that head to its own proportions through a table of
//! sections (`sections::HeadSections`). Such a hand-shaped head is a family.
//! A species has a share of each family (`Morphology::head_weights`), and a
//! mix of species mixes the shares.
//!
//! Everything the generator needs to know about a family is in its row of
//! `FAMILIES`: the cage that shapes the head, the tables that go with it,
//! what it adds to the masses the head is built from, and how much of the
//! detailed face it has. The generator never asks which family a head is; it
//! reads the rows in proportion to the shares (`plus`). A further family is a
//! further row, and `COUNT` and the species files follow.
use crate::sections::{HeadSections, DWARF, DWARF_REFERENCE, HARE_CHART, MOUNTAIN, REFERENCE};

/// Each longitudinal row stores (forward, height, half-width) at the jaw,
/// eye level and crown. Every family moves the same rest points with its cage.
pub type HeadCage = [[[f32; 3]; 3]; 4];

pub struct Family {
    /// Name in the species files.
    pub name: &'static str,
    pub cage: HeadCage,
    /// How far the cage is followed by the shaping of the nose, the orbits and the chin
    /// that was done over it for the hare (`model::sculpted_point`).
    pub nose: f32,
    /// The head as the cage alone leaves it, measured: the table a species' own table is read against.
    pub reference: HeadSections,
    /// The head the regions of the coat were drawn on.
    pub chart: HeadSections,
    /// The table a species of this family has until it is given its own.
    pub start: HeadSections,
    /// Eyelid construction and nasal motion. Also the default for the oral
    /// recess and jaw when a head does not specify a separate lip blend.
    pub detail: f32,
    pub masses: Masses,
    pub planes: Planes,
}

/// What a family adds to the ellipsoids the head is joined from, before the cage: places,
/// radii (`a` along, `b` up, `c` across) and angles in model units, each added to a value all
/// heads share.
pub struct Masses {
    pub eye_pitch: f32,
    pub cranium_x: f32,
    pub cranium_a: f32,
    pub cranium_b: f32,
    pub cranium_angle: f32,
    pub bridge_y: f32,
    pub bridge_b: f32,
    pub bridge_c: f32,
    pub lower_lip_x: f32,
    pub pad_x: f32,
    /// Added to the share of the muzzle's length the whisker pad takes.
    pub pad_a: f32,
    pub pad_b: f32,
    pub pad_c: f32,
    pub brow_z: f32,
    pub brow_a: f32,
    pub brow_b: f32,
    pub cheek_y: f32,
    pub cheek_b: f32,
    pub cheek_c: f32,
    pub upper_lip_x: f32,
    pub upper_lip_y: f32,
    pub upper_lip_z: f32,
    pub upper_lip_a: f32,
    pub upper_lip_c: f32,
}

/// Depths of the flat planes cut into the surface of the joined masses.
pub struct Planes {
    /// The crown lowered between the ears.
    pub crown: f32,
    /// The brow carried flat into the temple.
    pub brow: f32,
    /// The forehead eased into the bridge of the nose.
    pub forehead: f32,
    /// The hollow between brow and cheek.
    pub cheek: f32,
}

pub const FAMILIES: [Family; 2] = [
    Family {
        name: "hare",
        cage: [
            [[0.63, 0.98, 0.20], [0.63, 1.26, 0.204], [0.63, 1.53, 0.202]],
            [[0.80, 0.98, 0.22], [0.81, 1.27, 0.225], [0.81, 1.515, 0.215]],
            [[0.97, 0.98, 0.20], [0.98, 1.27, 0.229], [1.02, 1.490, 0.210]],
            [[1.095, 0.993, 0.178], [1.22, 1.235, 0.203], [1.125, 1.47, 0.194]],
        ],
        nose: 1.,
        reference: REFERENCE,
        chart: HARE_CHART,
        start: MOUNTAIN,
        detail: 1.,
        // The mountain hare has a broad transition between the orbits and the whisker pads.
        masses: Masses {
            eye_pitch: -0.10,
            cranium_x: 0.012, cranium_a: 0.030, cranium_b: -0.012, cranium_angle: -0.11,
            bridge_y: -0.026, bridge_b: -0.032, bridge_c: 0.022,
            lower_lip_x: 0.027,
            pad_x: 0., pad_a: 0., pad_b: 0., pad_c: 0.,
            brow_z: -0.016, brow_a: 0.020, brow_b: -0.004,
            cheek_y: -0.010, cheek_b: 0.028, cheek_c: 0.016,
            upper_lip_x: 0.013, upper_lip_y: -0.006, upper_lip_z: 0., upper_lip_a: 0., upper_lip_c: 0.,
        },
        planes: Planes { crown: 0.018, brow: 0.006, forehead: 0.008, cheek: 0.005 },
    },
    Family {
        name: "domestic",
        cage: [
            [[0.63, 1.00, 0.22], [0.63, 1.25, 0.24], [0.64, 1.52, 0.23]],
            [[0.81, 0.97, 0.276], [0.85, 1.25, 0.29], [0.86, 1.55, 0.27]],
            [[0.98, 0.99, 0.278], [1.01, 1.27, 0.29], [0.97, 1.55, 0.26]],
            [[1.085, 1.01, 0.24], [1.122, 1.27, 0.24], [1.075, 1.51, 0.21]],
        ],
        nose: 0.,
        reference: DWARF_REFERENCE,
        chart: DWARF_REFERENCE,
        start: DWARF,
        detail: 0.,
        masses: Masses {
            eye_pitch: 0.,
            cranium_x: 0., cranium_a: 0., cranium_b: 0., cranium_angle: 0.,
            bridge_y: 0., bridge_b: 0., bridge_c: 0.,
            lower_lip_x: 0.,
            pad_x: 0.015, pad_a: 0.12, pad_b: 0.012, pad_c: 0.016,
            brow_z: 0., brow_a: 0., brow_b: 0.,
            cheek_y: 0., cheek_b: 0., cheek_c: 0.,
            upper_lip_x: -0.025, upper_lip_y: 0., upper_lip_z: 0.016, upper_lip_a: 0.010, upper_lip_c: 0.023,
        },
        planes: Planes { crown: 0., brow: 0., forehead: 0., cheek: 0. },
    },
];
pub const COUNT: usize = FAMILIES.len();

/// `base` and what each family adds to it, in proportion to its share. The families are
/// added in one fixed order, so that a head comes out the same every time.
pub fn plus(base: f32, weights: &[f32; COUNT], of: fn(&Family) -> f32) -> f32 {
    let mut value = base;
    for (family, weight) in FAMILIES.iter().zip(weights).rev() {
        value += weight * of(family);
    }
    value
}

/// Share of the detailed face in a head of these shares.
pub fn detail(weights: &[f32; COUNT]) -> f32 {
    plus(0., weights, |f| f.detail)
}

/// The tables of the heads as their cages alone leave them.
pub fn references() -> [HeadSections; COUNT] {
    std::array::from_fn(|f| FAMILIES[f].reference)
}
pub fn charts() -> [HeadSections; COUNT] {
    std::array::from_fn(|f| FAMILIES[f].chart)
}
pub fn starts() -> [HeadSections; COUNT] {
    std::array::from_fn(|f| FAMILIES[f].start)
}
