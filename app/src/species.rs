//! A mane, a velvet pile, the Dutch pattern and the grizzle and nape of a wild coat are numbers of a sample, so any mix can wear a part of them.
//! Optional fleece and regional pigment rows follow the host rig independently.
//! Sole tint is a unit fraction, separate from the unbounded brush multiplier.
//! Head tables may override the family’s lip detail independently of eyelid shape.
//! The catalogue of species and breeds a rabbit can be mixed from.
//!
//! Each one is a file, `app/species/<id>.json`, and this module is the one
//! place that lists the files (`FILES`). Everything else reads the list: the
//! shape of a mix (`mix`), the coat a mix wears under each of the maker's coat
//! choices (`coat`), the tools that take a short name (`by_key`), and the
//! screen, which gets the list as the JavaScript module `app/species.js`
//! (`javascript`; a test keeps that file equal to this one).
//!
//! A species file holds everything that tells one species from another: its
//! names and where its measurements come from, the measures the generator
//! takes (`model::Morphology`), and the coat it wears under each coat choice.
//! A file stands on its own: it names no other species, and every value is
//! written out. `read` refuses a file that leaves a value out or carries one
//! that nothing reads, and a test checks that each file is exactly what
//! `write` makes of it, so the files stay in one form
//! (`WRITE_SPECIES=1 cargo test` rewrites them in that form).
//!
//! The coat varieties of domestic rabbits are one more file, `app/varieties.json` (`varieties`). A variety
//! takes the place of the samples' colours and leaves their shape and the length of their hair.
//!
//! Lengths are in the units of the model (200 mm × `size.scale` to a unit),
//! as the generator takes them; `hindfoot` and `tail` are half-lengths. The
//! values named `_mm` are millimetres of the real animal. `head.family` gives
//! the share of each sculpted head (`family::FAMILIES`) the head is made from,
//! and `head.sections` the table of sections for each family that has a
//! share. `limbs.build` names a row of bone proportions (`model::Limbs`) that
//! `limbs.femur` scales.
//!
//! A mix is a row of whole-number weights, one per entry of the catalogue, in
//! its order. Recipes and saved rabbits name entries by `id` and `version`, not
//! by place.
//!
//! When a published sample gets a new shape, its `version` goes up and the file it
//! had goes to `species/former/<id>-<version>.json` (`FORMER`). Those bodies follow
//! the current ones in the catalogue, so a rabbit made before the change keeps its
//! looks; the screen offers only the current ones as samples.
use crate::json::{self, Fields, Value};
use crate::family::{self, FAMILIES};
use crate::sections::STATIONS;
use crate::{export::{CoatState, Points, Tones}, model::{Limbs, Morphology}};
use std::sync::OnceLock;

/// The files, in the order the maker shows them.
const FILES: [&str; 13] = [
    include_str!("../species/lepus-arcticus.json"),
    include_str!("../species/lepus-timidus.json"),
    include_str!("../species/netherland-dwarf.json"),
    include_str!("../species/french-angora.json"),
    include_str!("../species/pentalagus-furnessi.json"),
    include_str!("../species/lepus-americanus.json"),
    include_str!("../species/lepus-brachyurus.json"),
    include_str!("../species/holland-lop.json"),
    include_str!("../species/ochotona-princeps.json"),
    include_str!("../species/dutch.json"),
    include_str!("../species/mini-rex.json"),
    include_str!("../species/lionhead.json"),
    include_str!("../species/oryctolagus-cuniculus.json"),
];
/// Bodies that published rabbits were made from and a later version replaced.
const FORMER: [&str; 2] = [
    include_str!("../species/former/netherland-dwarf-1.json"),
    include_str!("../species/former/holland-lop-1.json"),
];

/// The maker's coat choices, in the order of their numbers.
pub const COATS: [&str; 6] = ["winter", "summer", "northern-summer", "blue-winter", "early-autumn", "early-spring"];
// Additional views of the same seasonal rows, appended to keep old recipe indices.
pub const STAGES: [&str; 4] = ["start-autumn", "start-spring", "late-autumn", "late-spring"];

/// The rows of bone proportions a file can name.
const BUILDS: [(&str, Limbs); 4] = [("hare", Limbs::HARE), ("rabbit", Limbs::RABBIT), ("amami", Limbs::AMAMI), ("pika", Limbs::PIKA)];

/// What one species adds to the coat of a mix under one coat choice, each in
/// proportion to its share of the mix.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coat {
    /// The brown summer coat of the hares that turn white in winter.
    pub brown: f32,
    /// The grey summer coat of the far north.
    pub gray: f32,
    /// The part of `brown` that is buff with white feet.
    pub buff: f32,
    /// The blue-grey cast of a winter coat.
    pub blue: f32,
    /// How far the long winter hair gives way to the short hair of summer.
    pub shortening: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Species {
    /// Name in recipes and saved rabbits, and of the file. Never changes.
    pub id: String,
    /// Short name for tools and examples.
    pub key: String,
    /// Goes up when the shape or the coat of a published sample changes.
    pub version: u32,
    pub name: String,
    pub latin: String,
    /// A domestic breed rather than a wild species.
    pub breed: bool,
    /// Where its measurements come from, and a page to read about it.
    pub cite: String,
    pub url: String,
    /// Colour that stands for it in lists and in the bar of a mix.
    pub swatch: String,
    pub shape: Morphology,
    /// The row of bone proportions its limbs were made from (a name in `BUILDS`).
    pub build: String,
    /// The colours of its brown summer coat. They show as far as `Coat::brown` goes.
    pub tones: Tones,
    /// Its coat under each of `COATS`.
    pub coats: [Coat; 6],
    /// Coat choices beyond plain summer and winter that the maker offers while it is in the mix.
    pub special: Vec<String>,
    /// Share of the dark coat that keeps its colour all year.
    pub pigment: f32,
    /// How far it wears the Dutch pattern, 0 to 1: white from the shoulders forward, on the blaze and
    /// the toes, and colour on the cheeks, the ears and the rear.
    pub dutch: f32,
    /// The inside of its ears under the brown coat, and how far that colour shows.
    pub ear_lining: [f32; 3],
    pub lining_share: f32,
    /// How strongly the bands of its agouti hairs show as grizzle.
    pub ticking: f32,
    /// The patch on its nape and the top of its tail under the brown coat, and how far each shows.
    pub nape: [f32; 3],
    pub nape_share: f32,
    pub tail_top: [f32; 3],
    pub tail_share: f32,
}

