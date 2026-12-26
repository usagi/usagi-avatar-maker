//! The live bib samples the same chest, neck and fold volumes as the full skin.
//! Preview and skin use the same pinna cross sections, head cage and fold.
//! During editing, retain pointwise skull results outside the changed eye or muzzle support.
//! On cached edits, deform each exact surface record once and restore triangle order before contact.
//! Ear-only edits use the same socket, pigment, cranial and cheek passes as full builds.
//! Before fitting ears and deforming the head, the seated field can be reused for the same body and pose.
//! Cache only the head map and its Jacobian at exactly shared positions; normals remain per corner.
//! Bound the posed field per tile, evaluating exact samples at every surface crossing.
//! Reuse the exact normal and nearest carrier for repeated surface points.
//! For partly raised ears, round the middle and ease into a flatter tip.
//! Leave room between the breast and the distal forepaw so the palm can lift independently.
//! Round the inner lip of that gap where the forearm rolls away from the chest.
//! Fit the free blade of a hanging ear against the sculpted cheek while
//! preserving the hinge, the tip and the rig used to wash the ear.
//! In a broad, folded hind leg, form the thigh underside and foot dorsum
//! separately ahead of the ankle, returning both surfaces into the shin.
//! Sole tint blends independently of plantar coat length.
//! The instep and its stretch deformation share the same resting depth.
//! In the crouch, return the skin under the shin before it runs over the instep.
//! After binding the live mesh, tuck extra surface into this return. It opens
//! with the hind leg, keeping the foot pad, heel and toes on their anchors.
//! Overlapping forearm and carpal volumes keep the wrist filled through flexion.
//! Rounded foredigits overlap at the knuckles and narrow under separate tufts.
//! The optional dewlap grows across the upper breast and follows the rib cage independently of the arms.
//! The shoulder supports the lower neck without a separate projecting breast pad.
//! The folded neck settles into the breast. Broad joins at the shoulder and hip
//! leave the wrists and hocks free to move. Tail carriage blends with the limb build.
//! A compact shoulder build blends the throat into the chest and rounds the forearms.
//! The folded haunch and heel follow the limb build, including in blends.
//! The lip folds, oral recess and incisors share one blend weight independent of the eyelids.
//! Tail skin follows the volumes forming the tail, blending into the pelvis
//! at the root. Proximity alone would turn part of the back into tail skin.
//! Build the shared skin and facial features, then carry them to the blended head.
//! The ear blade is shaped in its upright frame. Hanging ears turn near the
//! attachment, leaving the distal blade free to move as a unit with its bone.
//! Side-set ears share their seating transform with the rig and the skin.
//! A side-set disc broadens from a recessed base below the free blade.
//! The embedded ring tapers beneath the scalp, leaving the blade above
//! the joint free to widen without exposing the open end.
//! Upright ears roll in at the base. The hollow shallows as it widens,
//! keeping its back clear of the opposite ear.
//! The round ear's short lining follows the cup. A separate basal fan
//! supplies the direction and length of hairs reaching across its opening.
//! Neighbouring follicles share a sweep while the recess stays dark beneath them.
use glam::{vec3, Mat4, Vec3};
use crate::family::{self, Family, FAMILIES};
use crate::sections::HeadSections;
use std::f32::consts::{PI, TAU};

pub(crate) const INSTEP_RADIUS: f32 = 0.084;
pub(crate) const INSTEP_WIDTH: f32 = 0.092;

#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub p: [f32; 3],
    pub n: [f32; 3],
    pub c: [f32; 3],
    pub bind: [f32; 3],
    pub groom: [f32; 3],
    pub tip: f32,
    pub eye_uv_side: [f32; 3],
    pub twitch: [f32; 3],
    /// Where this vertex sits on the head the coat was drawn on. Coat regions
    /// are read here, so they stay on the same anatomy when the head changes.
    pub chart: [f32; 3],
    /// The normal that goes with `chart`: which way the skin faces on the crouching rabbit.
    /// Export uses this normal. In the live GPU buffer the same three words
    /// instead carry the dewlap weight and its weighted sagittal pivot, or
    /// negative instep depth and the x,z derivatives of the positive depth.
    pub chart_n: [f32; 3],
    /// Third and fourth joint indices and their absolute weights for live skinning.
    pub extra_skin: [f32; 4],
}

// Work in the settled foot frame. The fixed height is just below the
// instep crest. Use the same compact warp on both lips of the opening,
// after diffusion so that the closer surfaces cannot change attachments.
// For x' = x - depth, |depth_x| <= 8/(3 sqrt(3)) * 0.035/0.14 < 0.39.
// This also bounds the inverse transpose used to turn the skin normal.
pub(crate) fn tuck_instep(v: &mut Vertex, ankle: Vec3) {
    let p = Vec3::from_array(v.p);
    let scale = vec3(1. / 0.14, 1. / 0.075, 1. / 0.125);
    let u = (p - vec3(ankle.x + 0.14, 0.17, ankle.z)) * scale;
    let f = 1. - u.length_squared();
    if f <= 0. { return; }
    let depth = 0.035 * f * f;
    let grad = -4. * 0.035 * f * u * scale;
    let n = Vec3::from_array(v.n);
    let shaft = Vec3::from_array(v.groom);
    v.p[0] -= depth;
    v.n = (n + grad * (n.x / (1. - grad.x))).normalize_or_zero().to_array();
    let tangent = shaft - Vec3::X * grad.dot(shaft);
    v.groom = (tangent.normalize_or_zero() * shaft.length()).to_array();
    v.chart_n = [-depth, grad.x, grad.z];
}

// Ease the ridge above the inner wrist after binding. Moving both sides
// together preserves the opening cut for the palm. The cubic falloff
// leaves the wrist plane fixed and keeps |d depth / dy| below 0.28.
pub(crate) fn round_axilla(v: &mut Vertex, wrist: Vec3) {
    let half = wrist.z * 0.5;
    if half.abs() < SKIN_STEP { return; }
    let scale = vec3(1. / 0.145, 10., half.abs().recip());
    let center = vec3(wrist.x + 0.04, wrist.y + 0.10, half);
    let u = (Vec3::from_array(v.p) - center) * scale;
    let f = 1. - u.length_squared();
    if f <= 0. { return; }
    // Keep the broad coat normals and hair flow across this small skin fold.
    v.p[1] -= 0.016 * f * f * f;
}

// Model coordinates: +X toward the nose, +Y up, ±Z across the body.
// Shape controls are ratios in model space, not taxonomic measurements.
#[derive(Clone, Debug, PartialEq)]
pub struct Morphology {
    /// Individual development of the fold beneath the chin, from 0 to 1.
    pub dewlap: f32,
    /// Share of each sculpted head (`family::FAMILIES`) in this head.
    pub head_weights: [f32; family::COUNT],
    /// Section tables of the head, one per family, each read against that
    /// family's reference in proportion to `head_weights`.
    pub heads: [HeadSections; family::COUNT],
    pub scale: f32,
    pub ear_tip_pigment: f32,
    pub ear_tip_start: f32,
    /// Size of the eye, lids included, over that of the sculpt. The globe,
    /// the lids and the skin around them shrink or grow about the cornea.
    pub eye_scale: f32,
    pub ear_front_contrast: f32,
    /// How far the inside of the ear is bare, flesh-coloured skin that the coat's colour does not reach.
    pub ear_flesh: f32,
    pub trunk: f32,
    pub hindfoot: f32,
    pub hind_toe_spacing: f32,
    pub plantar_brush: f32,
    pub sole_tint: f32,
    pub claw_length_scale: f32,
    /// How far the paws are short, round and thickly furred, on forearms that stay full to the
    /// wrist, 0 to 1: a compact pet breed's. 0 is the slender foot of a hare or a wild rabbit.
    pub mitten: f32,
    pub ear: f32,
    pub ear_width: f32,
    /// How far the tip of the ear is a broad rounded bowl: 0 tapers to a point, 1 is round.
    pub ear_tip_round: f32,
    /// How far the ear is a round, shallow disc on a broad base (a pika's) instead of the long
    /// leaf of a rabbit or a hare, 0 to 1. `ear` is then the disc's height and `ear_width` half
    /// its breadth.
    pub ear_disc: f32,
    /// How far the ear is seated on the side of the head behind the eye, leaning outward (a
    /// pika's), instead of standing on the crown, 0 to 1.
    pub ear_side: f32,
    /// Strength of a band of white hair all round the free margin of the ear (a pika's), 0 to 1.
    /// Not the hare's strip, which runs up one margin of a rolled ear and belongs to the coat.
    pub ear_rim: f32,
    /// How far the ear is the rolled ear of a hare: lips curled toward one another at the root,
    /// a broad blade, the opening turned outward, long hairs on the margins. 0 is the open scoop
    /// of the small domestic breeds. An ear's own value: it does not follow the head's family.
    pub ear_roll: f32,
    /// How far the ear hangs: 0 stands, 1 is the ear of a lop, which folds outward just above
    /// the scalp and hangs beside the cheek with its opening toward the head (`hang`).
    pub ear_carriage: f32,
    /// Length of blade over which a hanging ear moves out to clear the cheek, in model units. A
    /// short one takes the root away from the temple at once. Counts only as far as an ear hangs.
    pub ear_fold_ease: f32,
    pub iris_value: f32,
    pub iris_gold: f32,
    /// Strength of the brown left on the brow and the nose in the white winter coat.
    pub face_marks: f32,
    pub lash_length: f32,
    /// How far the eye and its lids are carried as one piece instead of following the head's
    /// map, 0 to 1. The map of a short head shortens the eye with the face and leaves it tall and
    /// narrow; as one piece the opening keeps `EYE_ASPECT`, and the lids and the cheek stand
    /// about the cornea as they do on the head the family starts from (see `deform_head_about`).
    pub eye_whole: f32,
    /// How far the eye and its lids lie in towards the midline from where the head's map puts
    /// them, in model units, so that the temple behind stands out past the cornea. Applies to
    /// an eye carried as one piece.
    pub eye_depth: f32,
    /// How far that eye is turned to face forward, in degrees about the vertical: the front
    /// corner lies in and the lids behind stand out, as on a short round head.
    pub eye_forward: f32,
    /// How far the lids stay apart round the globe, 0 to 1: 0 is the family's own opening (a
    /// hare's upper lid comes down and its lower lid up, a low almond), 1 a round bead (a pika's).
    pub eye_round: f32,
    pub brow_vibrissae: usize,
    /// Length of the whiskers against those the head is built with. They do not shrink with
    /// the head: a small animal's are long for it.
    pub whisker_length: f32,
    /// How far the whiskers are dark shafts instead of the hare's pale ones, 0 to 1. One in
    /// three stays pale.
    pub whisker_dark: f32,
    pub cheek_nap: f32,
    /// How much of the hare's long hair on the breast the animal has: 1 a hare's bib, 0 the
    /// breast as short as the rest of the trunk (a pika's underside is shorter than its back).
    pub breast_tuft: f32,
    /// How strongly the pigmented hairs of the coat are banded along their length, 0 to 1: a
    /// dark tip over a pale band. The tips end at different heights, so they show as dark points
    /// and short streaks scattered over the coat (a pika's flecked back). 0 is one colour, root to tip.
    pub tip_band: f32,
    /// How strongly pale-tipped guard hairs streak the coat over its darker ground, 0 to 1. Unlike
    /// the mottle of a dark coat they also show on a bright one, such as an orange rabbit's.
    pub pale_tips: f32,
    /// How far the coat falls into soft tufts with partings between them, 0 to 1 (a lop's plush coat).
    /// The tips turn away from each parting, and the crown and nape carry more hair.
    pub tousle: f32,
    /// Depth of the short dense coat of the face in millimetres, from the skin to the coat's
    /// surface: on a rabbit with a plush face the forehead, the crown and the cheeks are padded by
    /// it and the eye lies in a hollow of the coat. 0 for a sleek face, whose hair lies on the skin.
    /// Drawn on the screen as nested samples of the coat; the exported mesh does not carry it.
    pub face_plush_mm: f32,
    /// Share of the white winter hare coat: its lifted underfur, tufts and
    /// facial grooming. Separate from the head shape (`head_weights`).
    pub winter_coat: f32,
    pub trunk_wool: f32,
    /// Length of the long hair round the head of a maned rabbit in model units: on the cheeks, the upper
    /// forehead, the nape, the shoulders and the breast (`coat::mane_region`). 0 for no mane.
    pub mane: f32,
    /// How far the coat is a rex's, 0 to 1: hair of one length that stands nearly upright over the
    /// whole body, with no guard hairs reaching past it.
    pub velvet: f32,
    /// Length of the coat's pile on the trunk in millimetres (the underfur a hand sinks into;
    /// guard hairs reach past it). All of the coat is groomed for an animal whose pile is 19 mm
    /// at one model unit to 200 mm, and is lengthened or shortened by this in proportion: hair
    /// does not grow with the body, so a small rabbit carries a deeper coat for its size.
    pub pile_mm: f32,
    pub tail: f32,
    pub lip_detail: f32,
    pub skull_mm: f32,
    pub skull_width_mm: f32,
    /// Depth of the trunk under the skin, as a share of the loin's half-depth
    /// (see `generate_posed`), and its half-width at the chest. Both are set
    /// so that the body under the skin holds the volume its weight calls for;
    /// the coat makes up the rest of the outline.
    pub body_depth: f32,
    pub chest_width: f32,
    /// Height of the back over the loin.
    pub loin_height: f32,
    /// How far muscle and soft tissue round the haunch behind and above the hip while the animal
    /// sits, 0 to 1: the full, steep rump of a compact pet breed. 0 follows the slope of the pelvis.
    pub haunch: f32,
    /// How far the belly of the sitting animal hangs in a soft round between elbow and knee,
    /// down to the height of its feet, 0 to 1. A hare sits with its belly drawn up (0).
    pub belly: f32,
    /// How far the rabbit is settled into a crouch with its belly on the ground: 0 sits up on
    /// its forelegs, 1 lies folded (`Skeleton::crouch`). The usual posture of the species: hares
    /// and rabbits are shown sitting up, a pika rests as a ball with its feet under it.
    pub crouch: f32,
    /// Lengths of the scapula and the long bones of the limbs.
    pub limbs: Limbs,
}

/// Lengths of the limb bones in model units, as the skeleton lays them out.
///
/// Leporids come in few builds, and within one build the bones keep their
/// proportions as the animal grows larger or smaller: a Japanese hare
/// enlarged by the ratio of the femora matches the tibia, metatarsal,
/// calcaneus and hip bone of a European hare within 3 %, and a Japanese
/// White rabbit reduced the same way matches a wild rabbit. So a build is a
/// row of ratios to the femur, and an animal is a build at a femur length.
/// The foot is not part of it: hares of the snow have feet too large for
/// their legs, and the foot stays the external measurement of each species.
///
/// Ratios are means of both sexes from Otsuka, Toyomitsu & Nishinakagawa
/// (1981), Exp. Anim. 30(2):113–127 (greatest lengths; scapula along its
/// lateral side), checked against Fostowicz-Frelik (2007), Acta Palaeontol.
/// Pol. 52(3):447–476. No bone lengths are published for the mountain,
/// Arctic and snowshoe hares or for the small and woolled breeds: those use
/// the build of their nearest measured relative, which is an extrapolation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Limbs {
    /// Blend of the long-legged seated outline, independent of bone scale.
    pub long_leg: f32,
    /// Share of the short, deep forequarter profile, independent of bone lengths.
    pub compact_front: f32,
    /// Share of a resting tail carried down against the haunch.
    pub tail_down: f32,
    pub scapula: f32,
    pub humerus: f32,
    pub radius: f32,
    pub femur: f32,
    pub tibia: f32,
    /// Distance between the two hip joints (breadth across the acetabula).
    pub pelvis: f32,
    /// Length of the hip bone, from the crest of the ilium to the ischium.
    pub coxa: f32,
}
impl Limbs {
    /// *Lepus brachyurus*: femur 109.8 mm, tibia 123.7, humerus 85.2, radius 82.0, scapula 69.6,
    /// across the acetabula 38.1.
    pub const HARE: Self = Self { tail_down: 1., long_leg: 1., compact_front: 0., scapula: 0.63, humerus: 0.78, radius: 0.75, femur: 1., tibia: 1.13, pelvis: 0.35, coxa: 0.79 };
    /// *Oryctolagus cuniculus*, Japanese White: 93.8, 103.7, 71.9, 64.2, 66.7.
    pub const RABBIT: Self = Self { tail_down: 1., long_leg: 0., compact_front: 0., scapula: 0.71, humerus: 0.77, radius: 0.68, femur: 1., tibia: 1.11, pelvis: 0.41, coxa: 0.94 };
    /// *Pentalagus furnessi*: 93.8, 94.8, 68.1, 59.9, 66.3.
    pub const AMAMI: Self = Self { tail_down: 0., long_leg: 0., compact_front: 1., scapula: 0.71, humerus: 0.73, radius: 0.64, femur: 1., tibia: 1.01, pelvis: 0.37, coxa: 0.96 };
    /// *Ochotona princeps*: femur 26.9 mm, tibia 30.8, humerus 25.5, radius 19.8, scapula 18.5,
    /// hip bone 27.9. Means of 44 to 53 museum specimens, taken from the specimen table that
    /// accompanies Young, Danczak, Russo & Fellmann (2014), J. Anat. 225(4):403–418. The fore
    /// leg is nearly as long as the hind leg. The breadth across the acetabula is not in that
    /// table: it is the rabbit's, which is an extrapolation.
    pub const PIKA: Self = Self { tail_down: 0., long_leg: 0., compact_front: 0., scapula: 0.69, humerus: 0.95, radius: 0.74, femur: 1., tibia: 1.15, pelvis: 0.41, coxa: 1.04 };

    /// This build with a femur of the given length.
    pub fn at(self, femur: f32) -> Self {
        Self {
            long_leg: self.long_leg,
            compact_front: self.compact_front,
            tail_down: self.tail_down,
            scapula: self.scapula * femur,
            humerus: self.humerus * femur,
            radius: self.radius * femur,
            femur: self.femur * femur,
            tibia: self.tibia * femur,
            pelvis: self.pelvis * femur,
            coxa: self.coxa * femur,
        }
    }
}
/// The mane that counts as a full one, in model units.
pub const FULL_MANE: f32 = 0.30;

impl Morphology {
    /// Whether any of the coat is long hair, which is drawn as fleece.
    pub fn long_hair(&self) -> bool { self.trunk_wool > 0. || self.mane > 0. }
    /// How far the mane is a full one, 0 to 1.
    pub fn mane_share(&self) -> f32 { (self.mane / FULL_MANE).min(1.) }

    // Every value is the mean of the entries by weight, so nothing switches as one entry
    // overtakes another. Entries use canonical base-ID order: sums are taken in that order.
    pub fn weighted(bases: &[(Self, u32)]) -> Option<Self> {
        let total: f64 = bases.iter().map(|(_, weight)| f64::from(*weight)).sum();
        if total == 0. {
            return None;
        }
        let mean = |value: fn(&Self) -> f64| -> f64 {
            bases.iter().map(|(base, weight)| value(base) * f64::from(*weight)).sum::<f64>() / total
        };
        // Within a sculpt family, tables blend station by station.
        let mut heads = family::starts();
        for (family, head) in heads.iter_mut().enumerate() {
            let mut share = 0.;
            for (base, weight) in bases {
                let w = *weight as f32 * base.head_weights[family];
                if w > 0. {
                    share += w;
                    *head = head.blend(&base.heads[family], w / share);
                }
            }
        }
        Some(Self {
            heads,
            head_weights: std::array::from_fn(|f| {
                (bases.iter().map(|(base, weight)| base.head_weights[f] as f64 * f64::from(*weight)).sum::<f64>() / total) as f32
            }),
            scale: mean(|m| f64::from(m.scale)) as f32,
            ear_tip_pigment: mean(|m| f64::from(m.ear_tip_pigment)) as f32,
            ear_tip_start: mean(|m| f64::from(m.ear_tip_start)) as f32,
            eye_scale: mean(|m| f64::from(m.eye_scale)) as f32,
            ear_front_contrast: mean(|m| f64::from(m.ear_front_contrast)) as f32,
            ear_flesh: mean(|m| f64::from(m.ear_flesh)) as f32,
            trunk: mean(|m| f64::from(m.trunk)) as f32,
            hindfoot: mean(|m| f64::from(m.hindfoot)) as f32,
            hind_toe_spacing: mean(|m| f64::from(m.hind_toe_spacing)) as f32,
            plantar_brush: mean(|m| f64::from(m.plantar_brush)) as f32,
            sole_tint: mean(|m| f64::from(m.sole_tint)) as f32,
            claw_length_scale: mean(|m| f64::from(m.claw_length_scale)) as f32,
            mitten: mean(|m| f64::from(m.mitten)) as f32,
            ear: mean(|m| f64::from(m.ear)) as f32,
            ear_width: mean(|m| f64::from(m.ear_width)) as f32,
            ear_tip_round: mean(|m| f64::from(m.ear_tip_round)) as f32,
            ear_disc: mean(|m| f64::from(m.ear_disc)) as f32,
            ear_side: mean(|m| f64::from(m.ear_side)) as f32,
            ear_rim: mean(|m| f64::from(m.ear_rim)) as f32,
            ear_roll: mean(|m| f64::from(m.ear_roll)) as f32,
            ear_carriage: mean(|m| f64::from(m.ear_carriage)) as f32,
            ear_fold_ease: {
                // Of the samples whose ears hang, by how far each does: the others have no fold.
                let hanging = mean(|m| f64::from(m.ear_carriage));
                if hanging > 0. { (mean(|m| f64::from(m.ear_carriage) * f64::from(m.ear_fold_ease)) / hanging) as f32 }
                else { mean(|m| f64::from(m.ear_fold_ease)) as f32 }
            },
            iris_value: mean(|m| f64::from(m.iris_value)) as f32,
            iris_gold: mean(|m| f64::from(m.iris_gold)) as f32,
            face_marks: mean(|m| f64::from(m.face_marks)) as f32,
            lash_length: mean(|m| f64::from(m.lash_length)) as f32,
            eye_whole: mean(|m| f64::from(m.eye_whole)) as f32,
            eye_depth: mean(|m| f64::from(m.eye_depth)) as f32,
            eye_forward: mean(|m| f64::from(m.eye_forward)) as f32,
            eye_round: mean(|m| f64::from(m.eye_round)) as f32,
            brow_vibrissae: mean(|m| m.brow_vibrissae as f64).round() as usize,
            whisker_length: mean(|m| f64::from(m.whisker_length)) as f32,
            whisker_dark: mean(|m| f64::from(m.whisker_dark)) as f32,
            trunk_wool: mean(|m| f64::from(m.trunk_wool)) as f32,
            mane: mean(|m| f64::from(m.mane)) as f32,
            velvet: mean(|m| f64::from(m.velvet)) as f32,
            pile_mm: mean(|m| f64::from(m.pile_mm)) as f32,
            dewlap: mean(|m| f64::from(m.dewlap)) as f32,
            cheek_nap: mean(|m| f64::from(m.cheek_nap)) as f32,
            breast_tuft: mean(|m| f64::from(m.breast_tuft)) as f32,
            tip_band: mean(|m| f64::from(m.tip_band)) as f32,
            pale_tips: mean(|m| f64::from(m.pale_tips)) as f32,
            tousle: mean(|m| f64::from(m.tousle)) as f32,
            face_plush_mm: mean(|m| f64::from(m.face_plush_mm)) as f32,
            winter_coat: mean(|m| f64::from(m.winter_coat)) as f32,
            tail: mean(|m| f64::from(m.tail)) as f32,
            lip_detail: mean(|m| f64::from(m.lip_detail)) as f32,
            skull_mm: mean(|m| f64::from(m.skull_mm)) as f32,
            skull_width_mm: mean(|m| f64::from(m.skull_width_mm)) as f32,
            body_depth: mean(|m| f64::from(m.body_depth)) as f32,
            chest_width: mean(|m| f64::from(m.chest_width)) as f32,
            loin_height: mean(|m| f64::from(m.loin_height)) as f32,
            haunch: mean(|m| f64::from(m.haunch)) as f32,
            belly: mean(|m| f64::from(m.belly)) as f32,
            crouch: mean(|m| f64::from(m.crouch)) as f32,
            limbs: Limbs {
                tail_down: mean(|m| f64::from(m.limbs.tail_down)) as f32,
                compact_front: mean(|m| f64::from(m.limbs.compact_front)) as f32,
                long_leg: mean(|m| f64::from(m.limbs.long_leg)) as f32,
                scapula: mean(|m| f64::from(m.limbs.scapula)) as f32,
                humerus: mean(|m| f64::from(m.limbs.humerus)) as f32,
                radius: mean(|m| f64::from(m.limbs.radius)) as f32,
                femur: mean(|m| f64::from(m.limbs.femur)) as f32,
                tibia: mean(|m| f64::from(m.limbs.tibia)) as f32,
                pelvis: mean(|m| f64::from(m.limbs.pelvis)) as f32,
                coxa: mean(|m| f64::from(m.limbs.coxa)) as f32,
            },
        })
    }
}

// The measures the head is built at before the cages take it to a family's head: the place
// of the orbit along the skull, the radius of the muzzle, the half-width of the cheek, the
// breadths of skull and nasals in millimetres, and the height of the eye.
const ORBIT_FRACTION: f32 = 0.43;
const MUZZLE: f32 = 0.25;
const CHEEK_WIDTH: f32 = 0.088;
const SKULL_WIDTH_MM: f32 = 41.8;
const NASAL_WIDTH_MM: f32 = 18.8;
const EYE_HEIGHT: f32 = 0.067;

