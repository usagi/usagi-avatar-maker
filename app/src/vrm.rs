//! The standing rabbit as a VRM 1.0 file: a binary glTF with the VRMC_vrm,
//! VRMC_springBone, and VRMC_materials_mtoon extensions. Hand-written, so the app needs no glTF library.

//! Reserve highlight headroom in the VRM atlases only. Some MToon receivers
//! add direct and ambient contributions in display space before clipping.

//! `unavatar` writes the same rabbit for U.N. Avatar, which draws lilToon fur itself: the file adds
//! the maps of the fur and a tangent frame, and names springs and face shapes its way.

use crate::bake;
use crate::export::{ExportModel, Textures};
use crate::package::METRES_PER_UNIT;
use glam::Vec3;

const MIN_SPRING_LEN_M: f32 = 0.005;
const MIN_COLLIDER_RADIUS_M: f32 = 0.015;

fn validate_square_png(bytes: &[u8]) -> Result<(u32, u32), String> {
    const SIG: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    if bytes.len() < 24 || bytes[..8] != SIG {
        return Err("thumbnail must be a valid PNG".into());
    }
    let ihdr_len = u32::from_be_bytes(bytes[8..12].try_into().unwrap());
    if ihdr_len != 13 || &bytes[12..16] != b"IHDR" {
        return Err("thumbnail PNG missing valid IHDR chunk".into());
    }
    let width = u32::from_be_bytes(bytes[16..20].try_into().unwrap());
    let height = u32::from_be_bytes(bytes[20..24].try_into().unwrap());
    if width == 0 || height == 0 || width != height {
        return Err(format!("thumbnail PNG must be non-empty and square, got {width}x{height}"));
    }
    Ok((width, height))
}

fn seg_dist(p: Vec3, a: Vec3, b: Vec3) -> f32 {
    let ab = b - a;
    let len2 = ab.length_squared();
    let t = if len2 < 1e-12 { 0.0 } else { ((p - a).dot(ab) / len2).clamp(0.0, 1.0) };
    p.distance(a + ab * t)
}

// Use one gain per pixel to preserve colour ratios. The shoulder starts at
// neutral sRGB 152, easing into a 1:3 slope by 178. The darkest channel
// limits the correction so a saturated colour cannot trigger it on its own.
fn highlight(rgb: &mut [u8]) {
    let white = rgb[0].min(rgb[1]).min(rgb[2]) as u32;
    if white <= 152 { return; }
    let d = white - 152;
    let loss = if d < 26 { (d*d + 39)/78 } else { (2*(d-13)+1)/3 };
    for c in &mut rgb[..3] {
        *c = ((*c as u32 * (white - loss) + white / 2) / white) as u8;
    }
}

/// What the person exporting says about the avatar.
pub struct Meta<'a> {
    pub name: &'a str,
    /// Who made this rabbit with the maker. VRM requires at least one author.
    pub author: &'a str,
    pub version: &'a str,
    /// Share code of the avatar data: what the maker reads to make this rabbit again.
    pub code: &'a str,
    /// The terms of use in full, for people who open the file.
    pub terms: &'a str,
    /// Where the same edition of the terms can be read. VRM has a field for this link, but none for the text.
    pub terms_url: &'a str,
    /// Optional square PNG thumbnail embedded at `VRMC_vrm.meta.thumbnailImage`.
    pub thumbnail_png: Option<&'a [u8]>,
}

/// The "うさぎアバター利用条件" in the terms VRM 1.0 offers:
/// anyone may use, change and share the avatar, and individuals may earn with it, without credit;
/// corporations and groups buy a licence; it must not be used to harm others. VRM has no field for the last; the nearest, antisocial or hate usage, is refused.
/// Political or religious usage is refused as well: it would be read as the rabbit's own stance.
/// Violent and sexual expression is the user's own choice and is allowed (decided 2026-12-07).
const PERMISSIONS: &str = r#""avatarPermission":"everyone","allowExcessivelyViolentUsage":true,"allowExcessivelySexualUsage":true,"commercialUsage":"personalProfit","allowPoliticalOrReligiousUsage":false,"allowAntisocialOrHateUsage":false,"creditNotation":"unnecessary","allowRedistribution":true,"modification":"allowModificationRedistribution""#;

/// Unity's name of a human bone to VRM's: the same words, starting in lower case.
fn human_name(unity: &str) -> String {
    let mut c = unity.chars();
    c.next().map_or(String::new(), |first| first.to_lowercase().chain(c).collect())
}