/// The catalogue: the current samples, then the former bodies. A file that cannot be read stops the program: the files are part of it.
pub fn all() -> &'static [Species] {
    static ALL: OnceLock<Vec<Species>> = OnceLock::new();
    ALL.get_or_init(|| FILES.iter().chain(&FORMER).map(|text| read(text).unwrap_or_else(|error| panic!("species file: {error}"))).collect())
}

/// The samples the maker offers.
pub fn current() -> &'static [Species] {
    &all()[..FILES.len()]
}

/// A species from the text of its file.
pub fn read(text: &str) -> Result<Species, String> {
    let mut top = Fields::of(json::parse(text)?, "")?;
    let id = top.text("id")?;
    let species = fields(&mut top).and_then(|species| top.done().map(|_| species)).map_err(|error| format!("{id}: {error}"))?;
    Ok(Species { id, ..species })
}

fn fields(top: &mut Fields) -> Result<Species, String> {
    let key = top.text("key")?;
    let version = top.number("version")?;
    if version < 1. || version.fract() != 0. {
        return Err("version: expected a whole number from 1".into());
    }
    let name = top.text("name")?;
    let latin = top.text("latin")?;
    let breed = match top.text("kind")?.as_str() {
        "wild" => false,
        "breed" => true,
        other => return Err(format!("kind: \"{other}\" is neither \"wild\" nor \"breed\"")),
    };
    let cite = top.text("cite")?;
    let url = top.text("url")?;
    let swatch = top.text("swatch")?;

    let mut size = top.object("size")?;
    let (scale, trunk, body_depth) = (size.number("scale")?, size.number("trunk")?, size.number("body_depth")?);
    let (chest_width, loin_height, haunch, belly, tail) = (size.number("chest_width")?, size.number("loin_height")?, size.number("haunch")?, size.number("belly")?, size.number("tail")?);
    size.done()?;

    let mut limbs = top.object("limbs")?;
    let build = limbs.text("build")?;
    let row = BUILDS.iter().find(|(name, _)| *name == build).ok_or_else(|| format!("limbs.build: no build \"{build}\""))?.1;
    let bones = row.at(limbs.number("femur")?);
    let (hindfoot, hind_toe_spacing, claw_length_scale, mitten) = (limbs.number("hindfoot")?, limbs.number("toe_spacing")?, limbs.number("claw")?, limbs.number("mitten")?);
    limbs.done()?;

    let mut head = top.object("head")?;
    let mut shares = head.object("family")?;
    let mut head_weights = [0.; family::COUNT];
    for (weight, of) in head_weights.iter_mut().zip(&FAMILIES) {
        *weight = shares.number(of.name)?;
    }
    shares.done()?;
    if head_weights.iter().any(|&share| share < 0.) || (head_weights.iter().sum::<f32>() - 1.).abs() > 1e-6 {
        return Err("head.family: the shares are not parts of one whole".into());
    }
    let (skull_mm, skull_width_mm) = (head.number("skull_mm")?, head.number("skull_width_mm")?);

    let lip_detail = head.optional_number("lip_detail")?.unwrap_or_else(|| family::detail(&head_weights));
    if !(0. ..=1.).contains(&lip_detail) {
        return Err("head.lip_detail must be between 0 and 1".into());
    }
    // A table for each family the head has a share of, and for no other.
    let mut tables = head.object("sections")?;
    let mut heads = family::starts();
    for f in 0..family::COUNT {
        if head_weights[f] > 0. {
            let mut table = tables.object(FAMILIES[f].name)?;
            heads[f].x = table.row("x")?;
            heads[f].top = table.row("top")?;
            heads[f].bottom = table.row("bottom")?;
            let rows = table.array("half_width")?;
            if rows.len() != STATIONS {
                return Err(format!("head.sections.{}.half_width: expected {STATIONS} rows, found {}", FAMILIES[f].name, rows.len()));
            }
            for (k, row) in rows.iter().enumerate() {
                heads[f].half_width[k] = json::row(row, "head.sections.half_width")?;
            }
            table.done()?;
        }
    }
    tables.done()?;
    head.done()?;

    let mut eye = top.object("eye")?;
    let eye_scale = eye.number("scale")?;
    let eye_whole = eye.number("whole")?;
    let eye_depth = eye.number("depth")?;
    let eye_forward = eye.number("forward")?;
    let eye_round = eye.number("round")?;
    let (iris_value, iris_gold, lash_length) = (eye.number("iris_value")?, eye.number("iris_gold")?, eye.number("lash_length")?);
    let brows = eye.number("brow_vibrissae")?;
    if brows < 0. || brows.fract() != 0. {
        return Err("eye.brow_vibrissae: expected a whole number".into());
    }
    eye.done()?;

    let mut ear = top.object("ear")?;
    let (ear_length, ear_width, ear_tip_round, ear_roll) = (ear.number("length")?, ear.number("width")?, ear.number("tip_round")?, ear.number("roll")?);
    let ear_disc = ear.number("disc")?;
    let ear_side = ear.number("side")?;
    let ear_rim = ear.number("rim")?;
    let ear_carriage = ear.number("carriage")?;
    let ear_fold_ease = ear.number("fold_ease")?;
    if ear_fold_ease <= 0. {
        return Err("ear.fold_ease: expected a length above 0".into());
    }
    let (ear_tip_pigment, ear_tip_start) = (ear.number("tip_pigment")?, ear.number("tip_start")?);
    let (ear_front_contrast, ear_flesh) = (ear.number("front_contrast")?, ear.number("flesh")?);
    ear.done()?;

    let mut whiskers = top.object("whiskers")?;
    let (whisker_length, whisker_dark) = (whiskers.number("length")?, whiskers.number("dark")?);
    whiskers.done()?;

    let mut posture = top.object("posture")?;
    let crouch = posture.number("crouch")?;
    posture.done()?;

    let mut coat = top.object("coat")?;
    let (winter_coat, face_marks, trunk_wool) = (coat.number("winter_white")?, coat.number("face_marks")?, coat.number("trunk_wool")?);
    let (mane, velvet) = (coat.number("mane")?, coat.number("velvet")?);
    let pile_mm = coat.number("pile_mm")?;
    let breast_tuft = coat.number("breast_tuft")?;
    let tip_band = coat.number("tip_band")?;
    let pale_tips = coat.number("pale_tips")?;
    let tousle = coat.number("tousle")?;
    let (cheek_nap, face_plush_mm, plantar_brush, pigment) = (coat.number("cheek_nap")?, coat.number("face_plush_mm")?, coat.number("plantar_brush")?, coat.number("pigment")?);
    let sole_tint = coat.number("sole_tint")?;
    let dutch = coat.number("dutch")?;
    let (ear_lining, lining_share) = (coat.row("ear_lining")?, coat.number("lining_share")?);
    let ticking = coat.number("ticking")?;
    let (nape, nape_share) = (coat.row("nape")?, coat.number("nape_share")?);
    let (tail_top, tail_share) = (coat.row("tail_top")?, coat.number("tail_share")?);
    if [mane, velvet, dutch, lining_share, ticking, nape_share, tail_share].iter().any(|v| !(0.0..=1.0).contains(v)) {
        return Err("coat.mane, coat.velvet, coat.dutch, coat.lining_share, coat.ticking, coat.nape_share, coat.tail_share: expected numbers from 0 to 1".into());
    }
    if !(0.0..=1.0).contains(&sole_tint) {
        return Err("coat.sole_tint: expected a number from 0 to 1".into());
    }
    let mut special = Vec::new();
    for item in coat.array("special")? {
        match item {
            Value::Text(choice) if COATS.contains(&choice.as_str()) => special.push(choice),
            _ => return Err("coat.special: expected names of coat choices".into()),
        }
    }
    let mut zones = coat.object("brown_coat")?;
    let tones = Tones {
        back: zones.row("back")?, flank: zones.row("flank")?, limb: zones.row("limb")?,
        cheek: zones.row("cheek")?, muzzle: zones.row("muzzle")?, eye_ring: zones.row("eye_ring")?, pale: zones.number("pale")?, limb_height: zones.number("limb_height")?, shoulder: zones.row("shoulder")?, pale_from: zones.number("pale_from")?, pale_breast: zones.number("pale_breast")?, pale_ear: zones.number("pale_ear")?, winter_gray: zones.number("winter_gray")?, winter_trunk: zones.row("winter_trunk")?, nose: zones.row("nose")?, nose_share: zones.number("nose_share")?, lip: zones.row("lip")?, lip_share: zones.number("lip_share")?, shoulder_share: zones.number("shoulder_share")?,
    };
    zones.done()?;
    let mut rows = coat.object("coats")?;
    let mut coats = [Coat { brown: 0., gray: 0., buff: 0., blue: 0., shortening: 0. }; 6];
    for (choice, row) in COATS.iter().zip(&mut coats) {
        let mut parts = rows.object(choice)?;
        *row = Coat { brown: parts.number("brown")?, gray: parts.number("gray")?, buff: parts.number("buff")?, blue: parts.number("blue")?, shortening: parts.number("shortening")? };
        parts.done()?;
    }
    rows.done()?;
    coat.done()?;

    let shape = Morphology {
        dewlap: 0.,
        head_weights, heads, lip_detail, scale, ear_tip_pigment, ear_tip_start, eye_scale, eye_whole, eye_depth, eye_forward, eye_round, ear_front_contrast, ear_flesh, trunk, hindfoot,
        hind_toe_spacing, plantar_brush, sole_tint, claw_length_scale, mitten, ear: ear_length, ear_width, ear_tip_round, ear_disc, ear_side, ear_rim, ear_roll, ear_carriage, ear_fold_ease, iris_value, iris_gold, face_marks, lash_length,
        brow_vibrissae: brows as usize, whisker_length, whisker_dark, cheek_nap, breast_tuft, tip_band, pale_tips, tousle, face_plush_mm, winter_coat, trunk_wool, mane, velvet, pile_mm, tail, skull_mm, skull_width_mm, body_depth, chest_width, loin_height, haunch, belly, crouch, limbs: bones,
    };
    Ok(Species { id: String::new(), key, version: version as u32, name, latin, breed, cite, url, swatch, shape, build, tones, coats, special, pigment, dutch, ear_lining, lining_share, ticking, nape, nape_share, tail_top, tail_share })
}