#[derive(Clone)]
struct Volume {
    center: Vec3,
    radii: Vec3,
    rotation: (f32, f32),
    inv_radii: Vec3,
    /// Vertical rise at the lateral ends of a draped volume.
    rise: f32,
    /// The bone that carries this mass when the skeleton is posed before the skin is made.
    bone: usize,
}
impl Volume {
    // Interval bounds in ellipsoid coordinates. Absolute matrix columns
    // give a box enclosing the transformed tile. For the draped masses
    // the extra displacement is bounded by the entire rise.
    fn bounds(&self, back: Mat4, center: Vec3, extent: Vec3) -> (f32, f32) {
        let p = back.transform_point3(center) - self.center;
        let mut r = back.x_axis.truncate().abs() * extent.x
            + back.y_axis.truncate().abs() * extent.y
            + back.z_axis.truncate().abs() * extent.z;
        r.y += self.rise.abs();
        let (s,c) = self.rotation;
        let q = vec3(c*p.x + s*p.y, -s*p.x + c*p.y, p.z).abs();
        let d = vec3(c.abs()*r.x + s.abs()*r.y, s.abs()*r.x + c.abs()*r.y, r.z);
        let radius = self.radii.min_element();
        let low = ((q-d).max(Vec3::ZERO)*self.inv_radii).length();
        let high = ((q+d)*self.inv_radii).length();
        ((low-1.)*radius - 0.0001, (high-1.)*radius + 0.0001)
    }

    fn distance(&self, p: Vec3) -> f32 {
        let mut d = p - self.center;
        if self.rise > 0. {
            let lateral = (d.z * self.inv_radii.z).clamp(-1., 1.);
            d.y -= self.rise * lateral * lateral;
        }
        let (s, c) = self.rotation;
        let q = vec3(c * d.x + s * d.y, -s * d.x + c * d.y, d.z) * self.inv_radii;
        (q.length() - 1.) * self.radii.min_element()
    }
}
fn blend(a: f32, b: f32, k: f32) -> f32 {
    let h = (1. - (a - b).abs() / k).max(0.);
    a.min(b) - h * h * k * 0.25
}
pub(crate) fn vertex(p: Vec3, n: Vec3, c: Vec3) -> Vertex {
    Vertex {
        p: p.to_array(),
        n: n.to_array(),
        c: c.to_array(),
        bind: [0.; 3],
        groom: [0.; 3],
        tip: 0.,
        twitch: [0.; 3],
        eye_uv_side: [0.; 3],
        chart: p.to_array(),
        chart_n: n.to_array(),
        extra_skin: [0.; 4],
    }
}
fn patch(out: &mut Vec<Vertex>, rows: usize, cols: usize, f: impl Fn(f32, f32) -> (Vec3, Vec3)) {
    patch_with_section(out, rows, cols, f, |_, _, _| {});
}
fn patch_with_section(
    out: &mut Vec<Vertex>, rows: usize, cols: usize,
    f: impl Fn(f32, f32) -> (Vec3, Vec3), annotate: impl Fn(&mut Vertex, f32, f32),
) {
    let sample = |i: usize, j: usize| {
        let u = i as f32 / rows as f32;
        let v = j as f32 / cols as f32;
        let (p, col) = f(u, v);
        let du = f((u + 0.001).min(1.), v).0 - f((u - 0.001).max(0.), v).0;
        let u_dv = u.clamp(0.002, 0.998);
        let dv = f(u_dv, v + 0.001).0 - f(u_dv, v - 0.001).0;
        let mut point = vertex(p, du.cross(dv).normalize_or_zero(), col);
        annotate(&mut point, u, v);
        point
    };
    let grid: Vec<_> = (0..=rows)
        .flat_map(|i| (0..=cols).map(move |j| sample(i, j)))
        .collect();
    for i in 0..rows {
        for j in 0..cols {
            let a = i * (cols + 1) + j;
            let b = a + cols + 1;
            out.extend([
                grid[a],
                grid[b],
                grid[b + 1],
                grid[a],
                grid[b + 1],
                grid[a + 1],
            ])
        }
    }
}
/// The ear is built standing on the caudodorsal cranium, its base anchored at this point.
const EAR_ROOT: Vec3 = vec3(0.685, 1.375, 0.156);
/// Fraction of the parametric section buried inside the scalp along the ear axis.
const EAR_EMBED: f32 = 0.10;
/// An ear on the side of the head (`Morphology::ear_side` 1) turns down and outward into the
/// temple directly behind the eye and lowers its broad shell so the dorsal rim nears the crown.
const EAR_SIDE_TWIST: f32 = 0.27;
const EAR_SIDE_TILT: f32 = 0.29;
const EAR_SIDE_PITCH: f32 = 0.20;
const EAR_SIDE_YAW: f32 = 0.24;
const EAR_SIDE_SHIFT: Vec3 = vec3(-0.012, -0.076, 0.055);
fn ear_span(m: &Morphology) -> f32 {
    m.ear + 0.11
}
fn ear_center(m: &Morphology, u: f32, side: f32) -> Vec3 {
    let mountain = m.ear_roll.clamp(0., 1.);
    let disc = m.ear_disc.clamp(0., 1.);
    let side_ear = m.ear_side.clamp(0., 1.);
    let span = ear_span(m);
    let along = u - EAR_EMBED;
    let tilt_back = (0.13 + 0.05 * mountain) * (1. - 0.45 * disc);
    // Short upright ears have less length over which to clear one another
    // when turned inward. Open their axes a little farther about the joint.
    let upright = (1. - disc) * (1. - m.ear_carriage.clamp(0., 1.));
    let splay = (0.056 + 0.050 * ((m.ear - 0.28) / 0.20).clamp(0., 1.) + 0.075 * mountain)
        * (1. - 0.55 * disc) + 0.5 * (0.30 - m.ear).max(0.) * upright;
    let spread = (u / (0.28 + 0.38 * m.ear_carriage.clamp(0., 1.))).clamp(0., 1.);
    let spread = spread * spread * (3. - 2. * spread);
    // Let the free blade clear the temple as its leading edge widens.
    // Displacement stays linear in width for the exported width keys.
    let flare = vec3(-0.12, 0., side * 0.55)
        * (side_ear * m.ear_width * spread);
    vec3(
        EAR_ROOT.x - tilt_back * (span / 0.48) * along,
        EAR_ROOT.y + span * along,
        side * (EAR_ROOT.z + splay * (span / 0.48) * along),
    ) + flare + {
        // Extend the lower cup into the temple. Keep the tip fixed and
        // use the same centre line for the ear joint and both surfaces.
        let t = (1. - u / 0.5).max(0.);
        let inset = side_ear.min(disc);
        vec3(0., -0.064, -side * 0.17 * m.ear_width) * (inset * t * t)
    }
}
pub(crate) fn ear_bone(m: &Morphology, side: f32) -> (Vec3, Vec3) {
    let mut pts = [
        Vertex {
            p: ear_seat(m, ear_center(m, EAR_EMBED, side), side).to_array(),
            n: [0., 1., 0.],
            ..bytemuck::Zeroable::zeroed()
        },
        Vertex {
            p: ear_seat(m, ear_center(m, 1.0, side), side).to_array(),
            n: [0., 1., 0.],
            ..bytemuck::Zeroable::zeroed()
        },
    ];
    cranial_transform(&mut pts, m);
    (Vec3::from_array(pts[0].p), Vec3::from_array(pts[1].p))
}
fn ear_side_turn(s: f32, side: f32) -> glam::Quat {
    glam::Quat::from_rotation_y(-side * s * EAR_SIDE_YAW)
        * glam::Quat::from_rotation_z(s * EAR_SIDE_PITCH)
        * glam::Quat::from_rotation_x(side * s * EAR_SIDE_TILT)
        * glam::Quat::from_rotation_y(side * s * EAR_SIDE_TWIST)
}
/// Where a point of the ear built on the crown is once the ear is seated as the species asks.
pub(crate) fn ear_seat(m: &Morphology, p: Vec3, side: f32) -> Vec3 {
    let s = m.ear_side.clamp(0., 1.);
    if s <= 0. { return p; }
    let root = EAR_ROOT * vec3(1., 1., side);
    root + s * EAR_SIDE_SHIFT * vec3(1., 1., side) + ear_side_turn(s, side) * (p - root)
}
/// How far `ear_seat` moves the root of the ear, and where it turns a direction `along` the ear.
pub(crate) fn ear_seat_bone(m: &Morphology, along: Vec3, side: f32) -> (Vec3, Vec3) {
    let s = m.ear_side.clamp(0., 1.);
    if s <= 0. { return (Vec3::ZERO, along); }
    (s * EAR_SIDE_SHIFT * vec3(1., 1., side), ear_side_turn(s, side) * along)
}
/// The point of the ear built on the crown that `ear_seat` takes to `p`.
pub(crate) fn ear_unseat(m: &Morphology, p: Vec3, side: f32) -> Vec3 {
    let s = m.ear_side.clamp(0., 1.);
    if s <= 0. { return p; }
    let root = EAR_ROOT * vec3(1., 1., side);
    root + ear_side_turn(s, side).inverse() * (p - root - s * EAR_SIDE_SHIFT * vec3(1., 1., side))
}
// The preview samples exactly the same lamina before applying the head cage
// and the hanging fold. Colour is not needed for these section landmarks.
fn ear_sample(m: &Morphology, side: f32, cartilage: bool, u: f32, v: f32, paint: bool) -> (Vec3, Vec3) {
    let mountain = m.ear_roll;
    // The two outlines of the tip, mixed. At 0 and at 1 the mix is exactly one of them.
    let round = m.ear_tip_round.clamp(0., 1.);
    let tipped = |tapered: f32, rounded: f32| tapered * (1. - round) + rounded * round;
    let a = v * TAU;
    let carriage = m.ear_carriage.clamp(0., 1.);
    let disc = m.ear_disc.clamp(0., 1.);
    let upright = (1. - carriage) * (1. - disc);
    let upright_open = (1. - mountain).clamp(0., 1.) * upright;
    // Standing upright ears roll into a cylindrical conchal base like a hare; hanging and disc ears do not.
    let tube = mountain.clamp(0., 1.).max(0.72 * upright);
    // Diagonal forward-outward orientation on upright rabbit ears; more lateral in alert hares.
    let turn = mountain * (-0.28 + 0.26 * u) + upright_open * (0.06 + 0.08 * u);
    let (sin_turn, cos_turn) = turn.sin_cos();
    let forward = 0.62 * cos_turn + 0.785 * sin_turn;
    let outward = 0.785 * cos_turn - 0.62 * sin_turn;
    let opening = vec3(forward, 0., side * outward);
    let across = vec3(-outward, 0., side * forward);
    let lateral = a.cos();
    let face = a.sin();
    let arch = (PI * u).sin().max(0.);
    // Parallel-sided boat outline on standing ears (no distal ballooning), closing in a rounded cap;
    // hanging ears taper narrowly through the fold and widen below it into a soft paddle.
    let spread = (u / (0.28 + 0.38 * carriage)).clamp(0., 1.);
    let spread = spread * spread * (3. - 2. * spread);
    let ring_ease = (u / 0.30).clamp(0., 1.);
    let ring_ease = ring_ease * ring_ease * (3. - 2. * ring_ease);
    let tapered_stand = (0.52 + 0.52 * arch + 0.16 * u)
        * (1. - ((u - 0.48) / 0.52).max(0.).powi(2)).max(0.).powf(0.32)
        * (0.76 + 0.24 * ring_ease);
    let rabbit_round = (0.58 + 0.44 * arch)
        * (1. - ((u - 0.46) / 0.54).max(0.).powi(2)).max(0.).powf(0.34)
        * (0.76 + 0.24 * ring_ease);
    let standing_blade = tipped(tapered_stand, rabbit_round) * (0.86 + 0.14 * mountain);
    let lop_spread = (u / 0.52).clamp(0., 1.);
    let lop_spread = lop_spread * lop_spread * (3. - 2. * lop_spread);
    let lop_bowl = arch.powf(0.36) * (0.92 + 0.22 * u);
    let hanging_blade = 0.54 * (1. - u) * (1. - 0.5 * lop_spread) + lop_bowl * (0.52 + 0.48 * lop_spread);
    let non_disc = hanging_blade * carriage + standing_blade * (1. - carriage);
    // Circular 270-degree C-cup (`Morphology::ear_disc`): rounds inward at the ventral earlobe as well as the dorsal dome.
    let plate = if u < 0.50 {
        let du = ((0.50 - u) / 0.56).clamp(0., 1.);
        (1. - du * du).max(0.).sqrt()
    } else {
        let du = ((u - 0.50) / 0.50).clamp(0., 1.);
        (1. - du * du).max(0.).sqrt()
    };
    // The open fold of a hanging ear spans more of the temple than
    // a rolled base. Allow less width there, also on intermediate cups.
    // Fade to the full profile at the pivot, keeping width keys linear.
    let base = (1. - u / EAR_EMBED).max(0.);
    let fold = (0.18 + 0.20 * carriage) * (1. - disc);
    let taper = 1. - fold.max(1.6 * disc * (1. - disc)) * base * base;
    // A wide blade still needs a narrow throat to swivel beside its
    // neighbour. Ease from the insertion to the full width of the fan.
    let neck = upright * spread * (1. - u);
    let breadth = m.ear_width + (0.060 - m.ear_width) * neck;
    let width = breadth * (non_disc * (1. - disc) + plate * disc) * taper;
    let basal = (-((u - 0.14) / 0.16).powi(2)).exp();
    let open_arc = 2.12 - (0.78 - 0.23 * carriage) * u + 0.18 * basal;
    // Curl the basal lips into a cylindrical conchal tube around the rotation axis.
    let rolled_arc = 2.86 - 1.38 * u;
    let standing_arc = open_arc + tube * (rolled_arc - open_arc);
    let arc = standing_arc * (1. - disc) + 2.08 * disc;
    // Keep the margin curved across the blade without bowing its back along its length.
    let flat = (1. - 0.24 * carriage * { let t = ((u - 0.10) / 0.25).clamp(0., 1.); t * t * (3. - 2. * t) })
        * (1. - 0.50 * disc);
    let skew = (0.18 - tube * 0.13 - 0.06 * carriage) * (1. - disc);
    // Bring the lips together above the insertion before the blade
    // opens. Leave the buried ring and the distal rim unchanged.
    let throat = ((u - 0.04) / 0.10).clamp(0., 1.);
    let release = ((u - 0.18) / 0.25).clamp(0., 1.);
    let roll = upright * throat * throat * (3. - 2. * throat)
        * (1. - release * release * (3. - 2. * release));
    let theta = (lateral * arc + skew * lateral * lateral) * flat;
    let theta = theta + roll * (lateral * 2.99 - theta);
    let center = ear_center(m, u, side);
    let thickness = if cartilage { 0.003 } else { 0.009 + 0.0055 * carriage + 0.0065 * disc };
    let cup = ((0.32 + 0.34 * spread + 0.30 * basal * spread) * (1. - carriage)
        + (0.38 - 0.08 * lop_spread) * carriage) * (1. - 0.38 * disc);
    let depth = width * (cup + tube * (0.88 - cup)) * (1. - theta.cos());
    // Offset the two surfaces along the local section normal at the rim for rounded bullnose margins.
    let section_normal = opening * theta.cos() - across * (0.91 * theta.sin());
    let bullnose = tube.max(0.88 * carriage).max(0.82 * disc);
    let taper = 1. - (1. - 0.68 * carriage - 0.60 * disc) * u;
    let rim_swell = 1. + tube * (0.85 + 0.85 * lateral.abs()) + 0.45 * carriage * lateral.abs() + 0.35 * disc * lateral.abs();
    let offset = opening.lerp(section_normal.normalize(), bullnose)
        * thickness * face * taper * rim_swell;
    // Center the rolled conchal cylinder on `ear_center` from the root outward so axial swivel turns cleanly.
    let seat = tube * width * (0.28 + 0.22 * spread) * (1. - rolled_arc.cos());
    // Keep the outer lips in place as the centre of the cup rises.
    // The offset scales with width so the export keys remain linear.
    let floor = upright * tube * spread * seat * 0.38 * (1. + theta.cos());
    let p = ear_seat(m, center + across * width * theta.sin() + opening * (depth - seat + floor) + offset, side);
    if !paint { return (p, Vec3::ZERO); }
    let inner = face.max(0.);
    let col = if cartilage {
        vec3(0.68, 0.83, 0.74)
    } else {
        let smooth = |t: f32| { let t = t.clamp(0., 1.); t * t * (3. - 2. * t) };
        let base_clear = smooth((u - 0.10 - 0.06 * mountain) / 0.18);
        let tip_clear = 1. - smooth((u - 0.80) / 0.16);
        let rim_clear = 1. - smooth((lateral.abs() - (0.80 - 0.06 * disc)) / 0.16);
        let concha = smooth((face - 0.06) / 0.42) * base_clear * tip_clear * rim_clear;
        // Soft subdermal auricular vascular warmth in the thin inner scapha, blurred and low-contrast.
        let mid_axis = lateral - 0.045 * (4.6 * u).sin();
        let central = (-(mid_axis / 0.12).powi(2)).exp()
            * smooth((u - 0.16) / 0.18) * (1. - smooth((u - 0.78) / 0.15));
        let arc1 = (-(((u - 0.34 - 0.11 * lateral.abs()) / 0.075).powi(2))).exp();
        let arc2 = (-(((u - 0.52 - 0.12 * lateral.abs()) / 0.075).powi(2))).exp();
        let arc3 = (-(((u - 0.68 - 0.10 * lateral.abs()) / 0.070).powi(2))).exp();
        let branch_span = smooth((lateral.abs() - 0.05) / 0.18) * (1. - smooth((lateral.abs() - 0.68) / 0.14));
        let arcade = (-(((lateral.abs() - 0.58) / 0.10).powi(2))).exp()
            * smooth((u - 0.24) / 0.18) * (1. - smooth((u - 0.78) / 0.14));
        let vessels = concha * (0.50 * central + 0.32 * branch_span * (arc1 + 0.85 * arc2 + 0.65 * arc3).min(1.15) + 0.28 * arcade).clamp(0., 1.);
        let marking = u - m.ear_tip_start + 0.05 * lateral
            + 0.022 * (17. * lateral + 3. * u).sin();
        // Pale transverse band beneath the black apex (L. arcticus).
        // Its width and the pigment strengths are artistic parameters.
        let pale_band = (-((marking + 0.025) / 0.043).powi(2)).exp();
        let anterior = m.ear_front_contrast * inner * (u * 3.).min(1.);
        let anterior_dark = Vec3::splat(0.24).lerp(vec3(0.56, 0.55, 0.56), disc);
        vec3(0.87, 0.85, 0.82)
            .lerp(
                vec3(0.73, 0.64, 0.61).lerp(vec3(0.42, 0.38, 0.34), mountain),
                concha * (0.44 + mountain * (inner * inner * 0.85 - 0.44)).clamp(0., 1.),
            )
            .lerp(vec3(0.86, 0.66, 0.64), (m.ear_flesh * concha * 0.88).clamp(0., 1.))
            .lerp(vec3(0.83, 0.50, 0.51), (m.ear_flesh * vessels * 0.32).clamp(0., 0.30))
            .lerp(anterior_dark, anterior * (1. - pale_band))
            .lerp(Vec3::splat(0.93), anterior * pale_band)
            .lerp(
                Vec3::splat(0.22),
                m.ear_tip_pigment
                    * (marking * 7.8)
                        .clamp(0., 1.),
            )
    };
    (p, col)
}

pub(crate) fn ear_sections(m: &Morphology) -> [(Vec3, f32); 45] {
    let mut points = Vec::with_capacity(45 * 8);
    for i in 0..=44 {
        for j in 0..8 {
            let p = ear_sample(m, 1., false, i as f32 / 44., j as f32 / 8., false).0;
            points.push(vertex(p, Vec3::Y, Vec3::ZERO));
        }
    }
    cranial_transform(&mut points, m);
    std::array::from_fn(|i| {
        let ring = &points[i*8..i*8+8];
        let center = ring.iter().map(|v| Vec3::from_array(v.p)).sum::<Vec3>() / 8.;
        let radius = ring.iter().map(|v| Vec3::from_array(v.p).distance_squared(center)).sum::<f32>().sqrt();
        (center, radius)
    })
}

// Transverse sections sweep a thin curled lamina. At the meatus the walls
// approach one another; more distally they open into an asymmetric scoop.
pub fn pinna(out: &mut Vec<Vertex>, m: &Morphology, side: f32, cartilage: bool) {
    let begin = out.len();
    let mountain = m.ear_roll;
    patch_with_section(out, 44, 64, |u, v| {
        ear_sample(m, side, cartilage, u, v, true)
    }, |v, u, circumference| {
        // Use the section coordinate even when the cup is recessed.
        let control = if side < 0. { 4. } else { 5. };
        // The diagnostic cartilage needs the same longitudinal bend coordinate.
        v.eye_uv_side[1] = u;
        let influence = ((u - 0.04) / 0.14).clamp(0., 1.);
        v.bind = [3., control, influence * influence * (3. - 2. * influence)];
        let upright_open = (1. - mountain).clamp(0., 1.)
            * (1. - m.ear_carriage.clamp(0., 1.))
            * (1. - m.ear_disc.clamp(0., 1.));
        if !cartilage && m.ear_rim > 0. && mountain == 0. {
            let smooth = |t: f32| { let t = t.clamp(0., 1.); t * t * (3. - 2. * t) };
            let disc = m.ear_disc.clamp(0., 1.);
            let angle = circumference * TAU;
            let lateral = angle.cos();
            let inner = angle.sin().max(0.);
            let cap = ((u - 0.50) / 0.50).max(0.);
            let low_cap = (disc * (0.46 - u) / 0.38).max(0.);
            let radial = (lateral * lateral * (1. - cap * cap - low_cap * low_cap).max(0.15) + cap * cap + low_cap * low_cap).sqrt();
            let inside = (1. - radial).max(0.);
            let near = 1. - (inside / 0.12).clamp(0., 1.);
            let free_from = 0.15 + 0.16 * (-lateral).max(0.);
            let free = smooth((u - free_from) / 0.20);
            let rim_weight = near * near * (3. - 2. * near) * free;
            // The hollow lies toward the attachment. Its grey surround
            // fades before the darker distal cap and the thin pale rim.
            let lining = disc * smooth(inner / 0.48);
            let across = lateral * (1. - cap * cap).max(0.).sqrt();
            let radius = ((across + 0.13).powi(2) + ((u - 0.37) / 0.57).powi(2)).sqrt();
            let recess = lining * (1. - smooth((radius - 0.18) / 0.42));
            v.c = (Vec3::from_array(v.c) * (1. - 0.54 * recess)).to_array();
            let grey = smooth((radius - 0.16) / 0.52) * (1. - smooth((radius - 0.61) / 0.58));
            let wash = 0.44 * lining * grey * smooth((u - 0.12) / 0.26);
            v.eye_uv_side = [m.ear_rim * (rim_weight + wash * (1. - rim_weight)), u, -1.25];

            // The basal hairs run up the blade, fanning back from the
            // anterior attachment. Keep their length independent of pigment.
            let fan = lining * smooth((u - 0.10) / 0.13)
                * (1. - smooth((u - 0.29) / 0.20))
                * (1. - smooth((lateral + 0.38) / 0.65));
            // Vary neighbouring roots together, in blade coordinates so the
            // locks follow the rig and are stable across changes of ear width.
            let lock = (16. * lateral + 9. * u + (7. * lateral - 12. * u).sin()).sin();
            let sweep = fan * (0.32 + lateral * 0.22 + 0.19 * lock);
            let comb = vec3(-0.16 - sweep, 1., side * (0.15 + 0.79 * sweep));
            let length = 0.0052 * (1. - 0.20 * u) + 0.0055 * (1. - smooth((u - 0.08) / 0.24))
                + (0.027 + 0.009 * lock) * fan;
            v.groom = ear_seat_bone(m, comb.normalize() * length, side).1.to_array();
        } else if !cartilage {
            let angle = circumference * TAU;
            let lip = angle.cos();
            let inside = angle.sin().max(0.);
            // Smooth upward/margin-aligned comb for both rolled and unrolled pinnae.
            v.eye_uv_side = [circumference, u, -1.5];
            let turn = 0.67 + mountain * (-0.28 + 0.26 * u) + upright_open * (0.06 + 0.08 * u);
            let across = vec3(-turn.cos(), 0., side * turn.sin());
            v.groom = (vec3(-0.14, 1., side * (0.12 + 0.07 * mountain))
                - across * lip * (0.22 + 0.28 * mountain + (0.45 + 0.90 * mountain) * inside)).to_array();
        }
    });
    for v in &mut out[begin..] {
        // CCW parametrization is mirrored on the contralateral ear.
        if side > 0. {
            for n in &mut v.n {
                *n = -*n;
            }
        }
    }
}
// Rest-space displacement at peak sniff. Whiskers inherit this at the follicle.
fn oral_recess(p: Vec3) -> f32 {
    let lip_height = 1.054 - 0.017 * (1. - (-(p.z / 0.046).powi(2)).exp());
    (vec3((1.39 - p.x).max(0.) / 0.085, (p.y - lip_height) / 0.0085,
        p.z / 0.099).length() - 1.) * 0.0085
}