fn quote(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The binary buffer and the JSON of what lies in it.
#[derive(Default)]
struct Buffer {
    bytes: Vec<u8>,
    views: Vec<String>,
    accessors: Vec<String>,
}

impl Buffer {
    fn view(&mut self, data: &[u8], target: Option<u32>) -> usize {
        while self.bytes.len() % 4 != 0 { self.bytes.push(0); }
        let target = target.map_or(String::new(), |t| format!(r#","target":{t}"#));
        self.views.push(format!(r#"{{"buffer":0,"byteOffset":{},"byteLength":{}{target}}}"#, self.bytes.len(), data.len()));
        self.bytes.extend(data);
        self.views.len() - 1
    }
    /// Float vectors of `N` components; `bounds` adds the minimum and maximum glTF wants of positions.
    fn floats<const N: usize>(&mut self, values: &[[f32; N]], bounds: bool, target: Option<u32>) -> usize {
        let view = self.view(bytemuck::cast_slice(values), target);
        let kind = match N { 2 => "VEC2", 3 => "VEC3", 4 => "VEC4", _ => "MAT4" };
        let list = |v: [f32; N]| v.iter().map(|c| format!("{c}")).collect::<Vec<_>>().join(",");
        let bounds = if bounds {
            let low = values.iter().fold([f32::MAX; N], |a, v| std::array::from_fn(|k| a[k].min(v[k])));
            let high = values.iter().fold([f32::MIN; N], |a, v| std::array::from_fn(|k| a[k].max(v[k])));
            format!(r#","min":[{}],"max":[{}]"#, list(low), list(high))
        } else { String::new() };
        self.accessors.push(format!(r#"{{"bufferView":{view},"componentType":5126,"count":{},"type":"{kind}"{bounds}}}"#, values.len()));
        self.accessors.len() - 1
    }
}

/// One chain that sways: its name, its first bone, and for each joint the node with its hit radius,
/// stiffness, gravity and drag. The last joint is the tip and has none.
struct Spring {
    name: String,
    root: usize,
    joints: Vec<(usize, Option<[f32; 4]>)>,
}

/// A face shape of the file: its name, the shapes of the model it adds up, and the side it is kept to.
type Shape<'a> = (&'a str, Vec<(&'a str, f32)>, Option<f32>);

/// The spots the strands of fur grow from: even noise that repeats without a seam, made here so
/// that the file carries no picture of anyone else's.
fn strands() -> bake::Image {
    const SIZE: usize = 128;
    let mut seed = 0x2545_f491u32;
    let raw: Vec<f32> = (0..SIZE * SIZE).map(|_| {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as f32 / u32::MAX as f32
    }).collect();
    let at = |x: usize, y: usize| raw[(y % SIZE) * SIZE + x % SIZE];
    let mut soft: Vec<(f32, usize)> = (0..SIZE * SIZE).map(|i| {
        let (x, y) = (i % SIZE + SIZE, i / SIZE + SIZE);
        let sides = at(x - 1, y) + at(x + 1, y) + at(x, y - 1) + at(x, y + 1);
        let corners = at(x - 1, y - 1) + at(x + 1, y - 1) + at(x - 1, y + 1) + at(x + 1, y + 1);
        (at(x, y) + 0.35 * sides + 0.12 * corners, i)
    }).collect();
    // Every level takes the same share of the picture.
    soft.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut rgba = vec![255; 4 * SIZE * SIZE];
    for (rank, &(_, i)) in soft.iter().enumerate() {
        rgba[4 * i..4 * i + 3].fill((rank * 256 / (SIZE * SIZE)) as u8);
    }
    bake::Image { size: SIZE as u32, rgba }
}

/// Tangents along u, with the side that makes the second axis run up the picture, as lilToon reads the lay.
fn tangents(positions: &[[f32; 3]], normals: &[[f32; 3]], uv: &[[f32; 2]], indices: &[u32]) -> Vec<[f32; 4]> {
    let mut along = vec![(Vec3::ZERO, Vec3::ZERO); positions.len()];
    for t in indices.chunks_exact(3) {
        let [a, b, c] = [0, 1, 2].map(|k| t[k] as usize);
        let edge = |i: usize| Vec3::from_array(positions[i]) - Vec3::from_array(positions[a]);
        let step = |i: usize| [uv[i][0] - uv[a][0], uv[i][1] - uv[a][1]];
        let (e, f, s, t) = (edge(b), edge(c), step(b), step(c));
        let area = s[0] * t[1] - t[0] * s[1];
        if area.abs() < 1e-12 { continue; }
        let (u, v) = ((e * t[1] - f * s[1]) / area, (f * s[0] - e * t[0]) / area);
        for i in [a, b, c] { along[i].0 += u; along[i].1 += v; }
    }
    along.iter().zip(normals).map(|(&(u, v), n)| {
        let n = Vec3::from_array(*n);
        let u = (u - n * n.dot(u)).normalize_or(n.any_orthonormal_vector());
        // v runs down the picture in glTF.
        u.extend(if n.cross(u).dot(-v) < 0. { -1. } else { 1. }).to_array()
    }).collect()
}

/// The materials for U.N. Avatar: the values `LagomorphRigImporter.cs` gives lilToon in Unity.
/// `reach` is the length of the longest hair and `edge` the side of the coat atlas, both in metres.
fn liltoon(wool: f32, reach: f32, edge: f32) -> Vec<String> {
    let mix = |a: f32, b: f32| a + (b - a) * wool;
    let repeats = edge / mix(1. / 256., 1. / 7.);
    let shade = r#""_UseShadow":1,"_ShadowStrength":1,"_ShadowBorder":0.75,"_ShadowBlur":0.5,"_ShadowReceive":0"#;
    let colours = r#""colorParams":{"_ShadowColor":[0.5,0.5,0.5,1],"_Shadow2ndColor":[0,0,0,0],"_ShadowBorderColor":[0,0,0,1]}"#;
    let entry = |name: &str, texture: usize, both: bool, extras: String| format!(
        r#"{{"name":"{name}","pbrMetallicRoughness":{{"baseColorTexture":{{"index":{texture}}},"metallicFactor":0,"roughnessFactor":1}},"alphaMode":"OPAQUE","doubleSided":{both},"extras":{{"UN_avatar_material":{{"family":"liltoon","unMaterialModel":"UNToon",{colours},{extras}}}}}}}"#);
    let fur = format!(
        r#""sourceShader":"Hidden/lilToonFurTwoPass","floatParams":{{{shade},"_UseFur":1,"_FurLayerNum":3,"_FurVectorScale":1,"_FurGravity":0,"_FurAO":0.2,"_FurRootOffset":{},"_FurCutoutLength":{},"_FurRandomize":{},"_Cutoff":0.001,"_Cull":2,"_FurCull":0,"_FlipNormal":0,"_FurNoiseTiling":{repeats}}},"vectorParams":{{"_FurVector":[0,0,1,{reach}]}},"untoon":{{"furLengthMaskTextureIndex":2,"furVectorTextureIndex":3,"furNoiseMaskTextureIndex":4}}"#,
        mix(-1., -0.7), mix(0.8, 0.39), 0.34 * wool);
    // As in lilToon, the skin shows its front alone and the strands both of their sides, lit alike.
    // U.N. Avatar 2.4.0 reads no `_FurCull` and leaves out the strands that face away.
    vec![entry("Coat", 0, false, fur), entry("Parts", 1, true, format!(r#""sourceShader":"lilToon","floatParams":{{{shade}}},"untoon":{{}}"#))]
}

/// The VRM file of a rabbit built with `ExportModel::build_standing`.
pub fn vrm(model: &ExportModel, textures: &Textures, meta: &Meta, protect_highlights: bool) -> Result<Vec<u8>, String> {
    write(model, textures, meta, protect_highlights, false)
}

/// The same rabbit for U.N. Avatar, with its fur.
pub fn unavatar(model: &ExportModel, textures: &Textures, meta: &Meta) -> Result<Vec<u8>, String> {
    write(model, textures, meta, false, true)
}

fn write(model: &ExportModel, textures: &Textures, meta: &Meta, protect_highlights: bool, furred: bool) -> Result<Vec<u8>, String> {
    if let Some(png) = meta.thumbnail_png {
        validate_square_png(png)?;
    }
    let stance = model.stance.as_ref().expect("a VRM needs the standing rabbit: ExportModel::build_standing");
    let unit = METRES_PER_UNIT * model.scale;
    // The maker looks along +x with +z to the rabbit's right; VRM looks along +z with +x to its left.
    let turn = |[x, y, z]: [f32; 3]| [-z, y, x];
    let place = |p: [f32; 3]| turn(p).map(|c| c * unit);
    let mut buffer = Buffer::default();

    // One node per bone, each only shifted from its parent, then the node that holds the skin,
    // followed by optional virtual tip nodes used exclusively by VRMC_springBone.
    let at: Vec<[f32; 3]> = stance.bones.iter().map(|b| place(b.2.to_array())).collect();
    let tip_at: Vec<[f32; 3]> = stance.bones.iter().map(|b| place(b.3.to_array())).collect();
    let bone_index = |name: &str| stance.bones.iter().position(|b| b.0 == name);
    let mut node_children: Vec<Vec<usize>> = (0..stance.bones.len())
        .map(|i| stance.bones.iter().enumerate().filter(|(_, b)| b.1 == i as i32).map(|(k, _)| k).collect())
        .collect();
    let skin_node = stance.bones.len();
    let mut extra_nodes: Vec<(String, [f32; 3])> = Vec::new();
    let mut add_tip_node = |parent: usize, name: String, local_offset: [f32; 3]| -> usize {
        let idx = skin_node + 1 + extra_nodes.len();
        extra_nodes.push((name, local_offset));
        node_children[parent].push(idx);
        idx
    };

    // Build spring chains for ears (including EarFlex when present) and tail.
    let mut springs: Vec<Spring> = Vec::new();
    let mut ear_segments: Vec<(Vec3, Vec3)> = Vec::new();
    let mut max_ear_hit_radius: f32 = 0.0;
    for side in ["L", "R"] {
        let Some(ear_idx) = bone_index(&format!("Ear.{side}")) else { continue };
        let flex_idx = bone_index(&format!("EarFlex.{side}"));
        let term_idx = flex_idx.unwrap_or(ear_idx);
        let local_tip = [
            tip_at[term_idx][0] - at[term_idx][0],
            tip_at[term_idx][1] - at[term_idx][1],
            tip_at[term_idx][2] - at[term_idx][2],
        ];
        if Vec3::from_array(local_tip).length() <= MIN_SPRING_LEN_M {
            continue;
        }
        let tip_node = add_tip_node(term_idx, format!("EarTip.{side}"), local_tip);
        let joints = if let Some(flex) = flex_idx {
            ear_segments.push((Vec3::from_array(at[ear_idx]), Vec3::from_array(tip_at[ear_idx])));
            ear_segments.push((Vec3::from_array(at[flex]), Vec3::from_array(tip_at[flex])));
            max_ear_hit_radius = max_ear_hit_radius.max(0.025).max(0.022);
            vec![
                (ear_idx, Some([0.025, 1.8, 0.10, 0.60])),
                (flex, Some([0.022, 1.0, 0.18, 0.55])),
                (tip_node, None),
            ]
        } else if model.morphology.ear_carriage >= 1.0 {
            ear_segments.push((Vec3::from_array(at[ear_idx]), Vec3::from_array(tip_at[ear_idx])));
            max_ear_hit_radius = max_ear_hit_radius.max(0.028);
            vec![
                (ear_idx, Some([0.028, 1.2, 0.15, 0.60])),
                (tip_node, None),
            ]
        } else {
            ear_segments.push((Vec3::from_array(at[ear_idx]), Vec3::from_array(tip_at[ear_idx])));
            max_ear_hit_radius = max_ear_hit_radius.max(0.025);
            vec![
                (ear_idx, Some([0.025, 2.2, 0.05, 0.65])),
                (tip_node, None),
            ]
        };
        springs.push(Spring { name: format!("Ear.{side}"), root: ear_idx, joints });
    }

    let tail_spring = bone_index("Tail").and_then(|tail_idx| {
        let local_tip = [
            tip_at[tail_idx][0] - at[tail_idx][0],
            tip_at[tail_idx][1] - at[tail_idx][1],
            tip_at[tail_idx][2] - at[tail_idx][2],
        ];
        if Vec3::from_array(local_tip).length() <= MIN_SPRING_LEN_M {
            return None;
        }
        let tip_node = add_tip_node(tail_idx, "TailTip".into(), local_tip);
        Some(Spring { name: "Tail".into(), root: tail_idx, joints: vec![(tail_idx, Some([0.025, 1.8, 0.08, 0.65])), (tip_node, None)] })
    });

    let mut nodes: Vec<String> = stance.bones.iter().enumerate().map(|(i, (name, parent, _, _))| {
        let from = if *parent < 0 { [0.; 3] } else { at[*parent as usize] };
        let children = if node_children[i].is_empty() {
            String::new()
        } else {
            format!(r#","children":[{}]"#, node_children[i].iter().map(|k| k.to_string()).collect::<Vec<_>>().join(","))
        };
        format!(r#"{{"name":{},"translation":[{},{},{}]{children}}}"#, quote(name), at[i][0] - from[0], at[i][1] - from[1], at[i][2] - from[2])
    }).collect();
    nodes.push(r#"{"name":"Rabbit","mesh":0,"skin":0}"#.into());
    for (name, t) in &extra_nodes {
        nodes.push(format!(r#"{{"name":{},"translation":[{},{},{}]}}"#, quote(name), t[0], t[1], t[2]));
    }
    let mut roots: Vec<String> = stance.bones.iter().enumerate().filter(|(_, b)| b.1 < 0).map(|(i, _)| i.to_string()).chain([skin_node.to_string()]).collect();
    if furred {
        // One node holds the whole rabbit: U.N. Avatar names bones by their path below it.
        nodes.push(format!(r#"{{"name":"Usagi","children":[{}]}}"#, roots.join(",")));
        roots = vec![(nodes.len() - 1).to_string()];
    }
    let inverse: Vec<[f32; 16]> = at.iter().map(|p| [1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., -p[0], -p[1], -p[2], 1.]).collect();
    let inverse_bind = buffer.floats(&inverse, false, None);

    // One primitive per atlas: the coat, and the small parts.
    // Append VRM-only blinkLeft/blinkRight targets after existing shapes so blink stays at index 0.
    let mut shapes: Vec<&str> = Vec::new();
    for p in &model.parts {
        for s in &p.shapes { if !shapes.contains(&s.0) { shapes.push(s.0); } }
    }
    let has_blink = shapes.contains(&"blink");
    let mut made: Vec<Shape> = Vec::new();
    if furred {
        // U.N. Avatar drives a face by the names of perfect sync.
        if has_blink {
            made.push(("eyeBlinkLeft", vec![("blink", 1.)], Some(-1.)));
            made.push(("eyeBlinkRight", vec![("blink", 1.)], Some(1.)));
        }
        if shapes.contains(&"lip") { made.push(("jawOpen", vec![("lip", 1.), ("nostril", 0.35)], None)); }
    } else {
        made.extend(shapes.iter().map(|&s| (s, vec![(s, 1.)], None)));
        if has_blink {
            made.push(("blinkLeft", vec![("blink", 1.)], Some(-1.)));
            made.push(("blinkRight", vec![("blink", 1.)], Some(1.)));
        }
    }
    let shapes: Vec<&str> = made.iter().map(|s| s.0).collect();
    let mut primitives = Vec::new();
    for atlas in 0..model.atlases.len() {
        let parts: Vec<_> = model.parts.iter().filter(|p| p.atlas == atlas).collect();
        let size = model.atlases[atlas].size as f32;
        let vertices = || parts.iter().flat_map(|p| p.vertices.iter());
        let positions: Vec<[f32; 3]> = vertices().map(|v| place(v.p)).collect();
        let normals: Vec<[f32; 3]> = vertices().map(|v| turn(Vec3::from_array(v.n).normalize_or(Vec3::Y).to_array())).collect();
        let uv: Vec<[f32; 2]> = parts.iter().flat_map(|p| p.uv.iter()).map(|uv| [uv[0] / size, uv[1] / size]).collect();
        // A joint that carries no weight is written as joint 0, as glTF asks.
        let skin = || parts.iter().flat_map(|p| p.skin.iter());
        let joints: Vec<[u16; 4]> = skin().map(|s| s.map(|(bone, w)| if w > 0. { stance.index[bone as usize] as u16 } else { 0 })).collect();
        let weights: Vec<[f32; 4]> = skin().map(|s| s.map(|(_, w)| w)).collect();
        let mut indices: Vec<u32> = Vec::new();
        let mut base = 0;
        for p in &parts {
            indices.extend(p.indices.iter().map(|i| i + base));
            base += p.vertices.len() as u32;
        }
        let position = buffer.floats(&positions, true, Some(34962));
        let normal = buffer.floats(&normals, false, Some(34962));
        let texcoord = buffer.floats(&uv, false, Some(34962));
        let view = buffer.view(bytemuck::cast_slice(&joints), Some(34962));
        buffer.accessors.push(format!(r#"{{"bufferView":{view},"componentType":5123,"count":{},"type":"VEC4"}}"#, joints.len()));
        let joint = buffer.accessors.len() - 1;
        let weight = buffer.floats(&weights, false, Some(34962));
        let view = buffer.view(bytemuck::cast_slice(&indices), Some(34963));
        buffer.accessors.push(format!(r#"{{"bufferView":{view},"componentType":5125,"count":{},"type":"SCALAR"}}"#, indices.len()));
        let index = buffer.accessors.len() - 1;
        let tangent = if furred {
            format!(r#","TANGENT":{}"#, buffer.floats(&tangents(&positions, &normals, &uv, &indices), false, Some(34962)))
        } else { String::new() };
        // Every primitive of a mesh carries every shape, moved or not.
        // In model coordinates, v.p[2] < 0 is the rabbit's left (VRM +x), > 0 is right (VRM -x).
        let targets: Vec<String> = made.iter().map(|(_, sources, side)| {
            let moved: Vec<[f32; 3]> = parts.iter().flat_map(|p| {
                let mut sum = vec![Vec3::ZERO; p.vertices.len()];
                for (source, weight) in sources {
                    let Some(shape) = p.shapes.iter().find(|s| s.0 == *source) else { continue };
                    for ((to, d), v) in sum.iter_mut().zip(&shape.1).zip(&p.vertices) {
                        if side.is_none_or(|sign| v.p[2] * sign > 0.) { *to += Vec3::from_array(*d) * *weight; }
                    }
                }
                sum.into_iter().map(|d| if d == Vec3::ZERO { [0.; 3] } else { place(d.to_array()) })
            }).collect();
            format!(r#"{{"POSITION":{}}}"#, buffer.floats(&moved, true, Some(34962)))
        }).collect();
        primitives.push(format!(
            r#"{{"attributes":{{"POSITION":{position},"NORMAL":{normal},"TEXCOORD_0":{texcoord},"JOINTS_0":{joint},"WEIGHTS_0":{weight}{tangent}}},"indices":{index},"material":{atlas},"targets":[{}]}}"#,
            targets.join(",")));
    }

    let mut images: Vec<String> = [&textures.coat, &textures.parts].iter().zip(["Coat", "Parts"]).map(|(image, name)| {
        let png = if protect_highlights {
            bake::png_rows(image, |row| row.chunks_exact_mut(4).for_each(highlight))
        } else {
            bake::png(image)
        };
        let view = buffer.view(&png, None);
        format!(r#"{{"name":"{name}","bufferView":{view},"mimeType":"image/png"}}"#)
    }).collect();
    let looks = furred.then(|| {
        for (name, image) in [("FurLength", &textures.length), ("FurLay", &textures.lay), ("FurStrands", &strands())] {
            let view = buffer.view(&bake::png(image), None);
            images.push(format!(r#"{{"name":"{name}","bufferView":{view},"mimeType":"image/png"}}"#));
        }
        let atlas = &model.atlases[0];
        liltoon(model.wool_fraction(), textures.longest * unit, atlas.size as f32 / atlas.texels_per_unit * unit)
    });
    let thumbnail_field = if let Some(png) = meta.thumbnail_png {
        let thumb_index = images.len();
        let view = buffer.view(png, None);
        images.push(format!(r#"{{"name":"Thumbnail","bufferView":{view},"mimeType":"image/png"}}"#));
        format!(r#","thumbnailImage":{thumb_index}"#)
    } else {
        String::new()
    };
    // MToon has no fur: the coat is its colour on the skin, with long hair carried as shape
    // (`ExportModel::loft`). Keep a softer shadow floor and slight negative shift aligned with
    // `lilToon` so lit/unlit transitions avoid harsh banding on white coats and dark pelt areas.
    let materials: Vec<String> = if let Some(looks) = &looks { looks.clone() } else { ["Coat", "Parts"].iter().enumerate().map(|(i, name)| format!(
        r#"{{"name":"{name}","pbrMetallicRoughness":{{"baseColorTexture":{{"index":{i}}},"metallicFactor":0,"roughnessFactor":1}},"alphaMode":"OPAQUE","doubleSided":{},"extensions":{{"KHR_materials_unlit":{{}},"VRMC_materials_mtoon":{{"specVersion":"1.0","shadeColorFactor":[0.34,0.34,0.34],"shadeMultiplyTexture":{{"index":{i}}},"shadingShiftFactor":-0.15,"shadingToonyFactor":0.1,"giEqualizationFactor":0.9}}}}}}"#,
        i == 1)).collect() };

    // Midway between the eyes, from the head bone: where the avatar looks from.
    let head = stance.human.iter().find(|h| h.0 == "Head").and_then(|h| bone_index(&h.1)).expect("head");
    let eyes: Vec<Vec3> = model.parts.iter().filter(|p| p.name == "eyes").flat_map(|p| p.vertices.iter().map(|v| Vec3::from_array(place(v.p)))).collect();
    let gaze = eyes.iter().sum::<Vec3>() / eyes.len().max(1) as f32 - Vec3::from_array(at[head]);
    let humans: Vec<String> = stance.human.iter().map(|(human, bone)| {
        format!(r#""{}":{{"node":{}}}"#, human_name(human), bone_index(bone).expect("bone of the human map"))
    }).collect();

    // Head sphere collider for ear springs only, omitted if it would penetrate at rest.
    let head_collider_radius = if !ear_segments.is_empty() {
        let head_center_local = Vec3::new(0.0, gaze.y * 0.5, gaze.z * 0.35);
        let head_center_world = Vec3::from_array(at[head]) + head_center_local;
        let min_dist = ear_segments.iter()
            .map(|&(a, b)| seg_dist(head_center_world, a, b))
            .fold(f32::INFINITY, f32::min);
        let r = min_dist - max_ear_hit_radius - 0.005;
        (r.is_finite() && r >= MIN_COLLIDER_RADIUS_M).then_some((head_center_local, r))
    } else {
        None
    };

    let ears = springs.len();
    springs.extend(tail_spring);
    let spring_entries: Vec<String> = springs.iter().enumerate().map(|(i, spring)| {
        let joints: Vec<String> = spring.joints.iter().map(|&(node, sway)| match sway {
            Some([hit_radius, stiffness, gravity_power, drag_force]) => format!(
                r#"{{"node":{node},"hitRadius":{hit_radius},"stiffness":{stiffness},"gravityPower":{gravity_power},"gravityDir":[0,-1,0],"dragForce":{drag_force}}}"#),
            None => format!(r#"{{"node":{node}}}"#),
        }).collect();
        // Only the ears can meet the head.
        let meets = if i < ears && head_collider_radius.is_some() { r#","colliderGroups":[0]"# } else { "" };
        format!(r#"{{"name":{},"joints":[{}]{meets}}}"#, quote(&spring.name), joints.join(","))
    }).collect();
    let has_spring_bone = !spring_entries.is_empty();
    let spring_bone_ext = if has_spring_bone {
        let collider_part = match head_collider_radius {
            Some((offset, radius)) => format!(
                r#""colliders":[{{"node":{head},"shape":{{"sphere":{{"offset":[{},{},{}],"radius":{radius}}}}}}}],"colliderGroups":[{{"name":"Head","colliders":[0]}}],"#,
                offset.x, offset.y, offset.z
            ),
            None => String::new(),
        };
        format!(
            r#","VRMC_springBone":{{"specVersion":"1.0",{collider_part}"springs":[{}]}}"#,
            spring_entries.join(",")
        )
    } else {
        String::new()
    };

    let bind_list = |pairs: &[(&str, f32)]| -> String {
        pairs.iter()
            .filter_map(|&(name, w)| {
                shapes.iter().position(|s| *s == name).map(|idx| {
                    format!(r#"{{"node":{skin_node},"index":{idx},"weight":{w}}}"#)
                })
            })
            .collect::<Vec<_>>()
            .join(",")
    };
    let expr = |pairs: &[(&str, f32)], override_blink: &str| {
        format!(
            r#"{{"morphTargetBinds":[{}],"isBinary":false,"overrideBlink":"{override_blink}","overrideLookAt":"none","overrideMouth":"none"}}"#,
            bind_list(pairs)
        )
    };
    let mut preset: Vec<String> = Vec::new();
    let preset_defs: [(&str, &[(&str, f32)], &str); 12] = [
        ("blink", &[("blink", 1.0)], "none"),
        ("blinkLeft", &[("blinkLeft", 1.0)], "none"),
        ("blinkRight", &[("blinkRight", 1.0)], "none"),
        ("aa", &[("lip", 1.0), ("nostril", 0.35)], "none"),
        ("oh", &[("lip", 0.75), ("nostril", 0.25)], "none"),
        ("ou", &[("lip", 0.50), ("nostril", 0.50)], "none"),
        ("ee", &[("lip", 0.65), ("nostril", 0.15)], "none"),
        ("ih", &[("lip", 0.40), ("nostril", 0.20)], "none"),
        ("neutral", &[], "none"),
        ("relaxed", &[("blink", 1.0)], "block"),
        ("happy", &[("blink", 1.0), ("lip", 0.45), ("nostril", 0.35)], "block"),
        ("surprised", &[("nostril", 0.90), ("lip", 0.25)], "block"),
    ];
    for (name, binds, override_blink) in preset_defs {
        if name == "neutral" || !bind_list(binds).is_empty() {
            preset.push(format!(r#""{name}":{}"#, expr(binds, override_blink)));
        }
    }
    let custom: Vec<String> = shapes.iter()
        .filter(|s| !matches!(**s, "blink" | "blinkLeft" | "blinkRight"))
        .map(|s| format!(r#""{s}":{}"#, expr(&[(s, 1.0)], "none")))
        .collect();
    let names: Vec<String> = shapes.iter().map(|s| quote(s)).collect();
    let joints: Vec<String> = (0..stance.bones.len()).map(|i| i.to_string()).collect();
    let extensions_used = if furred {
        r#""UN_avatar","USAGI_avatar""#
    } else if has_spring_bone {
        r#""VRMC_vrm","VRMC_springBone","VRMC_materials_mtoon","KHR_materials_unlit","USAGI_avatar""#
    } else {
        r#""VRMC_vrm","VRMC_materials_mtoon","KHR_materials_unlit","USAGI_avatar""#
    };

    let avatar = if furred {
        // U.N. Avatar finds bones by their path, and reads offsets with x mirrored, as Unity has it.
        let path = |mut i: usize| {
            let mut names = vec![stance.bones[i].0.as_str()];
            while stance.bones[i].1 >= 0 { i = stance.bones[i].1 as usize; names.push(&stance.bones[i].0); }
            names.reverse();
            names.join("/")
        };
        let bones: Vec<String> = stance.human.iter().map(|(human, bone)| format!(r#""{}":{}"#, human_name(human), quote(&path(bone_index(bone).expect("bone of the human map"))))).collect();
        let dynamics: Vec<String> = springs.iter().filter_map(|spring| {
            let [radius, stiffness, gravity, drag] = spring.joints[0].1?;
            Some(format!(r#"{{"id":{0},"name":{0},"source":"vrm_spring_bone","enabled":true,"roots":[{1}],"stiffness":{stiffness},"drag":{drag},"gravityPower":{gravity},"gravity":[0,-1,0],"radius":{radius}}}"#, quote(&spring.name), spring.root))
        }).collect();
        let colliders = head_collider_radius.map_or(String::new(), |(at, radius)| format!(
            r#"{{"id":"head","node":{{"path":{}}},"shape":"sphere","offset":[{},{},{}],"radius":{radius}}}"#, quote(&path(head)), -at.x, at.y, at.z));
        format!(
            r#""UN_avatar":{{"specVersion":"0.1.0","manifest":{{"generator":"Usagi Avatar Maker","sourceType":"gltf"}},"humanoid":{{{}}},"dynamics":[{}],"colliders":[{colliders}],"provenance":{{"name":{},"authors":[{}],"licenseUrl":{}}}}}"#,
            bones.join(","), dynamics.join(","), quote(meta.name), quote(meta.author), quote(meta.terms_url))
    } else {
        format!(
            concat!(
                r#""VRMC_vrm":{{"specVersion":"1.0","#,
                r#""meta":{{"name":{name},"version":{version},"authors":[{author}],"licenseUrl":"https://vrm.dev/licenses/1.0/","otherLicenseUrl":{terms_url}{thumbnail_field},{permissions}}},"#,
                r#""humanoid":{{"humanBones":{{{humans}}}}},"#,
                r#""expressions":{{"preset":{{{preset}}},"custom":{{{custom}}}}},"#,
                r#""lookAt":{{"offsetFromHeadBone":[{gx},{gy},{gz}],"type":"bone"}}}}{spring_bone_ext}"#,
            ),
            name = quote(meta.name), version = quote(meta.version), author = quote(meta.author), terms_url = quote(meta.terms_url), thumbnail_field = thumbnail_field, permissions = PERMISSIONS,
            humans = humans.join(","), preset = preset.join(","), custom = custom.join(","), gx = gaze.x, gy = gaze.y, gz = gaze.z,
            spring_bone_ext = spring_bone_ext,
        )
    };

    let json = format!(
        concat!(
            r#"{{"asset":{{"version":"2.0","generator":"Usagi Avatar Maker","extras":{{"usage":{terms}}}}},"#,
            r#""extensionsUsed":[{extensions_used}],"#,
            r#""scene":0,"scenes":[{{"nodes":[{roots}]}}],"nodes":[{nodes}],"#,
            r#""meshes":[{{"name":"Rabbit","primitives":[{primitives}],"extras":{{"targetNames":[{names}]}}}}],"#,
            r#""skins":[{{"inverseBindMatrices":{inverse_bind},"joints":[{skin_joints}]}}],"#,
            r#""materials":[{materials}],"textures":[{texture_list}],"#,
            r#""samplers":[{{"magFilter":9729,"minFilter":9987,"wrapS":33071,"wrapT":33071}}{strand_sampler}],"images":[{images}],"#,
            r#""accessors":[{accessors}],"bufferViews":[{views}],"buffers":[{{"byteLength":{length}}}],"#,
            r#""extensions":{{"USAGI_avatar":{{"data":{code}}},{avatar}}}}}"#,
        ),
        extensions_used = extensions_used,
        roots = roots.join(","), nodes = nodes.join(","), primitives = primitives.join(","), names = names.join(","),
        inverse_bind = inverse_bind, skin_joints = joints.join(","), materials = materials.join(","), images = images.join(","),
        accessors = buffer.accessors.join(","), views = buffer.views.join(","), length = buffer.bytes.len(),
        code = quote(meta.code), terms = quote(meta.terms), avatar = avatar,
        // The noise of the strands repeats, and lilToon reads it with the sampler of the coat.
        texture_list = (0..if furred { 5 } else { 2 }).map(|i| format!(r#"{{"sampler":{},"source":{i}}}"#, u8::from(furred && matches!(i, 0 | 4)))).collect::<Vec<_>>().join(","),
        strand_sampler = if furred { r#",{"magFilter":9729,"minFilter":9987,"wrapS":10497,"wrapT":10497}"# } else { "" },
    );

    // Binary glTF: a header, the JSON padded with spaces, the buffer padded with zeros.
    let mut json = json.into_bytes();
    while json.len() % 4 != 0 { json.push(b' '); }
    let mut bin = buffer.bytes;
    while bin.len() % 4 != 0 { bin.push(0); }
    let mut out = Vec::with_capacity(28 + json.len() + bin.len());
    out.extend(b"glTF");
    out.extend(2u32.to_le_bytes());
    out.extend((28 + json.len() as u32 + bin.len() as u32).to_le_bytes());
    out.extend((json.len() as u32).to_le_bytes());
    out.extend(b"JSON");
    out.extend(&json);
    out.extend((bin.len() as u32).to_le_bytes());
    out.extend(b"BIN\0");
    out.extend(&bin);
    Ok(out)
}

#[cfg(test)]
mod tests {
    #[test]
    fn highlight_rolloff_preserves_dark_colours_alpha_and_neutral_order() {
        let mut last = 0;
        for v in 0..=255 {
            let mut rgba = [v,v,v,127];
            super::highlight(&mut rgba);
            assert_eq!(rgba, [rgba[0],rgba[0],rgba[0],127]);
            assert!((last..=v).contains(&rgba[0]));
            if v <= 152 { assert_eq!(v,rgba[0]); }
            last = rgba[0];
        }
        assert_eq!(last,195);
        let mut warm = [251,201,105,255];
        super::highlight(&mut warm);
        assert_eq!(warm,[251,201,105,255]);
    }

    #[test]
    fn usages_vrm_asks_about_follow_the_terms() {
        for (usage, allowed) in [("allowExcessivelyViolentUsage", true), ("allowExcessivelySexualUsage", true), ("allowPoliticalOrReligiousUsage", false), ("allowAntisocialOrHateUsage", false)] {
            assert!(super::PERMISSIONS.contains(&format!("\"{usage}\":{allowed}")), "{usage}");
        }
        assert!(super::PERMISSIONS.contains(r#""commercialUsage":"personalProfit""#));
    }

    #[test]
    fn human_bones_take_vrm_names() {
        assert_eq!(super::human_name("LeftUpperLeg"), "leftUpperLeg");
        assert_eq!(super::human_name("Hips"), "hips");
    }

    fn parse_glb_json(file: &[u8]) -> (String, &[u8]) {
        assert_eq!(&file[..4], b"glTF");
        assert_eq!(u32::from_le_bytes(file[8..12].try_into().unwrap()) as usize, file.len());
        let json_length = u32::from_le_bytes(file[12..16].try_into().unwrap()) as usize;
        assert_eq!(json_length % 4, 0);
        let json = std::str::from_utf8(&file[20..20 + json_length]).unwrap().to_string();
        assert_eq!(&file[24 + json_length..28 + json_length], b"BIN\0");
        let bin_length = u32::from_le_bytes(file[20 + json_length..24 + json_length].try_into().unwrap()) as usize;
        (json, &file[28 + json_length..28 + json_length + bin_length])
    }

    fn meta(thumbnail_png: Option<&[u8]>) -> super::Meta<'_> {
        super::Meta {
            name: "t\"est",
            author: "a",
            version: "1",
            code: "U1.x",
            terms: "terms",
            terms_url: "https://example.com/t.txt",
            thumbnail_png,
        }
    }

    fn square_png(size: u32) -> Vec<u8> {
        let pixels = vec![128u8; (size * size * 4) as usize];
        crate::bake::png(&crate::bake::Image { size, rgba: pixels })
    }

    #[test]
    fn file_is_a_binary_gltf_that_names_its_parts() {
        let model = crate::export::ExportModel::build_standing(&crate::head_export::preset("mountain"), 8_000);
        let textures = model.bake(&Default::default());
        let file = super::vrm(&model, &textures, &meta(None), true).unwrap();
        let (json, _) = parse_glb_json(&file);
        for part in [
            r#""name":"t\"est""#,
            r#""leftUpperArm":{"node":"#,
            r#""leftToes":{"node":"#,
            r#""rightToes":{"node":"#,
            r#""blink":{"morphTargetBinds""#,
            r#""blinkLeft":{"morphTargetBinds""#,
            r#""blinkRight":{"morphTargetBinds""#,
            r#""aa":{"morphTargetBinds""#,
            r#""ih":{"morphTargetBinds""#,
            r#""ou":{"morphTargetBinds""#,
            r#""ee":{"morphTargetBinds""#,
            r#""oh":{"morphTargetBinds""#,
            r#""happy":{"morphTargetBinds""#,
            r#""relaxed":{"morphTargetBinds""#,
            r#""surprised":{"morphTargetBinds""#,
            r#""neutral":{"morphTargetBinds":[]"#,
            r#""nostril":{"morphTargetBinds""#,
            r#""lip":{"morphTargetBinds""#,
            r#""USAGI_avatar":{"data":"U1.x"}"#,
            r#""VRMC_springBone""#,
            r#""shadeColorFactor":[0.34,0.34,0.34]"#,
            r#""shadingShiftFactor":-0.15"#,
            r#""relaxed":{"morphTargetBinds":[{"node":42,"index":2,"weight":1}]"#,
            r#""happy":{"morphTargetBinds":[{"node":42,"index":2,"weight":1},{"node":42,"index":1,"weight":0.45},{"node":42,"index":0,"weight":0.35}]"#,
            r#""licenseUrl":"https://vrm.dev/licenses/1.0/""#,
            r#""otherLicenseUrl":"https://example.com/t.txt""#,
        ] {
            assert!(json.contains(part), "{part}");
        }
        assert!(!json.contains(r#""angry":"#));
        assert!(!json.contains(r#""sad":"#));
        assert!(!json.contains(r#""thumbnailImage""#));
    }

    #[test]
    fn square_thumbnail_embeds_at_image_index_2_and_invalid_png_fails() {
        let model = crate::export::ExportModel::build_standing(&crate::head_export::preset("mountain"), 8_000);
        let textures = model.bake(&Default::default());
        let thumb = square_png(4);
        let file = super::vrm(&model, &textures, &meta(Some(&thumb)), false).unwrap();
        let (json, _) = parse_glb_json(&file);
        assert!(json.contains(r#""thumbnailImage":2"#));
        assert!(json.contains(r#""name":"Thumbnail""#));

        // Corrupt PNG bytes fail.
        assert!(super::vrm(&model, &textures, &meta(Some(&[1, 2, 3, 4])), false).is_err());

        // Non-square PNG fails.
        let mut rect = thumb.clone();
        rect[16..20].copy_from_slice(&8u32.to_be_bytes());
        assert!(super::vrm(&model, &textures, &meta(Some(&rect)), false).is_err());
    }

    #[test]
    fn spring_bones_adapt_to_ear_carriage_and_tailless_species() {
        // Mountain hare: upright ears + tail.
        let hare = crate::export::ExportModel::build_standing(&crate::species::shape("mountain").unwrap(), 8_000);
        let hare_tex = hare.bake(&Default::default());
        let (hare_json, _) = parse_glb_json(&super::vrm(&hare, &hare_tex, &meta(None), false).unwrap());
        assert!(hare_json.contains(r#""name":"EarTip.L""#));
        assert!(hare_json.contains(r#""name":"EarTip.R""#));
        assert!(hare_json.contains(r#""name":"TailTip""#));
        assert!(hare_json.contains(r#""name":"Tail","joints""#));

        // Holland Lop: full lop ears + tail.
        let lop = crate::export::ExportModel::build_standing(&crate::species::shape("lop").unwrap(), 8_000);
        let lop_tex = lop.bake(&Default::default());
        let (lop_json, _) = parse_glb_json(&super::vrm(&lop, &lop_tex, &meta(None), false).unwrap());
        assert!(lop_json.contains(r#""name":"Ear.L""#));
        assert!(lop_json.contains(r#""name":"EarTip.L""#));
        assert!(lop_json.contains(r#""name":"Tail","joints""#));
        assert!(lop_json.contains(r#""stiffness":1.2"#));

        // Pika: upright ears, tailless -> NO tail spring.
        let pika = crate::export::ExportModel::build_standing(&crate::species::shape("pika").unwrap(), 8_000);
        let pika_tex = pika.bake(&Default::default());
        let (pika_json, _) = parse_glb_json(&super::vrm(&pika, &pika_tex, &meta(None), false).unwrap());
        assert!(pika_json.contains(r#""name":"Ear.L""#));
        assert!(!pika_json.contains(r#""name":"TailTip""#));
        assert!(!pika_json.contains(r#""name":"Tail","joints""#));

        // 50:50 mountain/lop: semi-lop with EarFlex.L / EarFlex.R chains.
        let mut weights = vec![0u32; crate::species::all().len()];
        weights[crate::species::by_key("mountain").unwrap()] = 1;
        weights[crate::species::by_key("lop").unwrap()] = 1;
        let semi = crate::export::ExportModel::build_standing(&crate::species::mix(&weights).unwrap(), 8_000);
        let semi_tex = semi.bake(&Default::default());
        let (semi_json, _) = parse_glb_json(&super::vrm(&semi, &semi_tex, &meta(None), false).unwrap());
        let skin_joints_count = semi.stance.as_ref().unwrap().bones.len();
        assert!(semi_json.contains(r#""name":"EarFlex.L""#));
        assert!(semi_json.contains(r#""name":"EarTip.L""#));
        assert!(semi_json.contains(r#""stiffness":1,"#));
        // skins[0].joints must keep exactly stance.bones.len() entries (no virtual tips).
        let joints_prefix = format!(r#""joints":[{}]"#, (0..skin_joints_count).map(|i| i.to_string()).collect::<Vec<_>>().join(","));
        assert!(semi_json.contains(&joints_prefix));
    }

    #[test]
    fn blink_left_and_right_separate_eyes_by_side() {
        let model = crate::export::ExportModel::build_standing(&crate::head_export::preset("mountain"), 8_000);
        let textures = model.bake(&Default::default());
        let file = super::vrm(&model, &textures, &meta(None), false).unwrap();
        let (json_str, bin) = parse_glb_json(&file);
        // Extract targetNames list from meshes[0].extras.targetNames.
        let tn_marker = r#""targetNames":["#;
        let tn_start = json_str.find(tn_marker).unwrap() + tn_marker.len();
        let tn_end = json_str[tn_start..].find(']').unwrap() + tn_start;
        let target_names: Vec<&str> = json_str[tn_start..tn_end]
            .split(',')
            .map(|s| s.trim_matches('"'))
            .collect();
        let left_i = target_names.iter().position(|&s| s == "blinkLeft").unwrap();
        let right_i = target_names.iter().position(|&s| s == "blinkRight").unwrap();

        // Parse bufferViews byteOffset array.
        let bv_marker = r#""bufferViews":["#;
        let bv_start = json_str.find(bv_marker).unwrap() + bv_marker.len();
        let bv_end = json_str[bv_start..].find("],\"buffers\"").unwrap() + bv_start;
        let bv_offsets: Vec<usize> = json_str[bv_start..bv_end]
            .split(r#""byteOffset":"#)
            .skip(1)
            .map(|seg| seg.split(|c: char| !c.is_ascii_digit()).next().unwrap().parse().unwrap())
            .collect();

        // Parse accessors (bufferView, count) array.
        let acc_marker = r#""accessors":["#;
        let acc_start = json_str.find(acc_marker).unwrap() + acc_marker.len();
        let acc_end = json_str[acc_start..].find("],\"bufferViews\"").unwrap() + acc_start;
        let acc_info: Vec<(usize, usize)> = json_str[acc_start..acc_end]
            .split(r#""bufferView":"#)
            .skip(1)
            .map(|seg| {
                let bv: usize = seg.split(|c: char| !c.is_ascii_digit()).next().unwrap().parse().unwrap();
                let c_pos = seg.find(r#""count":"#).unwrap() + r#""count":"#.len();
                let count: usize = seg[c_pos..].split(|c: char| !c.is_ascii_digit()).next().unwrap().parse().unwrap();
                (bv, count)
            })
            .collect();

        let read_vec3 = |acc_idx: usize| -> Vec<[f32; 3]> {
            let (bv, count) = acc_info[acc_idx];
            let off = bv_offsets[bv];
            bin[off..off + count * 12]
                .chunks_exact(12)
                .map(|c| [
                    f32::from_le_bytes(c[0..4].try_into().unwrap()),
                    f32::from_le_bytes(c[4..8].try_into().unwrap()),
                    f32::from_le_bytes(c[8..12].try_into().unwrap()),
                ])
                .collect()
        };

        let mut moved_left_x = Vec::new();
        let mut moved_right_x = Vec::new();
        for seg in json_str.split(r#""attributes":{"POSITION":"#).skip(1) {
            let pos_acc: usize = seg.split(|c: char| !c.is_ascii_digit()).next().unwrap().parse().unwrap();
            let pos = read_vec3(pos_acc);
            let t_marker = r#""targets":["#;
            let t_start = seg.find(t_marker).unwrap() + t_marker.len();
            let t_end = seg[t_start..].find(']').unwrap() + t_start;
            let target_accs: Vec<usize> = seg[t_start..t_end]
                .split(r#""POSITION":"#)
                .skip(1)
                .map(|s| s.split(|c: char| !c.is_ascii_digit()).next().unwrap().parse().unwrap())
                .collect();
            for (k, d) in read_vec3(target_accs[left_i]).iter().enumerate() {
                if d[0] != 0. || d[1] != 0. || d[2] != 0. { moved_left_x.push(pos[k][0]); }
            }
            for (k, d) in read_vec3(target_accs[right_i]).iter().enumerate() {
                if d[0] != 0. || d[1] != 0. || d[2] != 0. { moved_right_x.push(pos[k][0]); }
            }
        }
        assert!(!moved_left_x.is_empty() && moved_left_x.iter().all(|&x| x > 0.0));
        assert!(!moved_right_x.is_empty() && moved_right_x.iter().all(|&x| x < 0.0));
    }

    #[test]
    fn unavatar_carries_the_fur_and_names_that_resolve() {
        let model = crate::export::ExportModel::build_standing(&crate::species::shape("angora").unwrap(), 8_000);
        let textures = model.bake(&Default::default());
        let file = super::unavatar(&model, &textures, &meta(None)).unwrap();
        let (json, bin) = parse_glb_json(&file);
        assert!(!json.contains("VRMC_") && json.contains(r#""USAGI_avatar":{"data":"#));
        assert_eq!(json.matches(r#""TANGENT":"#).count(), 2);
        assert_eq!(json.matches(r#""mimeType":"image/png""#).count(), 5);
        // Coat and strands repeat.
        assert_eq!(json.matches(r#"{"sampler":0,"source":"#).count(), 3);
        assert!(json.contains(r#"{"sampler":1,"source":0}"#) && json.contains(r#"{"sampler":1,"source":4}"#));
        assert!(json.contains(r#""targetNames":["eyeBlinkLeft","eyeBlinkRight","jawOpen"]"#));
        // Bones are found by their path from the root; every part of it is the name of a node.
        let head = r#""head":"Hips/Spine/Chest/Neck/Head""#;
        assert!(json.contains(head));
        assert!(json.contains(r#"{"name":"Usagi","children":["#));
        // Ears that lie close to the head leave no room for its collider.
        assert_eq!(json.contains(r#""id":"head""#), json.contains(r#""node":{"path":"Hips/Spine/Chest/Neck/Head"}"#));
        for spring in ["Ear.L", "Ear.R", "Tail"] { assert!(json.contains(&format!(r#""id":"{spring}""#))); }
        // The species reader knows neither yes-or-no values nor escapes; the rest is plain JSON.
        crate::json::parse(json.trim_end().replace("true", "1").replace("false", "0").replace("\\n", " ").as_str()).unwrap();
        assert!(!bin.is_empty());
    }

    #[test]
    fn tangent_frames_are_unit_and_run_up_the_picture() {
        // A square in the x-y plane, facing +z, whose picture is upright: v = 0 at the top.
        let positions = [[0., 0., 0.], [1., 0., 0.], [1., 1., 0.], [0., 1., 0.]];
        let uv = [[0., 1.], [1., 1.], [1., 0.], [0., 0.]];
        for t in super::tangents(&positions, &[[0., 0., 1.]; 4], &uv, &[0, 1, 2, 0, 2, 3]) {
            assert!((t[0] - 1.).abs() < 1e-6 && t[1].abs() < 1e-6 && t[2].abs() < 1e-6 && t[3] == 1., "{t:?}");
        }
        let noise = super::strands();
        let mean = noise.rgba.chunks_exact(4).map(|p| p[0] as f32).sum::<f32>() / (noise.size * noise.size) as f32;
        assert!((mean - 127.5).abs() < 1.);
    }

    #[test]
    fn text_is_quoted_for_json() {
        assert_eq!(super::quote("a\"b\\c\n"), "\"a\\\"b\\\\c\\u000a\"");
    }
}