/// The file of a species, in the one form the files are kept in.
pub fn write(s: &Species) -> String {
    let m = &s.shape;
    let list = |values: &[f32]| values.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(", ");
    let mut tables = Vec::new();
    for f in 0..family::COUNT {
        if m.head_weights[f] > 0. {
            let h = &m.heads[f];
            let widths: Vec<String> = h.half_width.iter().map(|row| format!("          [{}]", list(row))).collect();
            tables.push(format!(
                "      {}: {{\n        \"x\": [{}],\n        \"top\": [{}],\n        \"bottom\": [{}],\n        \"half_width\": [\n{}\n        ]\n      }}",
                json::quote(FAMILIES[f].name), list(&h.x), list(&h.top), list(&h.bottom), widths.join(",\n")
            ));
        }
    }
    let coats: Vec<String> = COATS.iter().zip(&s.coats).map(|(choice, c)| format!(
        "      {}: {{\"brown\": {}, \"gray\": {}, \"buff\": {}, \"blue\": {}, \"shortening\": {}}}",
        json::quote(choice), c.brown, c.gray, c.buff, c.blue, c.shortening
    )).collect();
    let special: Vec<String> = s.special.iter().map(|choice| json::quote(choice)).collect();
    let kind = String::from(if s.breed { "breed" } else { "wild" });
    let mut out = String::from("{\n");
    for (key, value) in [("id", &s.id), ("key", &s.key), ("name", &s.name), ("latin", &s.latin),
        ("kind", &kind), ("cite", &s.cite), ("url", &s.url), ("swatch", &s.swatch)] {
        out += &format!("  \"{key}\": {},\n", json::quote(value));
        if key == "key" { out += &format!("  \"version\": {},\n", s.version); }
    }
    out += &format!("  \"size\": {{\"scale\": {}, \"trunk\": {}, \"body_depth\": {}, \"chest_width\": {}, \"loin_height\": {}, \"haunch\": {}, \"belly\": {}, \"tail\": {}}},\n",
        m.scale, m.trunk, m.body_depth, m.chest_width, m.loin_height, m.haunch, m.belly, m.tail);
    out += &format!("  \"limbs\": {{\"build\": {}, \"femur\": {}, \"hindfoot\": {}, \"toe_spacing\": {}, \"claw\": {}, \"mitten\": {}}},\n",
        json::quote(&s.build), m.limbs.femur, m.hindfoot, m.hind_toe_spacing, m.claw_length_scale, m.mitten);
    let shares: Vec<String> = FAMILIES.iter().zip(m.head_weights).map(|(of, share)| format!("{}: {share}", json::quote(of.name))).collect();
    out += &format!("  \"head\": {{\n    \"family\": {{{}}},\n", shares.join(", "));
    out += &format!("    \"skull_mm\": {}, \"skull_width_mm\": {},\n", m.skull_mm, m.skull_width_mm);
    if m.lip_detail != family::detail(&m.head_weights) {
        out += &format!("    \"lip_detail\": {},\n", m.lip_detail);
    }
    out += &format!("    \"sections\": {{\n{}\n    }}\n  }},\n", tables.join(",\n"));
    out += &format!("  \"eye\": {{\"scale\": {}, \"whole\": {}, \"depth\": {}, \"forward\": {}, \"round\": {}, \"iris_value\": {}, \"iris_gold\": {}, \"lash_length\": {}, \"brow_vibrissae\": {}}},\n",
        m.eye_scale, m.eye_whole, m.eye_depth, m.eye_forward, m.eye_round, m.iris_value, m.iris_gold, m.lash_length, m.brow_vibrissae);
    out += &format!("  \"ear\": {{\"length\": {}, \"width\": {}, \"tip_round\": {}, \"disc\": {}, \"side\": {}, \"roll\": {}, \"carriage\": {}, \"fold_ease\": {}, \"tip_pigment\": {}, \"tip_start\": {}, \"front_contrast\": {}, \"flesh\": {}, \"rim\": {}}},\n",
        m.ear, m.ear_width, m.ear_tip_round, m.ear_disc, m.ear_side, m.ear_roll, m.ear_carriage, m.ear_fold_ease, m.ear_tip_pigment, m.ear_tip_start, m.ear_front_contrast, m.ear_flesh, m.ear_rim);
    out += &format!("  \"whiskers\": {{\"length\": {}, \"dark\": {}}},\n", m.whisker_length, m.whisker_dark);
    out += &format!("  \"posture\": {{\"crouch\": {}}},\n", m.crouch);
    out += &format!("  \"coat\": {{\n    \"winter_white\": {}, \"face_marks\": {}, \"trunk_wool\": {}, \"mane\": {}, \"velvet\": {}, \"pile_mm\": {}, \"breast_tuft\": {}, \"tip_band\": {}, \"pale_tips\": {}, \"tousle\": {}, \"cheek_nap\": {}, \"face_plush_mm\": {}, \"plantar_brush\": {}, \"sole_tint\": {}, \"pigment\": {}, \"dutch\": {}, \"ear_lining\": [{}], \"lining_share\": {}, \"ticking\": {}, \"nape\": [{}], \"nape_share\": {}, \"tail_top\": [{}], \"tail_share\": {},\n",
        m.winter_coat, m.face_marks, m.trunk_wool, m.mane, m.velvet, m.pile_mm, m.breast_tuft, m.tip_band, m.pale_tips, m.tousle, m.cheek_nap, m.face_plush_mm, m.plantar_brush, m.sole_tint, s.pigment, s.dutch, list(&s.ear_lining), s.lining_share, s.ticking, list(&s.nape), s.nape_share, list(&s.tail_top), s.tail_share);
    let t = &s.tones;
    out += &format!("    \"special\": [{}],\n", special.join(", "));
    out += &format!("    \"brown_coat\": {{\"back\": [{}], \"flank\": [{}], \"limb\": [{}], \"cheek\": [{}], \"muzzle\": [{}], \"eye_ring\": [{}], \"pale\": {}, \"limb_height\": {}, \"shoulder\": [{}], \"shoulder_share\": {}, \"pale_from\": {}, \"pale_breast\": {}, \"pale_ear\": {}, \"winter_gray\": {}, \"winter_trunk\": [{}], \"nose\": [{}], \"nose_share\": {}, \"lip\": [{}], \"lip_share\": {}}},\n",
        list(&t.back), list(&t.flank), list(&t.limb), list(&t.cheek), list(&t.muzzle), list(&t.eye_ring), t.pale, t.limb_height, list(&t.shoulder), t.shoulder_share, t.pale_from, t.pale_breast, t.pale_ear, t.winter_gray, list(&t.winter_trunk), list(&t.nose), t.nose_share, list(&t.lip), t.lip_share);
    out += &format!("    \"coats\": {{\n{}\n    }}\n  }}\n}}\n", coats.join(",\n"));
    out
}