pub(crate) fn nostril_height(z: f32) -> f32 {
    let t = (z.abs() / 0.089).min(1.);
    1.098 + 0.040 * t * (2. - t)
}

/// `detail`: share of the detailed face (`family::Family::detail`).
fn muzzle_excursion(p: Vec3, detail: f32) -> Vec3 {
    let front = ((p.x - 1.05) / 0.32).clamp(0., 1.);
    let envelope = front * front * (3. - 2. * front) * (-((p.y - 1.09) / 0.13).powi(4)).exp();
    let opening = nostril_height(p.z);
    let ala = (-((p.y - opening) / 0.027).powi(2)).exp();
    let nasal_scale = 1. - 0.52 * detail;
    vec3(
        0.010 + 0.010 * ala,
        0.015 + 0.028 * ala,
        (p.z * 25.).tanh() * (0.012 + 0.016 * ala),
    ) * nasal_scale * envelope * (1. - detail + detail * ((p.x - 1.20) / 0.15).clamp(0., 1.) * (-(p.z / 0.13).powi(4)).exp())
}
fn vibrissa(out: &mut Vec<Vertex>, root: Vec3, direction: Vec3, bend: Vec3, base_radius: f32, dark: f32) {
    patch(out, 20, 8, |u, v| {
        let axis = root + direction * u + bend * u * u;
        let tangent = (direction + 2. * bend * u).normalize();
        let across = tangent.cross(Vec3::Y).normalize();
        let up = tangent.cross(across);
        let a = v * TAU;
        let radius = base_radius * (1. - u).powf(0.78);
        (
            axis + radius * (across * a.cos() + up * a.sin()),
            vec3(0.58, 0.52, 0.46).lerp(vec3(0.83, 0.81, 0.75), u.sqrt()).lerp(vec3(0.10, 0.09, 0.08), dark * (1. - 0.5 * u * u)),
        )
    });
}

/// Coarse lattice spacing of the implicit skin in model coordinates.
pub(crate) const SKIN_STEP: f32 = 0.021;

pub fn generate(m: &Morphology, rig: &crate::skeleton::Skeleton) -> (Vec<Vertex>, usize) {
    let (mesh, skin_end, _) = generate_with_skin_range(m, rig);
    (mesh, skin_end)
}

pub(crate) fn generate_with_skin_range(m: &Morphology, rig: &crate::skeleton::Skeleton) -> (Vec<Vertex>, usize, usize) {
    let (mesh, skin_end, pinna_start, _) = generate_posed(m, rig, None, false);
    (mesh, skin_end, pinna_start)
}

/// The rabbit as it crouches, or with `pose` the skin made around a posed skeleton.
///
/// `pose` holds where each bone of `rig` has gone. Every mass of the body then moves with its
/// bone before the masses are joined into one skin, so limbs that lie against the trunk in the
/// crouch come out with a surface of their own. The head bone may only be shifted, not turned:
/// the face is sculpted in its own coordinates.
///
/// The vertices are still returned where they sit on the crouching rabbit, because everything
/// after the skin (eyes, coat regions, weights) is defined there. The last value names, for
/// every skin vertex, the bone whose `pose` matrix takes it to its place on the posed rabbit.
pub(crate) fn generate_posed(m: &Morphology, rig: &crate::skeleton::Skeleton, pose: Option<&[Mat4]>, standing: bool) -> (Vec<Vertex>, usize, usize, Vec<u8>) {
    generate_surface(m, rig, pose, standing, None, None)
}

fn volume_writer<'a>(volumes: &'a mut Vec<Volume>, bone: &'a std::cell::Cell<usize>,
    rise: &'a std::cell::Cell<f32>) -> impl FnMut(f32,f32,f32,f32,f32,f32,f32) + 'a {
    move |x, y, z, a, b, c, angle| {
        volumes.push(Volume {
            center: vec3(x, y, z),
            radii: vec3(a, b, c),
            rotation: f32::sin_cos(angle),
            inv_radii: Vec3::ONE / vec3(a, b, c),
            bone: bone.get(),
            rise: rise.get(),
        })
    }
}

fn trunk_volumes(m: &Morphology, rig: &crate::skeleton::Skeleton, pose: Option<&[Mat4]>, standing: bool)
    -> (Vec<Volume>, Vec3, f32, f32) {
    let mut volumes = Vec::new();
    let bone = std::cell::Cell::new(0);
    let rise = std::cell::Cell::new(0.);
    let mut add = volume_writer(&mut volumes, &bone, &rise);
    // The trunk hangs from the line of the back: each mass keeps its top
    // and is as deep and as wide as the body under the coat. The loin is
    // the widest part; the rib cage is narrower and shallower.
    let pelvis_dir = (rig.ilium - rig.ischium).normalize_or_zero();
    let inlet = if m.chest_width <= 0.26 {
        (0.144 + (m.chest_width - 0.23) * 1.2).clamp(0.126, 0.180)
    } else {
        (0.180 + (m.chest_width - 0.26) * 2.7).min(m.chest_width * 0.90)
    };
    let compact = if standing { 0. } else { m.limbs.compact_front };
    // Recover the fold from the actual pelvis, including pose overrides.
    let fold = pose.filter(|_| !standing).map_or(0., |to| {
        let hip = rig.bones[0].base;
        ((hip.y - to[0].transform_point3(hip).y) / (hip.y - crate::skeleton::CROUCHED_HIP_Y).max(0.01)).clamp(0., 1.)
    });
    let breast = compact + (1. - compact) * fold;
    let chest = m.body_depth * 0.72;
    if standing || pose.is_none() {
        let loin = m.body_depth * 0.85;
        let front = 0.24;
        let rear = rig.ischium.x + 0.02;
        add(
            0.5 * (front + rear),
            m.loin_height - loin,
            0.,
            0.5 * (front - rear) + 0.03,
            loin,
            m.chest_width * 0.89,
            -0.07,
        );
        let rump_top = vec3(rear + 0.16, m.loin_height - 0.075, 0.);
        let rump_bot = vec3(rig.ischium.x + 0.04, (rig.ischium.y + 0.05).max(0.28), 0.);
        let rump_d = rump_top - rump_bot;
        let rump_mid = 0.5 * (rump_top + rump_bot);
        let bridge_a = rig.bones[0].base.lerp(rig.ischium, 0.15) + vec3(0.03, 0.08, 0.);
        let bridge_b = rig.bones[0].tip + vec3(0.14, 0., 0.);
        let bridge_d = bridge_b - bridge_a;
        let bridge_mid = 0.5 * (bridge_a + bridge_b);
        add(
            bridge_mid.x,
            bridge_mid.y,
            0.,
            0.5 * bridge_d.length(),
            m.body_depth * 0.64,
            m.chest_width * 0.94,
            bridge_d.y.atan2(bridge_d.x),
        );
        add(
            rump_mid.x,
            rump_mid.y,
            0.,
            0.5 * rump_d.length(),
            (m.body_depth * 0.46).clamp(0.14, 0.175),
            (0.5 * m.limbs.pelvis + 0.055).max(m.chest_width * 0.85),
            rump_d.y.atan2(rump_d.x),
        );
        bone.set(1);
        add(
            0.38,
            m.loin_height - 0.094 - chest,
            0.,
            0.52,
            chest,
            inlet,
            0.38,
        );
        add(
            0.16,
            m.loin_height - 0.105 - chest,
            0.,
            0.34,
            chest * 0.95,
            m.chest_width * 0.96,
            0.10,
        );
        add(0.12, m.loin_height - 0.30, 0., 0.34, 0.28, m.chest_width * 0.95, 0.08);
        add(0.02, 0.76, 0., 0.24, m.body_depth * 0.70, m.chest_width * 0.96, 0.20);
    } else {
        // Sitting/crouching lagomorph trunk: arched thoracolumbar back peaking near mid-lumbar,
        // sloping steeply over the tilted sacrum/pelvis into a compact round rump, with a full
        // thoracic brisket tapering softly rearward behind the ribcage toward the stifle/groin.
        let loin = m.body_depth * 0.82;
        let front_l = 0.27;
        let rear_l = (rig.ilium.x + 0.07).min(-0.22);
        add(
            0.5 * (front_l + rear_l),
            m.loin_height - 0.036 - loin,
            0.,
            0.5 * (front_l - rear_l) + 0.04,
            loin,
            m.chest_width * 0.90,
            -0.16,
        );
        let croup_a = vec3(-0.08 * m.trunk, m.loin_height - 0.165, 0.);
        let croup_b = vec3(rig.ischium.x - 0.02, (rig.ischium.y + 0.14).max(0.39), 0.);
        let croup_d = croup_b - croup_a;
        let croup_mid = 0.5 * (croup_a + croup_b);
        add(
            croup_mid.x,
            croup_mid.y,
            0.,
            0.5 * croup_d.length() + 0.06,
            (m.body_depth * 0.56).clamp(0.155, 0.215),
            (0.5 * m.limbs.pelvis + 0.052).max(m.chest_width * 0.86),
            croup_d.y.atan2(croup_d.x),
        );
        // Gluteal muscle and the soft tissue over it round the sitting haunch. Placed where the
        // pelvis has settled, then carried back, so the bones and their motion stay as they are.
        if let Some(to) = pose.filter(|_| m.haunch > 0.) {
            let (h, femur) = (m.haunch.min(1.), m.limbs.femur);
            let across = to[0].transform_vector3(Vec3::X);
            let hip = to[0].transform_point3(rig.bones[0].base);
            let full = hip + femur * vec3(0.46, 0.57, 0.);
            let centre = to[0].transform_point3(croup_mid).lerp(full, h);
            let at = to[0].inverse().transform_point3(centre);
            let size = femur * (0.35 + 0.65 * h);
            let turned = across.y.atan2(across.x);
            add(at.x, at.y, 0., 0.91 * size, 0.76 * size, m.chest_width * 0.92 * (0.35 + 0.65 * h), 0.42 - turned);
            // The loose skin of the flank hangs from the loin to the fold of the knee.
            let belly = to[0].inverse().transform_point3(hip + femur * vec3(0.48, 0.03, 0.));
            add(belly.x, belly.y, 0., 0.60 * size, 0.38 * size, m.chest_width * 0.86 * (0.35 + 0.65 * h), -turned);
        }
        let sh_drop0 = (0.87 - rig.bones[1].tip.y).max(0.);
        let bridge_a = rig.bones[0].base.lerp(rig.ischium, 0.15) + vec3(0.03, 0.08, 0.);
        let bridge_b = rig.bones[0].tip + vec3(0.14, 0.01 - 0.35 * sh_drop0, 0.);
        let bridge_d = bridge_b - bridge_a;
        let bridge_mid = 0.5 * (bridge_a + bridge_b);
        add(
            bridge_mid.x,
            bridge_mid.y,
            0.,
            0.5 * bridge_d.length(),
            m.body_depth * 0.74 + 0.22 * sh_drop0,
            m.chest_width * 0.88,
            bridge_d.y.atan2(bridge_d.x),
        );
        bone.set(1);
        if let Some(to) = pose.filter(|_| m.belly > 0.) {
            // Placed between the settled knee and elbow, then carried back with the waist.
            let b = m.belly.min(1.);
            let across = to[1].transform_vector3(Vec3::X);
            let settled = |i: usize| to[i].transform_point3(rig.bones[i].tip);
            let (knee, elbow) = (settled(12), settled(15));
            let depth = 0.12 + 0.09 * b;
            let at = to[1].inverse().transform_point3(vec3(0.5 * (knee.x + elbow.x) - 0.045, 0.13 + 0.09 * (1. - b) + depth, 0.));
            add(at.x, at.y, 0., 0.5 * (elbow.x - knee.x) + 0.14, depth, m.chest_width * (0.55 + 0.23 * b), -across.y.atan2(across.x));
        }
        let (sh_x, sh_y) = (rig.bones[1].tip.x, rig.bones[1].tip.y);
        let sh_drop = (0.87 - sh_y).max(0.);
        let elbow_y = rig.bones[9].tip.y;
        let sternal_y = (elbow_y - 0.035).clamp(0.375, 0.495);
        add(
            sh_x - 0.20,
            m.loin_height - 0.068 - chest * 0.94 - 0.85 * sh_drop,
            0.,
            0.28,
            chest * 0.94,
            inlet.max(0.58 * m.chest_width),
            0.26,
        );
        let stern_a = vec3(sh_x - 0.01, sh_y - 0.07 - 0.035 * breast, 0.);
        let stern_b = vec3(sh_x - 0.31, sternal_y + 0.125, 0.);
        let stern_d = stern_a - stern_b;
        let stern_mid = 0.5 * (stern_a + stern_b);
        add(
            stern_mid.x,
            stern_mid.y,
            0.,
            0.5 * stern_d.length() + 0.045 + 0.025 * breast,
            (chest * 0.52).max(0.125) + 0.018 * breast,
            (0.56 * m.chest_width).max(inlet * 0.96) + 0.037 * breast,
            stern_d.y.atan2(stern_d.x),
        );
        add(
            0.16,
            m.loin_height - 0.056 - chest * 0.95 - 0.50 * sh_drop,
            0.,
            0.34,
            chest * 0.95,
            m.chest_width * 0.92,
            0.06,
        );
        add(
            0.11,
            m.loin_height - 0.28 - 0.42 * sh_drop,
            0.,
            0.34,
            (m.body_depth * 0.80).max(0.255),
            m.chest_width * 0.92,
            0.09,
        );
        let keel_b = (0.24 - 0.35 * sh_drop).clamp(0.145, 0.22);
        add(
            0.13,
            sternal_y + keel_b,
            0.,
            0.34,
            keel_b,
            m.chest_width * 0.78,
            -0.02,
        );
    }
    bone.set(2);
    if pose.is_some() && !standing {
        let sh_drop = (0.87 - rig.bones[1].tip.y).max(0.);
        // The neck folds into the shoulder girdle in a low stance.
        // An open neck already stands ahead of the sternum. Keep its
        // lower end inside the chest as the shoulder rises.
        let open = 1. - breast;
        add(0.555 + 0.018 * open, 1.04 - 0.70 * sh_drop + 0.06 * fold, 0.,
            0.207 + 0.012 * open, 0.30 - 0.06 * fold,
            (inlet * 1.08).clamp(0.155, 0.222) + 0.022 * breast, -0.22);
    } else {
        add(0.65, 0.98, 0., 0.258, 0.39, 0.218, -0.20);
    }
    // The fold spreads laterally around the throat. Keep its root in
    // the breast so it shares the skin and does not float on a head turn.
    if let Some(fold) = crate::dewlap::Fold::new(m, rig) {
        bone.set(1);
        rise.set(fold.rise);
        let [x, y, z] = fold.center.to_array();
        let [a, b, c] = fold.radii.to_array();
        add(x, y, z, a, b, c, crate::dewlap::TILT);
        rise.set(0.);
    }
    drop(add);
    (volumes, pelvis_dir, breast, compact)
}

fn join_trunk(d: f32, distance: f32, bone: usize, y: f32) -> f32 {
    blend(d, distance, match bone {
        0 | 1 => 0.080,
        2 => 0.072,
        _ => 0.014 + 0.039 * ((y - 0.12) / 0.10).clamp(0., 1.),
    })
}

fn blend_head_surface(v: &mut Vertex, moved: Vertex, from: Vec3, head_shift: Vec3, pose: Mat4, back: Mat4) {
    // The transform fades below the jaw and behind the head, but not sideways: a crouching
    // rabbit has nothing beside its head. Outstretched arms are there now, so fade it there too.
    let t = ((from.z.abs() - 0.30) / 0.15).clamp(0., 1.);
    // Behind the head the map ends where `deform_head_about` lets go of the skin. On the sitting
    // rabbit nothing is moved there: the back lies low. A crouching one brings its back up to the
    // height of the crown, where the map lifts or lowers the skull, and it would end in a step
    // across the back; so it fades out over the same stretch.
    let behind = ((from.x - 0.32) / 0.26).clamp(0., 1.);
    let keep = (1. - t * t * (3. - 2. * t)) * behind * behind * (3. - 2. * behind);
    let to = from.lerp(Vec3::from_array(moved.p), keep);
    let n = Vec3::from_array(v.n);
    let turned = pose.transform_vector3(n).lerp(Vec3::from_array(moved.n), keep).normalize_or_zero();
    v.p = back.transform_point3(to + head_shift).to_array();
    v.n = back.transform_vector3(turned).to_array();
}

// Sample horizontal rays from inside the sternum. The front half of the
// trunk is symmetric. Leave the arm, chin and contact seams to the builder.
// Point and chart offsets preserve the source topology. Sample the target
// normal and comb directly: adding two normal differences across a changing
// neck seam would amplify a bend already present in the original mesh.
pub(crate) const BIB_SAMPLES: usize = 10 * 17;
pub(crate) fn bib_patch(m: &Morphology, amount: f32, legacy: bool)
    -> (Vec3, [[f32; 4]; 4 * BIB_SAMPLES]) {
    let rig = crate::skeleton::Skeleton::new(m);
    let pose = rig.crouch(m, m.crouch);
    let back = [pose[0].inverse(), pose[1].inverse(), pose[2].inverse()];
    let origin = pose[1].transform_point3(rig.bones[1].tip) - vec3(0.12, 0.34, 0.);
    let mut target = m.clone();
    target.dewlap = amount;
    let mut out = [[0.; 4]; 4 * BIB_SAMPLES];
    for (shape, sign) in [(m, -1.), (&target, 1.)] {
        let (volumes, ..) = trunk_volumes(shape, &rig, Some(&pose), false);
        let field = |p: Vec3| {
            let mut surface = 20.;
            let mut nearest = (20., 1);
            for v in &volumes {
                let q = back[v.bone].transform_point3(p);
                let d = v.distance(q);
                surface = join_trunk(surface, d, v.bone, q.y);
                if d < nearest.0 { nearest = (d, v.bone); }
            }
            (surface, nearest.1)
        };
        let head_shift = pose[3].transform_point3(Vec3::ZERO);
        let mut samples = Vec::with_capacity(BIB_SAMPLES);
        let mut beside = Vec::with_capacity(BIB_SAMPLES);
        for i in 0..BIB_SAMPLES {
            let start = origin + Vec3::Y * (0.0315 * (i / 10) as f32);
            let a = (i % 10) as f32 / 9.;
            let ray = vec3(1. - a, 0., a).normalize();
            let (mut lo, mut hi) = (0., 0.58);
            for _ in 0..12 {
                let r = (lo + hi) * 0.5;
                if field(start + r * ray).0 < 0. { lo = r; } else { hi = r; }
            }
            let radius = (lo + hi) * 0.5;
            let p = start + ray * radius;
            let bone = field(p).1;
            let slope = |axis: Vec3| field(p + 0.008 * axis).0 - field(p - 0.008 * axis).0;
            let n = vec3(slope(Vec3::X), slope(Vec3::Y), slope(Vec3::Z)).normalize_or_zero();
            let rest = back[bone].transform_point3(p);
            let normal = pose[bone].transpose().transform_vector3(n).normalize_or_zero();
            let mut v = vertex(rest, normal, Vec3::ONE);
            let from = p - head_shift;
            v.eye_uv_side = [from.z, from.y, 3.];
            samples.push((v, bone, from, radius));
            beside.push(vertex(from, pose[bone].transform_vector3(normal), Vec3::ONE));
        }
        // The skull cage also moves the breast below a compact jaw. Keep
        // the pre-cage chart for grooming just as the full mesh does.
        deform_head(&mut beside, shape, false);
        for (i, ((mut v, bone, from, radius), moved)) in samples.into_iter().zip(beside).enumerate() {
            blend_head_surface(&mut v, moved, from, head_shift, pose[bone], back[bone]);
            v.bind = rig.bind(Vec3::from_array(v.p));
            crate::coat::groom(&mut v, &rig, shape, legacy);
            let g = Vec3::from_array(v.groom);
            let hair = pose[bone].transform_vector3(g).normalize_or_zero() * g.length();
            let n = back[bone].transpose().transform_vector3(Vec3::from_array(v.n)).normalize_or_zero();
            let point = pose[bone].transform_point3(Vec3::from_array(v.p));
            if sign > 0. {
                out[i][..3].copy_from_slice(&n.to_array());
                out[i+BIB_SAMPLES][..3].copy_from_slice(&hair.to_array());
            }
            for k in 0..3 {
                out[i+2*BIB_SAMPLES][k] += sign * point[k];
                out[i+3*BIB_SAMPLES][k] += sign * v.chart[k];
            }
            // The long under-chin pile shortens as its roots move out
            // of the ruff. Preserve the card's own scatter around this ratio.
            if sign < 0. { out[i+2*BIB_SAMPLES][3] = g.length(); }
            out[i][3] += sign * radius;
            if sign < 0. { out[i+BIB_SAMPLES][3] = radius; }
        }
    }
    (origin, out)
}

