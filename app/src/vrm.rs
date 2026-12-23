//! The standing rabbit as a VRM 1.0 file: a binary glTF with the VRMC_vrm and
//! VRMC_materials_mtoon extensions. Hand-written, so the app needs no glTF library.

//! Reserve highlight headroom in the VRM atlases only. Some MToon receivers
//! add direct and ambient contributions in display space before clipping.

use crate::bake;
use crate::export::{ExportModel, Textures};
use crate::package::METRES_PER_UNIT;
use glam::Vec3;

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

/// The VRM file of a rabbit built with `ExportModel::build_standing`.
pub fn vrm(model: &ExportModel, textures: &Textures, meta: &Meta, protect_highlights: bool) -> Vec<u8> {
    let stance = model.stance.as_ref().expect("a VRM needs the standing rabbit: ExportModel::build_standing");
    let unit = METRES_PER_UNIT * model.scale;
    // The maker looks along +x with +z to the rabbit's right; VRM looks along +z with +x to its left.
    let turn = |[x, y, z]: [f32; 3]| [-z, y, x];
    let place = |p: [f32; 3]| turn(p).map(|c| c * unit);
    let mut buffer = Buffer::default();

    // One node per bone, each only shifted from its parent, then the node that holds the skin.
    let at: Vec<[f32; 3]> = stance.bones.iter().map(|b| place(b.2.to_array())).collect();
    let mut nodes: Vec<String> = stance.bones.iter().enumerate().map(|(i, (name, parent, _, _))| {
        let from = if *parent < 0 { [0.; 3] } else { at[*parent as usize] };
        let children: Vec<String> = stance.bones.iter().enumerate().filter(|(_, b)| b.1 == i as i32).map(|(k, _)| k.to_string()).collect();
        let children = if children.is_empty() { String::new() } else { format!(r#","children":[{}]"#, children.join(",")) };
        format!(r#"{{"name":{},"translation":[{},{},{}]{children}}}"#, quote(name), at[i][0] - from[0], at[i][1] - from[1], at[i][2] - from[2])
    }).collect();
    let skin_node = nodes.len();
    nodes.push(r#"{"name":"Rabbit","mesh":0,"skin":0}"#.into());
    let roots: Vec<String> = stance.bones.iter().enumerate().filter(|(_, b)| b.1 < 0).map(|(i, _)| i.to_string()).chain([skin_node.to_string()]).collect();
    let inverse: Vec<[f32; 16]> = at.iter().map(|p| [1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., -p[0], -p[1], -p[2], 1.]).collect();
    let inverse_bind = buffer.floats(&inverse, false, None);

    // One primitive per atlas: the coat, and the small parts.
    let mut shapes: Vec<&str> = Vec::new();
    for p in &model.parts {
        for s in &p.shapes { if !shapes.contains(&s.0) { shapes.push(s.0); } }
    }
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
        // Every primitive of a mesh carries every shape, moved or not.
        let targets: Vec<String> = shapes.iter().map(|shape| {
            let moved: Vec<[f32; 3]> = parts.iter().flat_map(|p| match p.shapes.iter().find(|s| s.0 == *shape) {
                Some(s) => s.1.iter().map(|d| place(*d)).collect(),
                None => vec![[0.; 3]; p.vertices.len()],
            }).collect();
            format!(r#"{{"POSITION":{}}}"#, buffer.floats(&moved, true, Some(34962)))
        }).collect();
        primitives.push(format!(
            r#"{{"attributes":{{"POSITION":{position},"NORMAL":{normal},"TEXCOORD_0":{texcoord},"JOINTS_0":{joint},"WEIGHTS_0":{weight}}},"indices":{index},"material":{atlas},"targets":[{}]}}"#,
            targets.join(",")));
    }

    let images: Vec<String> = [&textures.coat, &textures.parts].iter().zip(["Coat", "Parts"]).map(|(image, name)| {
        let png = if protect_highlights {
            bake::png_rows(image, |row| row.chunks_exact_mut(4).for_each(highlight))
        } else {
            bake::png(image)
        };
        let view = buffer.view(&png, None);
        format!(r#"{{"name":"{name}","bufferView":{view},"mimeType":"image/png"}}"#)
    }).collect();
    // MToon has no fur: the coat is its colour on the skin, with long hair carried as shape
    // (`ExportModel::loft`). The shade is about half the colour as displayed (0.2 in linear light,
    // which is what the factor is given in) and falls off softly, as the maker's light does.
    let materials: Vec<String> = ["Coat", "Parts"].iter().enumerate().map(|(i, name)| format!(
        r#"{{"name":"{name}","pbrMetallicRoughness":{{"baseColorTexture":{{"index":{i}}},"metallicFactor":0,"roughnessFactor":1}},"alphaMode":"OPAQUE","doubleSided":{},"extensions":{{"KHR_materials_unlit":{{}},"VRMC_materials_mtoon":{{"specVersion":"1.0","shadeColorFactor":[0.2,0.2,0.2],"shadeMultiplyTexture":{{"index":{i}}},"shadingShiftFactor":0,"shadingToonyFactor":0.1,"giEqualizationFactor":0.9}}}}}}"#,
        i == 1)).collect();

    // Midway between the eyes, from the head bone: where the avatar looks from.
    let head = stance.human.iter().find(|h| h.0 == "Head").and_then(|h| stance.bones.iter().position(|b| b.0 == h.1)).expect("head");
    let eyes: Vec<Vec3> = model.parts.iter().filter(|p| p.name == "eyes").flat_map(|p| p.vertices.iter().map(|v| Vec3::from_array(place(v.p)))).collect();
    let gaze = eyes.iter().sum::<Vec3>() / eyes.len().max(1) as f32 - Vec3::from_array(at[head]);
    let humans: Vec<String> = stance.human.iter().map(|(human, bone)| {
        format!(r#""{}":{{"node":{}}}"#, human_name(human), stance.bones.iter().position(|b| &b.0 == bone).expect("bone of the human map"))
    }).collect();
    let expression = |shape: &str| format!(
        r#"{{"morphTargetBinds":[{{"node":{skin_node},"index":{},"weight":1}}],"isBinary":false,"overrideBlink":"none","overrideLookAt":"none","overrideMouth":"none"}}"#,
        shapes.iter().position(|s| *s == shape).unwrap());
    let preset: Vec<String> = shapes.iter().filter(|s| **s == "blink").map(|s| format!(r#""{s}":{}"#, expression(s))).collect();
    let custom: Vec<String> = shapes.iter().filter(|s| **s != "blink").map(|s| format!(r#""{s}":{}"#, expression(s))).collect();
    let names: Vec<String> = shapes.iter().map(|s| quote(s)).collect();
    let joints: Vec<String> = (0..stance.bones.len()).map(|i| i.to_string()).collect();

    let json = format!(
        concat!(
            r#"{{"asset":{{"version":"2.0","generator":"Usagi Avatar Maker","extras":{{"usage":{terms}}}}},"#,
            r#""extensionsUsed":["VRMC_vrm","VRMC_materials_mtoon","KHR_materials_unlit","USAGI_avatar"],"#,
            r#""scene":0,"scenes":[{{"nodes":[{roots}]}}],"nodes":[{nodes}],"#,
            r#""meshes":[{{"name":"Rabbit","primitives":[{primitives}],"extras":{{"targetNames":[{names}]}}}}],"#,
            r#""skins":[{{"inverseBindMatrices":{inverse_bind},"joints":[{skin_joints}]}}],"#,
            r#""materials":[{materials}],"textures":[{{"sampler":0,"source":0}},{{"sampler":0,"source":1}}],"#,
            r#""samplers":[{{"magFilter":9729,"minFilter":9987,"wrapS":33071,"wrapT":33071}}],"images":[{images}],"#,
            r#""accessors":[{accessors}],"bufferViews":[{views}],"buffers":[{{"byteLength":{length}}}],"#,
            r#""extensions":{{"USAGI_avatar":{{"data":{code}}},"VRMC_vrm":{{"specVersion":"1.0","#,
            r#""meta":{{"name":{name},"version":{version},"authors":[{author}],"licenseUrl":"https://vrm.dev/licenses/1.0/","otherLicenseUrl":{terms_url},{permissions}}},"#,
            r#""humanoid":{{"humanBones":{{{humans}}}}},"#,
            r#""expressions":{{"preset":{{{preset}}},"custom":{{{custom}}}}},"#,
            r#""lookAt":{{"offsetFromHeadBone":[{gx},{gy},{gz}],"type":"bone"}}}}}}}}"#,
        ),
        roots = roots.join(","), nodes = nodes.join(","), primitives = primitives.join(","), names = names.join(","),
        inverse_bind = inverse_bind, skin_joints = joints.join(","), materials = materials.join(","), images = images.join(","),
        accessors = buffer.accessors.join(","), views = buffer.views.join(","), length = buffer.bytes.len(),
        name = quote(meta.name), version = quote(meta.version), author = quote(meta.author), code = quote(meta.code), terms = quote(meta.terms), terms_url = quote(meta.terms_url), permissions = PERMISSIONS,
        humans = humans.join(","), preset = preset.join(","), custom = custom.join(","), gx = gaze.x, gy = gaze.y, gz = gaze.z,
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
    out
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

    #[test]
    fn file_is_a_binary_gltf_that_names_its_parts() {
        let model = crate::export::ExportModel::build_standing(&crate::head_export::preset("mountain"), 8_000);
        let textures = model.bake(&Default::default());
        let file = super::vrm(&model, &textures, &super::Meta { name: "t\"est", author: "a", version: "1", code: "U1.x", terms: "terms", terms_url: "https://example.com/t.txt" }, true);
        assert_eq!(&file[..4], b"glTF");
        assert_eq!(u32::from_le_bytes(file[8..12].try_into().unwrap()) as usize, file.len());
        let json_length = u32::from_le_bytes(file[12..16].try_into().unwrap()) as usize;
        assert_eq!(json_length % 4, 0);
        let json = std::str::from_utf8(&file[20..20 + json_length]).unwrap();
        for part in [r#""name":"t\"est""#, r#""leftUpperArm":{"node":"#, r#""blink":{"morphTargetBinds""#, r#""USAGI_avatar":{"data":"U1.x"}"#, r#""licenseUrl":"https://vrm.dev/licenses/1.0/""#, r#""otherLicenseUrl":"https://example.com/t.txt""#] {
            assert!(json.contains(part), "{part}");
        }
        assert_eq!(&file[24 + json_length..28 + json_length], b"BIN\0");
    }

    #[test]
    fn text_is_quoted_for_json() {
        assert_eq!(super::quote("a\"b\\c\n"), "\"a\\\"b\\\\c\\u000a\"");
    }
}