/// Place in the catalogue of the entry with this short name.
pub fn by_key(key: &str) -> Option<usize> {
    all().iter().position(|s| s.key == key)
}

/// The shape of the entry with this short name.
pub fn shape(key: &str) -> Option<Morphology> {
    Some(all()[by_key(key)?].shape.clone())
}

/// A row of weights with this entry alone.
pub fn only(key: &str) -> Option<Vec<u32>> {
    let at = by_key(key)?;
    Some((0..all().len()).map(|i| (i == at) as u32).collect())
}

/// The shape of a mix: every measure is the mean of the entries' measures by weight.
/// `weights` has one number per entry of the catalogue; `None` if it has not, or if all are zero.
pub fn mix(weights: &[u32]) -> Option<Morphology> {
    let all = all();
    if weights.len() != all.len() { return None; }
    // Sums run in the order of the ids, so that a mix does not depend on the order of the catalogue.
    let mut order: Vec<usize> = (0..all.len()).collect();
    order.sort_by_key(|&i| &all[i].id);
    let entries: Vec<(Morphology, u32)> = order.iter().map(|&i| (all[i].shape.clone(), weights[i])).collect();
    Morphology::weighted(&entries)
}

/// A row for the whole catalogue from the weights of its first entries; the rest have none.
#[cfg(test)]
pub fn row(first: &[u32]) -> Vec<u32> {
    first.iter().copied().chain(std::iter::repeat(0)).take(all().len()).collect()
}