pub(crate) fn generate_surface(m: &Morphology, rig: &crate::skeleton::Skeleton, pose: Option<&[Mat4]>, standing: bool,
    mut surface: Option<&mut Surface<'_>>, cheek: Option<&[u32]>) -> (Vec<Vertex>, usize, usize, Vec<u8>) {
    let (mut volumes, pelvis_dir, breast, compact) = trunk_volumes(m, rig, pose, standing);
    let bone = std::cell::Cell::new(0);
    let rise = std::cell::Cell::new(0.);
    let mut add = volume_writer(&mut volumes, &bone, &rise);
    bone.set(3);
    // The head is built at the measures the cages were made for; a species' own
    // proportions come afterwards, through its table of sections (`deform_head_about`).
    let orbit_x = 0.637 + ORBIT_FRACTION * 0.80;
    let nasal_half = NASAL_WIDTH_MM / 400. / (SKULL_WIDTH_MM / 61.);
    // What the families add, in proportion to their shares of this head.
    let shares = m.head_weights;
    let fam = |base: f32, of: fn(&Family) -> f32| family::plus(base, &shares, of);
    let detail = family::detail(&shares);
    let eye_pitch = fam(0.13, |f| f.masses.eye_pitch);
    add(fam(0.835, |f| f.masses.cranium_x), 1.236, 0., fam(0.305, |f| f.masses.cranium_a),
        fam(0.274, |f| f.masses.cranium_b), 0.268, fam(-0.07, |f| f.masses.cranium_angle));
    // Sloping nasal bridge and deep mandible behind the diastema.
    add(1.095, fam(1.254, |f| f.masses.bridge_y), 0., 0.285,
        fam(0.121, |f| f.masses.bridge_b), fam(nasal_half + 0.067, |f| f.masses.bridge_c), -0.37);
    add(0.988, 1.071, 0., 0.261, 0.134, 0.209, -0.13);
    add(1.17, 1.12, 0., MUZZLE, 0.127, nasal_half + 0.080, -0.2);
    if m.tail > 0.015 {
        bone.set(18);
        let tail = &rig.bones[18];
        let axis = tail.tip - tail.base;
        let ang = axis.y.atan2(axis.x);
        // A single oval keeps the middle full even on long tails whose
        // thickness is capped. Both ends reach the original bone endpoints.
        let center = tail.base.lerp(tail.tip, 0.5);
        let radius = (m.tail * (0.54 + 0.17 * m.limbs.tail_down)).min(0.072 + 0.023 * m.limbs.long_leg);
        add(center.x, center.y, 0., m.tail, radius, radius * 1.10, ang);
    }
    bone.set(3);
    // Lower lip supports the paired upper lobes at the closed mouth.
    add(fam(1.262, |f| f.masses.lower_lip_x), 1.018, 0., 0.118, 0.057, 0.103, -0.10);
    for s in [-1., 1.] {
        bone.set(3);
        let limb_start = if s < 0. { 6 } else { 12 };
        // Carry the whisker pad back into the cheek and out toward the oral commissure.
        add(fam(1.17, |f| f.masses.pad_x), 1.097, s * 0.119,
            MUZZLE * fam(0.76, |f| f.masses.pad_a), fam(0.110, |f| f.masses.pad_b), fam(0.116, |f| f.masses.pad_c), -0.14);
        add(
            orbit_x - 0.037,
            1.326,
            s * fam(0.157, |f| f.masses.brow_z),
            fam(0.156, |f| f.masses.brow_a),
            fam(0.080, |f| f.masses.brow_b),
            0.059,
            -0.13,
        );
        add(
            orbit_x - 0.016,
            fam(1.179, |f| f.masses.cheek_y),
            s * 0.184,
            0.214,
            fam(0.107, |f| f.masses.cheek_b),
            fam(CHEEK_WIDTH, |f| f.masses.cheek_c),
            -0.20,
        );
        add(1.20, 1.034, s * 0.081, 0.13, 0.059, 0.081, -0.13);
        // Paired upper lip lobes descend on either side of the philtrum.
        add(
            fam(1.17 + MUZZLE * 0.57, |f| f.masses.upper_lip_x),
            fam(1.071, |f| f.masses.upper_lip_y),
            s * fam(0.077, |f| f.masses.upper_lip_z),
            fam(0.122, |f| f.masses.upper_lip_a),
            0.080,
            fam(0.103, |f| f.masses.upper_lip_c),
            -0.20,
        );
        // Sagittal landmarks in a common seated pose. The stifle is forward
        // of the hip; the hock folds back, then the toes project forward.
        let limb = rig.limbs(s);
        let (hip, stifle, hock) = (limb[0].base, limb[0].tip, limb[1].tip);
        let (shoulder, elbow, carpus) = (limb[3].base, limb[3].tip, limb[4].tip);
        bone.set(0);
        // Lateral pelvic musculature bridges the sacrum/ilium out to the hip stance so
        // thighs join the pelvis smoothly without separating into detached pods.
        if standing {
            let stand_hip_z = (0.5 * m.limbs.pelvis + 0.05).max(0.14);
            add(hip.x + 0.06, hip.y + 0.10, s * (stand_hip_z * 0.56), 0.21, 0.17, (stand_hip_z * 0.62).max(m.chest_width * 0.50), -0.15);
        } else {
            let hip_span = hock.z.abs();
            // Carry the round back of the thigh on the pelvis, clear of the
            // moving knee. Leave room below for the shin to fold toward it.
            let fold = m.limbs.long_leg;
            let hip_bridge = vec3(hip.x + 0.03 - 0.029 * fold, hip.y + 0.04 + 0.043 * fold, s * (hip_span * (0.44 - 0.30 * fold)));
            add(hip_bridge.x, hip_bridge.y, hip_bridge.z, 0.16 + 0.024 * fold, 0.14 + 0.045 * fold,
                (hip_span * 0.48).max(m.chest_width * 0.44) + 0.064 * fold, -0.18);
        }
        bone.set(limb_start);
        // Proximal hip cap reaches medially into the pelvic socket for a continuous hip fold.
        add(hip.x + 0.02, hip.y + 0.02, hip.z - s * 0.05, 0.14, 0.14, 0.115, 0.);
        if standing {
            bone.set(limb_start + 1);
            add(hock.x + 0.018, hock.y + 0.045, hock.z, 0.078, 0.078, 0.074, 0.);
            bone.set(limb_start + 3);
            add(shoulder.x, shoulder.y, shoulder.z, 0.092, 0.088, 0.084, 0.);
        }
        // Thigh muscle and its skin come down over the folded shin and the instep.
        if let Some(to) = pose.filter(|_| !standing && m.haunch > 0.) {
            let (h, femur) = (m.haunch.min(1.), m.limbs.femur);
            let across = to[limb_start].transform_vector3(Vec3::X);
            let (from, knee) = (to[limb_start].transform_point3(hip), to[limb_start].transform_point3(stifle));
            let low = from.lerp(knee, 0.50) + femur * vec3(0., -0.22 * h, s * 0.03);
            let at = to[limb_start].inverse().transform_point3(low);
            add(at.x, at.y, at.z, femur * 0.60, femur * (0.24 + 0.12 * h), 0.098 + 0.02 * h, 0.12 - across.y.atan2(across.x));
        }
        let mut segment = |from: Vec3, to: Vec3, depth, width| {
            let d = to - from;
            let c = (from + to) * 0.5;
            add(
                c.x,
                c.y,
                c.z,
                d.length() * 0.62,
                depth,
                width,
                d.y.atan2(d.x),
            );
        };
        bone.set(limb_start);
        if standing {
            segment(hip, stifle, 0.124, 0.098);
            segment(hip + pelvis_dir * (0.34 * m.limbs.coxa), stifle, 0.102, 0.086);
            segment(hip + vec3(0., -0.035, 0.), stifle.lerp(hock, 0.22), 0.102, 0.086);
            bone.set(limb_start + 1);
            segment(stifle, hock, 0.100, 0.084);
            segment(stifle.lerp(hock, 0.18), stifle.lerp(hock, 0.78), 0.098, 0.082);
        } else {
            // Muscular folded thigh and calf haunch clearly distinct outside the flank.
            segment(hip, stifle, 0.154, 0.116);
            segment(hip + pelvis_dir * (0.28 * m.limbs.coxa), stifle, 0.128, 0.102);
            let fold = m.limbs.long_leg;
            segment(hip + vec3(-0.03, -0.05 - 0.048 * fold, 0.),
                stifle.lerp(hock, 0.36 + 0.13 * fold), 0.136 + 0.026 * fold, 0.106 + 0.018 * fold);
            bone.set(limb_start + 1);
            segment(stifle, hock, 0.082, 0.074);
            segment(stifle.lerp(hock, 0.14), stifle.lerp(hock, 0.56), 0.104, 0.088);
        }
        bone.set(1);
        // Scapular and pectoral sling blends the upper ribcage into the shoulder joint.
        if !standing && pose.is_some() {
            segment(
                shoulder + vec3(-0.18, 0.08, -s * 0.025),
                shoulder.lerp(elbow, 0.56) + vec3(-0.03, 0.01, -s * 0.02),
                0.108,
                0.078,
            );
            segment(
                shoulder + vec3(-0.09, -0.02, -s * 0.035),
                shoulder + vec3(0.02, -0.02, -s * 0.015),
                0.094,
                0.072,
            );
        } else {
            segment(shoulder + vec3(-0.18, 0.06, -s * 0.03), shoulder + vec3(-0.02, -0.01, -s * 0.01), 0.088, 0.066);
        }
        bone.set(limb_start + 3);
        if standing {
            segment(shoulder, elbow, 0.104, 0.084);
            bone.set(limb_start + 4);
            segment(elbow, carpus, 0.082, 0.068);
        } else if pose.is_some() {
            // Keep the end of the upper arm inside the shoulder. The
            // segment extends 12% of its length beyond either endpoint.
            let cap = shoulder.lerp(elbow, 0.09);
            segment(cap, elbow, 0.094, 0.074 + 0.012 * breast);
            segment(
                cap + vec3(-0.025, 0.02, -s * 0.015),
                shoulder.lerp(elbow, 0.68),
                0.102,
                0.078,
            );
        } else {
            segment(shoulder, elbow, 0.082, 0.066);
        }
        if !standing {
            bone.set(limb_start + 4);
            // The belly peaks nearer the elbow. Carry a narrower shaft
            // past its taper so flexion does not expose an ellipsoid tip.
            segment(elbow, elbow.lerp(carpus, 0.78), 0.065 + 0.018 * breast + 0.014 * m.mitten, 0.055 + 0.015 * breast + 0.010 * m.mitten);
            let shaft = 0.056 + 0.011 * breast + 0.012 * m.mitten;
            segment(elbow.lerp(carpus, 0.30), carpus, shaft, shaft * 0.94);
            add(carpus.x, carpus.y, carpus.z, shaft, shaft, shaft * 0.94, 0.);
        }
        bone.set(limb_start + 2);
        // Extend the heel behind the ankle without moving the toes.
        let heel_pad = if standing { 0. } else { 0.018 * m.limbs.long_leg };
        add(
            hock.x + m.hindfoot * 0.56 - heel_pad,
            0.093,
            hock.z,
            m.hindfoot * 0.67 + heel_pad,
            INSTEP_RADIUS,
            INSTEP_WIDTH,
            -0.012,
        );
        bone.set(limb_start + 5);
        if standing {
            add(carpus.x + 0.073, 0.088, carpus.z, 0.102, 0.068, 0.082, -0.06);
        } else {
            add(carpus.x + 0.073, 0.088, carpus.z, 0.099 + 0.012 * compact, 0.056 + 0.008 * compact, 0.068 + 0.010 * compact, -0.06);
            // A sloping dorsum ends over the knuckles, clear of the toes.
            add(carpus.x + 0.067, carpus.y + 0.006, carpus.z,
                0.102, 0.032 + 0.006 * compact, 0.053 + 0.007 * compact, -0.30);
        }
        for hind in [true, false] {
            // Build in the foot frame. Skin weights carry finger flexion.
            bone.set(limb_start + if hind { 2 } else { 5 });
            for (i, b) in rig.digits(s, hind).iter().enumerate() {
                let axis = b.tip - b.base;
                if i != 4 {
                    let origin = if hind { hock } else { carpus };
                    let root = origin.lerp(b.base, 0.32);
                    let end = b.base + axis * 0.19;
                    let mid = root.lerp(end, 0.5);
                    let radius = if hind { 0.049 } else { 0.029 };
                    add(
                        mid.x,
                        mid.y,
                        mid.z,
                        (end - root).length() * 0.62,
                        radius,
                        radius * 1.05,
                        (end.y - root.y).atan2(end.x - root.x),
                    );
                }
                // Overlapping proximal and distal phalangeal masses along each ray.
                for (along, span) in [(0.31, 0.41), (0.78, 0.31)] {
                    let p = b.base + along * axis;
                    let width = if i == 4 {
                        0.022
                    } else if hind {
                        0.037
                    } else {
                        0.032
                    };
                    add(
                        p.x,
                        p.y,
                        p.z,
                        axis.length() * span,
                        width * 1.05,
                        if hind || i == 4 { width } else if along < 0.5 { 0.025 } else { 0.020 },
                        axis.y.atan2(axis.x),
                    );
                }
            }
        }
    }
    drop(add);
    let joined = |p: Vec3, masses: &[Volume]| {
        if standing {
            return masses.iter().fold(20., |d, v| {
                blend(
                    d,
                    v.distance(p),
                    0.014 + 0.039 * ((p.y - 0.12) / 0.10).clamp(0., 1.),
                )
            });
        }
        let k_trunk = 0.014 + 0.039 * ((p.y - 0.12) / 0.10).clamp(0., 1.);
        let k_limb = 0.014 + 0.016 * ((p.y - 0.12) / 0.10).clamp(0., 1.);
        let (mut d_trunk, mut d_limb) = (20.0_f32, 20.0_f32);
        for v in masses {
            let d = v.distance(p);
            if matches!(v.bone, 6..=17) {
                d_limb = blend(d_limb, d, k_limb);
            } else {
                d_trunk = blend(d_trunk, d, k_trunk);
            }
        }
        blend(d_trunk, d_limb, 0.022)
    };
    // The face, sculpted into the joined masses. `p` is in the head's own (crouching) coordinates.
    let plane_crown = fam(0., |f| f.planes.crown);
    let plane_brow = fam(0., |f| f.planes.brow);
    let plane_forehead = fam(0., |f| f.planes.forehead);
    let plane_cheek = fam(0., |f| f.planes.cheek);
    let ear_side = m.ear_side.clamp(0., 1.);
    let unseat = [-1., 1.].map(|side| {
        let sign = vec3(1., 1., side);
        (EAR_ROOT * sign, ear_side_turn(ear_side, side).inverse(), ear_side * EAR_SIDE_SHIFT * sign)
    });
    let sculpt = |mut surface: f32, p: Vec3| {
        // Lower the scalp smoothly into the open concha. Cutting a closed
        // ellipsoid here leaves two narrow tongues of scalp inside the pinna.
        let seated = p;
        let p = if ear_side > 0. {
            let (root, turn, shift) = unseat[(p.z >= 0.) as usize];
            root + turn * (p - root - shift)
        } else { p };
        if p.y > 1.31 {
            let u = ((p.y - 1.39) / (m.ear + 0.08)).clamp(0., 1.);
            let dx = p.x - (0.79 - 0.15 * u);
            let dz = p.z.abs() - (0.17 + 0.13 * u);
            let across = -0.785 * dx + 0.62 * dz;
            let outward = 0.62 * dx + 0.785 * dz;
            let hollow = (-(across / 0.067).powi(2) - ((outward - 0.039) / 0.077).powi(2)).exp();
            let height = ((p.y - 1.31) / 0.10).clamp(0., 1.);
            surface += 0.032 * hollow * height * height * (3. - 2. * height);
        }
        let p = seated;
        // Lower the crown between the pinnae, fading out before their attachments.
        let crown = ((p.y - 1.37) / 0.11).clamp(0., 1.);
        let cap = (-((p.x - 0.84) / 0.23).powi(4) - (p.z / 0.155).powi(4)).exp();
        surface += plane_crown * cap * crown * crown * (3. - 2. * crown);
        // Soften the anterior forehead into the lower dorsum above the eyes.
        let forehead = (-((p.x - 1.025) / 0.13).powi(2) - (p.z / 0.16).powi(4)).exp();
        let brow_plane = (-((p.x - 0.970) / 0.184).powi(2)
            - ((p.z.abs() - 0.115) / 0.135).powi(2)
            - ((p.y - 1.409) / 0.080).powi(2)).exp();
        // Let the forehead carry into the temple behind the eye.
        let caudal = ((orbit_x + 0.04 - p.x) / 0.16).clamp(0., 1.);
        surface += plane_brow * brow_plane * (1. - 0.70 * caudal * caudal * (3. - 2. * caudal));
        let upper = ((p.y - 1.29) / 0.12).clamp(0., 1.);
        surface += plane_forehead * forehead * upper * upper * (3. - 2. * upper);
        // A broad lateral fossa sits between the projecting brow and cheek.
        // Its long axis descends toward the nasal root, tapering into the temple.
        let dx = p.x - orbit_x;
        let dy = p.y - 1.281 + 0.22 * dx;
        if dx.abs() < 0.34 && dy.abs() < 0.23 && p.z.abs() > 0.11 {
            let basin = (-(dx / 0.142).powi(2) - (dy / 0.077).powi(2)).exp();
            let brow = (-((dx + 0.045) / 0.16).powi(2) - ((dy - 0.077) / 0.042).powi(2)).exp();
            let cheek = (-((dx + 0.040) / 0.18).powi(2) - ((dy + 0.108) / 0.056).powi(2)).exp();
            // Support the lower lid across the cheek plane. The displacement
            // and its slope vanish at eye level, keeping the globe seat fixed.
            let cheek_rise = ((-dy - 0.008) / 0.072).clamp(0., 1.);
            let cheek_plane = (-((dx + 0.020) / 0.153).powi(2)
                - ((dy + 0.079) / 0.080).powi(2)).exp()
                * cheek_rise * cheek_rise * (3. - 2. * cheek_rise);

            // The bridge narrows forward of the medial canthus. Leave the
            // lower cheek full so it frames the eye in frontal projection.
            let medial_slope =
                (-((dx - 0.085) / 0.085).powi(2) - ((dy - 0.008) / 0.078).powi(2)).exp();
            surface += ((p.z.abs() - 0.11) / 0.07).clamp(0., 1.)
                * (0.001 * basin + 0.002 * medial_slope - 0.001 * brow - 0.004 * cheek - plane_cheek * cheek_plane);
        }
        if p.x < 1.28 || p.y > 1.16 || p.y < 0.98 {
            return surface;
        }
        let z = p.z.abs();
        let opening = nostril_height(z);
        // Use inward distance to turn the vestibule under the upper rim.
        // The blind end widens behind its narrow entrance.
        let depth = (-surface).max(0.);
        let inner_y = opening + 0.011 * (depth / 0.021).min(1.);
        let width = 0.009 + 0.003 * (depth / 0.017).min(1.);
        let tunnel = vec3(
            (z - 0.045) / 0.045,
            (p.y - inner_y) / width,
            (surface - 0.004) / 0.025,
        )
        .length()
            - 1.;
        let rim =
            (-((z - 0.045) / 0.046).powi(4) - ((p.y - opening - 0.010) / 0.009).powi(2)).exp();
        let cut = -blend(-(surface - 0.0035 * rim), tunnel * width, 0.0045);
        // The midline cleft bifurcates above a recessed lower lip.
        let lip_line =
            1.054 - 0.017 * (1. - (-(z / 0.046).powi(2)).exp());
        let groove = (-(z / 0.009).powi(2) - ((p.y - 1.076) / 0.026).powi(6)).exp();
        let fold = (-((p.y - lip_line) / 0.0065).powi(2) - (z / 0.077).powi(2)).exp();
        let front = ((p.x - 1.28) / 0.075).clamp(0., 1.);
        let skin = surface + front * (cut - surface + 0.012 * groove + (0.0035 + 0.005 * m.lip_detail) * fold);
        // A blind oral recess has a roof, floor and rounded commissures.
        // Resolve both surfaces on the dense muzzle lattice before posing.
        skin
    };
    let outer_skin = |p: Vec3| sculpt(joined(p, &volumes), p);
    let mouth = |skin: f32, p: Vec3| {
        if m.lip_detail <= 0. || p.x < 1.28 || p.y > 1.16 || p.y < 0.98 { return skin; }
        let oral = oral_recess(p);
        skin + m.lip_detail * (skin.max(-oral) - skin)
    };
    let field = |p: Vec3| mouth(outer_skin(p), p);
    // Around a posed skeleton every mass is met in the coordinates of its own bone.
    let back: Vec<Mat4> = pose.map_or(Vec::new(), |pose| pose.iter().map(Mat4::inverse).collect());
    let head_shift = pose.map_or(Vec3::ZERO, |pose| pose[3].transform_point3(Vec3::ZERO));
    // Keep a continuous heel. Move the start of the return towards the
    // ankle as a long leg folds against a relatively broad paw.
    let reach = crate::foot_release(m);
    let returns = [8, 14].map(|foot| {
        let ankle = pose?[foot].transform_point3(rig.bones[foot].base);
        // Start outside the full toe envelope on compact blends.
        Some((foot, ankle, m.hindfoot * (1.8 - 1.35 * reach) + ankle.x))
    });

    let all: Vec<usize> = (0..volumes.len()).collect();
    let joined_posed = |x: Vec3, active: &[usize]| {
        let mut nearest = (f32::MAX, 0);
        if standing {
            let surface = volumes.iter().fold(20., |d, v| {
                let p = back[v.bone].transform_point3(x);
                let distance = v.distance(p);
                if distance < nearest.0 { nearest = (distance, v.bone); }
                blend(d, distance, 0.014 + 0.039 * ((p.y - 0.12) / 0.10).clamp(0., 1.))
            });
            return (surface, nearest.1);
        }
        let pocket = returns[(x.z >= 0.) as usize].filter(|&(_, ankle, start)| {
            reach > 0. && x.x > start - 0.04 && x.x < ankle.x + m.hindfoot * 1.35
                && (x.z - ankle.z).abs() < 0.14 && x.y < 0.26
        });
        let mut forepaw = (f32::MAX, 0);
        let mut paw = 20.0_f32;
        let (mut d_trunk, mut d_limb) = (20.0_f32, 20.0_f32);
        for &index in active {
            let v = &volumes[index];
            let p = back[v.bone].transform_point3(x);
            let distance = v.distance(p);
            if pocket.is_some_and(|(foot, _, _)| v.bone == foot) {
                paw = paw.min(distance);
                continue;
            }
            if distance < nearest.0 { nearest = (distance, v.bone); }
            if matches!(v.bone, 6..=17) {
                if matches!(v.bone, 10 | 11 | 16 | 17) && distance < forepaw.0 {
                    forepaw = (distance, v.bone);
                }
                let k_limb = 0.014 + 0.016 * ((p.y - 0.12) / 0.10).clamp(0., 1.);
                d_limb = blend(d_limb, distance, k_limb);
            } else {
                d_trunk = join_trunk(d_trunk, distance, v.bone, p.y);
            }
        }

        // Soften only proximal folds. The distal legs must still separate.
        let smooth = |t: f32| t * t * (3. - 2. * t);
        let axilla = smooth(((x.x - 0.16) / 0.18).clamp(0., 1.))
            * smooth(((x.y - 0.34) / 0.14).clamp(0., 1.));
        let haunch = smooth(((0.04 - x.x) / 0.24).clamp(0., 1.))
            * smooth(((x.y - 0.18) / 0.18).clamp(0., 1.));
        let k_join = 0.014 + 0.008 * ((x.y - 0.12) / 0.10).clamp(0., 1.)
            + (0.049 + 0.029 * breast) * axilla + 0.059 * haunch;
        // Open the space above a tucked palm before extracting the skin.
        // A shared patch here stretches from the chest to the raised hand.
        if x.y < 0.28 && forepaw.0 < 0.08 && d_trunk < 0.06 {
            let wrist = if forepaw.1 <= 11 { 11 } else { 17 };
            let local = back[wrist].transform_point3(x) - rig.bones[wrist].base;
            let distal = smooth(((local.x + 0.055) / 0.11).clamp(0.,1.));
            let under = smooth(((0.28 - x.y) / 0.08).clamp(0.,1.));
            let near = smooth(((0.08 - forepaw.0) / 0.03).clamp(0., 1.));
            // Leave more than a lattice cell between the two zero sets.
            let relieved = -blend(-d_trunk, d_limb - 1.9 * SKIN_STEP, 0.012);
            d_trunk += distal * under * near * (relieved - d_trunk);
            if d_limb < d_trunk && !matches!(nearest.1, 6..=17) {
                nearest.1 = forepaw.1;
            }
        }
        let mut surface = blend(d_trunk, d_limb, k_join);
        if let Some((foot, _, start)) = pocket {
            // Round each facing surface into the shin. Behind the return
            // the two solids still overlap and form a continuous heel.
            let end = x.x - start;
            let cap = |height: f32| -blend(-height, end, 0.035);
            // Follow the curved sides of the paw instead of shaving a
            // horizontal shelf across the entire underside of the thigh.
            let clearance = -blend(-cap(x.y - 0.183), 0.035 - paw, 0.012);
            let upper = -blend(-surface, clearance, 0.016);
            let lower = -blend(-paw, cap(0.153 - x.y), 0.016);
            surface = blend(upper, lower, 0.016);
            if lower < upper {
                nearest.1 = foot;
            }
        }
        (surface, nearest.1)
    };
    // Locate the first opening over each instep. In a deep crouch it
    // can lie beyond the middle of the paw, even on a short foot.
    let folds = [8, 14].map(|foot| {
        let pose = pose.filter(|_| !standing)?;
        let origin = pose[foot].transform_point3(rig.bones[foot].base);
        let step = SKIN_STEP * 0.5;
        let mut best = 1.5 * m.hindfoot;
        let mut center = None;
        // Probe the opening at several heights: a single horizontal
        // line can follow the top of a long foot past the actual fold.
        for level in 2..=7 {
            let base = origin + Vec3::Y * (level as f32 * step);
            let mut x = INSTEP_RADIUS;
            let mut d = joined_posed(base + Vec3::X * x, &all).0;
            while d < 0. && x < best {
                let next = joined_posed(base + Vec3::X * (x + step), &all).0;
                if next >= 0. {
                    let edge = x + step * d / (d - next);
                    if edge < best {
                        best = edge;
                        center = Some(base + Vec3::X * best);
                    }
                }
                x += step;
                d = next;
            }
        }
        // Preserve an opening already within one instep diameter of
        // the ankle. Only a longer contact patch needs a deeper fold.
        let span = 2. * INSTEP_RADIUS;
        let depth = (best - span).min(0.4 * span);
        center.filter(|_| depth > 0.).map(|p| (p, depth))
    });
    // Draw the existing return of the skin back into the crease rather
    // than cutting the contact surface. A compact, smooth warp keeps
    // the heel, sole and toes in place and preserves mesh connectivity.
    let instep_fold = |q: Vec3, n: Vec3| {
        let Some((center, depth)) = folds[(q.z >= 0.) as usize] else { return (q, n); };
        // The medial half meets the thigh. Keep that contact clear of
        // the fold; on the free side it can extend over the full instep.
        let relative = q - center;
        let medial = relative.z * center.z < 0.;
        let scale = vec3(0.5 / INSTEP_RADIUS, 1. / INSTEP_RADIUS,
            if medial { 2. / INSTEP_WIDTH } else { 1. / INSTEP_WIDTH });
        let u = relative * scale;
        let falloff = 1. - u.length_squared();
        if falloff <= 0. { return (q, n); }
        // Transform the normal by the inverse transpose. The depth cap
        // bounds the axial gradient below 0.62, so the map cannot invert.
        let shift = depth * falloff * falloff;
        let gradient = -4. * depth * falloff * u * scale;
        let normal = n + gradient * (n.x / (1. - gradient.x));
        (q - Vec3::X * shift, normal.normalize_or_zero())
    };
    let shape = |x: Vec3, active: &[usize]| {
        if pose.is_none() { return field(x); }
        let p = x - head_shift;
        mouth(sculpt(joined_posed(x, active).0, p), p)
    };
    // Marching tetrahedra; shared lattice samples give a continuous trunk/limb surface.
    let step = SKIN_STEP;
    let mut low = Vec3::splat(f32::INFINITY);
    let mut high = -low;
    for v in &volumes {
        let (sin, cos) = v.rotation;
        let ext = vec3(
            (cos * v.radii.x).hypot(sin * v.radii.y),
            (sin * v.radii.x).hypot(cos * v.radii.y) + v.rise,
            v.radii.z,
        ) + Vec3::splat(0.12);
        match pose {
            Some(pose) => {
                let centre = pose[v.bone].transform_point3(v.center);
                let reach = Vec3::splat(v.radii.max_element() + v.rise + 0.12);
                low = low.min(centre - reach);
                high = high.max(centre + reach);
            }
            None => {
                low = low.min(v.center - ext);
                high = high.max(v.center + ext);
            }
        }
    }
    // Shared rectilinear lattice resolves the narrow alar rim and lip edges.
    let axis = |min: f32, max: f32, detail: std::ops::Range<f32>| {
        let mut coords = vec![min];
        let mut x = min;
        while x < max {
            x += if detail.contains(&x) {
                step * 0.24
            } else {
                step
            };
            coords.push(x)
        }
        coords
    };
    // The lattice starts on a fixed grid, so that a change to one part of the
    // body does not shift the samples everywhere else.
    let low = (low / step).floor() * step;
    let xs = axis(low.x, high.x, 1.27 + head_shift.x..1.50 + head_shift.x);
    let ys = axis(low.y, high.y, 0.99 + head_shift.y..1.16 + head_shift.y);
    let zs = axis(low.z, high.z, -0.12..0.12);
    let (nx, ny, nz) = (xs.len(), ys.len(), zs.len());
    let index = |x, y, z| (x * ny + y) * nz + z;
    let pos = |x: usize, y: usize, z: usize| vec3(xs[x], ys[y], zs[z]);
    let mut corners = None;
    let (mut out, carried) = if cheek.is_some() {
        (Vec::new(), Vec::new())
    } else if let Some((vertices, bones, indices)) = surface.as_ref().and_then(|s| s.restore()) {
        corners = Some(indices);
        (vertices, bones)
    } else {
        // A smooth minimum is at most either argument, and ignores a later
        // distance if it exceeds the running minimum by the full blend width.
        // Use bounds on the complete tile, including the next lattice plane
        // and the two normal probes. No spatial resampling or LOD is involved.
        const TILE: usize = 5;
        const NORMAL_STEP: f32 = 0.002;
        let tiles = [nx, ny, nz].map(|n| n.div_ceil(TILE));
        let mut offsets = Vec::new();
        let mut active_indices = Vec::new();
        // The smooth minimum is monotone in both distances and decreases with
        // width. Including a pocket foot in the limb union can only lower it.
        // Relief, cuts and the ear hollow raise the field. Allow for the final
        // pocket blend (0.016/4), brow and cheek (0.005), nostril rim (0.0035)
        // and all outward face planes, plus rounding slack.
        let outward = 0.014 + (-plane_crown).max(0.) + (-plane_brow).max(0.)
            + (-plane_forehead).max(0.) + plane_cheek.max(0.);
        crate::timed("field");
        let mut samples = vec![f32::INFINITY; nx * ny * nz];
        for x in (0..nx).step_by(TILE) {
            for y in (0..ny).step_by(TILE) {
                for z in (0..nz).step_by(TILE) {
                    let start = active_indices.len();
                    offsets.push(start);
                    let lo = pos(x,y,z);
                    let hi = pos((x+TILE).min(nx-1), (y+TILE).min(ny-1), (z+TILE).min(nz-1));
                    let center = (lo+hi)*0.5;
                    let extent = (hi-lo)*0.5 + Vec3::splat(NORMAL_STEP + 0.0001);
                    let pocket = reach > 0. && lo.y < 0.26 + NORMAL_STEP + 0.0001;
                    let mut best = [f32::INFINITY; 4];
                    if pose.is_some() && !standing {
                        let mut lower = [20.; 2];
                        for (index, v) in volumes.iter().enumerate() {
                            let (min, max) = v.bounds(back[v.bone], center, extent);
                            // Keep each possible pocket foot separate: it may be
                            // removed from the limb union at any point in the tile.
                            let (group, width) = match v.bone {
                                8 if pocket => (2, 0.030),
                                14 if pocket => (3, 0.030),
                                6..=17 => (1, 0.030),
                                _ => (0, 0.080),
                            };
                            let wrist = matches!(v.bone, 10|11|16|17) && min <= 0.08;
                            let part = usize::from(group != 0);
                            lower[part] = blend(lower[part], min, width);
                            if wrist || min <= best[group] + width {
                                active_indices.push(index);
                                best[group] = best[group].min(max);
                            }
                        }
                        // Axilla and haunch have disjoint x support.
                        if blend(lower[0], lower[1], 0.101) > outward {
                            continue;
                        }
                    }
                    let active = &active_indices[start..];
                    for i in x..(x+TILE).min(nx) {
                        for j in y..(y+TILE).min(ny) {
                            for k in z..(z+TILE).min(nz) {
                                samples[index(i,j,k)] = shape(pos(i,j,k), active);
                            }
                        }
                    }
                }
            }
        }
        offsets.push(active_indices.len());
        crate::timed("extract");
        let mut out = Vec::new();
        let mut carried = Vec::new();
        let mut normals = std::collections::HashMap::new();
        let corners = [
            (0, 0, 0),
            (1, 0, 0),
            (1, 1, 0),
            (0, 1, 0),
            (0, 0, 1),
            (1, 0, 1),
            (1, 1, 1),
            (0, 1, 1),
        ];
        let tets = [
            [0, 1, 2, 6],
            [0, 2, 3, 6],
            [0, 3, 7, 6],
            [0, 7, 4, 6],
            [0, 4, 5, 6],
            [0, 5, 1, 6],
        ];
        for x in 0..nx - 1 {
            for y in 0..ny - 1 {
                for z in 0..nz - 1 {
                    let mut d = corners.map(|(i, j, k)| samples[index(x + i, y + j, z + k)]);
                    if d.iter().all(|&v| v >= 0.) || d.iter().all(|&v| v < 0.) {
                        continue;
                    }
                    let tile = (x/TILE * tiles[1] + y/TILE)*tiles[2] + z/TILE;
                    let active = &active_indices[offsets[tile]..offsets[tile+1]];
                    let p = corners.map(|(i, j, k)| pos(x + i, y + j, z + k));
                    // A neighbouring exterior tile can contribute a positive
                    // endpoint. Never interpolate against the sign-only sentinel.
                    for (i, value) in d.iter_mut().enumerate() {
                        if *value == f32::INFINITY {
                            *value = shape(p[i], active);
                        }
                    }
                    for tet in tets {
                        let (mut inside, mut outside) = ([0; 4], [0; 4]);
                        let mut n = 0;
                        for (k, i) in tet.into_iter().enumerate() {
                            if d[i] < 0. {
                                inside[n] = i;
                                n += 1;
                            } else {
                                outside[k - n] = i;
                            }
                        }
                        let edge = |i: usize, j: usize| {
                            let mut a = p[i];
                            let mut b = p[j];
                            let mut da = d[i];
                            let mut db = d[j];
                            let face = (a + b) * 0.5 - head_shift;
                            if face.x > 1.30 && (1.0..1.16).contains(&face.y) && face.z.abs() < 0.14 {
                                // Curved lips of the opening can turn within a lattice cell.
                                for _ in 0..3 {
                                    let mid = (a + b) * 0.5;
                                    let dm = shape(mid, active);
                                    if dm.is_sign_negative() == da.is_sign_negative() {
                                        a = mid;
                                        da = dm;
                                    } else {
                                        b = mid;
                                        db = dm;
                                    }
                                }
                            }
                            a.lerp(b, da / (da - db))
                        };
                        let mut tri = |a: Vec3, b: Vec3, c: Vec3| {
                            for q in [a, b, c] {
                                let e = NORMAL_STEP;
                                let (n, by) = *normals
                                    .entry(q.to_array().map(f32::to_bits))
                                    .or_insert_with(|| {
                                        let n = Vec3::from_array(
                                            [Vec3::X, Vec3::Y, Vec3::Z]
                                                .map(|v| shape(q + v * e, active) - shape(q - v * e, active)),
                                        )
                                        .normalize_or_zero();
                                        (n, if pose.is_some() { joined_posed(q, active).1 } else { 0 })
                                    });
                                // Back to where this point sits on the crouching rabbit.
                                let (q, n) = if pose.is_some() {
                                    carried.push(by as u8);
                                    let (q, n) = instep_fold(q, n);
                                    (back[by].transform_point3(q), back[by].transform_vector3(n))
                                } else {
                                    (q, n)
                                };
                                let col = vec3(0.82, 0.80, 0.75)
                                    .lerp(vec3(0.92, 0.90, 0.85), (-n.y * 0.75 + 0.20).clamp(0., 1.));
                                let bridge = (-((q.x - 1.32) / 0.18).powi(2) - (q.z / 0.075).powi(2))
                                    .exp()
                                    * (0.78 * n.y + 0.48 * n.x).clamp(0., 1.);
                                out.push(vertex(
                                    q,
                                    n,
                                    col.lerp(vec3(0.65, 0.59, 0.52), bridge * 0.73),
                                ))
                            }
                        };
                        match n {
                            1 | 3 => {
                                let (a, b) = if n == 1 {
                                    (&inside, &outside)
                                } else {
                                    (&outside, &inside)
                                };
                                tri(edge(a[0], b[0]), edge(a[0], b[1]), edge(a[0], b[2]))
                            }
                            2 => {
                                let (a, b, c, d) = (
                                    edge(inside[0], outside[0]),
                                    edge(inside[1], outside[0]),
                                    edge(inside[1], outside[1]),
                                    edge(inside[0], outside[1]),
                                );
                                tri(a, b, c);
                                tri(a, c, d)
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
        if let Some(s) = surface.as_mut() { s.store(&out, &carried); }
        (out, carried)
    };
    crate::timed("ears");
    let pinna_start = out.len();
    for side in [-1., 1.] {
        pinna(&mut out, m, side, false);
    }
    crate::timed("eyes");
    let skin_count = out.len();
    // The lid repeatedly probes small boxes in the unposed field.
    // Omit a mass only if even its closest point cannot change the
    // running smooth minimum. Keep the same order and all 19 bisections.
    let origin = vec3(orbit_x - 0.20, 1.281 - 0.20, 0.);
    let boxes: Vec<_> = (0..64).map(|i| {
        let center = origin + vec3((i/16) as f32, (i/4%4) as f32, (i%4) as f32)*0.10
            + Vec3::splat(0.05);
        let mut best = [20.0f32; 2];
        volumes.iter().filter(|v| {
            let group = usize::from(!standing && matches!(v.bone, 6..=17));
            let (lo, hi) = v.bounds(Mat4::IDENTITY, center, Vec3::splat(0.0501));
            let keep = lo <= best[group] + if group == 0 { 0.054 } else { 0.031 };
            best[group] = best[group].min(hi);
            keep
        }).cloned().collect::<Vec<_>>()
    }).collect();
    let lid_field = |p: Vec3| {
        let q = (p - origin) * 10.;
        if q.min_element() < 0. || q.max_element() >= 4. { return field(p); }
        let i = q.x as usize * 16 + q.y as usize * 4 + q.z as usize;
        let value = mouth(sculpt(joined(p, &boxes[i]), p), p);
        #[cfg(test)]
        assert_eq!(value.to_bits(), field(p).to_bits(), "lid field at {p:?}");
        value
    };
    // Both eyelids share only bit-identical queries before mirroring.
    let aperture = std::cell::RefCell::new(std::collections::HashMap::new());
    for side in [-1., 1.] {
        // One continuous aperture, fixed to the orbital surface. Sample the
        // actual skin at each point so both canthi and the lid surround meet it.
        let skin_z = |x: f32, y: f32| {
            let key = (x.to_bits(), y.to_bits());
            if let Some(&z) = aperture.borrow().get(&key) { return z; }
            let (mut lo, mut hi) = (0., 0.40);
            for _ in 0..19 {
                let mid = (lo + hi) * 0.5;
                if lid_field(vec3(x, y, mid)) < 0. {
                    lo = mid
                } else {
                    hi = mid
                }
            }
            let z = (lo + hi) * 0.5;
            aperture.borrow_mut().insert(key, z);
            z
        };
        let eye_width = 0.095 * 0.88;
        let eye_height = EYE_HEIGHT * 0.88;
        let orbital_point = |u: f32, v: f32| {
            let dx = eye_width * u;
            let x = orbit_x + dx;
            let y = 1.281 + eye_height * v - eye_pitch * dx;
            vec3(x, y, skin_z(x, y))
        };
        // Seat the cornea on its own tangent plane; only the skin follows the fossa.
        let center = orbital_point(0., 0.).z;
        let tilt_x = (orbital_point(0.25, 0.).z - orbital_point(-0.25, 0.).z) * 2.;
        // A rounded head can have a steep cheek-to-brow slope. The cornea
        // and free lid margin share a frame independent of that full slope.
        let skin_tilt_y = (orbital_point(0., 0.25).z - orbital_point(0., -0.25).z) * 2.;
        let tilt_y = skin_tilt_y * ((1. - detail) + 0.46 * detail);
        // Seat the globe and both lid margins together beneath the brow.
        let globe = |u: f32, v: f32| {
            center + (tilt_x - 0.012 * (1. - detail)) * u + tilt_y * v + 0.028 - 0.006 * detail - 0.034 * (u * u + v * v)
        };
        // Sculpt the facial surface under the palpebral opening. The lid's outer
        // edge lands on this same surface, while the globe is independent of this skin displacement.
        let socket_depth = |x: f32, y: f32, lateral: f32| {
            let u = (x - orbit_x) / eye_width;
            let v = (y - 1.281 + eye_pitch * (x - orbit_x)) / eye_height;
            let r = u.hypot(v);
            // The cheek supports the nasal half of the lower lid. Leave clearance
            // under the cap while retaining the cheek surface outside its edge.
            let nasal = (0.5 + 0.5 * u).clamp(0., 1.);
            let cheek_support = ((r - 0.78) / 0.30).clamp(0., 1.);
            let apron = detail * (-v).clamp(0., 1.)
                * (1. - nasal * cheek_support * cheek_support * (3. - 2. * cheek_support));
            // Spread the change in surface slope over the brow and cheek.
            // Keep the central seat clear and soften the shoulder before it reaches the hair.
            let shoulder = detail * (0.04 + 0.04 * nasal);
            let t = ((1.20 + shoulder + 0.08 * apron - r)
                / (0.28 + 1.3 * shoulder + 0.08 * apron)).clamp(0., 1.);
            let depth = (lateral - globe(u, v) - 0.045 * (r * r - 0.86_f32.powi(2)).max(0.)
                + 0.009 + 0.005 * apron).max(0.) * t * t * (3. - 2. * t);
            // Behind the nasal corner the underlying cheek must clear the lid
            // throughout the blink. Taper the recess within the covered area.
            let radial = ((u - 0.78) / 0.23).powi(2) + ((v + 0.27) / 0.25).powi(2);
            let canthus = (1. - radial).max(0.);
            depth + detail * 0.004 * canthus * canthus
        };
        for (i, vertex) in out[..skin_count].iter_mut().enumerate() {
            // On a posed rabbit only the skin of the head is in the head's coordinates.
            if pose.is_some() && i < pinna_start && carried[i] != 3 { continue; }
            let [x, y, z] = vertex.p;
            if side * z <= 0.11 {
                continue;
            }
            let lateral = side * z;
            let depth = socket_depth(x, y, lateral);
            if depth == 0. {
                continue;
            }
            vertex.p[2] -= side * depth;
            let dx = (socket_depth(x + 0.0001, y, lateral) - socket_depth(x - 0.0001, y, lateral)) / 0.0002;
            let dy = (socket_depth(x, y + 0.0001, lateral) - socket_depth(x, y - 0.0001, lateral)) / 0.0002;
            let [nx, ny, nz] = vertex.n;
            let dz = (socket_depth(x, y, lateral + 0.0001) - socket_depth(x, y, lateral - 0.0001)) / 0.0002;
            let scale = (1. - dz).max(0.);
            vertex.n = vec3(scale * nx + side * nz * dx, scale * ny + side * nz * dy, nz).normalize_or_zero().to_array();
        }
        if cheek.is_some() { continue; }
        // Separate the width of the opening from the sweep of its upper and lower arcs.
        let lid_point = |r: f32, sin: f32, cos: f32| {
            let height = 0.91;
            let nasal = cos.max(0.).powi(2);
            let lower = (-sin).max(0.);
            let sweep = detail * (0.13 * sin.max(0.) + 0.08 * lower);
            (r * cos, r * sin * (height - sweep + 0.10 * lower * nasal))
        };
        let eye_start = out.len();
        patch(&mut out, 24, 96, |radius, t| {
            let a = side * t * TAU;
            let (sin, cos) = a.sin_cos();
            let r = radius * 0.85;
            let (u, v) = (r * cos, r * sin);
            let mut p = orbital_point(u, v);
            // Let the peripheral cap turn under the moving lids.
            // Keep the central optical surface on its original tangent plane.
            let periphery = ((r - 0.66) / (0.85 - 0.66)).clamp(0., 1.);
            p.z = side * (globe(u, v) - detail * 0.011 * periphery.powi(2));
            (p, Vec3::ZERO)
        });
        for vertex in &mut out[eye_start..] {
            let dx = vertex.p[0] - orbit_x;
            vertex.eye_uv_side = [dx / eye_width, (vertex.p[1] - 1.281 + eye_pitch * dx) / eye_height, side];
        }
        // A separate lamina sits over the cornea and beneath both free lid margins.
        let membrane_start = out.len();
        out.extend_from_within(eye_start..membrane_start);
        for v in &mut out[membrane_start..] {
            v.p[2] += side * 0.0007;
            v.eye_uv_side[2] = -2.;
        }
        // Each lid turns from a buried inner face over the free edge and
        // back into the orbital skin. Both arcs share their canthal sections.
        for half in [0., 0.5] {
            let start = out.len();
            // The detailed face lowers the upper lid and raises the lower one over the globe: the low
            // almond of a hare's eye. A species whose eye shows as a round bead keeps the margins apart.
            let lidded = detail * (1. - m.eye_round);
            patch_with_section(&mut out, 20, 64, |section, t| {
                let a = side * (half + 0.5 * t) * TAU;
                let (sin, cos) = a.sin_cos();
                // The upper temporal margin turns into the canthus under the temple skin.
                let temporal_lid = (-cos).max(0.) * sin.max(0.);
                let inner = 0.82 - lidded * (0.065 * sin.max(0.) + 0.044 * (-sin).max(0.) + 0.21 * temporal_lid);
                let lip = (section / 0.22).min(1.);
                let outer = ((section - 0.22) / 0.78).max(0.);
                // Spread the temporal attachment over the temple. The free margin
                // stays registered to the globe; the outer skin broadens caudally.
                let temporal = (-cos).max(0.).powi(2);
                let attachment = 1.29 - 0.07 * temporal + detail * (0.23 * sin.max(0.) + 0.16 * (-sin).max(0.));
                let r = inner + 0.045 * (1. - lip).powi(2) + (attachment - inner) * outer;
                let (u, rest_v) = lid_point(r, sin, cos);
                // Raise the cheek-side margin and carry the nasal corner lower.
                // The offset tapers into the stationary outer lid attachment.
                let rim = lidded * (1. - outer).powi(2);
                let corner = -0.20 * cos - 0.13 * cos * cos;
                let upper_lid = sin.max(0.).powi(2) * (0.045 - 0.12 * cos);
                let cheek_arc = (-sin).max(0.);
                let lower_lid = 0.21 * cheek_arc * cheek_arc + 0.19 * cheek_arc * cos.max(0.);
                // Converge the two margins near the nasal canthus; fade
                // the taper into the skin with the rest of the rim.
                let nasal_taper = 0.35 * cos.max(0.).powi(4) * rest_v;
                let v = rest_v + rim * (corner + upper_lid + lower_lid - nasal_taper);
                let mut p = orbital_point(u, v);
                let thickness = (0.004 + 0.003 * sin.max(0.) + 0.0025 * detail * (-sin).max(0.))
                    * (1. - 0.24 * temporal);
                let edge = -0.003 + thickness * (lip * std::f32::consts::FRAC_PI_2).sin();
                let fold = (1. - 0.65 * detail)
                    * (0.0018 + 0.004 * sin.max(0.)) * (1. - temporal) * (outer * std::f32::consts::PI).sin().powi(2);
                let head_depth = p.z;
                let upper_rear = (sin.max(0.) + temporal).min(1.);
                let join = (outer / (0.74 - 0.16 * temporal - 0.24 * detail * upper_rear)).min(1.);
                let blend = join * join * (3. - 2. * join);
                p.z = side
                    * ((globe(u, v) + edge) * (1. - blend)
                        + (p.z - socket_depth(p.x, p.y, p.z) - 0.003 * outer.powi(3)) * blend
                        + fold);
                // Keep the hair-bearing lid on the outer side of the cornea.
                if section >= 0.20 {
                    // End corneal support at the visible cap on the upper/temporal lid.
                    let support = 1.07 - 0.20 * detail * upper_rear;
                    let follow = ((support - u.hypot(v)) / (0.20 - 0.18 * detail * upper_rear)).clamp(0., 1.);
                    p.z += side * follow * (globe(u, v) + 0.001 - side * p.z).max(0.);
                }
                // Carry the margin into the uncarved brow and cheek. Express the
                // relief relative to the head so its slope matches the face at the attachment.
                if outer > 0. && detail > 0. {
                    let (ru, rv) = lid_point(inner, sin, cos);
                    let rv = rv + lidded * (corner + upper_lid + lower_lid
                        - 0.35 * cos.max(0.).powi(4) * rv);
                    let rim_point = orbital_point(ru, rv);
                    let rim_skin = rim_point.z - socket_depth(rim_point.x, rim_point.y, rim_point.z);
                    let rim_relief = globe(ru, rv) + edge - rim_skin;
                    let release = outer * outer * (3. - 2. * outer);
                    let face_depth = head_depth;
                    let face_depth = face_depth - socket_depth(p.x, p.y, face_depth);
                    // Span the hollow between the fixed margin and the uncut facial
                    // surface. Blend back onto the head before the buried attachment.
                    let (au, av) = lid_point(attachment, sin, cos);
                    let anchor = orbital_point(au, av);
                    let anchor_z = anchor.z - socket_depth(anchor.x, anchor.y, anchor.z);
                    let chord = (globe(ru, rv) + edge) * (1. - outer) + anchor_z * outer;
                    let span_weight = 4. * outer * (1. - outer) * sin * sin;
                    let seated = face_depth + rim_relief * (1. - release);
                    // Let the skin approach the face tangentially. Bury only the
                    // attachment instead of depressing the entire hair-bearing section.
                    let tuck = outer.powi(4);
                    let span_depth = seated + span_weight * (chord - seated)
                        - 0.003 * tuck;
                    let ease = (outer / 0.15).min(1.);
                    // Both halves meet with the same relief and slope at the corner.
                    let corner_share = 0.64 + 0.36 * sin * sin;
                    let weight = detail * ease * ease * (3. - 2. * ease) * corner_share;
                    let clearance = globe(u, v) + 0.001;
                    let support = (1. - ((u.hypot(v) - 0.78) / 0.18).clamp(0., 1.)).powi(2);
                    let depth = span_depth + support * (clearance - span_depth).max(0.);
                    p.z += weight * (side * depth - p.z);
                }
                let upper = sin.max(0.) * detail;
                let lower = (-sin).max(0.) * detail;
                // Pigmentation follows the narrow free margin. The skin that
                // unfolds over the globe carries the surrounding coat colour.
                let margin_width = 0.25 - detail * (0.10 + 0.04 * temporal + 0.045 * (-sin).max(0.));
                let coverage = (outer / margin_width).min(1.);
                let coat = coverage + detail * (coverage * coverage * (3. - 2. * coverage) - coverage);
                let edge_color = vec3(0.28, 0.20, 0.16) * (1. - 0.48 * upper - 0.30 * lower);
                (p, edge_color.lerp(vec3(0.82, 0.80, 0.75), coat))
            }, |point, section, _| {
                // The rolled free edge meets the seam; the outer lid stays attached.
                let outer = ((section - 0.22) / 0.78).clamp(0., 1.);
                // Hair coverage belongs to the lid section, independent of pigmentation.
                point.eye_uv_side[0] = (outer / 0.25).min(1.);
                let travel = (1. - outer).powi(2);
                // Both lips carry a patch of skin with the moving edge. A cubic
                // falloff has zero slope at the rolled margin and fixed attachment.
                let drape = travel * (1. + 2. * outer);
                point.tip = travel + detail * (drape - travel);
                // Match the facial surface that actually meets the outer lid. Compute
                // this once per shared grid point, before the triangles are emitted.
                let q = Vec3::from_array(point.p);
                let skin_normal = Vec3::from_array([Vec3::X, Vec3::Y, Vec3::Z]
                    .map(|axis| field(q + axis * 0.002) - field(q - axis * 0.002))).normalize_or_zero();
                let mut attachment_normal = skin_normal;
                if detail > 0. && point.tip < 1. {
                    let surface = |x, y| {
                        let z = skin_z(x, y);
                        z - socket_depth(x, y, z)
                    };
                    let h = 0.0015;
                    let dx = surface(q.x + h, q.y) - surface(q.x - h, q.y);
                    let dy = surface(q.x, q.y + h) - surface(q.x, q.y - h);
                    let shaped = vec3(-dx, -dy, side * 2. * h).normalize_or_zero();
                    attachment_normal = skin_normal.lerp(shaped, detail).normalize_or_zero();
                }
                point.n = attachment_normal.lerp(Vec3::from_array(point.n), point.tip)
                    .normalize_or_zero().to_array();
            });
            for vertex in &mut out[start..] {
                let dx = vertex.p[0] - orbit_x;
                let u = dx / eye_width;
                let v = (vertex.p[1] - 1.281 + eye_pitch * dx) / eye_height;
                let weight = vertex.tip;
                // Keep the endpoints of the closure curve at the two resting canthi.
                let x = (u / 0.82).clamp(-1., 1.);
                let seam = -0.14 * (1. - x * x) - lidded * x * (0.20 + 0.13 * x) * (0.55 + 0.45 * x * x);
                let travel = (seam - v) * weight;
                let q = Vec3::from_array(vertex.p);
                vertex.twitch = [
                    0.,
                    eye_height * travel,
                    side * (globe(u, v + travel) - globe(u, v) + 0.0025 * weight),
                ];
                if weight < 1. {
                    let closed_v = v + travel;
                    let follow = ((1.07 - u.hypot(closed_v)) / 0.2).clamp(0., 1.);
                    let closed_depth = side * (q.z + vertex.twitch[2]);
                    vertex.twitch[2] += side * follow * (globe(u, closed_v) + 0.001 - closed_depth).max(0.);
                }
                // Additional convexity at intermediate closures keeps the lid on the cornea.
                vertex.eye_uv_side[1] = side * 0.034 * travel * travel;
                vertex.eye_uv_side[2] = 2.5;
            }
            let upper_arc = (half == 0.) == (side > 0.);
            // The lashes of the upper margin are the species' own length; the shorter hairs of the lower
            // margin belong to the detailed face and go with them (none where the species has no lashes).
            let margin_hair = if upper_arc { m.lash_length } else { 0.010 * detail * (m.lash_length / 0.017).min(1.) };
            if margin_hair > 0. {
                let end = out.len();
                for i in 0..17 {
                    // Sample the hair-bearing side of the upper free margin.
                    let spacing = 0.15 * (2.3 * i as f32).sin()
                        + detail * 0.23 * (1.17 * i as f32).sin();
                    let a = 0.42 + 2.40 * (i as f32 + spacing) / 16.;
                    let (arc, cs) = a.sin_cos();
                    let sn = if upper_arc { arc } else { -arc };
                    let (u, v) = lid_point(0.865, sn, cs);
                    let mut target = orbital_point(u, v);
                    target.z = side * (globe(u, v) + 0.004);
                    let mut root = *out[start..end].iter().filter(|p| p.eye_uv_side[0] > 0.1)
                        .min_by(|a,b| Vec3::from_array(a.p).distance_squared(target)
                            .total_cmp(&Vec3::from_array(b.p).distance_squared(target))).unwrap();
                    let variation = 0.5 + 0.5 * (2.39 * i as f32).sin();
                    if detail > 0. {
                        // Place the follicle on the moving triangle itself. The two arcs
                        // traverse the lid grid in opposite nasal-to-temporal directions.
                        let along = a / PI;
                        let column = (if half == 0. { along } else { 1. - along }) * 64.;
                        let row = (if upper_arc { 0.26 + 0.065 * variation }
                                   else { 0.27 + 0.23 * variation }) * 20.;
                        let cell = start + 6 * (row as usize * 64 + column as usize);
                        let (r, c) = (row.fract(), column.fract());
                        let (tri, w) = if r >= c {
                            (cell, [1. - r, r - c, c])
                        } else {
                            (cell + 3, [1. - c, r, c - r])
                        };
                        let interpolate = |field: fn(&Vertex) -> [f32; 3]| {
                            (0..3).map(|k| Vec3::from_array(field(&out[tri+k])) * w[k]).sum::<Vec3>()
                        };
                        root.p = Vec3::from_array(root.p).lerp(interpolate(|v| v.p), detail).to_array();
                        root.c = Vec3::from_array(root.c).lerp(interpolate(|v| v.c), detail).to_array();
                        root.twitch = Vec3::from_array(root.twitch).lerp(interpolate(|v| v.twitch), detail).to_array();
                        let clearance: f32 = (0..3).map(|k| out[tri+k].eye_uv_side[1] * w[k]).sum();
                        root.eye_uv_side[1] += detail * (clearance - root.eye_uv_side[1]);
                    }
                    let length = margin_hair * (0.55 + 0.45 * arc)
                        * (1. + detail * (-0.16 + 0.86 * variation));
                    let start_pos = Vec3::from_array(root.p);
                    let first = out.len();
                    patch(&mut out, 4, 5, |t, angle| {
                        // At the temporal corner the free hairs recline into the cheek coat.
                        let temporal = detail * (-cs).max(0.).powi(2);
                        let erect = vec3(-0.35*t, sn.signum()*(0.32*t + 0.44*t*t), side*t);
                        let reclined = vec3(-1.12*t, sn.signum()*0.31*t - 0.12*t*t, side*(0.40*t - 0.16*t*t));
                        let free_hair = erect.lerp(reclined, temporal);
                        // Fine lower-lid hairs lie along the cheek and blend into its coat.
                        let lower_nap = if upper_arc { 0. } else { detail };
                        let cheekward = vec3((-0.72 - 0.39*variation)*t, -(0.22 + 0.38*variation)*t, side*(0.69*t - 0.36*t*t));
                        // Upper fringe turns over the margin; individual tips travel with its skin.
                        let upper_nap = if upper_arc { detail * arc } else { 0. };
                        let sweep = 0.42 * (1.17 * i as f32).sin() + 0.18 * cs;
                        let bend = t*t * (0.72 + 0.46*variation);
                        let over_margin = vec3((-0.17 + sweep)*t - 0.42*bend,
                            -0.20*t - (0.84 + 0.36*variation)*bend,
                            side*(1.18*t - 0.73*bend));
                        let axis = start_pos + length * free_hair.lerp(cheekward, lower_nap).lerp(over_margin, upper_nap);
                        // Broader, pale proximal shafts overlap the upper margin. Lower
                        // fibers taper into the cheek rather than tracing a dark rim.
                        let shaft_width = 1. + upper_nap * (0.48 + 0.74 * variation)
                            - lower_nap * (0.18 + 0.16 * variation);
                        let radius = (0.00135 - 0.00076 * detail) * shaft_width * (1. - 0.97*t) * (1. - 0.52*upper_nap*t);
                        // Cross sections follow the swept shaft, including the cheekward hairs.
                        let tangent = (axis - start_pos).try_normalize().unwrap_or(vec3(-0.5, sn.signum()*0.4, side).normalize());
                        let cross = tangent.cross(Vec3::Y).normalize_or_zero();
                        let binormal = cross.cross(tangent);
                        let (s, c) = (angle*TAU).sin_cos();
                        let section = vec3(c,s,0.).lerp(cross*c + binormal*s, detail);
                        (axis + radius * (1. + 0.35 * upper_nap - 0.30 * lower_nap) * section,
                         vec3(0.25,0.19,0.15).lerp(Vec3::from_array(root.c), lower_nap * (0.62 + 0.32*t) + upper_nap * (0.55 + 0.32*t))
                             .lerp(vec3(0.80,0.77,0.71), (0.24 + 0.39*variation) * (upper_nap + 0.55*lower_nap)))
                    });
                    for vertex in &mut out[first..] {
                        vertex.twitch = root.twitch;
                        vertex.eye_uv_side = [0.,root.eye_uv_side[1],2.6];
                    }
                }
            }
        }
    }
    if cheek.is_none() {
        crate::timed("whiskers");
        let follicle = |x: f32, y: f32, side: f32| {
            let (mut lo, mut hi) = (0., 0.35);
            for _ in 0..17 {
                let z = (lo + hi) * 0.5;
                if field(vec3(x, y, z)) < 0. {
                    lo = z
                } else {
                    hi = z
                }
            }
            vec3(x, y, side * lo)
        };
        for side in [-1., 1.] {
            // Supraorbital shafts rise from the brow skin and follow the skull.
            for strand in 0..m.brow_vibrissae {
                let t = strand as f32;
                let root = follicle(orbit_x - 0.052 + 0.038*t, 1.368 + 0.014*t, side);
                let dir = vec3(-0.068 + 0.047*t, 0.092 + 0.022*t, side*(0.112 - 0.020*t));
                vibrissa(&mut out, root, dir, vec3(-0.017, -0.029, side*0.012), 0.0011, m.whisker_dark);
            }
            for row in 0..3 {
                for hair in 0..5 {
                    let t = hair as f32 / 4.;
                    let jitter = ((hair * 7 + row * 11) as f32 * 2.37 + side * 0.83).sin();
                    let r = row as f32;
                    let x = 1.195 + 0.123 * t + 0.010 * (r - 1.);
                    let y = 1.045 + 0.024 * r + 0.013 * t;
                    let root = follicle(x, y, side);
                    let direction = vec3(
                        -0.24 + 0.29 * t,
                        0.075 * (r - 1.) + 0.095 * t + 0.027 * jitter,
                        side * (0.285 + 0.11 * (1. - t) + 0.045 * jitter),
                    );
                    let bend = vec3(-0.09 - 0.04 * t, -0.13 + 0.035 * r + 0.024 * jitter, 0.);
                    let (direction, bend) = (direction * m.whisker_length, bend * m.whisker_length);
                    let strand_start = out.len();
                    vibrissa(&mut out, root, direction, bend, 0.00145, if (hair + row) % 3 == 0 { 0. } else { m.whisker_dark });
                    for v in &mut out[strand_start..] {
                        v.twitch = muzzle_excursion(root, detail).to_array();
                        // Follicle follows the lip; the free shaft responds farther out.
                        v.eye_uv_side = [root.y, ((v.p[2] - root.z) / direction.z).clamp(0., 1.), -3.];
                    }
                }
            }
        }
        // The claw emerges from the distal digit, with the proximal horn buried in fur.
        for (id, b) in rig.bones.iter().enumerate().skip(19) {
            let forward = (b.tip - b.base).normalize();
            let lateral = forward.cross(Vec3::Y).normalize();
            let up = lateral.cross(forward);
            let length = (b.tip - b.base).length().mul_add(0.13, 0.021) * m.claw_length_scale;
            let start = out.len();
            patch(&mut out, 16, 24, |t, v| {
                let (sn, cs) = (v * TAU).sin_cos();
                // Round the worn end across a finite cross section.
                let shaft = (t / 0.8).min(1.);
                let cap = ((t - 0.8) / 0.2).clamp(0., 1.) * PI * 0.5;
                let radius = 0.012 * (1. - 0.46 * shaft) * cap.cos().max(0.);
                let axis = b.tip
                    + forward * (length * (0.9 * shaft - 0.18) + 0.004 * cap.sin())
                    + up * (0.010 - 0.015 * shaft * shaft);
                let height = if sn < 0. { 0.76 } else { 1.20 };
                let color = vec3(0.46, 0.39, 0.32)
                    .lerp(vec3(0.57, 0.50, 0.42), 0.40 * shaft + 0.25 * cap.sin());
                (
                    axis + radius * (lateral * cs * 0.82 + up * sn * height),
                    color,
                )
            });
            for v in &mut out[start..] {
                v.eye_uv_side[2] = -0.5;
                v.bind = [id as f32, id as f32, 0.];
            }
        }
        if m.lip_detail > 0. {
            for side in [-1., 1.] {
                for (tag, x, z, root_y, edge_y, width, depth) in [
                    (-4., 1.380, 0.013, 1.078, 1.050, 0.012, 0.006),
                    (-4., 1.361, 0.010, 1.074, 1.052, 0.006, 0.003),
                    (-5., 1.371, 0.011, 1.018, 1.055, 0.010, 0.004),
                ] {
                    patch_with_section(&mut out, 12, 28, |u, v| {
                        let (sin, cos) = (TAU * v).sin_cos();
                        let cap = ((1. - u) * 8.).clamp(0., 1.).sqrt();
                        let crown = vec3(x + depth * cos * cap + 0.004 * u,
                            root_y + (edge_y - root_y) * u, side*z + width*sin*cap);
                        (crown, vec3(0.80, 0.76, 0.63))
                    }, |v, _, _| v.eye_uv_side[2] = tag);
                }
            }
            #[cfg(feature = "bite-study")]
            patch_with_section(&mut out, 24, 10, |u,v| {
                let (sin,cos)=(TAU*v).sin_cos();
                let r=0.0028*(1.-0.55*u);
                (vec3(1.371+0.26*u, 1.0515-0.06*u*u+r*cos, 0.003+0.26*u+r*sin),
                    vec3(0.43,0.52,0.16))
            }, |v,_,_| v.eye_uv_side[2] = -7.);
        }
    }
    // Carry orbital, nasal and pinna attachments through the same smooth
    // cranial transform as the skin. Normals follow its inverse transpose.
    // Bind all facial tissue and attachments to the skull in the same rest
    // frame. Only the neck transition blends; pinnae retain their own weights.
    crate::timed("face");
    for (i, v) in out.iter_mut().enumerate() {
        // Regions of the face are tested where the vertex lies beside the head. On a posed
        // rabbit, skin off the head is stored elsewhere (see `generate_posed`), so go through the pose.
        let beside_head = match pose {
            Some(pose) if i < pinna_start && carried[i] != 3 => pose[carried[i] as usize].transform_point3(Vec3::from_array(v.p)) - head_shift,
            _ => Vec3::from_array(v.p),
        };
        let off_neck = pose.is_some() && i < pinna_start && !matches!(carried[i], 2 | 3);
        let [x, y, z] = beside_head.to_array();
        let lid_fur = v.eye_uv_side[2] == 2.5;
        if m.face_marks > 0. && x > 0.84 && y > 1.09 && (i < skin_count || lid_fur) {
            // Small brown remnants in the white winter morph (L. timidus).
            // Evaluate in the same rest frame for facial skin and mobile lids.
            let brow = ((x - orbit_x + 0.02) / 0.062).powi(2)
                + ((y - 1.365 + 0.13 * (x - orbit_x)) / 0.028).powi(2)
                + ((z.abs() - 0.218) / 0.084).powi(2);
            let nose = ((x - 1.402) / 0.085).powi(2)
                + ((y - nostril_height(z) - 0.012) / 0.019).powi(2) + (z / 0.054).powi(2);
            let fur = if lid_fur { v.eye_uv_side[0] } else { 1. };
            v.c = Vec3::from_array(v.c)
                .lerp(vec3(0.30, 0.19, 0.12), m.face_marks * (fur * (0.35 * (-brow).exp()).max((-nose).exp()) * ((y - 1.09) / 0.02).clamp(0., 1.)))
                .to_array();
        }
        if i < skin_count {
            v.twitch = muzzle_excursion(beside_head, detail).to_array();
        }
        if v.bind[1] != 0. {
            continue;
        }
        if off_neck {
            // Limbs and trunk of a posed rabbit are bound where the bones stand, by the caller.
        } else if i >= skin_count || (x > 0.58 && y > 1.12) || (x > 0.74 && y > 0.92) {
            v.bind = [3., 3., 0.];
        } else if x > 0.52 && y > 0.88 {
            let t = ((x - 0.52) / 0.22).clamp(0., 1.) * ((y - 0.88) / 0.12).clamp(0., 1.);
            v.bind = [2., 3., t * t * (3. - 2. * t)];
        }
        if i < skin_count {
            let eu = ear_unseat(m, beside_head, z.signum());
            if eu.y > EAR_ROOT.y - 0.03 {
                let d = ((eu.x - EAR_ROOT.x) / 0.115).powi(2) + ((eu.z.abs() - EAR_ROOT.z) / 0.090).powi(2);
                let cuff = 0.32 * (-1.6 * d).exp() * ((eu.y - (EAR_ROOT.y - 0.03)) / 0.11).clamp(0., 1.);
                if cuff > 0.001 {
                    v.bind = [3., if z < 0. { 4. } else { 5. }, cuff];
                }
            }
            // Rest-space coordinates drive fine creases continuously on the skin.
            v.eye_uv_side = [z, y, 3. + ((x - 1.25) / 0.03).clamp(0., 1.)];
            if m.lip_detail > 0. && x > 1.29 && z.abs() < 0.12 && y < 1.08 {
                let gap = oral_recess(vec3(x,y,z)).abs();
                // Signed depth from the intact skin follows the curved lip margin around each side.
                let inside = (-outer_skin(vec3(x, y, z)) / 0.005).clamp(0., 1.);
                // The floor and roof turn toward the opposing lip before they recede
                // behind the muzzle silhouette. Keep these facing surfaces hairless.
                let facing = ((v.n[1].abs() - 0.50) / 0.42).clamp(0., 1.);
                let inner_wall = (inside * inside * (3. - 2. * inside))
                    .max(facing * facing * (3. - 2. * facing));
                let lining = inner_wall * (1. - gap / 0.003).clamp(0.,1.) * m.lip_detail;
                let bare = inner_wall * (1. - gap / 0.008).clamp(0.,1.) * m.lip_detail;
                v.tip = -bare;
                let depth = ((1.395 - x) / 0.068).clamp(0., 1.);
                let mucosa = vec3(0.43, 0.24, 0.22).lerp(vec3(0.24, 0.105, 0.10), depth);
                v.c = Vec3::from_array(v.c).lerp(mucosa, lining).to_array();
                v.twitch = (Vec3::from_array(v.twitch) * (1. - bare)).to_array();
            }
        }
        if i < skin_count && z.abs() > 0.16 {
            let d = (((x - orbit_x) / 0.105).powi(2)
                + ((y - 1.281 + eye_pitch * (x - orbit_x)) / 0.070).powi(2))
            .sqrt();
            let outer = ((orbit_x - x) / 0.085).clamp(0., 1.);
            let fade = ((2.0 - d) / 0.85).clamp(0., 1.) * outer;
            if fade > 0. {
                v.eye_uv_side = [fade, (y - 1.281) / 0.070, 2.];
            }
            if d < 1.42 {
                let ramp = ((d - 0.70) / 0.72).clamp(0., 1.);
                v.tip = ramp * ramp * (3. - 2. * ramp) - 1.;
            }
        }
    }
    if let Some(points) = cheek {
        cranial_transform(&mut out, m);
        if m.ear_carriage > 0. {
            let triangles = points.chunks_exact(9).map(|t| std::array::from_fn(|i| {
                Vec3::from_array(std::array::from_fn(|j| f32::from_bits(t[3*i+j])))
            }));
            fit_cheek(triangles, &mut out, m, &rig.bones[5]);
        }
        return (out, skin_count, pinna_start, carried);
    }
    crate::timed("head");
    // The eye is resized about the corneal apex of the undeformed head.
    let apex = out.iter().filter(|v| v.eye_uv_side[2].abs() == 1.)
        .map(|v| v.p[2].abs()).fold(0., f32::max);
    let eye = (apex > 0.).then(|| vec3(orbit_x, 1.281, apex));
    match pose {
        Some(pose) => {
            // The same, with every vertex taken beside the head and put back afterwards.
            let mut beside = out[..pinna_start].to_vec();
            for (v, &by) in beside.iter_mut().zip(&carried) {
                if by == 3 { continue; }
                v.p = (pose[by as usize].transform_point3(Vec3::from_array(v.p)) - head_shift).to_array();
                v.n = pose[by as usize].transform_vector3(Vec3::from_array(v.n)).to_array();
            }
            let before: Vec<Vec3> = beside.iter().map(|v| Vec3::from_array(v.p)).collect();
            let edit = surface.as_mut().and_then(|s| s.head.as_mut());
            deform_head_local(&mut beside, m, false, eye, edit);
            let tail_surface = volumes.iter().find(|v| v.bone == 18);
            for (((v, moved), &by), from) in out.iter_mut().zip(beside).zip(&carried).zip(before) {
                if by == 3 { *v = moved; continue; }
                blend_head_surface(v, moved, from, head_shift, pose[by as usize], back[by as usize]);
                if by == 18 {
                    let tail = &rig.bones[18];
                    let axis = tail.tip - tail.base;
                    let along = (Vec3::from_array(v.p) - tail.base).dot(axis) / axis.length_squared();
                    // At equal distances the smooth union raises the skin by
                    // k/4 above each surface. Fade the tail across this seam.
                    let gap = tail_surface.unwrap().distance(Vec3::from_array(v.p));
                    let seam = 1. - (gap / (0.053 * 0.25)).clamp(0., 1.);
                    let t = (2. * along).clamp(0., 1.) * seam;
                    v.bind = [0., 18., t * t * (3. - 2. * t)];
                }
            }
        }
        None => deform_head_about(&mut out[..pinna_start], m, false, eye),
    }
    // Socket cuts, facial markings and skull maps above are pointwise.
    // Ear pressure below queries actual triangles, including their winding.
    let (mut out, carried, pinna_start, skin_count) = if let Some(indices) = corners {
        let start = indices.len();
        let end = start + (skin_count - pinna_start);
        let mut mesh = Vec::with_capacity(start + (out.len() - pinna_start));
        let mut bones = Vec::with_capacity(start);
        for &offset in indices {
            let i = (offset as usize - 1) / 10;
            mesh.push(out[i]);
            bones.push(carried[i]);
        }
        mesh.extend_from_slice(&out[pinna_start..]);
        (mesh, bones, start, end)
    } else {
        (out, carried, pinna_start, skin_count)
    };
    crate::timed("cheek");
    cranial_transform(&mut out[pinna_start..skin_count], m);
    if m.ear_carriage > 0. {
        let (body, ears) = out[..skin_count].split_at_mut(pinna_start);
        fit_cheek(cheek_triangles(body, &carried), ears, m, &rig.bones[5]);
    }
    deform_head_about(&mut out[skin_count..], m, false, eye);
    (out, skin_count, pinna_start, carried)
}
// Only the pre-ear field has this compact layout: chart and chart_n still
// equal p and n, and all attachments are zero. Keep exact float bits even
// at split seams. A small direct table limits the cost of indexing corners.
// Only compact surface records participate. Their order and the set of
// points held by the cage depend on the field and pose, not face sliders.
pub(crate) struct HeadEdit<'a> {
    pub previous: &'a [u32],
    pub changed: u32,
    pub output: Vec<u32>,
    pub reused: usize,
}

pub(crate) struct Surface<'a> {
    pub head: Option<HeadEdit<'a>>,
    pub input: &'a [u32],
    pub output: Vec<u32>,
}
impl<'a> Surface<'a> {
    fn store(&mut self, vertices: &[Vertex], carried: &[u8]) {
        let mut recent = vec![0usize; 65536];
        let mut indices = Vec::with_capacity(vertices.len());
        let mut data = vec![vertices.len() as u32];
        for (v, &bone) in vertices.iter().zip(carried) {
            let [x,y,z] = v.p.map(f32::to_bits);
            let slot = ((x ^ y.rotate_left(13) ^ z.rotate_left(24)).wrapping_mul(0x9e3779b9) >> 16) as usize;
            let mut record = [0; 10];
            record[..3].copy_from_slice(&v.p.map(f32::to_bits));
            record[3..6].copy_from_slice(&v.n.map(f32::to_bits));
            record[6..9].copy_from_slice(&v.c.map(f32::to_bits));
            record[9] = bone as u32;
            let offset = &mut recent[slot];
            if *offset == 0 || data[*offset..*offset+10] != record {
                *offset = data.len();
                data.extend(record);
            }
            indices.push(*offset as u32);
        }
        data.extend(indices);
        self.output = data;
    }
    fn restore(&self) -> Option<(Vec<Vertex>,Vec<u8>,&'a [u32])> {
        let count = *self.input.first()? as usize;
        if count == 0 || count > 1_500_000 || count % 3 != 0 { return None; }
        let (data, indices) = self.input.split_at(self.input.len().checked_sub(count)?);
        let records = data.get(1..)?;
        if records.len() % 10 != 0 || records.len() / 10 > count ||
            indices.iter().any(|&i| i == 0 || (i - 1) % 10 != 0 || i as usize >= data.len()) {
            return None;
        }
        let mut vertices = Vec::with_capacity(records.len() / 10);
        let mut carried = Vec::with_capacity(records.len() / 10);
        for r in records.chunks_exact(10) {
            if r[9] >= 37 || matches!(r[9], 4 | 5) { return None; }
            let xyz = |i: usize| Vec3::new(f32::from_bits(r[i]), f32::from_bits(r[i+1]), f32::from_bits(r[i+2]));
            vertices.push(vertex(xyz(0),xyz(3),xyz(6)));
            carried.push(r[9] as u8);
        }
        Some((vertices,carried,indices))
    }
}

pub(crate) fn cheek_triangles<'a>(body: &'a [Vertex], carried: &'a [u8]) -> impl Iterator<Item=[Vec3;3]> + 'a {
    body.chunks_exact(3).enumerate().filter_map(move |(i, tri)| {
        if carried.get(3*i).is_some_and(|&by| by != 3) || tri[0].p[2] < 0. { return None; }
        Some(std::array::from_fn(|i| Vec3::from_array(tri[i].p)))
    })
}

/// Fit one symmetric arch to the two blades. The anatomical fold already
/// clears the temple. Three landmarks there do not capture the convexity
/// lower down on an independently chosen cheek. Work in head space before
/// seating the rig, so the same shape reaches the preview and the exporter.
fn fit_cheek(triangles: impl Iterator<Item=[Vec3;3]>, ears: &mut [Vertex], m: &Morphology, pivot: &crate::skeleton::Bone) {
    // The material coordinate survives twisting, unlike world height.
    let bow = |u: f32| {
        let t = ((u - 0.19) / 0.25).min((0.87 - u) / 0.27).clamp(0., 1.);
        t * t * (3. - 2. * t)
    };
    let mut points: Vec<_> = ears.iter()
        .filter(|v| v.p[2] > 0. && bow(v.eye_uv_side[1]) > 0.5)
        .map(|v| Vec3::from_array(v.p)).collect();
    points.sort_unstable_by(|a,b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)).then(a.z.total_cmp(&b.z)));
    points.dedup();
    // Test the swivel and pitch envelope in skull coordinates. A resting
    // blade may just clear the cheek, then turn its leading edge into it.
    let axis = (pivot.tip - pivot.base).normalize_or(Vec3::Y);
    let mut samples: Vec<_> = points.iter().map(|&p| (p, true)).collect();
    for swivel in [-0.18, 0.18] {
        for pitch in [-0.21, 0., 0.21] {
            let rotation = glam::Quat::from_rotation_z(pitch) * glam::Quat::from_axis_angle(axis, swivel);
            for &p in &points {
                samples.push((pivot.base + rotation * (p - pivot.base), false));
            }
        }
    }
    samples.sort_unstable_by(|a,b| a.0.x.total_cmp(&b.0.x));
    let mut rest = f32::INFINITY;
    let mut gap = f32::INFINITY;
    for [a,b,c] in triangles {
        let lo = a.min(b).min(c);
        let hi = a.max(b).max(c);
        let ab = b-a;
        let ac = c-a;
        let det = ab.cross(ac).z;
        if det.abs() < 1e-12 { continue; }
        let first = samples.partition_point(|(p, _)| p.x < lo.x);
        for &(p, static_pose) in &samples[first..] {
            if p.x > hi.x { break; }
            if p.y < lo.y || p.y > hi.y { continue; }
            let d = p-a;
            let s = d.cross(ac).z / det;
            let t = ab.cross(d).z / det;
            if s >= 0. && t >= 0. && s+t <= 1. {
                let distance = d.z - s*ab.z - t*ac.z;
                gap = gap.min(distance);
                if static_pose { rest = rest.min(distance); }
            }
        }
    }
    // Allow the small inward sweep at release without moving the whole
    // ear outwards. Fade this allowance for intermediate carriage.
    // Keep the established paw path on cheeks already clear at rest.
    let need = ((0.003 - rest) / 0.005).clamp(0., 1.);
    let lift = (0.003 - gap).clamp(0., 0.035) * m.ear_carriage * need * need * (3. - 2. * need);
    if lift == 0. { return; }
    for v in ears {
        let u = v.eye_uv_side[1];
        if bow(u) == 0. { continue; }
        let shift = lift * v.p[2].signum();
        v.p[2] += shift * bow(u);
        // Approximate the tangent of the hanging blade along -Y.
        let slope = shift * (bow(u+0.001)-bow(u-0.001)) / (0.002 * ear_span(m));
        let n = Vec3::from_array(v.n);
        v.n = (n + Vec3::Y * (slope * n.z)).normalize_or_zero().to_array();
        v.groom[2] -= slope * v.groom[1];
    }
}

/// Where the material at a rostral position of the head of family `from` lies on
/// the head of family `to`. All families move the same rest points, so stations found
/// this way are homologous. Sampled on the flank at mid height.
pub(crate) fn station(from: usize, to: usize, x: f32) -> f32 {
    let (from, to) = (&FAMILIES[from], &FAMILIES[to]);
    let at = |x: f32| vec3(x, 1.25, 0.15);
    let (mut lo, mut hi) = (0.2_f32, 1.8_f32);
    for _ in 0..40 {
        let mid = 0.5 * (lo + hi);
        if sculpted_point(at(mid), &from.cage, from.nose).x < x { lo = mid } else { hi = mid }
    }
    sculpted_point(at(0.5 * (lo + hi)), &to.cage, to.nose).x
}

fn sculpted_point(p: Vec3, cage: &family::HeadCage, nose_weight: f32) -> Vec3 {
    let u = ((p.x - 0.63) / 0.79).clamp(0., 1.);
    let v = ((p.y - 0.98) / 0.56).clamp(0., 1.);
    let a = 1. - u;
    let b = 1. - v;
    // Extend the last Bezier tangent through the lip tips. Switching to unit
    // slope at this plane stamped its contour into the muzzle normals.
    let beyond = ((p.x - 1.42) / 0.79).max(0.);
    let rows = [a * a * a, 3. * u * a * a, 3. * u * u * a - 3. * beyond,
        u * u * u + 3. * beyond];
    let mut q = Vec3::ZERO;
    for (row, w) in cage.iter().zip(rows) {
        q += w
            * (b * b * Vec3::from_array(row[0])
                + 2. * b * v * Vec3::from_array(row[1])
                + v * v * Vec3::from_array(row[2]));
    }
    q.x += (p.x - 0.63).min(0.);
    q.y += p.y - (0.98 + 0.56 * v);
    q.z *= p.z / 0.30;
    let tip = ((p.x - 1.23) / 0.20).clamp(0., 1.);
    let tip = nose_weight * tip * tip * (3. - 2. * tip);
    q.x += tip * 0.28 * (p.y - 1.065);

    // The hare carries orbital width into the forehead and posterior cheek.
    // Taper the upper muzzle separately from the paired lip pads lower down.
    // All features, including the eye and its supporting skin, share this map.
    if nose_weight > 0. {
        let section = |x: f32, y: f32, length: f32, height: f32| {
            (-((p.x - x) / length).powi(2) - ((p.y - y) / height).powi(2)).exp()
        };
        let orbit = section(0.99, 1.32, 0.20, 0.16);
        let bridge = section(1.235, 1.265, 0.135, 0.125);
        let cheek = section(0.96, 1.15, 0.18, 0.105);
        let muzzle = section(1.32, 1.105, 0.17, 0.13);
        q.z += p.z * 0.72 * nose_weight * (0.06 * orbit - 0.09 * bridge
            + 0.08 * cheek - 0.08 * muzzle);
        q.y -= nose_weight * 0.008 * bridge;
        q.x -= nose_weight * 0.026 * cheek;

        // Tuck the rostral underside beneath the paired lip pads; leave
        // the closed lip seam and the bridge fixed. Ease back into the jaw
        // over a longer span than the small chin at the front.
        let below_lip = ((1.053 - p.y) / 0.104).clamp(0., 1.);
        let underside = below_lip * below_lip * (3. - 2. * below_lip);
        let jaw_front = (-((p.x - 1.28) / 0.23).powi(2)).exp();
        let chin = nose_weight * underside * jaw_front;
        q.y += 0.036 * chin;
        q.x -= 0.027 * chin;
        q.z -= 0.16 * p.z * chin;
    }

    let smooth = |x: f32| {
        let t = x.clamp(0., 1.);
        t * t * (3. - 2. * t)
    };
    p.lerp(q, smooth((p.y - 0.72) / 0.27) * smooth((p.x - 0.12) / 0.36))
}

pub fn cranial_transform(vertices: &mut [Vertex], m: &Morphology) {
    if m.ear_carriage <= 0. { return deform_head(vertices, m, true); }
    let built: Vec<f32> = vertices.iter().map(|v| ear_unseat(m, Vec3::from_array(v.p), if v.p[2] < 0. { -1. } else { 1. }).y).collect();
    deform_head(vertices, m, true);
    hang(vertices, &built, m);
}

/// Where the fold of a hanging ear begins, as a height in the ear as it is built, and the
/// length of ear the fold takes. A lop's ear is the same blade as a standing ear: its
/// cartilages do not lock at the base (a gap of 3 to 5 mm between the tragus and the annular
/// cartilage, Keeble 2023, In Practice 45(2):87-99), so the ear folds outward there and the
/// blade beyond hangs. The fold is a bend with a radius, for skin and coat cover it.
const FOLD_FROM: f32 = 1.375;
/// The fold starts flush from the crown and finishes above the free blade.
const FOLD_TIGHT: f32 = 0.045;
const FOLD_WIDE: f32 = 0.19;
/// The turn of a fully hanging ear, draping softly beside the cheek instead of flaring outward.
const FOLD_TURN: f32 = 2.76;
/// A standing ear leans back; hanging, the blade comes forward to hang upright behind the eye.
const FOLD_FORWARD: f32 = 0.56;
/// The hanging blade is also turned about its own length, so that its hollow faces the cheek
/// and the furred back of the ear faces outward and forward: from the front a lop shows the
/// backs of its ears. As far as a widened ear still clears a widened cheek.
const FOLD_TWIST: f32 = -1.30;

/// How far the cheek may stand out beyond the ear's root before the fold must reach further.
const FOLD_CLEARS: f32 = 0.018;

/// The turn of the ear where it has turned through `angle` of its fold.
fn fold_at(side: f32, angle: f32) -> glam::Mat3 {
    let share = angle / FOLD_TURN;
    glam::Mat3::from_rotation_z(FOLD_FORWARD * share) * glam::Mat3::from_rotation_x(side * angle)
}

/// The angle the ear has turned through at the height `y` of the ear as built.
pub(crate) fn fold_turn(m: &Morphology, y: f32) -> f32 {
    let ease = |t: f32| { let t = t.clamp(0., 1.); t * t * (3. - 2. * t) };
    let level = 1.50;
    let t2 = ((y - FOLD_FROM - FOLD_TIGHT) / FOLD_WIDE).clamp(0., 1.);
    let continuous = 1. - (1. - t2).powf(1.85);
    let h = m.ear_carriage.clamp(0., 1.);
    let root = ease((y - FOLD_FROM) / FOLD_TIGHT);
    let base = h * (level * root + (FOLD_TURN - level) * continuous);
    // A partially supported ear first rises off the crown. Spread the
    // remaining turn over its free length instead of hinging a flat blade.
    let u = ((y - FOLD_FROM) / (ear_span(m) * (1. - EAR_EMBED))).clamp(0., 1.);
    // Same terminal angle and mean turn. Blend linear and cubic profiles
    // so curvature stays positive even at the ends of the free blade.
    let blade = 0.35 * u + 0.65 * ease(u);
    base + 4. * h * (1. - h) * root * (0.82 * blade - 0.33)
}

/// The whole turn of the ear on one side, for what lies along the blade. Nothing at carriage 0.
#[allow(dead_code)]
pub(crate) fn fold_of(m: &Morphology, side: f32) -> glam::Mat3 {
    let angle = fold_turn(m, f32::INFINITY);
    if angle <= 0. { return glam::Mat3::IDENTITY; }
    fold_at(side, angle)
}

/// Bend standing ears, already seated on the head, into hanging ears. `built` is the height
/// of each vertex in the ear as built, which says how far along the ear it is. The ear's
/// middle line is carried to the head like the ear itself, then walked from the root to the
/// tip, each step turned about the head's long axis by the angle of the fold so far; a vertex
/// keeps its place beside the middle line, turned by the same angle.
fn hang(vertices: &mut [Vertex], built: &[f32], m: &Morphology) {
    const STEPS: usize = 96;
    for side in [-1., 1.] {
        let mut line: Vec<Vertex> = (0..=STEPS).map(|k| {
            let u = k as f32 / STEPS as f32;
            Vertex { p: ear_seat(m, ear_center(m, u, side), side).to_array(), ..bytemuck::Zeroable::zeroed() }
        }).collect();
        deform_head(&mut line, m, true);
        let straight: Vec<Vec3> = line.iter().map(|v| Vec3::from_array(v.p)).collect();
        let heights: Vec<f32> = (0..=STEPS).map(|k| ear_center(m, k as f32 / STEPS as f32, side).y).collect();
        // The fold reaches out as far as the cheek is wide: sample the cheek and temple ahead of the ear's root.
        let mut cheek = [
            Vertex { p: [0.66, 1.14, side * 0.16], ..bytemuck::Zeroable::zeroed() },
            Vertex { p: [0.74, 1.18, side * 0.17], ..bytemuck::Zeroable::zeroed() },
            Vertex { p: [0.82, 1.18, side * 0.18], ..bytemuck::Zeroable::zeroed() },
        ];
        deform_head(&mut cheek, m, false);
        let cheek_z = cheek.iter().map(|v| v.p[2] * side).fold(f32::NEG_INFINITY, f32::max);
        let beyond = cheek_z - straight[0].z * side + 0.42 * m.ear_width;
        let run = Vec3::Z * side * m.ear_carriage.clamp(0., 1.) * (beyond - FOLD_CLEARS).max(0.);
        let turn = |angle: f32| fold_at(side, angle);
        let mut walked = vec![straight[0]];
        for k in 1..=STEPS {
            let middle = fold_turn(m, (heights[k - 1] + heights[k]) / 2.);
            walked.push(walked[k - 1] + turn(middle) * (straight[k] - straight[k - 1]));
        }
        // Ease cheek clearance down the cheek: the root stays against the temple, behind the eye.
        let bent: Vec<Vec3> = walked.iter().zip(&heights).map(|(&p, &y)| { let t = ((y - FOLD_FROM) / m.ear_fold_ease).clamp(0., 1.); p + run * t * t * (3. - 2. * t) }).collect();
        for (v, &y) in vertices.iter_mut().zip(built) {
            if v.p[2] * side < 0. { continue; }
            let k = heights.partition_point(|&h| h <= y).clamp(1, STEPS);
            let t = ((y - heights[k - 1]) / (heights[k] - heights[k - 1])).clamp(0., 1.);
            let angle = fold_turn(m, y);
            // Keep the opening visible while the ear is held out. The
            // full inward roll belongs to the blade resting on the cheek.
            let h = m.ear_carriage.clamp(0., 1.);
            let twist = FOLD_TWIST * angle / FOLD_TURN * h * h;
            let turned = turn(angle) * glam::Mat3::from_rotation_y(side * twist);
            let p = bent[k - 1].lerp(bent[k], t) + turned * (Vec3::from_array(v.p) - straight[k - 1].lerp(straight[k], t));
            v.p = p.to_array();
            v.n = (turned * Vec3::from_array(v.n)).to_array();
            v.groom = (turned * Vec3::from_array(v.groom)).to_array();
        }
    }
}

pub(crate) fn deform_head(vertices: &mut [Vertex], m: &Morphology, pinna: bool) {
    deform_head_about(vertices, m, pinna, None);
}

/// Resize the surroundings of the eye at `centre` (mirrored to the side of
/// `p`) by `scale`: uniform within the lids, easing to nothing in the cheek.
/// Round the eye: within `EYE_LIDS` of its middle lie the globe and the lids, and by `EYE_REACH`
/// the cheek and the brow are the head's own again.
const EYE_LIDS: f32 = 0.075;
/// Length over height of the eye's mesh as the generator builds it, before any head's map.
const EYE_ASPECT_BUILT: f32 = 1.36;
/// Length over height of the eye's mesh carried as one piece: that of the mountain hare's eye,
/// which was set against photographs (1.11). A dwarf rabbit's eye in profile reads 1.0 to 1.1.
const EYE_ASPECT: f32 = 1.1;
const EYE_REACH: f32 = 0.175;

fn resized_eye(p: Vec3, centre: Vec3, scale: f32) -> Vec3 {
    const LIDS: f32 = EYE_LIDS;
    const REACH: f32 = EYE_REACH;
    let c = vec3(centre.x, centre.y, centre.z * p.z.signum());
    let t = ((p.distance(c) - LIDS) / (REACH - LIDS)).clamp(0., 1.);
    c + (p - c) * (scale + (1. - scale) * t * t * (3. - 2. * t))
}

/// Take vertices of the head as the generator builds it (the same for every rabbit) to the
/// head of `m`: through the cage of each family and on to that family's table of sections,
/// mixed by the families' shares. Below the jaw and behind the head the cages leave points
/// where they are. `chart` gets the place on the head the coat's regions were drawn on.
///
/// `pinna`: the vertices are an ear, which is seated on the scalp and carried rigidly above it.
/// `eye`: corneal apex of the head as built, where `Morphology::eye_scale` applies.
pub(crate) fn deform_head_about(vertices: &mut [Vertex], m: &Morphology, pinna: bool, eye: Option<Vec3>) {
    deform_head_local(vertices, m, pinna, eye, None)
}

fn deform_head_local(vertices: &mut [Vertex], m: &Morphology, pinna: bool, eye: Option<Vec3>,
                     mut edit: Option<&mut HeadEdit<'_>>) {
    let muzzle = std::cell::Cell::new(false);
    let tracking = edit.is_some();
    let shares = m.head_weights;
    let smooth = |t: f32| t * t * (3. - 2. * t);
    // Each family is carried to its own table, then the results are
    // mixed, so a mix stays the straight blend of its ends.
    let carried = |heads: &[HeadSections; family::COUNT], f: usize, p: Vec3| {
        let family = &FAMILIES[f];
        let q = sculpted_point(p, &family.cage, family.nose);
        // with_muzzle_length starts at station 8. Catmull-Rom uses
        // i-1..i+2. Track every family and all six Jacobian samples.
        if tracking && q.x >= family.reference.x[6] { muzzle.set(true); }
        family.reference.map(&heads[f], q)
    };
    let mixed = |heads: &[HeadSections; family::COUNT], p: Vec3| {
        let mut present = (0..family::COUNT).filter(|&f| shares[f] > 0.);
        let first = present.next().expect("a head has a share of some family");
        let Some(second) = present.next() else { return carried(heads, first, p) };
        let mut sum = shares[first] * carried(heads, first, p) + shares[second] * carried(heads, second, p);
        let mut total = shares[first] + shares[second];
        for f in present {
            sum += shares[f] * carried(heads, f, p);
            total += shares[f];
        }
        sum / total
    };
    // At the insertion, cartilage follows the very same map as scalp.
    // Ease into rigid translation above the cup to retain the blade shape.
    let carry = |heads: &[HeadSections; family::COUNT], point: Vec3| {
        let sculpt = |p: Vec3| mixed(heads, p);
        if !pinna { return sculpt(point); }
        let side = point.z.signum();
        let built = ear_unseat(m, point, side);
        let root = ear_seat(m, vec3(EAR_ROOT.x, EAR_ROOT.y, side * EAR_ROOT.z), side);
        let side_scale = 1. - 0.35 * m.ear_side.clamp(0., 1.);
        // Blend across the whole recessed cup. A short transition near
        // the crown pinches the underside into a stalk on side-set discs.
        let recess = 0.081 * m.ear_side.min(m.ear_disc).clamp(0., 1.);
        let free = smooth(((built.y - (EAR_ROOT.y - 0.015 - recess))
            / (0.065 * side_scale + recess)).clamp(0., 1.));
        let rigid = point + (sculpt(root) - root);
        if free >= 1. { return rigid; }
        // Sample the scalp gradient on the centreline, so width keys
        // still interpolate exactly for every vertex of a given ring.
        let axis = ear_seat(m, vec3(EAR_ROOT.x, built.y, side * EAR_ROOT.z), side);
        let h = 0.001;
        let tangent = (sculpt(axis + Vec3::X * h)
            - sculpt(axis - Vec3::X * h)) / (2. * h);
        let center = sculpt(axis);
        let seated = center + tangent * (point.x - axis.x)
            + Vec3::Z * (center.z / axis.z) * (point.z - axis.z);
        seated.lerp(rigid, free)
    };
    // The cage and the table of a short head shorten everything along the head, the eye with
    // it, and leave a tall narrow eye. Where the species asks (`Morphology::eye_whole`) the eye
    // and its lids are carried as one piece instead: turned the way the head's map turns them at
    // the eye, with the area of the opening the map gives it there, and with the proportions of
    // `EYE_ASPECT`, and with the relief of the family's first head (below). The surrounding skin
    // eases from that back to the head's own map, over the same distances as `resized_eye`.
    let whole = eye.filter(|_| m.eye_whole > 0.).map(|c| {
        let h = 0.002;
        let column = |axis: Vec3| (carry(&m.heads, c + h * axis) - carry(&m.heads, c - h * axis)) / (2. * h);
        let (along, up) = (column(Vec3::X), column(Vec3::Y));
        let mut turn = glam::Mat3::from_cols(along, up, column(Vec3::Z));
        for _ in 0..12 { turn = (turn + turn.inverse().transpose()) * 0.5; }
        let stretch = (EYE_ASPECT / EYE_ASPECT_BUILT).sqrt();
        // The relief round the eye is not in the head as built: on the hare's head the lower lid
        // and the cheek stand out beyond the cornea until the table draws each height in by its
        // own amount. So the piece keeps the relief of the head its family starts from
        // (`Family::start`): what that head's map adds to its own straight part at the eye.
        let starts = family::starts();
        let first = |axis: Vec3| (carry(&starts, c + h * axis) - carry(&starts, c - h * axis)) / (2. * h);
        let straight = glam::Mat3::from_cols(first(Vec3::X), first(Vec3::Y), first(Vec3::Z));
        (c, carry(&m.heads, c) - m.eye_depth * Vec3::Z, glam::Mat3::from_rotation_y(m.eye_forward.to_radians()) * turn * (along.length() * up.length()).sqrt() * glam::Mat3::from_diagonal(vec3(stretch, 1. / stretch, 1.)),
            starts, carry(&starts, c), straight, straight.inverse())
    });
    // The chart keeps the eye at the size the coat was drawn for.
    let compact_lip = (m.lip_detail - family::detail(&shares)).max(0.);
    let map = |point: Vec3| {
        let from = match eye {
            Some(c) if m.eye_scale != 1. => resized_eye(point, c, m.eye_scale),
            _ => point,
        };
        let mut carried = carry(&m.heads, from);
        // The compact muzzle keeps a narrow nasal rim above two full lip
        // pads. Work in the same coordinates as the nostril and oral cuts
        // so the Jacobian carries normals and sniff motion along with them.
        if compact_lip > 0. && from.x > 1.23 && !pinna {
            let front = compact_lip * smooth(((from.x - 1.23) / 0.16).clamp(0., 1.));
            let z = from.z.abs();
            let rim = (-((from.y - 1.121) / 0.049).powi(2) - (z / 0.115).powi(4)).exp();
            // Displace from the shared landmark, never scale an already
            // blended width (that would make a half mix nonlinear).
            carried.z -= 0.13 * from.z * front * rim;
            carried.y += front * rim * (0.15 * (z.hypot(0.008) - 0.008) - 0.005);
            let pad = (-((from.y - 1.075) / 0.041).powi(2) - ((z.hypot(0.01) - 0.067) / 0.051).powi(2)).exp();
            carried.x += 0.012 * front * pad;
        }
        let Some((c, to, linear, starts, started, straight, back)) = &whole else { return carried };
        let (c, to, linear) = (*c, *to, *linear);
        let side = vec3(1., 1., if point.z < 0. { -1. } else { 1. });
        let t = (((point * side).distance(c) - EYE_LIDS) / (EYE_REACH - EYE_LIDS)).clamp(0., 1.);
        if t >= 1. { return carried; }
        let built = from * side - c;
        let relief = *back * (carry(starts, c + built) - *started - *straight * built);
        let piece = (to + linear * (built + relief)) * side;
        carried.lerp(piece, m.eye_whole * (1. - smooth(t)))
    };
    let charts = family::charts();
    // The same lattice intersection occurs at multiple corners. Only
    // position determines the local frame; the normal and twitch vector
    // may differ at a seam. Keep the cache local to this particular map.
    type HeadFrame = ([u32; 3], [f32; 3], [f32; 3], glam::Mat3, glam::Mat3, bool);
    let mut frames = vec![None::<HeadFrame>; 2048];
    for v in vertices {
        let p = Vec3::from_array(v.p);
        // Where the cages take hold (`sculpted_point`). Elsewhere a vertex stays as it is.
        let hold = smooth(((p.y - 0.72) / 0.27).clamp(0., 1.)) * smooth(((p.x - 0.12) / 0.36).clamp(0., 1.));
        if hold <= 0. {
            v.chart = v.p;
            v.n = Vec3::from_array(v.n).normalize_or_zero().to_array();
            continue;
        }
        // Cover both the globe and the support of its local linear map.
        // The latter can also depend on the muzzle through the eye centre.
        let near_eye = tracking && eye.is_some_and(|c| {
            let d = (p.abs() - c.abs()).length();
            d <= EYE_REACH + 0.001
        });
        if let Some(e) = edit.as_mut() {
            let at = e.output.len();
            if let Some(old) = e.previous.get(at..at+13) {
                if e.changed & old[0] == 0 {
                    let xyz = |i: usize| std::array::from_fn(|k| f32::from_bits(old[i+k]));
                    v.p = xyz(1);
                    v.n = xyz(4);
                    v.chart = xyz(7);
                    v.twitch = xyz(10);
                    e.output.extend_from_slice(old);
                    e.reused += 1;
                    continue;
                }
            }
        }
        let key = v.p.map(f32::to_bits);
        let hash = key[0] ^ key[1].rotate_left(13) ^ key[2].rotate_left(24);
        let slot = (hash.wrapping_mul(0x9e3779b9) >> 21) as usize;
        let (_, to, chart, jac, normal, nose) = match frames[slot] {
            Some(entry @ (at, ..)) if at == key => entry,
            _ => {
                muzzle.set(false);
                let h = 0.0005;
                let column = |axis: Vec3| (map(p + h * axis) - map(p - h * axis)) / (2. * h);
                let jac = glam::Mat3::from_cols(column(Vec3::X), column(Vec3::Y), column(Vec3::Z));
                let entry = (key, map(p).to_array(), carry(&charts, p).to_array(), jac, jac.inverse().transpose(), muzzle.get());
                frames[slot] = Some(entry);
                entry
            }
        };
        v.p = to;
        v.chart = chart;
        v.n = (normal * Vec3::from_array(v.n)).normalize_or_zero().to_array();
        let raw_twitch = Vec3::from_array(v.twitch);
        v.twitch = if (v.eye_uv_side[2] == 2.5 || v.eye_uv_side[2] == 2.6) && raw_twitch.length_squared() > 0. {
            (map(p + raw_twitch) - Vec3::from_array(to)).to_array()
        } else {
            (jac * raw_twitch).to_array()
        };
        if let Some(e) = edit.as_mut() {
            let mask = if near_eye { 3 } else if nose { 2 } else { 0 };
            e.output.push(mask);
            for xyz in [v.p, v.n, v.chart, v.twitch] {
                e.output.extend(xyz.map(f32::to_bits));
            }
        }
    }
}

#[test]
fn bib_preview_reverses_skin_and_keeps_a_finite_comb() {
    let all = crate::species::all();
    let mut cases: Vec<_> = all.iter().map(|s| s.shape.clone()).collect();
    let n = all.len();
    for share in [1, 2, 3] {
        let mut weights = vec![0; 3*n];
        weights[1] = share;
        weights[3] = 4 - share;
        weights[n+7] = 1;
        weights[2*n+8] = 1;
        cases.push(crate::species::design(&weights).unwrap());
    }
    for mut m in cases {
        for (a, b) in [(0., 1.), (0.25, 0.75), (0.6, 0.6)] {
            m.dewlap = a;
            let (origin, forward) = bib_patch(&m, b, false);
            m.dewlap = b;
            let (back, reverse) = bib_patch(&m, a, false);
            assert_eq!(origin, back);
            for i in 0..BIB_SAMPLES {
                let j = i + BIB_SAMPLES;
                for k in 0..3 {
                    assert!(forward[i][k].is_finite() && forward[j][k].is_finite());
                    for plane in 2..4 {
                        let index = i + plane * BIB_SAMPLES;
                        assert_eq!(forward[index][k], -reverse[index][k]);
                    }
                }
                assert!(forward[i][3] >= 0.);
                assert!((forward[j][3] + forward[i][3] - reverse[j][3]).abs() < 1e-6);
            }
            if a != b {
                assert!(forward[..BIB_SAMPLES].iter().any(|v| v[3] > SKIN_STEP));
                assert!(forward[BIB_SAMPLES..2*BIB_SAMPLES].iter().any(|v| v[0].abs() > 0.001));
            } else {
                assert!(forward[..BIB_SAMPLES].iter().all(|v| v[3] == 0.));
            }
        }
    }
}

#[test]
fn tile_bounds_enclose_rotated_draped_volume() {
    let v = Volume {
        center: vec3(0.7, 0.4, 0.2), radii: vec3(0.1, 0.32, 0.04),
        inv_radii: Vec3::ONE / vec3(0.1, 0.32, 0.04), rotation: 0.7_f32.sin_cos(),
        rise: 0.09, bone: 1,
    };
    let extent = vec3(0.024, 0.05, 0.045);
    for i in -5..=5 {
        let back = Mat4::from_rotation_x(i as f32 * 0.1) * Mat4::from_rotation_z(i as f32 * 0.2);
        let center = back.inverse().transform_point3(v.center + Vec3::Z * (0.03 * i as f32));
        let (min, max) = v.bounds(back, center, extent);
        for x in -2..=2 { for y in -2..=2 { for z in -2..=2 {
            let p = center + extent * vec3(x as f32, y as f32, z as f32) * 0.5;
            assert!((min..=max).contains(&v.distance(back.transform_point3(p))));
        }}}
    }
}

#[cfg(test)]
mod pinna_tests {
    use super::*;

    // Check both mirrors before the cheek contact pass. The preview keeps
    // the blade thickness approximate, so compare against leaving it frozen.
    #[test]
    fn ear_preview_tracks_the_generated_blade() {
        let all = crate::species::all();
        let n = all.len();
        let mut rows: Vec<_> = all.iter().map(|s| s.shape.clone()).collect();
        for share in [25, 50, 75] {
            let mut weights = vec![0; 3 * n];
            weights[8] = 100;
            weights[n + 1] = 100 - share;
            weights[n + 7] = share;
            weights[2*n + 2] = 100;
            rows.push(crate::species::design(&weights).unwrap());
        }
        for base in rows {
            let old = ear_sections(&base);
            for width in [0.65, 1.45] {
                let mut edited = base.clone();
                edited.ear_width *= width;
                edited.ear_tip_round = 1.;
                let new = ear_sections(&edited);
                for side in [-1., 1.] {
                    let blade = |m: &Morphology| {
                        let mut v = Vec::new();
                        pinna(&mut v, m, side, false);
                        cranial_transform(&mut v, m);
                        v
                    };
                    let mut error = 0.;
                    let mut frozen = 0.;
                    for (a, b) in blade(&base).iter().zip(blade(&edited)) {
                        let i = (a.eye_uv_side[1] * 44.).round() as usize;
                        let (center, radius) = old[i];
                        let scale = if radius > 0.001 { new[i].1 / radius } else { 1. };
                        let mirror = vec3(1., 1., side);
                        let p = Vec3::from_array(a.p);
                        let q = Vec3::from_array(b.p);
                        let predicted = new[i].0 * mirror + (p - center * mirror) * scale;
                        error += predicted.distance_squared(q);
                        frozen += p.distance_squared(q);
                    }
                    assert!(error < frozen, "ear {side} width {width}: {error} vs {frozen}");
                }
            }
        }
    }

    #[test]
    fn wide_upright_cups_clear_the_midline_while_swivelling() {
        for species in crate::species::all() {
            let mut m = species.shape.clone();
            if m.ear_carriage > 0. || m.ear_disc > 0. { continue; }
            m.ear_width *= crate::check::SLIDERS[0][1] as f32 / 100.;
            let mut rig = crate::skeleton::Skeleton::new(&m);
            for side in [-1., 1.] {
                let mut ear = Vec::new();
                pinna(&mut ear, &m, side, false);
                cranial_transform(&mut ear, &m);
                for (spread, forward) in [(0_f32, 0_f32), (12., 0.), (-8., 17.)] {
                    rig.ear_spread = spread.to_radians();
                    rig.ear_forward = forward.to_radians();
                    // Measure in the moving head frame. The head turns
                    // during idle motion and the ears have different periods.
                    for step in 0..48 {
                        let pose = rig.pose(step as f32 * 0.25, 0., 0., 0., false);
                        let joint = if side < 0. { 4 } else { 5 };
                        let turn = pose[3].inverse() * pose[joint];
                        for v in &ear {
                            let p = Vec3::from_array(v.p);
                            let q = p.lerp(turn.transform_point3(p), v.bind[2]);
                            assert!(side * q.z > 0., "{} crossed at {q:?}", species.key);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn both_ear_openings_stay_under_the_scalp_at_maximum_width() {
        for species in crate::species::all() {
            let mut m = species.shape.clone();
            m.ear_width *= crate::check::SLIDERS[0][1] as f32 / 100.;
            check_ear_roots(&m, &species.key);
        }
    }

    #[test]
    fn round_and_mixed_ear_openings_stay_under_the_temple() {
        check_ear_roots(&crate::species::shape("pika").unwrap(), "pika");
        let mut mix = crate::check::individuals("pika").unwrap().into_iter()
            .find(|c| c.weights[crate::species::by_key("lop").unwrap()] > 0).unwrap();
        mix.ear = 145;
        check_ear_roots(&crate::check::shape(&mix).unwrap(), "pika / lop");
    }

    #[test]
    fn independent_ear_roots() {
        for (b,e,f) in [(1,7,1),(8,1,7),(7,8,8),(8,7,8),(7,8,1),(1,1,8)] {
            let n=crate::species::all().len();
            let mut w=vec![0;3*n];
            w[b]=1;w[n+e]=1;w[2*n+f]=1;
            let m=crate::species::design(&w).unwrap();
            check_ear_roots(&m,&format!("{b}{e}{f}"));
        }
    }

    fn check_ear_roots(m: &Morphology, label: &str) {
        let rig = crate::skeleton::Skeleton::new(m);
        let (mesh, end, start) = generate_with_skin_range(m, &rig);
        // Cast outwards from the entire open ring. A single close pair
        // of vertices cannot distinguish contact from a partly exposed rim.
        for side in [-1., 1.] {
            let ring = mesh[start..end].iter()
                .filter(|v| v.eye_uv_side[1] == 0. && side * v.p[2] > 0.);
            let (lo, hi) = ring.clone().fold((Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)), |(lo, hi), v| {
                let p = Vec3::from_array(v.p);
                (lo.min(p), hi.max(p))
            });
            assert!(lo.is_finite());
            let temple: Vec<_> = mesh[..start].chunks_exact(3).filter(|tri| {
                (0..2).all(|i| tri.iter().any(|v| v.p[i] >= lo[i]) && tri.iter().any(|v| v.p[i] <= hi[i]))
            }).collect();
            for v in ring {
                assert_eq!(v.bind[2], 0.);
                let p = Vec3::from_array(v.p);
                let covered = temple.iter().any(|tri| {
                    let a = Vec3::from_array(tri[0].p);
                    let b = Vec3::from_array(tri[1].p) - a;
                    let c = Vec3::from_array(tri[2].p) - a;
                    let d = p - a;
                    let det = b.cross(c).z;
                    if det.abs() < 1e-12 { return false; }
                    let u = d.cross(c).z / det;
                    let w = b.cross(d).z / det;
                    u >= 0. && w >= 0. && u + w <= 1.
                        && side * (b.z * u + c.z * w - d.z) > 0.
                });
                assert!(covered, "{label}: exposed ear root at {p:?}");
            }
        }
    }

    #[test]
    fn hanging_blade_is_longer_than_it_is_wide_in_profile() {
        let m = crate::species::shape("lop").unwrap();
        let mut ear = Vec::new();
        pinna(&mut ear, &m, 1., false);
        cranial_transform(&mut ear, &m);
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = Vec3::splat(f32::NEG_INFINITY);
        for v in ear {
            let p = Vec3::from_array(v.p);
            assert!(p.is_finite());
            lo = lo.min(p);
            hi = hi.max(p);
        }
        let span = hi - lo;
        // Guard against the inflated, nearly circular outline. This is a
        // regression bound for the preset, not a breed measurement.
        assert!(span.y > 1.7 * span.x, "{span:?}");
    }

    #[test]
    fn intermediate_ears_bend_progressively_across_the_free_blade() {
        let n = crate::species::all().len();
        for (body, face) in [(1, 1), (7, 7), (8, 1), (2, 7)] {
            let mut weights = vec![0; 3 * n];
            weights[body] = 100;
            weights[2 * n + face] = 100;
            let mut previous: Option<Vec3> = None;
            for share in 0..=100 {
                weights[n + 1] = 100 - share;
                weights[n + 7] = share;
                let m = crate::species::design(&weights).unwrap();
                let (base, tip) = ear_bone(&m, 1.);
                let axis = tip - base;
                assert!(axis.is_finite() && axis.length() > 0.20);
                if let Some(last) = previous {
                    assert!(last.distance(axis) < 0.04, "{body}/{face} at {share}");
                }
                previous = Some(axis);
                if share == 50 {
                    let turn = |u| fold_turn(&m, ear_center(&m, u, 1.).y);
                    assert!(turn(0.95) - turn(0.6) > 0.2);
                }
            }
        }
    }

    #[test]
    fn hanging_ears_keep_their_pivot_and_lift_clear_of_the_head() {
        let lop = crate::species::shape("lop").unwrap();
        for key in ["dwarf", "pika", "mountain"] {
            let other = crate::species::shape(key).unwrap();
            for share in 0..=4 {
                let m = Morphology::weighted(&[(lop.clone(), share), (other.clone(), 4 - share)]).unwrap();
                let mut rig = crate::skeleton::Skeleton::new(&m);
                for (spread, forward) in [(0_f32, 0_f32), (12., 0.), (-8., 17.)] {
                    rig.ear_spread = spread.to_radians();
                    rig.ear_forward = forward.to_radians();
                    let pose = rig.pose(0., 0., 0., 1., false);
                    for i in [4, 5] {
                        let b = &rig.bones[i];
                        let root = pose[i].transform_point3(b.base);
                        let tip = pose[i].transform_point3(b.tip);
                        assert!(root.distance(pose[3].transform_point3(b.base)) < 1e-5);
                        assert!((root.distance(tip) - b.base.distance(b.tip)).abs() < 1e-5);
                        if spread > 0. {
                            assert!(tip.distance(b.tip) > 0.01, "{key}, lop share {share}/4");
                        }
                        if share == 4 && spread != 0. {
                            assert!(tip.z.abs() > b.tip.z.abs() && tip.y > b.tip.y);
                        }
                    }
                }
            }
        }
    }

    fn sample(percent: f32, side: f32, cartilage: bool) -> Vec<Vertex> {
        let mut morph = crate::species::shape("mountain").unwrap();
        morph.ear_width *= percent / 100.;
        let mut vertices = Vec::new();
        pinna(&mut vertices, &morph, side, cartilage);
        cranial_transform(&mut vertices, &morph);
        vertices
    }

    /// The ear is shaped by its own values: the same ear comes out whichever family the head is of,
    /// and it stays whole on a head of the other family.
    #[test]
    fn the_ear_does_not_follow_the_family_of_the_head() {
        let hare = crate::species::shape("mountain").unwrap();
        let dwarf = crate::species::shape("dwarf").unwrap();
        let lamina = |m: &Morphology| { let mut v = Vec::new(); pinna(&mut v, m, 1., false); v };
        let crossed = Morphology { head_weights: dwarf.head_weights, heads: dwarf.heads, ..hare.clone() };
        assert!(lamina(&crossed).iter().zip(lamina(&hare)).all(|(a, b)| a.p == b.p && a.c == b.c));
        for roll in [0., 0.5, 1.] {
            for base in [&hare, &dwarf] {
                let morph = Morphology { ear_roll: roll, ..base.clone() };
                let (mesh, _) = generate(&morph, &crate::skeleton::Skeleton::new(&morph));
                assert!(mesh.iter().all(|v| Vec3::from_array(v.p).is_finite() && Vec3::from_array(v.n).is_finite()));
            }
        }
    }

    #[test]
    fn pinna_coat_is_rooted_on_the_edited_surface() {
        for (key, rounded) in [("mountain", 0.), ("mountain", 0.5), ("mountain", 1.), ("pika", 0.)] {
            for width in [65., 100., 145.] {
                let mut morph = crate::species::shape(key).unwrap();
                morph.ear_width *= width / 100.;
                morph.ear_tip_round = rounded;
                let rig = crate::skeleton::Skeleton::new(&morph);
                for side in [-1., 1.] {
                    let mut skin = Vec::new();
                    pinna(&mut skin, &morph, side, false);
                    cranial_transform(&mut skin, &morph);
                    for v in &mut skin {
                        let root = v.p;
                        let bind = v.bind;
                        crate::coat::groom(v, &rig, &morph, false);
                        assert_eq!(v.p, root);
                        assert_eq!(v.bind, bind);
                        let n = Vec3::from_array(v.n);
                        let flow = Vec3::from_array(v.groom);
                        assert!(flow.is_finite() && n.is_finite());
                        assert!(n.dot(flow) >= -1e-6);
                    }
                    let mut checked = 0;
                    for tri in skin.chunks_exact(3) {
                        let a = Vec3::from_array(tri[0].p);
                        let ab = Vec3::from_array(tri[1].p) - a;
                        let ac = Vec3::from_array(tri[2].p) - a;
                        let cross = ab.cross(ac);
                        if cross.length_squared() < 1e-15 { continue; }
                        for hair in crate::coat::guard_hairs(tri).chunks_exact(9) {
                            let root = (Vec3::from_array(hair[0].p) + Vec3::from_array(hair[1].p)) * 0.5;
                            let offset = root - a;
                            let u = offset.cross(ac).dot(cross) / cross.length_squared();
                            let v = ab.cross(offset).dot(cross) / cross.length_squared();
                            assert!(u >= -0.001 && v >= -0.001 && u + v <= 1.001);
                            assert!(cross.normalize().dot(offset).abs() < 1e-6);
                            let attachment = tri[0].bind[2] * (1. - u - v)
                                + tri[1].bind[2] * u + tri[2].bind[2] * v;
                            assert!((hair[0].bind[2] - attachment).abs() < 1e-4);
                            checked += 1;
                        }
                    }
                    assert!(checked > 0, "missing guard hairs at width {width}");
                }
            }
        }
    }

    #[test]
    fn width_target_preserves_vertex_correspondence() {
        for side in [-1., 1.] {
            for cartilage in [false, true] {
                let narrow = sample(65., side, cartilage);
                let broad = sample(145., side, cartilage);
                assert_eq!(narrow.len(), 44 * 64 * 6);
                assert_eq!(broad.len(), narrow.len());
                for width in [80., 100., 125.] {
                    let actual = sample(width, side, cartilage);
                    assert_eq!(actual.len(), narrow.len());
                    for ((a, b), v) in narrow.iter().zip(&broad).zip(actual) {
                        let position = Vec3::from_array(a.p).lerp(b.p.into(), (width - 65.) / 80.);
                        assert!(position.distance(v.p.into()) < 1e-6);
                        assert_eq!(a.bind, b.bind);
                        assert_eq!(a.bind, v.bind);
                        assert_eq!(a.c, v.c);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod blend_tests {
    use super::Morphology as M;

    fn blend(a: u32, b: u32, c: u32) -> Option<M> {
        M::weighted(&[(crate::species::shape("arctic").unwrap(), a), (crate::species::shape("mountain").unwrap(), b), (crate::species::shape("dwarf").unwrap(), c)])
    }

    #[cfg(feature = "bite-study")]
    #[test]
    fn grass_crosses_both_incising_surfaces_in_the_bite_pose() {
        use super::{generate, Vec3};
        let morph = crate::species::shape("mountain").unwrap();
        let rig = crate::skeleton::Skeleton::new(&morph);
        let (mesh, _) = generate(&morph, &rig);
        let surfaces = |tag| {
            mesh.chunks_exact(3).filter(|t| t[0].eye_uv_side[2] == tag)
                .map(|t| std::array::from_fn(|i| {
                    let mut p = Vec3::from_array(t[i].p);
                    if tag == -5. {
                        let (sin, cos) = (-0.21_f32 * 0.08).sin_cos();
                        let (x,y) = (p.x-0.89,p.y-1.17);
                        p.x = 0.89+cos*x-sin*y;
                        p.y = 1.17+sin*x+cos*y;
                    }
                    p
                })).collect::<Vec<[Vec3; 3]>>()
        };
        fn pierces(a: Vec3, b: Vec3, t: &[Vec3; 3]) -> bool {
            let ab=t[1]-t[0]; let ac=t[2]-t[0];
            let axis=b-a; let h=axis.cross(ac); let det=ab.dot(h);
            if det.abs()<1e-14 {return false;}
            let delta=a-t[0]; let u=delta.dot(h)/det;
            let q=delta.cross(ab); let v=axis.dot(q)/det;
            let along=ac.dot(q)/det;
            u>=0. && v>=0. && u+v<=1. && (0.0..=1.).contains(&along)
        }
        let stem=surfaces(-7.);
        for tag in [-4.,-5.] {
            let teeth=surfaces(tag);
            assert!(stem.iter().any(|s| teeth.iter().any(|t| (0..3).any(|i|
                pierces(s[i],s[(i+1)%3],t) || pierces(t[i],t[(i+1)%3],s)))),
                "stem misses tooth group {tag}");
        }
    }

    #[test]
    fn muzzle_normals_do_not_fold_at_the_front_of_the_cage() {
        use super::{sculpted_point, vec3, Vec3};
        const DWARF_HEAD: crate::family::HeadCage = crate::family::FAMILIES[1].cage;
        let step = 0.001;
        for side in [-1., 1.] {
            let p = vec3(1.42, 1.07, side * 0.07);
            let center = sculpted_point(p, &DWARF_HEAD, 0.);
            let inward = (center - sculpted_point(p - step * Vec3::X, &DWARF_HEAD, 0.)) / step;
            let outward = (sculpted_point(p + step * Vec3::X, &DWARF_HEAD, 0.) - center) / step;
            assert!(inward.distance(outward) < 0.005);
        }
    }

    #[test]
    fn corresponding_head_points_interpolate_at_half_weight() {
        use super::{deform_head, vec3, Vec3, Vertex};
        let transform = |p, morph: &M| {
            let mut vertex: Vertex = bytemuck::Zeroable::zeroed();
            vertex.p = p;
            vertex.n = Vec3::Z.to_array();
            deform_head(std::slice::from_mut(&mut vertex), morph, false);
            assert!(Vec3::from_array(vertex.n).is_normalized());
            Vec3::from_array(vertex.p)
        };
        let half = blend(0, 1, 1).unwrap();
        for p in [vec3(0.85, 1.49, 0.10), vec3(1.0, 1.28, -0.23),
                  vec3(0.98, 1.17, 0.25), vec3(1.36, 1.08, 0.08)] {
            let a = transform(p.to_array(), &crate::species::shape("mountain").unwrap());
            let b = transform(p.to_array(), &crate::species::shape("dwarf").unwrap());
            assert!(a.distance(b) > 0.01);
            assert!(transform(p.to_array(), &half).distance(a.lerp(b, 0.5)) < 1e-6);
        }
    }

    #[test]
    fn fur_card_shader_reads_whole_vertices() {
        // fur_cards.wgsl copies vertices as arrays of words and has to name their length.
        let words = std::mem::size_of::<super::Vertex>() / 4;
        assert!(include_str!("fur_cards.wgsl").contains(&format!("struct PackedVertex {{ words:array<f32,{words}> }}")));
    }

    #[test]
    fn coat_chart_stays_on_the_head_the_coat_was_drawn_on() {
        use super::{deform_head, vec3, Vec3, Vertex};
        let carried = |p: Vec3, morph: &M| {
            let mut vertex: Vertex = bytemuck::Zeroable::zeroed();
            vertex.p = p.to_array();
            vertex.n = Vec3::Z.to_array();
            deform_head(std::slice::from_mut(&mut vertex), morph, false);
            (Vec3::from_array(vertex.p), Vec3::from_array(vertex.chart))
        };
        let on_chart = M { heads: crate::family::charts(), eye_scale: 1., eye_whole: 0., ..crate::species::shape("mountain").unwrap() };
        for p in [vec3(0.85, 1.49, 0.10), vec3(1.0, 1.28, -0.23),
                  vec3(0.98, 1.17, 0.25), vec3(1.36, 1.08, 0.08), vec3(0.2, 0.5, 0.1)] {
            let (base_p, _) = carried(p, &on_chart);
            let (mountain, chart) = carried(p, &crate::species::shape("mountain").unwrap());
            assert_eq!(chart, base_p);
            let (arctic, chart_arctic) = carried(p, &crate::species::shape("arctic").unwrap());
            assert_eq!(chart_arctic, chart);
            if p.x > 1.2 { assert!(mountain.distance(chart) > 0.003); }
            if p.y > 1. { assert!(arctic.distance(chart_arctic) > 0.003); }
        }
    }

    #[test]
    fn eye_scale_resizes_only_the_surroundings_of_the_eye() {
        use super::{resized_eye, vec3};
        let centre = vec3(0.86, 1.281, 0.24);
        let near = vec3(0.89, 1.30, 0.24);
        assert_eq!(resized_eye(near, centre, 1.), near);
        let shrunk = resized_eye(near, centre, 0.7);
        assert!((shrunk.distance(centre) - 0.7 * near.distance(centre)).abs() < 1e-6);
        // The other side mirrors, and the cheek beyond the reach stays put.
        let mirrored = resized_eye(near * vec3(1., 1., -1.), centre, 0.7);
        assert!((mirrored - shrunk * vec3(1., 1., -1.)).length() < 1e-6);
        let far = vec3(1.10, 1.15, 0.20);
        assert_eq!(resized_eye(far, centre, 0.7), far);
    }

    #[test]
    fn setting_the_eye_moves_it_as_asked_and_leaves_the_rest_of_the_head() {
        use super::{deform_head_about, vec3, vertex, Morphology, Vec3, EYE_REACH};
        let eye = vec3(0.86, 1.281, 0.24);
        let plain = Morphology { eye_whole: 1., eye_depth: 0., eye_forward: 0., ..crate::species::shape("dwarf").unwrap() };
        let at = |p: Vec3, m: &Morphology| {
            let mut v = vertex(p, Vec3::Z, Vec3::ZERO);
            deform_head_about(std::slice::from_mut(&mut v), m, false, Some(eye));
            Vec3::from_array(v.p)
        };
        for side in [vec3(1., 1., 1.), vec3(1., 1., -1.)] {
            let deep = Morphology { eye_depth: 0.02, ..plain.clone() };
            let moved = (at(eye * side, &deep) - at(eye * side, &plain)) * side;
            assert!(moved.distance(vec3(0., 0., -0.02)) < 1e-5, "{moved:?}");
            // Turned, the front corner lies further in and the back one further out, by the same.
            let turned = Morphology { eye_forward: 20., ..plain.clone() };
            let out = |x: f32| ((at((eye + vec3(x, 0., 0.)) * side, &turned) - at((eye + vec3(x, 0., 0.)) * side, &plain)) * side).z;
            assert!(out(0.04) < -0.005 && out(-0.04) > 0.005 && out(0.).abs() < 1e-5, "{} {}", out(0.04), out(-0.04));
            let both = Morphology { eye_depth: 0.02, eye_forward: 20., ..plain.clone() };
            for away in [Vec3::X, -Vec3::X, Vec3::Y, -Vec3::Y] {
                let p = (eye + away * (EYE_REACH + 0.002)) * side;
                assert_eq!(at(p, &both), at(p, &plain));
            }
        }
    }

    #[test]
    fn endpoints_scale_and_all_three_contributions() {
        assert_eq!(blend(0, 0, 0), None);
        assert_eq!(blend(7, 0, 0), Some(crate::species::shape("arctic").unwrap()));
        assert_eq!(blend(0, 11, 0), Some(crate::species::shape("mountain").unwrap()));
        assert_eq!(blend(0, 0, 13), Some(crate::species::shape("dwarf").unwrap()));
        let mixed = blend(3, 1, 2).unwrap();
        assert_eq!(Some(blend(6, 2, 4).unwrap()), Some(blend(3, 1, 2).unwrap()));
        let expected = (3. * crate::species::shape("arctic").unwrap().ear + crate::species::shape("mountain").unwrap().ear + 2. * crate::species::shape("dwarf").unwrap().ear) / 6.;
        assert!((mixed.ear - expected).abs() < 1e-6);
        // What used to follow the heaviest entry is now a mean like the rest.
        assert_eq!(blend(1, 1, 0).unwrap().face_marks, 0.5);
        assert_eq!(blend(0, 1, 1).unwrap().ear_roll, 0.5);
    }
}