/// One shared row, three shape rows, or five rows including fleece and colour.
/// Assemble in rig units before fitting the skull, seating the ears and
/// building the action solvers. Only the body determines world scale.
pub fn design(weights: &[u32]) -> Option<Morphology> {
    let n = all().len();
    if weights.len() == n { return mix(weights); }
    if weights.len() != 3*n && weights.len() != 5*n { return None; }
    let mut body = mix(&weights[..n])?;
    let ears = mix(&weights[n..2*n])?;
    let face = mix(&weights[2*n..3*n])?;
    macro_rules! inherit {
        ($source:ident, $($field:ident),+) => { $(body.$field = $source.$field;)+ };
    }
    inherit!(ears, ear, ear_width, ear_tip_round, ear_disc, ear_side, ear_rim,
        ear_roll, ear_carriage, ear_fold_ease, ear_tip_pigment, ear_tip_start, ear_front_contrast, ear_flesh);
    inherit!(face, head_weights, heads, eye_scale, eye_whole, eye_depth, eye_forward, eye_round, iris_value,
        iris_gold, lash_length, brow_vibrissae, whisker_length, whisker_dark,
        cheek_nap, lip_detail, face_marks);
    // Preserve dimensionless proportions even on a much smaller host.
    let ratio = body.scale / face.scale;
    body.face_plush_mm = face.face_plush_mm * ratio;
    body.skull_mm = face.skull_mm * ratio;
    body.skull_width_mm = face.skull_width_mm * ratio;
    // The host supplies world scale. Transfer millimetres as proportions
    // of the source rig, while normalized fleece vectors already fit.
    if let Some(row) = coat_row(weights, 3) {
        let fur = mix(row)?;
        inherit!(fur, trunk_wool, mane, velvet, tousle, cheek_nap, breast_tuft, plantar_brush);
        let size = body.scale / fur.scale;
        body.pile_mm = fur.pile_mm * size;
        body.face_plush_mm = fur.face_plush_mm * size;
    }
    if let Some(row) = coat_row(weights, 4) {
        let zones = mix(row)?;
        inherit!(zones, winter_coat, tip_band, pale_tips, face_marks, sole_tint,
            ear_tip_pigment, ear_tip_start, ear_front_contrast);
    }
    Some(body)
}

// A zero row follows the original body/ear/face rules, even after editing.
fn coat_row(weights: &[u32], index: usize) -> Option<&[u32]> {
    let n = all().len();
    weights.get(index*n..(index+1)*n).filter(|row| row.iter().any(|&w| w != 0))
}

pub fn design_coat(choice: usize, weights: &[u32]) -> Option<CoatState> {
    let (choice, stage) = match choice {
        6 | 7 => (choice - 2, 2),
        8 | 9 => (choice - 4, 3),
        _ => (choice, 1),
    };
    let base = weights.get(..all().len())?;
    let colour = coat_row(weights, 4).unwrap_or(base);
    let fur = coat_row(weights, 3).unwrap_or(base);
    let mut state = coat(choice, colour)?;
    state.molt *= stage;
    if fur != colour {
        let hair = coat(choice, fur)?;
        state.shortening = hair.shortening;
        state.points.mane = hair.points.mane;
    }
    Some(state)
}

/// The coat a mix wears under coat choice `choice` (a place in `COATS`). Colours, pattern
/// and the like are left as they are by default.
pub fn coat(choice: usize, weights: &[u32]) -> Option<CoatState> {
    let all = all();
    if weights.len() != all.len() || choice >= COATS.len() { return None; }
    let total: f64 = weights.iter().map(|&w| f64::from(w)).sum();
    if total == 0. { return None; }
    let share = |of: fn(&Species, usize) -> f32| -> f32 {
        all.iter().zip(weights).map(|(s, &w)| f64::from(w) / total * f64::from(of(s, choice))).sum::<f64>() as f32
    };
    // The colours of the brown coat come from the species that wear it, each by its share of
    // the brown in the mix; a mix with no brown in it has no use for them and gets the plain mean.
    let brown = |s: &Species| f64::from(s.coats[choice].brown);
    let dyed: f64 = all.iter().zip(weights).map(|(s, &w)| f64::from(w) * brown(s)).sum();
    let part = |s: &Species, w: u32| if dyed > 0. { f64::from(w) * brown(s) / dyed } else { f64::from(w) / total };
    let mut tones = [0f64; Tones::NUMBERS];
    for (s, &w) in all.iter().zip(weights) {
        for (sum, value) in tones.iter_mut().zip(s.tones.numbers()) { *sum += part(s, w) * f64::from(value); }
    }
    // The colour of a patch: of the samples that wear it, by how far each does.
    let worn = |patch: fn(&Species) -> ([f32; 3], f32)| [0, 1, 2].map(|k| {
        let (mut sum, mut of) = (0f64, 0f64);
        for (s, &w) in all.iter().zip(weights) {
            let (colour, share) = patch(s);
            of += f64::from(w) * f64::from(share);
            sum += f64::from(w) * f64::from(share) * f64::from(colour[k]);
        }
        if of == 0. { 0. } else { (sum / of) as f32 }
    });
    Some(CoatState {
        tones: Tones::of(&tones.map(|v| v as f32)),
        brown: share(|s, c| s.coats[c].brown),
        gray: share(|s, c| s.coats[c].gray),
        buff: share(|s, c| s.coats[c].buff),
        blue: share(|s, c| s.coats[c].blue),
        shortening: share(|s, c| s.coats[c].shortening),
        summer: choice == 1 || choice == 2,
        molt: match choice { 4 => -1, 5 => 1, _ => 0 },
        pigment: share(|s, _| s.pigment),
        points: Points {
            dutch: share(|s, _| s.dutch),
            mane: (share(|s, _| s.shape.mane) / crate::model::FULL_MANE).min(1.),
            inner: worn(|s| (s.ear_lining, s.lining_share)),
            inner_share: share(|s, _| s.lining_share),
            tick: share(|s, _| s.ticking),
            tan: worn(|s| (s.nape, s.nape_share)),
            nape_share: share(|s, _| s.nape_share),
            tail: worn(|s| (s.tail_top, s.tail_share)),
            tail_share: share(|s, _| s.tail_share),
            ..Points::default()
        },
        ..CoatState::default()
    })
}

/// A coat variety that domestic rabbits come in, worn in place of the colours of the samples.
#[derive(Clone, Debug, PartialEq)]
pub struct Variety {
    /// Name in recipes and saved rabbits. Never changes.
    pub id: String,
    pub name: String,
    /// One, two or three colours that stand for it in lists, from the most of the coat to the least.
    pub swatch: Vec<String>,
    /// Of these the ones that follow the build (how high the legs are coloured, where the belly begins) are left to the samples.
    pub tones: Tones,
    pub points: Points,
}

impl Variety {
    /// The coat with this variety over it: one colour all year, whatever the samples wear.
    pub fn on(&self, coat: CoatState) -> CoatState {
        let build = coat.tones;
        CoatState {
            tones: Tones { limb_height: build.limb_height, pale_from: build.pale_from, ..self.tones },
            points: Points { dutch: coat.points.dutch, mane: coat.points.mane, ..self.points }, brown: 1., gray: 0., blue: 0., buff: 0., pigment: 0., ..coat
        }
    }
}

/// The varieties, in the order of the file. Like the species files, one that cannot be read stops the program.
pub fn varieties() -> &'static [Variety] {
    static ALL: OnceLock<Vec<Variety>> = OnceLock::new();
    ALL.get_or_init(|| read_varieties(include_str!("../varieties.json")).unwrap_or_else(|error| panic!("varieties.json: {error}")))
}

fn read_varieties(text: &str) -> Result<Vec<Variety>, String> {
    let mut top = Fields::of(json::parse(text)?, "")?;
    top.text("note")?;
    let rows = top.array("varieties")?;
    top.done()?;
    rows.into_iter().map(|row| {
        let mut v = Fields::of(row, "variety")?;
        let id = v.text("id")?;
        let name = v.text("name")?;
        let swatch = v.array("swatch")?.into_iter().map(|c| match c { Value::Text(hex) => Ok(hex), _ => Err(format!("{id}: swatch: expected colours")) }).collect::<Result<Vec<_>, _>>()?;
        let mut zones = v.object("zones")?;
        let tones = Tones {
            back: zones.row("back")?, flank: zones.row("flank")?, limb: zones.row("limb")?, cheek: zones.row("cheek")?, muzzle: zones.row("muzzle")?, eye_ring: zones.row("eye_ring")?,
            nose: zones.row("nose")?, nose_share: zones.number("nose_share")?, lip: zones.row("lip")?, lip_share: zones.number("lip_share")?,
            pale: zones.number("pale")?, pale_breast: zones.number("pale_breast")?, pale_ear: 0., shoulder_share: 0., winter_gray: 0., winter_trunk: [1.; 3], ..Tones::default()
        };
        zones.done()?;
        let mut p = v.object("points")?;
        let points = Points {
            under: p.row("under")?, tick: p.number("tick")?, ear: p.row("ear")?, ear_share: p.number("ear_share")?, inner: p.row("inner")?, inner_share: p.number("inner_share")?,
            mask: p.row("mask")?, mask_share: p.number("mask_share")?, mask_reach: p.number("mask_reach")?, tail: p.row("tail")?, tail_share: p.number("tail_share")?,
            tan: p.row("tan")?, nape_share: p.number("nape_share")?, border_share: p.number("border_share")?,
            iris: p.row("iris")?, iris_share: p.number("iris_share")?, pupil: p.row("pupil")?, dutch: 0., mane: 0.,
        };
        p.done()?;
        v.done()?;
        let shares = [tones.nose_share, tones.lip_share, tones.pale, tones.pale_breast, points.tick, points.ear_share, points.inner_share, points.mask_share, points.tail_share, points.nape_share, points.border_share, points.iris_share];
        if shares.iter().any(|share| !(0. ..=1.).contains(share)) || points.mask_reach <= 0. { return Err(format!("{id}: a share is not between 0 and 1")); }
        Ok(Variety { id, name, swatch, tones, points })
    }).collect()
}

/// The catalogue as the JavaScript module the screen imports (`app/species.js`).
pub fn javascript() -> String {
    let mut out = String::from(
        "// The species and breeds a rabbit can be mixed from, in the order of the weights the\n\
         // generator takes. Written from app/src/species.rs by its test; change it there.\n\
         export const coats = [COATS];\nexport const species = [\n",
    ).replace("COATS", &COATS.into_iter().chain(STAGES).map(|c| format!("\"{c}\"")).collect::<Vec<_>>().join(", "));
    for (i, s) in all().iter().enumerate() {
        if i == FILES.len() {
            out += "];\n/** Bodies that a later version replaced. Their weights follow those of the samples. */\nexport const former = [\n";
        }
        let special: Vec<String> = s.special.iter().map(|c| format!("\"{c}\"")).collect();
        out += &format!(
            "  {{id: \"{}\", version: {}, name: \"{}\", latin: \"{}\", breed: {}, cite: \"{}\", url: \"{}\", swatch: \"{}\", coats: [{}]}},\n",
            s.id, s.version, s.name, s.latin, s.breed, s.cite, s.url, s.swatch, special.join(", ")
        );
    }
    out += "];\n/** The coat varieties of domestic rabbits, in the order of their numbers (app/varieties.json). */\nexport const varieties = [\n";
    for v in varieties() {
        let swatch: Vec<String> = v.swatch.iter().map(|c| format!("\"{c}\"")).collect();
        out += &format!("  {{id: \"{}\", name: \"{}\", swatch: [{}]}},\n", v.id, v.name, swatch.join(", "));
    }
    out + "];\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lip_blend_is_independent_of_the_eyelids() {
        for key in ["lop", "dwarf"] {
            let s = &all()[by_key(key).unwrap()];
            assert_eq!(s.shape.lip_detail, 1.);
            assert_eq!(family::detail(&s.shape.head_weights), 0.);
            let mut other = s.clone();
            other.shape.lip_detail = 0.;
            let legacy = read(&write(&other)).unwrap();
            assert_eq!(legacy.shape.lip_detail, 0.);
            let blend = Morphology::weighted(&[(s.shape.clone(), 1), (legacy.shape, 3)]).unwrap();
            assert_eq!(blend.lip_detail, 0.25);
            assert_eq!(family::detail(&blend.head_weights), 0.);
            other.shape.lip_detail = 1.1;
            assert!(read(&write(&other)).is_err());
        }
    }

    #[test]
    fn ids_and_keys_are_unique() {
        for (i, a) in all().iter().enumerate() {
            for b in &all()[i + 1..] {
                assert!((&a.id, a.version) != (&b.id, b.version) && a.key != b.key, "{} {}", a.id, b.id);
            }
        }
    }

    /// A former body belongs to a sample on offer, at a version before its own.
    #[test]
    fn a_former_body_has_a_newer_one() {
        for old in &all()[FILES.len()..] {
            assert!(current().iter().any(|s| s.id == old.id && s.version > old.version), "{}", old.key);
        }
        assert_eq!(all().len(), FILES.len() + FORMER.len());
        for (i, a) in current().iter().enumerate() {
            assert!(current()[i + 1..].iter().all(|b| a.id != b.id), "{}", a.id);
        }
    }

    /// Each file is what `write` makes of the species read from it, so nothing in it is
    /// left out, unread or written another way. `WRITE_SPECIES=1 cargo test` rewrites the files.
    #[test]
    fn the_files_are_in_the_one_form() {
        for (i, (text, s)) in FILES.iter().chain(&FORMER).zip(all()).enumerate() {
            let name = if i < FILES.len() { s.id.clone() } else { format!("former/{}-{}", s.id, s.version) };
            let path = format!("{}/species/{name}.json", env!("CARGO_MANIFEST_DIR"));
            if std::env::var("WRITE_SPECIES").is_ok() { std::fs::write(&path, write(s)).unwrap(); }
            assert!(std::fs::metadata(&path).is_ok(), "{}: the file is not named after its id", s.id);
            assert!(text.replace("\r\n", "\n") == write(s), "{}: run WRITE_SPECIES=1 cargo test and look at what changes", s.id);
            assert_eq!(read(&write(s)).as_ref(), Ok(s));
        }
    }

    #[test]
    fn a_file_may_not_leave_out_or_add_a_value() {
        let whole = write(&all()[0]);
        assert!(read(&whole.replace("\"trunk\": ", "\"trunc\": ")).unwrap_err().contains("size.trunk: missing"));
        assert!(read(&whole.replace("\"scale\": 1,", "\"scale\": 1, \"extra\": 2,")).unwrap_err().contains("size.extra"));
        assert!(read(&whole.replace("\"build\": \"hare\"", "\"build\": \"mole\"")).unwrap_err().contains("no build"));
        assert!(read(&whole.replace("\"hare\": 1, \"domestic\": 0", "\"hare\": 0.5, \"domestic\": 0.5")).unwrap_err().contains("sections.domestic: missing"));
        assert!(read(&whole.replace("\"hare\": 1, \"domestic\": 0", "\"hare\": 0.5, \"domestic\": 0")).unwrap_err().contains("one whole"));
    }

    #[test]
    fn one_entry_alone_is_its_own_shape_and_coat() {
        for s in all() {
            let weights = only(&s.key).unwrap();
            assert_eq!(mix(&weights).unwrap(), s.shape, "{}", s.id);
            for choice in 0..COATS.len() {
                let state = coat(choice, &weights).unwrap();
                let own = s.coats[choice];
                assert_eq!([state.brown, state.gray, state.buff, state.blue, state.shortening, state.pigment],
                    [own.brown, own.gray, own.buff, own.blue, own.shortening, s.pigment], "{} {choice}", s.id);
            }
        }
    }

    #[test]
    fn a_mix_needs_one_weight_per_entry_and_some_weight() {
        assert!(mix(&[1; 5]).is_none() && mix(&[0; 6]).is_none() && coat(1, &[0; 6]).is_none() && coat(6, &[1; 6]).is_none());
    }

    /// `app/species.js` is this catalogue. `WRITE_SPECIES_JS=1 cargo test` rewrites it.
    #[test]
    fn fleece_and_zones_follow_independent_rows() {
        let n = all().len();
        for (i, host) in all().iter().enumerate() {
            let mut row = vec![0; 5*n];
            for k in 0..3 { row[k*n+i] = 1; }
            let base = design(&row[..3*n]).unwrap();
            assert_eq!(design(&row).unwrap(), base);
            for (j, donor) in all().iter().enumerate() {
                row[3*n+j] = 1;
                row[4*n+(j+1)%n] = 1;
                let m = design(&row).unwrap();
                assert_eq!(m.scale, base.scale);
                assert_eq!(m.skull_mm, base.skull_mm);
                assert_eq!(m.ear, base.ear);
                assert_eq!(m.trunk_wool, donor.shape.trunk_wool);
                assert!((m.pile_mm/m.scale-donor.shape.pile_mm/donor.shape.scale).abs()<0.001);
                for c in 0..COATS.len() {
                    let state = design_coat(c,&row).unwrap();
                    assert_eq!(state.shortening,donor.coats[c].shortening);
                    assert_eq!(state.brown,all()[(j+1)%n].coats[c].brown,"{}",host.id);
                }
                row[3*n..].fill(0);
            }
        }
    }

    #[test]
    fn a_variety_is_the_same_on_every_sample() {
        for (i, v) in varieties().iter().enumerate() {
            assert!(varieties()[i + 1..].iter().all(|w| w.id != v.id && w.name != v.name), "{}", v.id);
            for s in all() {
                let weights = only(&s.key).unwrap();
                for choice in 0..COATS.len() {
                    let worn = v.on(coat(choice, &weights).unwrap());
                    assert_eq!((worn.brown, worn.gray, worn.blue, worn.buff, worn.pigment), (1., 0., 0., 0., 0.));
                    // The Dutch pattern belongs to the sample and is worn in the colour of the variety.
                    assert_eq!((worn.tones.back, worn.points), (v.tones.back, Points { dutch: s.dutch, mane: s.shape.mane_share(), ..v.points }), "{} on {}", v.id, s.id);
                    assert_eq!(worn.tones.pale_from, s.tones.pale_from);
                    assert_eq!(Points::of(&worn.points.numbers()), worn.points);
                }
            }
        }
    }

    #[test]
    fn the_screen_has_this_catalogue() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/species.js");
        if std::env::var("WRITE_SPECIES_JS").is_ok() { std::fs::write(path, javascript()).unwrap(); }
        let file = std::fs::read_to_string(path).unwrap_or_default().replace("\r\n", "\n");
        assert!(file == javascript(), "app/species.js is out of date: run WRITE_SPECIES_JS=1 cargo test");
    }
}
