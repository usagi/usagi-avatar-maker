//! While a finger turns the rabbit on a slow GPU, the standard coat draws fewer of its pile layers.
//! Long fleece samples two moving torso anchors in gesture time, independent of frame rate.
//! Fleece and colour donors travel with the full design through preview and export.
//! A smooth lead-in and release frame large gestures without tracking each limb.
//! The atelier fits a seated silhouette once per body. Camera drags and motion
//! then use that fixed reference, never the changing bounds of a gesture.
//! Live edits sample ear sections and a radial breast surface before replacing the settled mesh.
//! Live face sliders sample the current and target skull maps into a small GPU uniform.
//! Live edits read the indexed body in place and stage only gaps between inherited GPU ranges.
//! A new pose buffer inherits unchanged ranges on the GPU. Keep the previous geometry intact for undo.
//! A face edit can replay the welded corner order when all participating points match.
//! Face edits reuse settled skin and hair before applying contact-dependent corrections.
//! Live edits can reuse one preceding full mesh or install a finished worker skin.
//! Weld the body once. Its weight solve can overlap grooming before both meet at the fold.
//! The worker and the in-page comparison use the same WebGPU surface setup and rendering path.
//! Reuse identical settled corners while keeping seam-specific coat and attachment data.
//! Prepare the canvas device separately so the browser can compile the coat asynchronously.
//! The optional first-view asset stores full precision prepared skin. All live fur and posing use the same pipeline.
//! Carry coat shading across the folded forearm before the skin opens.
//! Let the skin over a lifting forearm slide back toward the breast in both rigs.
//! Share the fitted gesture solvers with the Unity clip sampler.
//! Shape the inner wrist in the same seated coordinates for both renderers.
//! Blend free ear motion into the skin and coat in the same draw.
//! A touch on the picture is traced back to the coat, to place and drag its patches (`spots.rs`).
//! The coat layout shares its eye and body frame with exported textures.
//! Local coat marks follow the rest chart, including toe anchors from the current rig.
//! Apply a complete recipe in one geometry pass, including face and dewlap overrides.
//! Attenuate the nose, lip and whisker motion together during both sleeping gestures.
//! A premultiplied canvas keeps fractional fur coverage when the photo
//! background is transparent. Ordinary previews stand in a lit room (`stage.rs`).
//! Fit face-down sleep to the resting muzzle, and let the camera follow the nod.
//! Check outward fold sharing and crest compression against the moving ankle.
//! Choose instep diagonals for both the seated and extended hind leg.
//! Fold the live instep after binding and before growing hair. Use relative
//! hind-leg rotations to release the same fold in CPU and GPU skinning.
//! Measure belly and chin clearance once on the settled skin before the first stretch.
//! Blend stretch relief with heel depth as the hind feet swing back.
//! During stretch, send foot release, ankle offsets and leg build in the inactive
//! throat slot to slide compact heel skin away from the passing thigh.
//! Test clearance with the inner fold slide and heel support tapered onto the shin.
//! Spread spinal flexion over the dorsal skin and coat without moving limb anchors.
//! Share the rising chest fold across the throat only during a rear.
//! Rear, wash, stretch or thump on the settled rig before evaluating soft tissue and camera tracking.
//! A damped response to jaw and chest motion moves the lower dewlap and its coat together.
//! Dewlap development is an individual setting shared by the preview and export worker.
//! The live body and its fur cards follow the same four weighted joints.
//! Camera anchors use the posed rig so the rump stays framed through changes of stance.
//! Lip motion uses the same blend as the meshed oral recess.
//! Long fleece uses curved cards over a dense inner coat in the weighted renderer.
//! Assemble the posed skin and coat for WebGPU. Most fur cards sample the
//! surface by area. Small fans of long ear hair get local samples as well.
#[cfg(not(target_arch = "wasm32"))]
pub mod skull_audit;
#[cfg(not(target_arch = "wasm32"))]
pub mod head_export;
pub mod export;
mod coat;
mod stage;
mod dewlap;
mod utatchi;
mod stretch;
mod doze;
mod chin;
mod thump;
mod kick;
mod mount;
mod wash;
mod pinna_motion;
mod spots;
mod gestures;
mod model;
pub mod sections;
pub mod simplify;
pub mod unwrap;
pub mod bake;
pub mod package;
pub mod humanoid;
pub mod vrm;
pub mod check;
pub mod family;
pub mod json;
pub mod species;
pub mod skeleton;
use glam::{vec3, Mat4, Vec3};
use wasm_bindgen::prelude::*;
use wgpu::util::DeviceExt;
/// Where the drift of a long coat starts in the scene uniform (`Scene.drift`).
const DRIFT: u64 = 64 * 38 + 800 + (35 + 93 + 4 * model::BIB_SAMPLES as u64) * 16;
/// After it `Scene.paleEar`: the strip up the ear, the tufts of the coat (`Morphology::tousle`), the mane and the upright hair of a rex.
const PALE_EAR: u64 = DRIFT + 32;
/// After it the points of a coat variety (`Scene.points`) and the seed and switch of a broken coat (`Scene.broken`).
const BROKEN: u64 = PALE_EAR + 16 + 4 * export::Points::NUMBERS as u64;
/// The standard fur mode with fewer pile layers, asked for by render-client.js.
const TURNING: u32 = 31;
/// Mutually exclusive whole-body actions on the live rig.
#[wasm_bindgen]
#[derive(Clone, Copy)]
pub enum BodyAction {
    Rest,
    Rear,
    Thump,
    Wash,
    Stretch,
    Doze,
    Chin,
    Kick,
    Mount,
}

#[wasm_bindgen]
pub struct View {
    #[cfg(target_arch = "wasm32")]
    validation: JsValue,
    snapshot: Option<Vec<u8>>,
    first_frame: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    /// The coat as the screen last set it: what an export is baked with.
    coat: export::CoatState,
    /// The coat choice as the screen last set it, a place in `species::COATS`.
    choice: usize,
    /// The coat variety worn in place of the samples' own colours.
    variety: Option<&'static species::Variety>,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    /// One colour, or none, in place of the lit room.
    background: Option<wgpu::Color>,
    stage: stage::Stage,
    pipeline: wgpu::RenderPipeline,
    transparent_pipeline: wgpu::RenderPipeline,
    transparent_bindings: wgpu::BindGroup,
    accumulation_pipeline: wgpu::RenderPipeline,
    accumulation_bindings: wgpu::BindGroup,
    resolve_pipeline: wgpu::RenderPipeline,
    accumulation: Option<(wgpu::Texture, wgpu::TextureView, wgpu::BindGroup)>,
    geometry: Geometry,
    // Comparison and one-step editing share one spare geometry.
    comparing: bool,
    alternate: Option<Box<(model::Morphology, Geometry)>>,
    morph: model::Morphology,
    /// A posture asked for from outside (`set_crouch`), in place of the species' own.
    posture: Option<f32>,
    base_ear_width: f32,
    base_ear_round: f32,
    base_eye_scale: f32,
    base_heads: [sections::HeadSections; 2],
    /// Eye size, muzzle length and cheek breadth over the base mix, in percent.
    face: [u32; 3],
    dewlap_percent: u32,
    /// The base mix and ear as the screen last set them; with `face`, all that decides `morph`.
    mix: (Vec<u32>, u32, bool),
    scale: f32,
    iris_value: f32,
    iris_gold: f32,
    view_projection: Mat4,
    /// The bones of the last picture drawn.
    pose: [Mat4; 37],
    last_time: f32,
    lag: f32,
    speed: f32,
    preview_shift: Vec3,
    camera: wgpu::Buffer,
    bindings: wgpu::BindGroup,
    depth: Option<wgpu::TextureView>,
}
/// Triangles of an exported rabbit.
const EXPORT_TRIANGLES: usize = 64_000;

fn faced(base_eye: f32, base_heads: [sections::HeadSections; 2], face: [u32; 3]) -> (f32, [sections::HeadSections; 2]) {
    let [eye, muzzle, cheek] = face.map(|percent| percent as f32 / 100.);
    (base_eye * eye, base_heads.map(|head| {
        // Untouched sliders must return the base tables bit for bit.
        let head = if muzzle == 1. { head } else { head.with_muzzle_length(muzzle) };
        if cheek == 1. { head } else { head.resized(1., 1., cheek, 1.) }
    }))
}

/// Everything an export needs to know about the rabbit on screen. It crosses to the thread
/// that writes the file as a row of numbers (`View::export_state`, `ExportJob::new`).
#[derive(Clone, Debug, PartialEq)]
struct ExportState {
    /// Catalogue weights for the body, optionally followed by ear and face rows.
    weights: Vec<u32>,
    ear_percent: u32,
    rounded: bool,
    face: [u32; 3],
    dewlap_percent: u32,
    coat: export::CoatState,
}
impl ExportState {
    /// Numbers of the row besides the weights.
    const REST: usize = 24 + export::Tones::NUMBERS + 29 + Self::VARIETY;
    /// The points of the coat variety and the broken pattern, after the tones.
    const VARIETY: usize = export::Points::NUMBERS + 2;
    /// The shape the maker shows for these settings, as `View` arrives at it.
    fn morph(&self) -> Option<model::Morphology> {
        let mut morph = species::design(&self.weights)?;
        morph.ear_width *= self.ear_percent.clamp(65, 145) as f32 / 100.;
        // The maker's choice of a round tip rounds a tapered ear; an ear round by its species stays so.
        if self.rounded { morph.ear_tip_round = 1.; }
        (morph.eye_scale, morph.heads) = faced(morph.eye_scale, morph.heads, self.face);
        morph.dewlap = self.dewlap_percent as f32 / 100.;
        Some(morph)
    }
    fn numbers(&self) -> Vec<f64> {
        let c = &self.coat;
        let colour = |chosen: Option<[f32; 3]>| { let [r, g, b] = chosen.unwrap_or_default(); [chosen.is_some() as u8 as f64, r as f64, g as f64, b as f64] };
        let mut out: Vec<f64> = self.weights.iter().chain([&self.ear_percent, &(self.rounded as u32)]).chain(&self.face).map(|&v| f64::from(v)).collect();
        out.extend([c.brown, c.gray, c.blue, c.shortening, c.summer as u8 as f32, c.pigment].map(f64::from));
        out.extend([f64::from(c.molt), c.pattern.is_some() as u8 as f64, f64::from(c.pattern.unwrap_or(0))]);
        out.extend(colour(c.summer_colour));
        out.extend(colour(c.winter_colour));
        out.push(f64::from(c.buff));
        out.extend(c.tones.numbers().map(f64::from));
        out.extend(c.points.numbers().map(f64::from));
        out.extend([c.broken.is_some() as u8 as f64, f64::from(c.broken.unwrap_or(0))]);
        out.extend(c.layout.map(f64::from));
        out.extend(c.markings.map(f64::from));
        out.push(f64::from(self.dewlap_percent));
        out
    }
    fn read(n: &[f64]) -> Option<Self> {
        let count = n.len().checked_sub(Self::REST)?;
        let bases = species::all().len();
        if (count != bases && count != 3*bases && count != 5*bases) || n.iter().any(|v| !v.is_finite()) { return None; }
        let whole = |i: usize| (n[i] >= 0. && n[i] <= f64::from(u32::MAX) && n[i].fract() == 0.).then_some(n[i] as u32);
        let colour = |i: usize| (n[i] != 0.).then(|| [n[i + 1] as f32, n[i + 2] as f32, n[i + 3] as f32]);
        let weights = (0..count).map(whole).collect::<Option<Vec<u32>>>()?;
        // The rest follows the weights.
        let n = &n[count..];
        let whole = |i: usize| whole(count + i);
        let layout = &n[Self::REST - 30..Self::REST - 10];
        if !valid_layout(layout.iter().copied()) { return None; }
        let marks = &n[Self::REST - 10..Self::REST - 1];
        if marks.iter().any(|v| v.abs() > 1.) || marks[..2].iter().any(|&v| v < 0.) { return None; }
        Some(Self {
            dewlap_percent: whole(Self::REST - 1).filter(|&v| v <= 100)?,
            weights, ear_percent: whole(0)?, rounded: n[1] != 0., face: [whole(2)?, whole(3)?, whole(4)?],
            coat: export::CoatState {
                layout: std::array::from_fn(|i| layout[i] as f32),
                markings: std::array::from_fn(|i| marks[i] as f32),
                brown: n[5] as f32, gray: n[6] as f32, blue: n[7] as f32, shortening: n[8] as f32, summer: n[9] != 0., pigment: n[10] as f32,
                molt: (n[11] as i32).clamp(-3, 3), pattern: (n[12] != 0.).then_some(whole(13)).flatten(),
                summer_colour: colour(count + 14), winter_colour: colour(count + 18), buff: n[22] as f32,
                tones: export::Tones::of(&std::array::from_fn(|k| n[23 + k] as f32)),
                points: export::Points::of(&std::array::from_fn(|k| n[23 + export::Tones::NUMBERS + k] as f32)),
                broken: (n[Self::REST - 32] != 0.).then_some(whole(Self::REST - 31)).flatten(),
            },
        })
    }
}

/// One export, run in steps so that the thread running it can report between them:
/// `shape`, then `paint`, then `pack`. It needs no screen and no GPU.
#[wasm_bindgen]
pub struct ExportJob {
    morph: model::Morphology,
    coat: export::CoatState,
    standing: bool,
    model: Option<export::ExportModel>,
    textures: Option<export::Textures>,
}
#[wasm_bindgen]
impl ExportJob {
    /// `state` is what `View::export_state` gave. `standing`: the Humanoid rig instead of the rabbit rig.
    #[wasm_bindgen(constructor)]
    pub fn new(state: &[f64], standing: bool) -> Result<ExportJob, JsValue> {
        let state = ExportState::read(state).ok_or("unreadable export state")?;
        let morph = state.morph().ok_or("no base in the mix")?;
        Ok(Self { morph, coat: state.coat, standing, model: None, textures: None })
    }
    /// Build the skin at the export's triangle budget and carry long hair as shape.
    pub fn shape(&mut self) {
        if self.model.is_some() { return; }
        let mut model = if self.standing { export::ExportModel::build_standing(&self.morph, EXPORT_TRIANGLES) } else { export::ExportModel::build(&self.morph, EXPORT_TRIANGLES) };
        model.loft(&self.coat);
        self.model = Some(model);
    }
    /// The shaped surface for a preview: position, normal and display colour of every vertex, nine numbers each.
    pub fn preview_vertices(&self) -> Result<Vec<f32>, JsValue> {
        Ok(self.model.as_ref().ok_or("not shaped yet")?.preview(&self.coat).0)
    }
    pub fn preview_triangles(&self) -> Result<Vec<u32>, JsValue> {
        Ok(self.model.as_ref().ok_or("not shaped yet")?.preview(&self.coat).1)
    }
    /// Draw the textures.
    pub fn paint(&mut self) -> Result<(), JsValue> {
        if self.textures.is_none() { self.textures = Some(self.model.as_ref().ok_or("not shaped yet")?.bake(&self.coat)); }
        Ok(())
    }
    /// Inspect the same baked maps and surface that pack() will use.
    pub fn coat_preview(&self) -> Result<Vec<u8>, JsValue> {
        let (Some(model), Some(textures)) = (&self.model, &self.textures) else { return Err("not painted yet".into()) };
        Ok(package::coat_preview(model, textures))
    }
    /// The file: kind 0 the rabbit rig and 1 the Humanoid rig as a .unitypackage, 2 the Humanoid rig
    /// as a .vrm, 3 as a .unavatar with its fur. `code` is the share code of the avatar data and `terms` the terms of use; both are
    /// written into the file as they are. Original VRM tones bypass highlight protection.
    pub fn pack(&self, kind: u32, name: &str, author: &str, code: &str, terms: &str, terms_url: &str, fleece: bool, original_vrm_tones: bool, thumbnail: Option<Vec<u8>>) -> Result<Vec<u8>, JsValue> {
        if kind > 3 || (kind >= 2 && fleece) || (kind != 0) != self.standing { return Err("this job was shaped for another kind of export".into()); }
        let (Some(model), Some(textures)) = (&self.model, &self.textures) else { return Err("not painted yet".into()) };
        Ok(if kind >= 2 {
            let meta = vrm::Meta { name: if name.is_empty() { "Rabbit" } else { name }, author: if author.is_empty() { "Usagi Avatar Maker user" } else { author }, version: "1", code, terms, terms_url, thumbnail_png: thumbnail.as_deref() };
            if kind == 3 { vrm::unavatar(model, textures, &meta) } else { vrm::vrm(model, textures, &meta, !original_vrm_tones) }
                .map_err(|e| JsValue::from_str(&e))?
        } else {
            // The same rabbit exported again replaces itself in a Unity project; another rabbit or rig sits beside it.
            let identity = format!("{code} {}{}", ["rabbit-rig", "humanoid-rig"][kind as usize], if fleece { "-fleece" } else { "" });
            let rabbit = package::Rabbit { name: if name.is_empty() { "Rabbit" } else { name }, identity: &identity, code, terms };
            if self.standing {
                // Humanoid muscles cannot fold the hocks like a rabbit, and the
                // T-pose skin lacks the haunches and axillary folds of the seated mesh.
                let mut seated = export::ExportModel::build(&self.morph, EXPORT_TRIANGLES);
                seated.loft(&self.coat);
                let coat = seated.bake(&self.coat);
                package::bundle(model, textures, &rabbit, Some((&seated, &coat)), fleece)
            } else {
                package::bundle(model, textures, &rabbit, None, fleece)
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn whole_camera_anticipates_extension_and_returns_without_a_cut() {
        for aspect in [0.55, 1., 1.2, 1.42, 1.8] {
            for (action, end) in [(BodyAction::Kick, 1.85), (BodyAction::Stretch, 6.4),
                                  (BodyAction::Mount, 3.4), (BodyAction::Chin, 3.8)] {
                let sample = |t| gesture_frame(action, t, aspect).unwrap();
                assert_eq!(sample(0.), (0., 0.));
                assert_eq!(sample(end), (0., 0.));
                for t in [0.001, end - 0.001] {
                    let (zoom, offset) = sample(t);
                    assert!(zoom.abs() < 0.00001 && offset.abs() < 0.00001);
                }
                for k in 1..=(end * 120.) as usize {
                    let t = k as f32 / 120.;
                    let (zoom, offset) = sample(t);
                    let prev = sample(t - 1. / 120.);
                    assert!((zoom - prev.0).abs() < 0.007);
                    assert!((offset - prev.1).abs() < 0.012);
                }
            }
            let kick = |t| gesture_frame(BodyAction::Kick, t, aspect).unwrap();
            assert_eq!(kick(0.66), kick(0.76));
        }
    }

    #[test]
    fn whole_camera_preserves_zoom_and_room_for_long_bodies() {
        let small = WholeFrame::from_skin(vec3(-0.9, 0., -0.3), vec3(0.9, 1.2, 0.3));
        let tall = WholeFrame::from_skin(vec3(-1., 0., -0.4), vec3(1., 2., 0.4));
        assert!(small.center.y < tall.center.y);
        assert!(small.distance(1.4) < tall.distance(1.4));
        assert!(small.distance(1.) > small.distance(1.4));
        assert_eq!(small.distance(0.6), small.distance(1.));
        assert!(small.distance(2.) >= 3.65);
    }

    /// A mix by the short names of its species, however many the catalogue holds.
    fn state(mix: &[(&str, u32)]) -> ExportState {
        let mut weights = vec![0; species::all().len()];
        for (key, weight) in mix { weights[species::by_key(key).unwrap()] = *weight; }
        ExportState { weights, ear_percent: 100, rounded: false, face: [100; 3], dewlap_percent: 0, coat: export::CoatState::default() }
    }
    #[test]
    fn export_state_of_a_single_base_is_the_preset() {
        for s in species::all() {
            assert_eq!(state(&[(&s.key, 1)]).morph().unwrap(), species::shape(&s.key).unwrap());
        }
    }
    #[test]
    fn independent_bases_survive_export_and_build_a_finite_rig() {
        for body in species::all() {
            let base = state(&[(&body.key, 1)]);
            for ears in species::all() {
                for face in species::all() {
                    let mut s = base.clone();
                    s.weights.extend(state(&[(&ears.key, 1)]).weights);
                    s.weights.extend(state(&[(&face.key, 1)]).weights);
                    let m = ExportState::read(&s.numbers()).unwrap().morph().unwrap();
                    assert_eq!(m.scale, body.shape.scale);
                    assert_eq!(m.ear_carriage, ears.shape.ear_carriage);
                    assert_eq!(m.head_weights, face.shape.head_weights);
                    let rig = skeleton::Skeleton::new(&m);
                    assert!(rig.bones.iter().all(|b| b.base.is_finite() && b.tip.is_finite()));
                    // Exercise contact and release with each ear carriage and face.
                    for frame in 0..=28 {
                        let mut pose = rig.pose(0., 0., 0., 0., false);
                        let (lift, blink) = rig.wash(&mut pose, frame as f32 * 0.2, m.ear_disc);
                        assert!(lift.is_finite() && blink.is_finite());
                        assert!(pose.iter().all(|matrix| matrix.is_finite()));
                    }
                    if body.key == ears.key && body.key == face.key { assert_eq!(m, base.morph().unwrap()); }
                }
            }
        }
    }
    #[test]
    fn export_state_survives_the_row_of_numbers() {
        let mut s = state(&[("arctic", 3), ("angora", 1), ("amami", 2)]);
        s.ear_percent = 131; s.rounded = true; s.face = [70, 115, 92]; s.dewlap_percent = 65;
        assert_eq!(s.morph().unwrap().dewlap, 0.65);
        s.coat = export::CoatState { brown: 0.25, gray: 0.5, blue: 0.125, shortening: 0.75, summer: true, molt: -1, pigment: 1. / 3.,
            summer_colour: Some([1., 0.3, 0.5]), winter_colour: None, pattern: Some(4_294_967_295), markings: [0.7, 1., -0.4, 0., -1., 0.9, 0., 0., 0.1], buff: 0.0625, layout: [0.5; 20],
            tones: export::Tones { back: [0.1, 0.2, 0.3], pale: 0.4, ..export::Tones::MOUNTAIN_HARE },
            points: export::Points { tail: [0.5, 0.25, 0.75], border_share: 0.5, mask_reach: 0.125, ..Default::default() }, broken: Some(77) };
        let numbers = s.numbers();
        assert_eq!(numbers.len(), species::all().len() + ExportState::REST);
        assert_eq!(ExportState::read(&numbers), Some(s));
        assert_eq!(ExportState::read(&numbers[1..]), None);
    }
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub struct CanvasDevice {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
}

#[cfg(target_arch = "wasm32")]
const STUDY: &str = concat!(include_str!("diffuse.wgsl"), "\n", include_str!("study.wgsl"));

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn study_shader() -> String { STUDY.into() }

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub async fn prepare_gpu(canvas: web_sys::HtmlCanvasElement) -> Result<CanvasDevice, JsValue> {
    prepare_surface(wgpu::SurfaceTarget::Canvas(canvas)).await
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub async fn prepare_offscreen(canvas: web_sys::OffscreenCanvas) -> Result<CanvasDevice, JsValue> {
    prepare_surface(wgpu::SurfaceTarget::OffscreenCanvas(canvas)).await
}

#[cfg(target_arch = "wasm32")]
async fn prepare_surface(target: wgpu::SurfaceTarget<'static>) -> Result<CanvasDevice, JsValue> {
    let instance = wgpu::Instance::default();
    let surface = instance
        .create_surface(target)
        .map_err(|e| e.to_string())?;
    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            compatible_surface: Some(&surface),
            ..Default::default()
        })
        .await
        .map_err(|e| e.to_string())?;
    let (device, queue) = adapter
        .request_device(&Default::default())
        .await
        .map_err(|e| e.to_string())?;
    let mut config = surface
        .get_default_config(&adapter, 1, 1)
        .ok_or("表示形式を取得できない")?;
    config.alpha_mode = wgpu::CompositeAlphaMode::PreMultiplied;
    surface.configure(&device, &config);
    Ok(CanvasDevice { surface, device, queue, config })
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn unpack_skin(bytes: Vec<u8>) -> Result<OpeningSkin, JsValue> {
    let mut skin = startup::decode(&bytes).ok_or("Invalid skin snapshot")?;
    let ends = finish_coat(&mut skin.mesh, skin.skin_count);
    let packed = if bytes.len() <= 48 << 20 { bytes } else { Vec::new() };
    Ok(OpeningSkin { skin, ends, packed, indexed: false })
}

// Keep the large indexed body separate from the small generated suffix.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn unpack_edit(bytes: Vec<u8>) -> Result<OpeningSkin, JsValue> {
    if bytes.len() > 48 << 20 { return unpack_skin(bytes); }
    let (mut skin, body) = startup::indexed(&bytes).ok_or("Invalid edit snapshot")?;
    let count = body.ids.len();
    let lids: Vec<_> = (skin.skin_count..count).map(|i| body.at(i))
        .filter(|v| v.eye_uv_side[2] == 2.5).copied().collect();
    skin.mesh = coat::guard_samples(skin.skin_count, |i| body.at(i));
    skin.mesh.extend(coat::guard_hairs(&lids));
    let fur = count + skin.mesh.len();
    skin.mesh.extend(lids);
    let ends = (count as u32, fur as u32, (count + skin.mesh.len()) as u32);
    Ok(OpeningSkin { skin, ends, packed: bytes, indexed: true })
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
pub struct OpeningSkin {
    indexed: bool,
    packed: Vec<u8>,
    skin: startup::Skin,
    ends: (u32, u32, u32),
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn open(gpu: CanvasDevice, preset: u32, prepared: Option<OpeningSkin>, design: Option<Vec<u32>>) -> Result<View, JsValue> {
    let CanvasDevice { surface, device, queue, config } = gpu;
    device.push_error_scope(wgpu::ErrorFilter::Validation);
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: None,
        source: wgpu::ShaderSource::Wgsl(STUDY.into()),
    });
    let additive = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add };
    let make_pipeline = |depth_write_enabled, weighted| device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: None,
        layout: None,
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs"),
            compilation_options: Default::default(),
            buffers: &[wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<model::Vertex>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &wgpu::vertex_attr_array![0=>Float32x3,1=>Float32x3,2=>Float32x3,3=>Float32x3,4=>Float32x3,5=>Float32,6=>Float32x3,7=>Float32x3,8=>Float32x3,9=>Float32x3,10=>Float32x4],
            }],
        },
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some(if weighted { "fs_weighted" } else { "fs" }),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState { format: if weighted { wgpu::TextureFormat::Rgba16Float } else { config.format }, blend: Some(if weighted { wgpu::BlendState {color: additive, alpha: additive} } else {wgpu::BlendState::ALPHA_BLENDING}), write_mask: wgpu::ColorWrites::ALL })],
        }),
        primitive: Default::default(),
        depth_stencil: Some(wgpu::DepthStencilState {
            format: wgpu::TextureFormat::Depth24Plus,
            depth_write_enabled,
            depth_compare: wgpu::CompareFunction::Less,
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: Default::default(),
        multiview: None,
        cache: None,
    });
    let pipeline = make_pipeline(true,false);
    let transparent_pipeline = make_pipeline(false,false);
    let accumulation_pipeline = make_pipeline(false,true);
    let resolve = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("resolve fur"), source: wgpu::ShaderSource::Wgsl(include_str!("fur_resolve.wgsl").into()) });
    let resolve_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("resolve fur"), layout: None,
        vertex: wgpu::VertexState {module: &resolve, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[]},
        fragment: Some(wgpu::FragmentState {module: &resolve, entry_point: Some("fs"), compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {format: config.format, blend: Some(wgpu::BlendState::ALPHA_BLENDING), write_mask: wgpu::ColorWrites::ALL})]}),
        primitive: Default::default(), multisample: Default::default(), depth_stencil: None, multiview: None, cache: None,
    });
    let mix = ["mountain", "arctic", "dwarf"].get(preset as usize).and_then(|key| species::only(key)).ok_or("Unknown rabbit preset")?;
    let state = match design {
        Some(row) if preset == 0 => startup::design(&row).ok_or("Invalid opening design")?,
        _ => ExportState { weights: mix, ear_percent: 100, rounded: false, face: [100; 3], dewlap_percent: 0, coat: Default::default() },
    };
    let base = species::design(&state.weights).ok_or("Unknown rabbit preset")?;
    let morph = state.morph().ok_or("Unknown rabbit preset")?;
    let prepared = prepared.filter(|_| preset == 0);
    let geometry = build_with_skin(&device, &morph, false, prepared, None, None);
    let camera = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: BROKEN + 16,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    // Columns run from ear to cheek, chest and saddle. Rows follow the
    // surface from root to tip on the pinna and from lower to upper flank.
    let coat_map = |label, pixels: &[[u8; 4]; 16]| {
        device.create_texture_with_data(&queue, &wgpu::TextureDescriptor {
            label: Some(label), size: wgpu::Extent3d { width: 4, height: 4, depth_or_array_layers: 1 },
            mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm, usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        }, wgpu::util::TextureDataOrder::LayerMajor, bytemuck::cast_slice(pixels)).create_view(&Default::default())
    };
    // Tangent and bitangent components use the lilToon normal-map encoding.
    let vector = coat_map("mountain winter fur vectors", &[
        [186,135,255,255],[193,166,255,255],[168,226,255,255],[195,208,255,255],
        [219,134,255,255],[209,164,255,255],[177,223,255,255],[212,195,255,255],
        [229,130,255,255],[208,150,255,255],[186,211,255,255],[224,169,255,255],
        [226,128,255,255],[203,139,255,255],[203,185,255,255],[231,135,255,255],
    ]);
    // Red is the lilToon length mask. Green controls undercoat coverage
    // and blue scales world gravity for UAM's regional grooming.
    let coat_masks = coat_map("mountain winter length coverage weight", &[
        [143,214,67,255],[185,219,145,255],[253,239,230,255],[245,214,211,255],
        [202,236,65,255],[201,224,140,255],[245,233,216,255],[229,217,184,255],
        [206,216,56,255],[184,219,120,255],[227,223,191,255],[208,228,139,255],
        [161,174,47,255],[161,207,100,255],[204,214,167,255],[192,233,99,255],
    ]);
    let comb_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, ..Default::default()
    });
    let make_bindings = |pipeline: &wgpu::RenderPipeline| device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: camera.as_entire_binding(),
        }, wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&vector) },
        wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&coat_masks) },
        wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::Sampler(&comb_sampler) }],
    });
    let bindings = make_bindings(&pipeline);
    let accumulation_bindings = make_bindings(&accumulation_pipeline);
    let transparent_bindings = make_bindings(&transparent_pipeline);
    let lit_room = stage::Stage::new(&device, config.format);
    // Keep validation observable without holding up the editor while the
    // driver compiles shaders. The caller awaits this before revealing the view.
    let gpu = device.clone();
    let validation = wasm_bindgen_futures::future_to_promise(async move {
        match gpu.pop_error_scope().await {
            Some(error) => Err(error.to_string().into()),
            None => Ok(JsValue::UNDEFINED),
        }
    }).into();
    queue.write_buffer(&camera, 64 * 38 + 76, bytemuck::bytes_of(&morph.winter_coat));
    queue.write_buffer(&camera, 64 * 38 + 164, bytemuck::bytes_of(&family::detail(&morph.head_weights)));
    // The third number of the pattern block carries the banding of the hair (a float in its bits).
    queue.write_buffer(&camera, 64 * 38 + 120, bytemuck::bytes_of(&morph.tip_band));
    queue.write_buffer(&camera, 64 * 38 + 172, bytemuck::bytes_of(&(morph.face_plush_mm / (200. * morph.scale))));
    queue.write_buffer(&camera, 64 * 38 + 320, bytemuck::bytes_of(&morph.trunk_wool));
    queue.write_buffer(&camera, 64 * 38 + 324, bytemuck::bytes_of(&morph.lip_detail));
    queue.write_buffer(&camera, 64 * 38 + 332, bytemuck::bytes_of(&morph.pale_tips));
    queue.write_buffer(&camera, PALE_EAR + 4, bytemuck::cast_slice(&[morph.tousle, morph.mane_share(), morph.velvet]));
    queue.write_buffer(&camera, PALE_EAR + 16, bytemuck::cast_slice(&export::Points::default().numbers()));
    Ok(View {
        validation, snapshot: None,
        first_frame: None,
        coat: export::CoatState::default(),
        choice: 0,
        variety: None,
        surface,
        device,
        queue,
        stage: lit_room,
        config,
        background: None,
        pipeline,
        transparent_pipeline,
        transparent_bindings,
        accumulation_pipeline, accumulation_bindings, resolve_pipeline, accumulation: None,
        geometry,
        comparing: false, alternate: None,
        base_ear_width: base.ear_width,
        base_ear_round: base.ear_tip_round,
        base_eye_scale: base.eye_scale,
        base_heads: base.heads,
        face: state.face, dewlap_percent: state.dewlap_percent,
        mix: (state.weights, state.ear_percent, state.rounded),
        scale: morph.scale,
        iris_value: morph.iris_value,
        iris_gold: morph.iris_gold,
        morph,
        posture: None,
        view_projection: Mat4::IDENTITY,
        pose: [Mat4::IDENTITY; 37],
        last_time: 0.,
        lag: 0.,
        speed: 0.,
        preview_shift: Vec3::ZERO,
        camera,
        bindings,
        depth: None,
    })
}
struct CoatPatch {
    offset: u64,
    words: Box<[u32]>,
    // XOR is its own inverse, so both switch directions share the same edits.
    changes: Box<[(u32, u32)]>,
}

// Only groom_geometry has repacked chart_n as a live attachment.
// The unprepared mesh still carries a signed normal in that slot.
fn live_skin_point(v: &model::Vertex, pose: &[Mat4]) -> Vec3 {
    let mut p = Vec3::from_array(v.p);
    if v.chart_n[0] < 0. {
        let foot = if p.z < 0. { 8 } else { 14 };
        let axis = |i: usize| pose[i].x_axis.truncate();
        let along = axis(foot);
        let cosine = along.dot(axis(foot-1)).min(along.dot(axis(foot-2)));
        let t = ((1. - cosine) / 0.015).clamp(0., 1.);
        p.x -= v.chart_n[0] * t * t * (3. - 2. * t);
    }
    p
}

fn skinned(v: &model::Vertex, pose: &[Mat4]) -> Vec3 {
    skin_at(v, pose, Vec3::from_array(v.p))
}

fn skin_at(v: &model::Vertex, pose: &[Mat4], p: Vec3) -> Vec3 {
    let [a, b, t] = v.bind;
    let [c, d, u, w] = v.extra_skin;
    pose[a as usize].transform_point3(p) * (1. - t - u - w)
        + pose[b as usize].transform_point3(p) * t
        + pose[c as usize].transform_point3(p) * u
        + pose[d as usize].transform_point3(p) * w
}

// Calibrate once on the settled skin. The same shoulder height can
// leave a shallow chest suspended or push a deep one through the floor.
fn belly_clearance(rig: &skeleton::Skeleton, mesh: &[model::Vertex], drop: f32) -> f32 {
    let mut pose = rig.pose(0., 0., 0., 0., false);
    // At full extension the transient leg sweep is zero for every build.
    rig.stretch(&mut pose, 3., drop, 0., 0.);
    let waist = pose[0].transform_point3(rig.bones[1].base);
    let shoulder = pose[1].transform_point3(rig.bones[9].base);
    mesh.iter().filter(|v| v.p[2].abs() < 0.08 && v.p[1] < rig.bones[1].base.y)
        .map(|v| skin_at(v, &pose, live_skin_point(v, &pose)))
        .filter(|q| q.x > waist.x - 0.25 && q.x < shoulder.x && q.z.abs() < 0.08)
        .map(|q| q.y).reduce(f32::min).unwrap_or(0.)
}

// A broad toe fan meets the folded thigh well ahead of the ankle.
// Use relative spacing so intermediate builds release that contact gradually.
fn foot_release(m: &model::Morphology) -> f32 {
    let ratio = m.hind_toe_spacing / m.hindfoot.max(f32::EPSILON);
    m.limbs.long_leg * ((ratio - 0.20) / 0.05).clamp(0., 1.)
}

fn stretch_drop(rig: &skeleton::Skeleton, mesh: &[model::Vertex]) -> f32 {
    // Keep a small allowance for compressed fur. The waist drops more
    // than the shoulder, so their midpoint descends by the measured gap.
    let gap = belly_clearance(rig, mesh, 0.);
    if gap >= 0. { return (gap - 0.015).clamp(0., 0.08); }
    // A full belly would sink into the floor instead: it bears the trunk up. How far the skin
    // follows the joints depends on where the belly hangs, so try once and correct by the result.
    let first = gap - 0.015;
    let moved = belly_clearance(rig, mesh, first) - gap;
    (first * -first / moved.max(1e-3)).clamp(-0.10, 0.)
}

// Lower only a suspended chin. Solve the vertical component of the neck
// chord with the skull still level relative to its original sleeping pose.
fn stretch_tuck(rig: &skeleton::Skeleton, skin: &[model::Vertex], drop: f32) -> f32 {
    let mut pose = rig.pose(0., 0., 0., 0., false);
    rig.stretch(&mut pose, 3., drop, 0., 0.);
    let skull = rig.bones[3].base;
    let chin = skin.iter().filter(|v| v.bind[0] == 3. && v.p[0] > skull.x)
        .map(|v| skinned(v, &pose).y).reduce(f32::min).unwrap_or(0.);
    let neck = pose[2].transform_vector3(skull - rig.bones[2].base).truncate();
    let target = neck.y - (chin - 0.125).max(0.);
    let pitch = (target / neck.length().max(1e-5)).clamp(-1., 1.).asin();
    (neck.y.atan2(neck.x) - pitch).clamp(0., 0.85)
}

fn valid_layout(values: impl Iterator<Item=f64>) -> bool {
    values.enumerate().all(|(i,v)| v.abs() <= 1. && (v >= 0. || (i >= 2 && (i < 4 || i % 4 != 3))))
}

// The floor is fixed; loose hairs and whiskers must not steer the camera.
// Carry the rest envelope with the cached geometry, including on undo.
#[derive(Clone, Copy)]
struct WholeFrame {
    center: Vec3,
    height: f32,
    length: f32,
}

impl WholeFrame {
    fn from_skin(lo: Vec3, hi: Vec3) -> Self {
        Self {
            center: vec3((lo.x + hi.x) * 0.5, hi.y * 0.5 + 0.035, 0.),
            height: hi.y,
            length: hi.x - lo.x,
        }
    }

    fn distance(self, aspect: f32) -> f32 {
        // 0.64 rad field of view. Leave room for the nearer paws, fur and UI.
        let span = self.height.max(self.length / aspect.max(1.));
        (span * 2.40).clamp(3.65, 5.35)
    }
}

// Time in seconds. Anticipate the widest silhouette and hold through
// contact. Following the ballistic flight directly jolts the camera on
// takeoff and landing. A positive offset makes space behind the rabbit.
fn gesture_frame(action: BodyAction, t: f32, aspect: f32) -> Option<(f32, f32)> {
    let ramp = |a: f32, b: f32| {
        let u = ((t - a) / (b - a)).clamp(0., 1.);
        u * u * (3. - 2. * u)
    };
    let narrow = ((1.42 - aspect) / 0.42).clamp(0., 1.);
    let (amount, zoom, behind) = match action {
        BodyAction::Kick => (ramp(0.16, 0.64) - ramp(0.8, 1.32), 0.12 + 0.10 * narrow, 0.44 * narrow),
        BodyAction::Stretch => (ramp(0.43, 1.39) - ramp(4.65, 5.98), 0.10 + 0.10 * narrow, 0.19 * narrow),
        BodyAction::Chin => (ramp(0., 0.35) - ramp(3.43, 3.8), 0.11 * narrow, -0.21 * narrow),
        BodyAction::Mount => (ramp(0., 0.56) - ramp(2.85, 3.4), 0.055 * narrow, -0.11 * narrow),
        _ => return None,
    };
    Some((zoom * amount, behind * amount))
}

struct Geometry {
    whole: WholeFrame,
    eye_center: Vec3,
    eye_chart: Vec3,
    packed: Vec<u8>,
    inherited: u32,
    coat_frame: export::CoatFrame,
    surface: spots::Surface,
    gestures: gestures::Fit,
    dewlap: dewlap::Motion,
    patches: Option<Vec<CoatPatch>>,
    legacy_coat: bool,
    cards: Option<(wgpu::Buffer, u32, u32)>,
    area_roots: Vec<u32>,
    vertices: wgpu::Buffer,
    skin_end: u32,
    body_end: u32,
    fur_end: u32,
    lid_coat_end: u32,
    count: u32,
    rig: skeleton::Skeleton,
}
// Systematic sampling of cumulative area gives each surface patch its share
// of a fixed card budget, including when triangles have different sizes.
#[cfg(test)]
fn area_roots(skin: &[model::Vertex], budget: usize) -> Vec<u32> {
    sample_roots(skin.len(), budget, |i| &skin[i])
}

fn sample_roots<'a>(count: usize, budget: usize, at: impl Fn(usize) -> &'a model::Vertex + Copy) -> Vec<u32> {
    let areas = (0..count/3).map(|t| {
        let [a,b,c] = [0,1,2].map(|i| Vec3::from_array(at(3*t+i).p));
        f64::from((b-a).cross(c-a).length())
    });
    let step = areas.clone().sum::<f64>() / budget.max(1) as f64;
    let mut roots = Vec::with_capacity(budget);
    let mut total = 0.;
    for (triangle, area) in areas.enumerate() {
        total += area;
        while roots.len() < budget && (roots.len() as f64 + 0.5) * step < total {
            roots.push(triangle as u32 * 3);
        }
    }
    roots
}

// Append local samples so the rest of the coat retains its random seeds.
// Only the basal fan needs denser sampling than the area budget supplies.
#[cfg(test)]
fn add_ear_roots(roots: &mut Vec<u32>, skin: &[model::Vertex], pinna_start: usize) {
    for index in (pinna_start..skin.len()).step_by(3) {
        let v = &skin[index];
        if v.eye_uv_side[2] == -1.25 && Vec3::from_array(v.groom).length_squared() > 0.05_f32.powi(2) {
            roots.push(index as u32);
        }
    }
}
impl Drop for Geometry {
    fn drop(&mut self) {
        if let Some((buffer, _, _)) = self.cards.take() {
            buffer.destroy();
        }
    }
}

/// A rabbit settled into another posture after its coat was groomed: where each bone went, the
/// bone that carries each skin vertex, where the skin ends and the ears begin, and the skeleton
/// as it stands in the posture.
struct Settled<'a> {
    to: &'a [Mat4],
    carried: &'a [u8],
    pinna_start: usize,
    rig: &'a skeleton::Skeleton,
}

// Approximate the dorsal arc over two rigid trunk links. The projected
// waist offset from the hip-shoulder chord measures flexion in rig units.
// Keep all joint transforms intact, including the planted hind feet.
fn dorsal_arc(rig: &skeleton::Skeleton, pose: &[Mat4; 37], lift: f32) -> [f32; 4] {
    if lift <= 0. { return [0.; 4]; }
    let hip = pose[0].transform_point3(rig.bones[0].base).truncate();
    let waist = pose[0].transform_point3(rig.bones[1].base).truncate();
    let shoulder = pose[1].transform_point3(rig.bones[1].tip).truncate();
    let chord = shoulder - hip;
    let axis = chord.normalize_or_zero();
    let offset = axis.perp_dot(waist - hip).max(0.);
    // The skin extends beyond both joint centres. Centre the arc over
    // the lumbar region (29% along the chord), fading out at the shoulder.
    let along = axis / (1.44 * chord.length().max(1e-5));
    [along.x, along.y, 0.30 - along.dot(hip), 1.05 * lift * offset]
}

// The skin generator knows which volume carried each point. Follow that
// volume through close contact, diffusing over shared edges at the joints.
// Skip the dense facial patch and keep authored head and tail weights.
// Preview uses the settled normal directly. Export has a separate coat
// chart and must keep the geometric normal to orient reduced triangles.
#[derive(Clone, Copy)]
enum CoatFrame { Surface, Chart }

fn bind_body(mesh: &mut [model::Vertex], carried: &[u8], rig: &skeleton::Skeleton, frame: CoatFrame) {
    let map = body_map(mesh, carried, |i| Vec3::from_array(mesh[i].p));
    let seeds: Vec<_> = map.first.iter().map(|&i| {
        (Vec3::from_array(mesh[i].p), mesh[i].bind, carried[i])
    }).collect();
    let skin = solve_body(&seeds, &map.indices, rig, None);
    apply_body(mesh, map, &skin, frame);
}

type Weights = [(u16, f32); 4];

struct BodyMap {
    corners: Vec<usize>,
    first: Vec<usize>,
    indices: Vec<u32>,
}

fn body_map(mesh: &[model::Vertex], carried: &[u8], point: impl Fn(usize) -> Vec3) -> BodyMap {
    weld_body(body_corners(mesh, carried), point)
}

fn body_corners(mesh: &[model::Vertex], carried: &[u8]) -> Vec<usize> {
    let mut corners = Vec::new();
    for (i, tri) in carried.chunks_exact(3).enumerate() {
        // A triangle entirely on the head may still share a moving
        // corner with the neck. Stop only at rigid skull or ear anchors.
        if tri.iter().enumerate().any(|(k, &by)| {
            let [a, b, _] = mesh[3*i+k].bind;
            matches!(by, 0..=2 | 6..=17)
                || (by == 3 && !(a == 3. && matches!(b as u16, 3..=5)))
        }) {
            corners.extend(3*i..3*i+3);
        }
    }
    corners
}

fn weld_body(corners: Vec<usize>, point: impl Fn(usize) -> Vec3) -> BodyMap {
    let points: Vec<_> = corners.iter().map(|&i| point(i)).collect();
    let (first, indices) = simplify::weld(&points, 1e-5, |_| 0);
    let first = first.into_iter().map(|j| corners[j]).collect();
    BodyMap { corners, first, indices }
}

fn solve_body(seeds: &[(Vec3, [f32; 3], u8)], indices: &[u32], rig: &skeleton::Skeleton, edit: Option<&mut skeleton::RelaxEdit>) -> Vec<Weights> {
    let mut skin = Vec::with_capacity(seeds.len());
    let mut fixed = Vec::with_capacity(seeds.len());
    for &(p, [a, b, w], carrier) in seeds {
        let by = carrier as u16;
        let authored = b != 0.;
        fixed.push(authored && (a == b || b == 18. || (a == 3. && matches!(b as u16, 4 | 5))));
        skin.push(if authored {
            [(a as u16, 1.-w), (b as u16, w), (0, 0.), (0, 0.)]
        } else if matches!(by, 9 | 10 | 15 | 16) {
            rig.foreleg_weights(p, by as usize)
        } else if matches!(by, 8 | 11 | 14 | 17) {
            rig.paw_weights(p, by as usize)
        } else {
            [(by, 1.), (0, 0.), (0, 0.), (0, 0.)]
        });
    }
    skeleton::diffuse_edit(&mut skin, indices, &fixed, rig, |i| seeds[i].0, edit);
    // The wrist travels further than the breast. Share its pull over the
    // inside of the forearm, not just at the crease, to avoid concentrating
    // stretch one row lower. Both bones must already carry this skin.
    for (&(p, _, _), row) in seeds.iter().zip(&mut skin) {
        let arm = if p.z < 0. { 10 } else { 16 };
        let Some(a) = row.iter().position(|&(b, w)| b == arm && w > 0.) else { continue };
        let Some(c) = row.iter().position(|&(b, w)| b == 1 && w > 0.) else { continue };
        let wrist = rig.bones[arm as usize + 1].base;
        let center = Vec3::new(wrist.x - 0.015, wrist.y + 0.03, wrist.z * 0.75);
        let radii = Vec3::new(0.24, 0.22, (0.9 * wrist.z.abs()).max(model::SKIN_STEP));
        let f = (1. - ((p - center) / radii).length_squared()).max(0.);
        // Fade to zero on free wrist skin. The transferred fraction is
        // bounded by one fifth, with no displacement in the seated pose.
        let chest = row[c].1;
        let slide = 0.22 * f * f * row[a].1 * chest / (chest + 0.12);
        row[a].1 -= slide;
        row[c].1 += slide;
    }
    skin
}

fn apply_body(mesh: &mut [model::Vertex], map: BodyMap, skin: &[Weights], frame: CoatFrame) {
    let BodyMap { corners, first, indices } = map;
    // On the export path the independent chart is settled after reduction.
    if matches!(frame, CoatFrame::Surface) {
        let apply = smooth_fold_coat(skin, &indices, &|i| &mesh[first[i]], frame);
        for (&i, &id) in corners.iter().zip(&indices) {
            apply(id as usize, &mut mesh[i]);
        }
    }
    for (&i, id) in corners.iter().zip(indices) {
        let [(a, _), (b, wb), (c, wc), (d, wd)] = skin[id as usize];
        let v = &mut mesh[i];
        if v.bind[1] == 18. { continue; }
        v.bind = [a as f32, b as f32, wb];
        v.extra_skin = [c as f32, d as f32, wc, wd];
    }
}

fn smooth_fold_coat<'a>(
    skin: &[[(u16, f32); 4]], indices: &[u32],
    vertex: &dyn Fn(usize) -> &'a model::Vertex, frame: CoatFrame,
) -> impl Fn(usize, &mut model::Vertex) + use<> {
    // A crease tucked under the wrist faces down in the seated coat
    // chart. When it opens, that narrow strip reads as a white streak.
    // Average the local coat frame across the welded skin (never across
    // the air gap). Preserve the chart positions and authored markings.
    let mut band = Vec::new();
    let mut slot = vec![usize::MAX; skin.len()];
    for (i, row) in skin.iter().enumerate() {
        let p = Vec3::from_array(vertex(i).p);
        if p.y > 0.4 { continue; }
        let arm = if p.z < 0. { 10 } else { 16 };
        let weight = |bone| row.iter().find(|e| e.0 == bone).map_or(0., |e| e.1);
        let t = (weight(arm).min(weight(1)) / 0.06).min(1.);
        if t > 0. {
            let fade = ((0.4 - p.y) / 0.12).min(1.);
            slot[i] = band.len();
            band.push((i, t * t * (3. - 2. * t) * fade, Vec::new()));
        }
    }
    for tri in indices.chunks_exact(3) {
        for &a in tri {
            if let Some((_, _, links)) = band.get_mut(slot[a as usize]) {
                for &b in tri {
                    if b != a && !links.contains(&b) { links.push(b); }
                }
            }
        }
    }
    let original = |i: usize| {
        let v = vertex(i);
        let normal = match frame { CoatFrame::Surface => v.n, CoatFrame::Chart => v.chart_n };
        [normal, v.c].map(Vec3::from_array)
    };
    let mut coat: Vec<_> = band.iter().map(|&(i, _, _)| original(i)).collect();
    let mut next = coat.clone();
    for _ in 0..24 {
        for (k, (_, _, links)) in band.iter().enumerate() {
            let mut sum = coat[k];
            for &b in links {
                let j = b as usize;
                let neighbor = coat.get(slot[j]).copied().unwrap_or_else(|| original(j));
                for n in 0..2 { sum[n] += neighbor[n]; }
            }
            next[k] = [sum[0].normalize_or(coat[k][0]), sum[1] / (1 + links.len()) as f32];
        }
        std::mem::swap(&mut next, &mut coat);
    }
    move |id, v| {
        let k = slot[id];
        if let Some(&[n, tint]) = coat.get(k) {
            let t = band[k].1;
            let normal = match frame {
                CoatFrame::Surface => &mut v.n,
                CoatFrame::Chart => &mut v.chart_n,
            };
            let old = Vec3::from_array(*normal);
            *normal = old.lerp(n, t).normalize_or(old).to_array();
            v.c = Vec3::from_array(v.c).lerp(tint, t).to_array();
        }
    }
}

// Round only after weights and any triangle reduction have been decided.
// Otherwise the reducer can span the gap with longer edges on the lifted arm.
const AXILLA_TOP: f32 = 0.33;
fn round_axillae(mesh: &mut [model::Vertex], rig: &skeleton::Skeleton) {
    for v in mesh {
        if v.p[1] < AXILLA_TOP {
            let wrist = if v.p[2] < 0. { 11 } else { 17 };
            model::round_axilla(v, rig.bones[wrist].base);
        }
    }
}

// Adjacent triangles from a four-edge cut have the order ABC, ACD.
// Change only their common edge, after diffusion so the weights stay fixed.
// Check convexity in the local tangent plane as well as triangle quality.
fn prefer_cross_edge([a, b, c, d]: [Vec3; 4]) -> bool {
    let quality = |p: Vec3, q: Vec3, r: Vec3| {
        let n = (q-p).cross(r-p);
        let sum = p.distance_squared(q) + q.distance_squared(r) + r.distance_squared(p);
        (n, n.length_squared() / (sum * sum).max(1e-24))
    };
    let (u, ab) = quality(a,b,c);
    let (v, cd) = quality(a,c,d);
    let (w, bc) = quality(b,c,d);
    let (z, da) = quality(b,d,a);
    let aligned = |x: Vec3, y: Vec3| {
        x.dot(y) > 0.95 * (x.length_squared() * y.length_squared()).sqrt()
    };
    bc.min(da) > ab.min(cd) * 1.05 && aligned(u,v) && aligned(w,z) && aligned(u,w)
}

fn connect_instep(mesh: &mut [model::Vertex], rig: &skeleton::Skeleton, long_leg: f32) {
    let mut pose = rig.pose(0.,0.,0.,0.,false);
    rig.stretch(&mut pose, 3., 0., long_leg, 0.);
    let mut i = 0;
    while i + 6 <= mesh.len() {
        let pair = &mut mesh[i..i+6];
        i += 3;
        if pair[0].p != pair[3].p || pair[2].p != pair[4].p { continue; }
        let quad = [pair[0], pair[1], pair[2], pair[5]];
        if !quad.iter().any(|v| v.chart_n[0] < 0.) { continue; }
        let rest = quad.map(|v| Vec3::from_array(v.p));
        if !prefer_cross_edge(rest) { continue; }
        let open = quad.map(|v| live_skin_point(&v, &pose));
        if !prefer_cross_edge(open) || !prefer_cross_edge(std::array::from_fn(|k| {
            skin_at(&quad[k], &pose, open[k])
        })) { continue; }
        let [a,b,c,d] = quad;
        pair.copy_from_slice(&[b,c,d,b,d,a]);
        i += 3;
    }
}

fn prepare_skin(mesh: &mut [model::Vertex], skin_count: usize, rig: &skeleton::Skeleton,
                  morph: &model::Morphology, legacy_coat: bool, pinna_start: usize, settled: Option<&Settled>) {
    groom_settled(mesh, skin_count, rig, morph, legacy_coat, settled);
    if let Some(s) = settled {
        bind_body(&mut mesh[..s.pinna_start], &s.carried[..s.pinna_start], s.rig, CoatFrame::Surface);
    }
    finish_skin(mesh, skin_count, rig, morph, pinna_start, settled, f32::INFINITY, None);
}

fn groom_settled(mesh: &mut [model::Vertex], skin_count: usize, rig: &skeleton::Skeleton,
                 morph: &model::Morphology, legacy_coat: bool, settled: Option<&Settled>) {
    groom_indexed(mesh, skin_count, rig, morph, legacy_coat, settled, &[], &mut []);
}

// The surface record fixes carrier, original pigment, coat chart, tags and
// authored attachment. Face sliders move the point and rotate its normal.
// Keep freshly evaluated twitch and bindings even on an exact frame hit.
const FRAME_WORDS: usize = 18;
fn groom_indexed(mesh: &mut [model::Vertex], skin_count: usize, rig: &skeleton::Skeleton,
                 morph: &model::Morphology, legacy_coat: bool, settled: Option<&Settled>,
                 records: &[u32], frames: &mut [u32]) {
    // Nearby tetrahedra usually share an entire vertex. Direct mapping
    // bounds memory, and comparing all bytes keeps split seams distinct.
    let mut recent = vec![None::<(u8, model::Vertex, model::Vertex)>; 2048];
    let normal_to = settled.map(|s| s.to.iter().map(|t| t.inverse().transpose()).collect::<Vec<_>>());
    for (i, v) in mesh.iter_mut().enumerate() {
        let mut frame = records.get(i).map(|&j| {
            let start = j as usize * FRAME_WORDS;
            &mut frames[start..start + FRAME_WORDS]
        });
        if let Some(ref row) = frame {
            if row[..3] == v.p.map(f32::to_bits) && row[3..6] == v.n.map(f32::to_bits) {
                let xyz = |at: usize| std::array::from_fn(|k| f32::from_bits(row[at+k]));
                v.p = xyz(6);
                v.n = xyz(9);
                v.c = xyz(12);
                v.groom = xyz(15);
                v.tip = 0.;
                let s = settled.unwrap();
                if v.bind[1] == 0. && s.carried[i] == 3 {
                    v.bind = s.rig.bind(Vec3::from_array(v.p));
                }
                continue;
            }
        }
        if let Some(row) = frame.as_deref_mut() {
            row[..3].copy_from_slice(&v.p.map(f32::to_bits));
            row[3..6].copy_from_slice(&v.n.map(f32::to_bits));
        }
        let remember = if let Some(s) = settled.filter(|s| frame.is_none() && i < s.pinna_start) {
            let key = v.p.map(f32::to_bits);
            let hash = key[0] ^ key[1].rotate_left(13) ^ key[2].rotate_left(24);
            let slot = (hash.wrapping_mul(0x9e3779b9) >> 21) as usize;
            let by = s.carried[i];
            if let Some((prev, input, output)) = &recent[slot] {
                if *prev == by && bytemuck::bytes_of(input) == bytemuck::bytes_of(v) {
                    *v = *output;
                    continue;
                }
            }
            Some((slot, by, *v))
        } else { None };
        let explicit = v.bind[1] != 0.;
        // A nearest-bone estimate must not masquerade as an authored
        // attachment when bind_body seeds the settled surface.
        if !explicit && settled.is_none() {
            v.bind = rig.bind(Vec3::from_array(v.p));
        }
        if i < skin_count || v.eye_uv_side[2] == 2.5 {
            coat::groom(v, rig, morph, legacy_coat)
        }
        // The coat is groomed where the rabbit sits; then skin, hair and everything set into
        // the skin go to the posture. Bind on the settled surface before growing cards.
        if let Some(s) = settled {
            let by = if i < s.pinna_start { s.carried[i] as usize } else if v.eye_uv_side[2] != -0.5 { 3 } else if v.bind[2] < 0.5 { v.bind[0] as usize } else { v.bind[1] as usize };
            let to = s.to[by];
            v.p = to.transform_point3(Vec3::from_array(v.p)).to_array();
            v.n = normal_to.as_ref().unwrap()[by].transform_vector3(Vec3::from_array(v.n)).normalize_or_zero().to_array();
            // Hair turns with the skin and keeps its length where the trunk is squashed.
            let hair = Vec3::from_array(v.groom);
            v.groom = (to.transform_vector3(hair).normalize_or_zero() * hair.length()).to_array();
            if !explicit && (i >= s.pinna_start || s.carried[i] == 3) {
                v.bind = s.rig.bind(Vec3::from_array(v.p));
            }
        }
        if let Some(row) = frame {
            for (dst, xyz) in row[6..].chunks_exact_mut(3).zip([v.p, v.n, v.c, v.groom]) {
                dst.copy_from_slice(&xyz.map(f32::to_bits));
            }
        }
        if let Some((slot, by, input)) = remember { recent[slot] = Some((by, input, *v)); }
    }
}

fn finish_skin(mesh: &mut [model::Vertex], skin_count: usize, rig: &skeleton::Skeleton,
               morph: &model::Morphology, pinna_start: usize, settled: Option<&Settled>, press_below: f32, released: Option<&mut Vec<u32>>) {
    if let Some(s) = settled {
        round_axillae(&mut mesh[..s.pinna_start], s.rig);
        // Evaluate once in common chest coordinates, including the seams
        // where the skin generator changes which bone carries the surface.
        let fold = dewlap::Fold::new(morph, rig);
        let back = s.to[1].inverse();
        let pivot = dewlap::Fold::pivot(s.rig);
        for (i, v) in mesh.iter_mut().enumerate() {
            let weight = match &fold {
                Some(f) if i < s.pinna_start => f.support(v, back),
                _ => 0.,
            };
            // Pack the weighted attachment so card interpolation is linear.
            v.chart_n = [weight, weight * pivot.x, weight * pivot.y];
            if i < s.pinna_start && v.p[1] < 0.245 {
                let foot = if v.p[2] < 0. { 8 } else { 14 };
                model::tuck_instep(v, s.rig.bones[foot].base);
            }
        }
        connect_instep(&mut mesh[..s.pinna_start], s.rig, morph.limbs.long_leg);
    }
    if morph.ear_carriage > 0. {
        let (skin, rest) = mesh.split_at_mut(pinna_start);
        coat::press_band(skin, &rest[..skin_count - pinna_start], f32::NEG_INFINITY..press_below, released);
    }
}

fn groom_geometry(mesh: &mut Vec<model::Vertex>, skin_count: usize, rig: &skeleton::Skeleton,
                  morph: &model::Morphology, legacy_coat: bool, pinna_start: usize, settled: Option<&Settled>) -> (u32, u32, u32) {
    prepare_skin(mesh, skin_count, rig, morph, legacy_coat, pinna_start, settled);
    finish_coat(mesh, skin_count)
}

fn finish_coat(mesh: &mut Vec<model::Vertex>, skin_count: usize) -> (u32,u32,u32) {
    let body_end = mesh.len() as u32;
    let lids: Vec<_> = mesh[skin_count..]
        .iter()
        .copied()
        .filter(|v| v.eye_uv_side[2] == 2.5)
        .collect();
    let hairs = coat::guard_hairs(&mesh[..skin_count]);
    mesh.extend(hairs);
    mesh.extend(coat::guard_hairs(&lids));
    let fur_end = mesh.len() as u32;
    mesh.extend(lids);
    let lid_coat_end = mesh.len() as u32;
    (body_end, fur_end, lid_coat_end)
}

fn build_geometry(device: &wgpu::Device, morph: &model::Morphology, legacy_coat: bool) -> Geometry {
    build_with_skin(device, morph, legacy_coat, None, None, None)
}

mod startup;

// Optional worker-local performance marks. Release builds omit the imports.
#[cfg(all(target_arch = "wasm32", feature = "generation-timing"))]
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = performance, js_name = mark)]
    fn generation_mark(name: &str);
}
#[inline]
fn timed(_stage: &str) {
    #[cfg(all(target_arch = "wasm32", feature = "generation-timing"))]
    generation_mark(_stage);
}
#[cfg(target_arch = "wasm32")]
mod skin_job;

// Write only gaps between matching runs. GPU copies and host writes
// are disjoint. The variable-length guard hair, lids and diagnostic tail
// always come from the new mesh, as do card roots and gesture fits.
fn upload_vertices(device: &wgpu::Device, mesh: &[model::Vertex], body: usize,
                   indexed: Option<startup::Indexed<'_>>, live: Option<(&wgpu::Queue, &Geometry)>) -> (wgpu::Buffer, u32) {
    let usage = wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::STORAGE
        | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC;
    let stride = std::mem::size_of::<model::Vertex>() as u64;
    let at = |i| indexed.map_or_else(|| &mesh[i], |source| source.at(i));
    let tail = if indexed.is_some() { mesh } else { &mesh[body..] };
    if let Some((queue, old)) = live {
        let runs = startup::matching_runs(&old.packed, body, at);
        let kept: usize = runs.iter().map(|r| r.len()).sum();
        if kept > body / 4 && runs.len() <= 192 {
            let dst = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Edited skin"), size: (body + tail.len()) as u64 * stride,
                usage, mapped_at_creation: false,
            });
            let mut encoder = device.create_command_encoder(&Default::default());
            let mut scratch = Vec::new();
            let mut write = |start: usize, end: usize| {
                for i in (start..end).step_by(32768) {
                    scratch.clear();
                    scratch.extend((i..(i+32768).min(end)).map(|j| *at(j)));
                    queue.write_buffer(&dst, i as u64 * stride, bytemuck::cast_slice(&scratch));
                }
            };
            let mut cursor = 0;
            for r in runs {
                write(cursor, r.start);
                let offset = r.start as u64 * stride;
                encoder.copy_buffer_to_buffer(&old.vertices, offset, &dst, offset, r.len() as u64 * stride);
                cursor = r.end;
            }
            write(cursor, body);
            queue.write_buffer(&dst, body as u64 * stride, bytemuck::cast_slice(tail));
            queue.submit(Some(encoder.finish()));
            return (dst, kept as u32);
        }
    }
    let mut full;
    let contents = if indexed.is_some() {
        full = Vec::with_capacity(body + tail.len());
        full.extend((0..body).map(|i| *at(i)));
        full.extend_from_slice(tail);
        &full[..]
    } else { mesh };
    (device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("Full skin"), contents: bytemuck::cast_slice(contents), usage,
    }), 0)
}

fn build_with_skin(device: &wgpu::Device, morph: &model::Morphology, legacy_coat: bool, mut prepared: Option<OpeningSkin>, capture: Option<&mut Option<Vec<u8>>>, live: Option<(&wgpu::Queue, &Geometry)>) -> Geometry {
    let packed = prepared.as_mut().map(|p| std::mem::take(&mut p.packed)).unwrap_or_default();
    let indexed = prepared.as_ref().filter(|p| p.indexed).map(|_| startup::indexed(&packed).unwrap().1);
    let legacy_coat = legacy_coat && morph.trunk_wool > 0.;
    let rig = skeleton::Skeleton::new(morph);
    let to = Some(rig.crouch(morph, morph.crouch));
    let settled_rig = to.as_ref().map(|to| rig.settled(to));
    let ends = prepared.as_ref().map(|p| p.ends);
    let fit = prepared.as_ref().map(|p| p.skin.gestures);
    let (mut mesh, skin_count, pinna_start, carried, coat_frame, mut alternate) = match prepared.map(|p| p.skin) {
        Some(startup::Skin { mesh, skin_count, pinna_start, coat_frame, .. }) =>
            (mesh, skin_count, pinna_start, Vec::new(), coat_frame, None),
        None => {
            let (mut mesh, skin_count, pinna_start, carried) = model::generate_posed(morph, &rig, to.as_deref(), false);
            let coat_frame = export::coat_frame(&mesh, &rig);
            let alternate = (morph.trunk_wool > 0.).then(|| mesh.clone());
            let settled = Settled { to: to.as_ref().unwrap(), carried: &carried, pinna_start, rig: settled_rig.as_ref().unwrap() };
            prepare_skin(&mut mesh, skin_count, &rig, morph, legacy_coat, pinna_start, Some(&settled));
            (mesh, skin_count, pinna_start, carried, coat_frame, alternate)
        }
    };
    let settled = to.as_ref().map(|to| Settled { to, carried: &carried, pinna_start, rig: settled_rig.as_ref().unwrap() });
    let settled = settled.as_ref();
    let (body_end, fur_end, lid_coat_end) = ends.unwrap_or_else(|| finish_coat(&mut mesh, skin_count));
    let skin_end = skin_count as u32;
    let patches = alternate.as_mut().and_then(|other| {
        let ends = groom_geometry(other, skin_count, &rig, morph, !legacy_coat, pinna_start, settled);
        if ends != (body_end, fur_end, lid_coat_end) {
            return None;
        }
        let (normal, legacy) = if legacy_coat { (&*other, &mesh) } else { (&mesh, &*other) };
        let mut patches = Vec::new();
        // Batch neighboring edits into a single upload, skipping unchanged blocks.
        for (block, (a, b)) in normal.chunks(64).zip(legacy.chunks(64)).enumerate() {
            if bytemuck::cast_slice::<_, u8>(a) != bytemuck::cast_slice::<_, u8>(b) {
                patches.push(CoatPatch {
                    offset: (block * 64 * std::mem::size_of::<model::Vertex>()) as u64,
                    words: bytemuck::cast_slice(if legacy_coat { b } else { a }).into(),
                    changes: bytemuck::cast_slice::<_, u32>(a).iter()
                        .zip(bytemuck::cast_slice::<_, u32>(b))
                        .enumerate()
                        .filter_map(|(i, (x, y))| (x != y).then_some((i as u32, x ^ y)))
                        .collect(),
                });
            }
        }
        Some(patches)
    });
    drop(alternate);
    mesh.extend(settled_rig.as_ref().unwrap_or(&rig).diagram());
    let start = mesh.len();
    for side in [-1., 1.] {
        model::pinna(&mut mesh, morph, side, true);
    }
    model::cranial_transform(&mut mesh[start..], morph);
    if let Some(to) = &to {
        for v in &mut mesh[start..] { v.p = to[3].transform_point3(Vec3::from_array(v.p)).to_array(); }
    }
    // Skeleton lines and the separate diagnostic ear mesh have no fold.
    let prefix = indexed.map_or(0, |s| s.ids.len());
    for v in &mut mesh[lid_coat_end as usize - prefix..] { v.chart_n = [0.; 3]; }
    let mut rig = settled_rig.unwrap_or(rig);
    let at = |i| indexed.map_or_else(|| &mesh[i], |s| s.at(i));
    let mut lo = Vec3::splat(f32::INFINITY);
    let mut hi = Vec3::splat(f32::NEG_INFINITY);
    rig.fit_sole_samples((0..skin_count).map(at).inspect(|v| {
        let p = Vec3::from_array(v.p);
        lo = lo.min(p);
        hi = hi.max(p);
    }));
    let whole = WholeFrame::from_skin(lo, hi);
    let count = (prefix + mesh.len()) as u32;
    let (vertices, inherited) = upload_vertices(device, &mesh, body_end as usize, indexed,
        live.filter(|(_, old)| !packed.is_empty() && !legacy_coat && !old.legacy_coat));
    let mut area_roots = sample_roots(skin_count, skin_count / 36, at);
    if morph.ear_rim > 0. {
        for index in (pinna_start..skin_count).step_by(3) {
            let v = at(index);
            if v.eye_uv_side[2] == -1.25 && Vec3::from_array(v.groom).length_squared() > 0.05_f32.powi(2) {
                area_roots.push(index as u32);
            }
        }
    }
    let gestures = fit.unwrap_or_else(|| gestures::Fit::new(&rig, morph, &mesh[..skin_count], pinna_start));
    if let Some(slot) = capture {
        *slot = (!legacy_coat).then(|| if indexed.is_some() { packed.clone() } else { startup::encode(&mesh[..body_end as usize], skin_count, pinna_start, coat_frame, gestures) });
    }
    // The central corneal sample belongs to this particular head mix.
    let eye = (skin_count..body_end as usize).map(at)
        .find(|v| v.eye_uv_side[2].abs() == 1. && v.eye_uv_side[..2] == [0., 0.])
        .expect("corneal centre");
    let eye_center = Vec3::from_array(eye.p).abs();
    let eye_chart = Vec3::from_array(eye.chart).abs();
    let surface = spots::Surface::new((0..skin_count).map(at), coat_frame.axis);
    Geometry { whole, eye_center, eye_chart, packed, inherited, coat_frame, surface, gestures, dewlap: Default::default(), patches, legacy_coat, area_roots, cards: None, vertices, skin_end, body_end, fur_end, lid_coat_end, count, rig }
}

#[wasm_bindgen]
impl View {
    #[cfg(target_arch = "wasm32")]
    pub fn validation(&self) -> JsValue { self.validation.clone() }

    pub fn take_snapshot(&mut self) -> Option<Vec<u8>> { self.snapshot.take() }

    pub fn first_frame_done(&self) -> bool {
        self.first_frame.as_ref().is_some_and(|flag| flag.load(std::sync::atomic::Ordering::Acquire))
    }

    /// Keep the export inspection aligned with the live orbit and crop.
    pub fn view_projection(&self) -> Vec<f32> { self.view_projection.to_cols_array().to_vec() }
    /// What lies under a point of the last picture (0..1 from the top left): nothing for the
    /// background, one zero for a part that takes no movable patch, else a patch's two places.
    pub fn touch_coat(&self, x: f32, y: f32) -> Vec<f32> {
        match self.geometry.surface.touch(&self.pose, self.view_projection, glam::Vec2::new(2. * x - 1., 1. - 2. * y)) {
            spots::Touch::Miss => Vec::new(),
            spots::Touch::Elsewhere => vec![0.],
            spots::Touch::Coat(place) => place.to_vec(),
        }
    }
    /// Where the four movable patches lie on the last picture: x, y, radius, facing.
    pub fn spot_rings(&mut self) -> Vec<f32> {
        let spots = std::array::from_fn(|i| self.coat.layout[4 + i]);
        self.geometry.surface.rings(&self.pose, self.view_projection, &spots).to_vec()
    }
    pub fn set_background(&mut self, rgb: Option<u32>, transparent: bool) {
        self.background = if transparent {
            Some(wgpu::Color::TRANSPARENT)
        } else {
            let channel = |rgb: u32, shift: u32| f64::from((rgb >> shift) & 255) / 255.;
            rgb.map(|rgb| wgpu::Color { r: channel(rgb, 16), g: channel(rgb, 8), b: channel(rgb, 0), a: 1. })
        };
    }
    /// Light the room for the page's day or night. Pictures taken later keep the room of their time.
    pub fn set_daylight(&mut self, day: bool) { self.stage.day = day; }
    pub fn release_fur_resources(&mut self) {
        if let Some((buffer, _, _)) = self.geometry.cards.take() {
            buffer.destroy();
        }
        if let Some((texture, _, _)) = self.accumulation.take() {
            texture.destroy();
        }
    }

    /// The mix of samples the rabbit is made from: one weight per entry of the catalogue
    /// (`species::ALL`, the order of `app/species.js`). False if that is not what it got, or
    /// all weights are zero; the rabbit then stays as it was.
    pub fn set_base_mix(&mut self, weights: &[u32], ear_percent: u32, rounded: bool) -> bool {
        self.set_design(weights, ear_percent, rounded, &[self.face[0], self.face[1], self.face[2], self.dewlap_percent])
    }

    pub fn set_comparing(&mut self, enabled: bool) {
        self.comparing = enabled;
        if !enabled { self.alternate = None; }
    }

    /// Change the shared row or independent shape and coat rows with the controls. Validate both
    /// before changing the view, so no intermediate rabbit is constructed.
    pub fn set_design(&mut self, weights: &[u32], ear_percent: u32, rounded: bool, shape: &[u32]) -> bool {
        self.design_view(weights, ear_percent, rounded, shape, false)
    }

    pub fn design_view(&mut self, weights: &[u32], ear_percent: u32, rounded: bool, shape: &[u32], capture: bool) -> bool {
        self.apply_design(weights, ear_percent, rounded, shape, capture, None)
    }

    // A custom diagnostic posture or legacy grooming needs the local builder.
    pub fn needs_skin(&self, row: &[u32]) -> bool {
        if self.posture.is_some() || self.geometry.legacy_coat { return false; }
        let Some(m) = startup::design(row).and_then(|s| s.morph()) else { return false; };
        m != self.morph && !self.alternate.as_ref().is_some_and(|other| other.0 == m && !other.1.legacy_coat)
    }

    #[cfg(target_arch = "wasm32")]
    pub fn inherited_vertices(&self) -> u32 { self.geometry.inherited }

    #[cfg(target_arch = "wasm32")]
    pub fn install_skin(&mut self, row: &[u32], skin: OpeningSkin) -> bool {
        let Some(s) = startup::design(row) else { return false; };
        self.apply_design(&s.weights, s.ear_percent, s.rounded,
            &[s.face[0], s.face[1], s.face[2], s.dewlap_percent], false, Some(skin))
    }

    fn apply_design(&mut self, weights: &[u32], ear_percent: u32, rounded: bool, shape: &[u32], capture: bool, skin: Option<OpeningSkin>) -> bool {
        self.preview_shape(0,0,0,0,0,false);
        self.snapshot = None;
        let &[eye, muzzle, cheek, dewlap] = shape else { return false; };
        let Some(mut morph) = species::design(weights) else {
            return false;
        };
        self.shape_controls(eye, muzzle, cheek, dewlap);
        self.mix = (weights.to_vec(), ear_percent, rounded);
        self.wear();
        self.queue.write_buffer(&self.camera, 64 * 38 + 72, bytemuck::cast_slice(&[self.coat.pigment, morph.winter_coat]));
        self.base_ear_width = morph.ear_width;
        morph.ear_width *= ear_percent.clamp(65, 145) as f32 / 100.;
        self.base_ear_round = morph.ear_tip_round;
        if rounded { morph.ear_tip_round = 1.; }
        self.base_eye_scale = morph.eye_scale;
        self.base_heads = morph.heads;
        (morph.eye_scale, morph.heads) = self.faced();
        morph.dewlap = self.dewlap_percent as f32 / 100.;
        if let Some(amount) = self.posture { morph.crouch = amount; }
        self.queue.write_buffer(&self.camera, 64 * 38 + 164, bytemuck::bytes_of(&family::detail(&morph.head_weights)));
        self.queue.write_buffer(&self.camera, 64 * 38 + 120, bytemuck::bytes_of(&morph.tip_band));
        self.queue.write_buffer(&self.camera, 64 * 38 + 172, bytemuck::bytes_of(&(morph.face_plush_mm / (200. * morph.scale))));
        self.queue.write_buffer(&self.camera, 64 * 38 + 320, bytemuck::bytes_of(&morph.trunk_wool));
        self.queue.write_buffer(&self.camera, 64 * 38 + 324, bytemuck::bytes_of(&morph.lip_detail));
        self.queue.write_buffer(&self.camera, 64 * 38 + 332, bytemuck::bytes_of(&morph.pale_tips));
        self.queue.write_buffer(&self.camera, PALE_EAR + 4, bytemuck::cast_slice(&[morph.tousle, morph.mane_share(), morph.velvet]));
        if morph != self.morph {
            let next = match self.alternate.take() {
                Some(other) if other.0 == morph && other.1.legacy_coat == self.geometry.legacy_coat => other.1,
                _ => build_with_skin(&self.device, &morph, self.geometry.legacy_coat, skin, capture.then_some(&mut self.snapshot), Some((&self.queue, &self.geometry))),
            };
            let mut previous = std::mem::replace(&mut self.geometry, next);
            previous.packed = Vec::new();
            previous.inherited = 0;
            // Do not retain a trail of edits or duplicate the comparison cache.
            // Drop regenerable cards and cap the spare's main allocations.
            if let Some((buffer, _, _)) = previous.cards.take() { buffer.destroy(); }
            let bytes = previous.vertices.size() + previous.area_roots.capacity() as u64 * 4;
            if self.comparing || (previous.patches.is_none() && bytes <= 224 * 1024 * 1024) {
                previous.dewlap = Default::default();
                self.alternate = Some(Box::new((self.morph.clone(), previous)));
            }
            self.upload_markings();
            self.scale = morph.scale;
            self.iris_value = morph.iris_value;
            self.iris_gold = morph.iris_gold;
            self.morph = morph;
        }
        true
    }
    /// Put the rabbit in a posture other than its species' own (0 sits up on its forelegs, 1 lies
    /// folded), for looking at it. Stays in force across later changes of the mix. Only the screen
    /// follows it; exports take the posture of the species.
    pub fn set_crouch(&mut self, amount: f32) {
        let amount = amount.clamp(0., 1.);
        self.posture = Some(amount);
        if self.morph.crouch != amount {
            self.morph.crouch = amount;
            self.geometry = build_geometry(&self.device, &self.morph, self.geometry.legacy_coat);
            self.upload_markings();
        }
    }
    fn shape_controls(&mut self, eye: u32, muzzle: u32, cheek: u32, dewlap: u32) {
        self.dewlap_percent = dewlap.min(100);
        self.face = [eye.clamp(70, 130), muzzle.clamp(85, 115), cheek.clamp(85, 115)];
    }
    fn faced(&self) -> (f32, [sections::HeadSections; 2]) {
        faced(self.base_eye_scale, self.base_heads, self.face)
    }
    /// The preview never changes the stored recipe, rest mesh or gesture fits.
    pub fn preview_shape(&mut self, eye: u32, muzzle: u32, cheek: u32, dewlap: u32, width: u32, rounded: bool) {
        let edit = 64 * 38 + 800 + 35 * 16;
        let ears = eye != 0 && (width != self.mix.1 || rounded != self.mix.2);
        let chest = eye != 0 && dewlap != self.dewlap_percent;
        let mut data = [[0f32; 4]; 93];
        data[0] = [ears as u8 as f32, chest as u8 as f32, 0., 0.];
        if chest {
            let amount = dewlap.min(100) as f32 / 100.;
            let shoulder = self.geometry.rig.bones[1].tip;
            // Expanding a short coat exposes the sampled skin. Dense fleece
            // obscures it, and shrinking a fold cannot remove old roots.
            let wool = (self.morph.trunk_wool / 0.32).clamp(0., 1.);
            let share = if amount > self.morph.dewlap { 1. - wool*wool*(3. - 2.*wool) } else { 0. };
            data[0][2] = share;
            data[1] = shoulder.extend(self.morph.chest_width).to_array();
            data[2] = [self.morph.dewlap.sqrt(), amount.sqrt(), 0., 0.];
            if share > 0. {
                let (_, patch) = model::bib_patch(&self.morph, amount, self.geometry.legacy_coat);
                self.queue.write_buffer(&self.camera, edit + 93 * 16, bytemuck::cast_slice(&patch));
            }
        }
        if ears {
            let rig = skeleton::Skeleton::new(&self.morph);
            let pose = rig.crouch(&self.morph, self.morph.crouch);
            let mut next = self.morph.clone();
            next.ear_width = self.base_ear_width * (width.clamp(65,145) as f32 / 100.);
            next.ear_tip_round = if rounded { 1. } else { self.base_ear_round };
            let old = model::ear_sections(&self.morph);
            let new = model::ear_sections(&next);
            for i in 0..45 {
                let (center, radius) = old[i];
                let scale = if radius > 0.001 { new[i].1 / radius } else { 1. };
                data[3+i] = pose[3].transform_point3(center).extend(scale-1.).to_array();
                data[48+i] = pose[3].transform_vector3(new[i].0-center).extend(0.).to_array();
            }
        }
        let count = if ears { 93 } else if chest { 3 } else { 1 };
        self.queue.write_buffer(&self.camera, edit, bytemuck::cast_slice(&data[..count]));
        let offset = 64 * 38 + 800;
        let target = [eye.clamp(70,130), muzzle.clamp(85,115), cheek.clamp(85,115)];
        if eye == 0 || target == self.face {
            self.preview_shift = Vec3::ZERO;
            self.queue.write_buffer(&self.camera, offset, &[0;16]);
            return;
        }
        let mut table = [[0f32;4];35];
        let mut m = self.morph.clone();
        (m.eye_scale, m.heads) = faced(self.base_eye_scale, self.base_heads, target);
        let shift = |m: &model::Morphology| {
            let rig = skeleton::Skeleton::new(m);
            rig.crouch(m, m.crouch)[3].transform_point3(Vec3::ZERO)
        };
        let delta = shift(&m) - shift(&self.morph);
        self.preview_shift = delta;
        table[0] = delta.extend(1.).to_array();
        table[1] = self.geometry.eye_center.extend(target[0] as f32 / self.face[0] as f32 - 1.).to_array();
        table[2] = self.geometry.eye_chart.extend(target[2] as f32 / self.face[2] as f32 - 1.).to_array();
        // Evaluate the same breed-specific cages as the generator. Tabulate
        // in coat-chart space so all fur layers sample the same displacement.
        let mut old: Vec<_> = (0..44).map(|i| model::vertex(
            vec3(0.48 + i as f32 * 0.025, 1.16, 0.16), Vec3::Z, Vec3::ZERO)).collect();
        let mut new = old.clone();
        model::deform_head_about(&mut old, &self.morph, false, None);
        model::deform_head_about(&mut new, &m, false, None);
        for (i, entry) in table[3..].iter_mut().enumerate() {
            let x = 0.40 + 0.032 * i as f32;
            let j = old.partition_point(|v| v.chart[0] < x).clamp(1,old.len()-1);
            let t = ((x-old[j-1].chart[0])/(old[j].chart[0]-old[j-1].chart[0]).max(1e-6)).clamp(0.,1.);
            let sample = |k: usize| vec3(new[k].p[0]-old[k].p[0],
                (new[k].p[2]-old[k].p[2])/old[k].p[2].max(0.001), new[k].p[2]-old[k].p[2]);
            *entry = sample(j-1).lerp(sample(j),t).extend(0.).to_array();
        }
        self.queue.write_buffer(&self.camera, offset, bytemuck::cast_slice(&table));
    }

    pub fn set_ear_posture(&mut self, spread: f32, forward: f32) {
        self.geometry.rig.ear_spread = spread.clamp(-12., 24.).to_radians();
        self.geometry.rig.ear_forward = forward.clamp(-20., 25.).to_radians();
    }
    /// Eye size (70 to 130), muzzle length and cheek breadth (85 to 115) over
    /// those of the current base mix, in percent. They stay in force across
    /// later changes of the mix.
    /// Dewlap development is absolute (0 to 100) and does not rescale the head.
    pub fn set_shape(&mut self, eye: u32, muzzle: u32, cheek: u32, dewlap: u32) {
        self.preview_shape(0,0,0,0,0,false);
        self.shape_controls(eye, muzzle, cheek, dewlap);
        let fold = self.dewlap_percent as f32 / 100.;
        let (scale, heads) = self.faced();
        if self.morph.eye_scale != scale || self.morph.heads != heads || self.morph.dewlap != fold {
            self.morph.dewlap = fold;
            self.morph.eye_scale = scale;
            self.morph.heads = heads;
            self.geometry = build_geometry(&self.device, &self.morph, self.geometry.legacy_coat);
            self.upload_markings();
        }
    }
    pub fn set_ear_width(&mut self, percent: u32) {
        self.set_ear_shape(percent, self.mix.2);
    }
    pub fn set_ear_shape(&mut self, percent: u32, rounded: bool) {
        self.preview_shape(0,0,0,0,0,false);
        (self.mix.1, self.mix.2) = (percent, rounded);
        let width = self.base_ear_width * (percent.clamp(65, 145) as f32 / 100.);
        let round = if rounded { 1. } else { self.base_ear_round };
        if self.morph.ear_width != width || self.morph.ear_tip_round != round {
            self.morph.ear_tip_round = round;
            self.morph.ear_width = width;
            self.geometry = build_geometry(&self.device, &self.morph, self.geometry.legacy_coat);
            self.upload_markings();
        }
    }
    pub fn set_mouth(&self, opening: f32, stem: bool) {
        self.queue.write_buffer(&self.camera, 64 * 38 + 156, bytemuck::bytes_of(&opening.clamp(0., 1.)));
        self.queue.write_buffer(&self.camera, 64 * 38 + 160, bytemuck::bytes_of(&(stem as u32)));
    }
    pub fn set_normal_view(&self, enabled: bool) {
        self.queue.write_buffer(&self.camera, 64 * 38 + 152, bytemuck::bytes_of(&(enabled as u32)));
    }
    /// The coat choice (base coats followed by the additional moult stages). What the
    /// rabbit wears under it follows from the mix, now and when the mix changes.
    pub fn set_coat_choice(&mut self, choice: u32) {
        self.choice = (choice as usize).min(species::COATS.len() + species::STAGES.len() - 1);
        self.wear();
    }
    /// Put on the coat of the current mix under the current choice. Colours and pattern stay.
    fn wear(&mut self) {
        let Some(worn) = species::design_coat(self.choice, &self.mix.0) else { return };
        let worn = self.variety.map_or(worn.clone(), |v| v.on(worn));
        let export::CoatState { brown, gray, blue, shortening, summer, buff, molt, pigment, tones, points, .. } = worn;
        self.coat = export::CoatState { brown, gray, blue, shortening, summer, buff, molt, pigment, tones, points, ..self.coat.clone() };
        self.queue.write_buffer(&self.camera, PALE_EAR + 16, bytemuck::cast_slice(&points.numbers()));
        // Six zones of the brown coat, red green blue each; the fourth number of the first is how pale the
        // underside is, that of the third (the limbs) how high up the legs their colour reaches; the others
        // carry the colour of the patch on the shoulder (second, fourth, fifth) and its share (sixth).
        let n = tones.numbers();
        let zones: [[f32; 4]; 6] = std::array::from_fn(|k| [n[3 * k], n[3 * k + 1], n[3 * k + 2], [tones.pale, tones.shoulder[0], tones.limb_height, tones.shoulder[1], tones.shoulder[2], tones.shoulder_share][k]]);
        self.queue.write_buffer(&self.camera, 64 * 38 + 176, bytemuck::cast_slice(&zones));
        // Where the pale of the underside begins: the fourth number of the pattern block (a float in its bits).
        self.queue.write_buffer(&self.camera, 64 * 38 + 124, bytemuck::bytes_of(&tones.pale_from));
        // How far the underside of the chest is as pale as the belly.
        self.queue.write_buffer(&self.camera, 64 * 38 + 328, bytemuck::bytes_of(&tones.pale_breast));
        self.queue.write_buffer(&self.camera, PALE_EAR, bytemuck::bytes_of(&tones.pale_ear));
        // What winter does to the brown coat: the tint of the long trunk coat, and how far the colour grays.
        let [r, g, b] = tones.winter_trunk;
        self.queue.write_buffer(&self.camera, 64 * 38 + 272, bytemuck::cast_slice(&[r, g, b, tones.winter_gray]));
        let ([r, g, b], [r2, g2, b2]) = (tones.nose, tones.lip);
        self.queue.write_buffer(&self.camera, 64 * 38 + 288, bytemuck::cast_slice(&[r, g, b, tones.nose_share, r2, g2, b2, tones.lip_share]));
        self.queue.write_buffer(&self.camera, 64 * 38 + 168, bytemuck::bytes_of(&buff));
        self.queue.write_buffer(&self.camera, 64 * 38 + 48, bytemuck::cast_slice(&[brown, gray, blue, shortening]));
        self.queue.write_buffer(&self.camera, 64 * 38 + 64, bytemuck::bytes_of(&(molt as f32)));
        self.queue.write_buffer(&self.camera, 64 * 38 + 68, bytemuck::bytes_of(&(summer as u8 as f32)));
        self.queue.write_buffer(&self.camera, 64 * 38 + 72, bytemuck::bytes_of(&pigment));
    }
    pub fn set_markings(&mut self, values: &[f32]) -> Result<(), JsValue> {
        if !matches!(values.len(), 9 | 29) { return Err("Invalid coat control count".into()); }
        let mut layout = [0.; 20];
        if values.len() == 29 { layout.copy_from_slice(&values[9..]); }
        if !valid_layout(layout.iter().copied().map(f64::from)) { return Err("Invalid coat layout".into()); }
        let Ok(marks) = <[f32; 9]>::try_from(&values[..9]) else { return Err("Expected nine coat controls".into()); };
        if marks.iter().any(|v| !v.is_finite() || v.abs() > 1.) || marks[0] < 0. || marks[1] < 0. {
            return Err("Invalid coat controls".into());
        }
        self.coat.layout = layout;
        self.coat.markings = marks;
        self.upload_markings();
        Ok(())
    }
    fn upload_markings(&self) {
        let [front, hind] = self.geometry.coat_frame.toes;
        let [width, height, shift, left, right, fl, fr, hl, hr] = self.coat.markings;
        let active = (width > 0. || self.coat.markings[3..].iter().any(|&v| v != 0.)) as u8 as f32;
        let active = active + 2. * (self.coat.layout != [0.; 20]) as u8 as f32;
        let mut data = [0f32; 36];
        data[..12].copy_from_slice(&[width, height, shift, active, left, right, front, hind, fl, fr, hl, hr]);
        data[12..16].copy_from_slice(&self.geometry.coat_frame.axis);
        data[16..].copy_from_slice(&self.coat.layout);
        self.queue.write_buffer(&self.camera, 64 * 38 + 528, bytemuck::cast_slice(&data));
    }
    pub fn set_pattern(&mut self, seed: u32, enabled: bool) {
        self.coat.pattern = enabled.then_some(seed);
        self.queue.write_buffer(&self.camera, 64 * 38 + 112, bytemuck::cast_slice(&[seed, enabled as u32]));
    }
    /// Wear a named coat variety (its place in `species::varieties`, negative for the samples' own colours),
    /// solid or broken with white. A chosen flat colour still covers it.
    pub fn set_variety(&mut self, index: i32, seed: u32, broken: bool) {
        self.variety = usize::try_from(index).ok().and_then(|i| species::varieties().get(i));
        self.coat.broken = broken.then_some(seed);
        self.queue.write_buffer(&self.camera, BROKEN, bytemuck::cast_slice(&[seed, broken as u32]));
        self.wear();
    }
    pub fn set_palette(&mut self, summer: i32, winter: i32) {
        let rgb = |packed: i32| {
            // The coat is shaded in the colours of the screen, so a chosen colour goes in as it was chosen.
            let channel = |shift: u32| ((packed >> shift) & 255) as f32 / 255.;
            [channel(16), channel(8), channel(0), (packed >= 0) as u8 as f32]
        };
        let chosen = |packed: i32| (packed >= 0).then(|| { let [r, g, b, _] = rgb(packed); [r, g, b] });
        (self.coat.summer_colour, self.coat.winter_colour) = (chosen(summer), chosen(winter));
        self.queue.write_buffer(&self.camera, 64 * 38 + 80, bytemuck::cast_slice(&[rgb(summer), rgb(winter)]));
    }
    /// The rabbit on screen for `ExportJob::new`, which writes it to a file on another thread.
    /// Fails if the row of numbers would not rebuild the shape on screen.
    pub fn export_state(&self) -> Result<Vec<f64>, JsValue> {
        let (weights, ear_percent, rounded) = self.mix.clone();
        let state = ExportState { weights, ear_percent, rounded, face: self.face, dewlap_percent: self.dewlap_percent, coat: self.coat.clone() };
        if state.morph().as_ref() != Some(&self.morph) { return Err("the export would not match the rabbit on screen".into()); }
        Ok(state.numbers())
    }
    pub fn draw(
        &mut self,
        w: u32,
        h: u32,
        yaw: f32,
        pitch: f32,
        distance: f32,
        time: f32,
        elapsed: f32,
        mode: u32,
        sniff: f32,
        lip: f32,
        whisker: f32,
        lead: f32,
        face: f32,
        attention: f32,
        closure: f32,
        membrane: f32,
        folded: bool,
        camera_anchor: u8,
        pan_x: f32,
        pan_y: f32,
        pan_z: f32,
        rgb_diffuse: bool,
        omit_grazing: bool,
        fiber_specular: bool,
        omit_eye_panel: bool,
        panel_angle: f32,
        key_angle: f32,
        action: BodyAction,
        action_time: f32,
    ) -> Result<bool, JsValue> {
        // Each pile layer redraws the whole skin. Short coats look the same without them; long ones need two for their bulk.
        let (mode, piles): (u32, &[u32]) = match mode {
            TURNING => (18, if self.morph.long_hair() { &[36, 39] } else { &[] }),
            _ => (mode, &[35, 36, 37, 38, 39, 40]),
        };
        let legacy_coat = mode == 0 && self.morph.trunk_wool > 0.;
        if legacy_coat != self.geometry.legacy_coat {
            if let Some(patches) = &mut self.geometry.patches {
                for patch in patches {
                    for &(index, mask) in &patch.changes {
                        patch.words[index as usize] ^= mask;
                    }
                    self.queue.write_buffer(&self.geometry.vertices, patch.offset, bytemuck::cast_slice(&patch.words));
                }
                self.geometry.legacy_coat = legacy_coat;
            } else {
                self.geometry = build_geometry(&self.device, &self.morph, legacy_coat);
            }
        }
        self.queue.write_buffer(&self.camera, 64 * 38 + 128, bytemuck::cast_slice(&[rgb_diffuse as u32, omit_grazing as u32, fiber_specular as u32, omit_eye_panel as u32]));
        self.queue.write_buffer(&self.camera, 64 * 38 + 144, bytemuck::cast_slice(&[panel_angle, key_angle]));
        let resized = self.depth.is_none() || w != self.config.width || h != self.config.height;
        if resized || !matches!(mode, 18..=30) {
            if let Some((texture, _, _)) = self.accumulation.take() {
                texture.destroy();
            }
        }
        if self.geometry.cards.as_ref().is_some_and(|cards| cards.2 != mode) {
            if let Some((buffer, _, _)) = self.geometry.cards.take() {
                buffer.destroy();
            }
        }
        if resized {
            self.config.width = w;
            self.config.height = h;
            self.surface.configure(&self.device, &self.config);

            self.depth = Some(
                self.device
                    .create_texture(&wgpu::TextureDescriptor {
                        label: None,
                        size: wgpu::Extent3d {
                            width: w,
                            height: h,
                            depth_or_array_layers: 1,
                        },
                        mip_level_count: 1,
                        sample_count: 1,
                        dimension: wgpu::TextureDimension::D2,
                        format: wgpu::TextureFormat::Depth24Plus,
                        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                        view_formats: &[],
                    })
                    .create_view(&Default::default()),
            )
        }
        let quiet = if matches!(action, BodyAction::Doze) {
            doze::quiet(action_time)
        } else if matches!(action, BodyAction::Chin) {
            chin::quiet(action_time)
        } else { 0. };
        let mut pose = self.geometry.rig.pose_with_fold(
            time, lead, face, attention.max(quiet), if folded { 1. - quiet } else { 0. },
        );
        let rig = &self.geometry.rig;
        // Reuse the same idle input for both samples. A scrub or camera change
        // cannot leave behind velocity from a different gesture or individual.
        let mut previous = pose;
        let (rise, squint, prop) = self.geometry.gestures.apply(rig, &self.morph, &mut pose, action, action_time);
        if self.morph.long_hair() {
            let mut drift = [[0f32; 4]; 2];
            if action_time > 0. && !matches!(action, BodyAction::Rest) {
                self.geometry.gestures.apply(rig, &self.morph, &mut previous, action, (action_time - 0.075).max(0.));
                for (i, offset) in drift.iter_mut().enumerate() {
                    let at = rig.bones[i].tip + glam::Vec3::Y * self.morph.body_depth;
                    let delta = previous[i].transform_point3(at) - pose[i].transform_point3(at);
                    *offset = (0.8 * delta).clamp_length_max(0.14).extend(0.).to_array();
                }
            }
            self.queue.write_buffer(&self.camera, DRIFT, bytemuck::cast_slice(&drift));
        }
        if let Some(prop) = prop {
            self.queue.write_buffer(&self.camera, 64 * 38 + 512, bytemuck::bytes_of(&prop));
        }
        // The same pair drives the blade surface, its fur and diagnostic cartilage.
        let blades = pinna_motion::offsets(rig, &pose, action, action_time);
        self.queue.write_buffer(&self.camera, 64 * 38 + 672, bytemuck::cast_slice(&blades.map(|m| m.to_cols_array())));
        // Use the action envelope, so a manual blink never stops sniffing.
        // Keep this independent of the pose and its fitted floor contacts.
        let muzzle = if matches!(action, BodyAction::Stretch) { squint } else { quiet };
        let sniff_gain = 1. - 0.76 * muzzle;
        let closure = closure.max(squint);
        let (shift, settling) = self.geometry.dewlap.step(
            &self.geometry.rig, &pose, self.morph.dewlap, elapsed,
        );
        let support = if matches!(action, BodyAction::Rear) { utatchi::throat_support(action_time) } else { 0. };
        // A positive rearward ankle distance (w) selects stretch instead of throat support.
        let bend_hocks = matches!(action, BodyAction::Stretch | BodyAction::Kick);
        let throat = if bend_hocks {
            let ankle = rig.bones[8].base;
            [foot_release(&self.morph), ankle.z.abs(), self.morph.limbs.long_leg, -ankle.x]
        } else {
            [rig.bones[1].tip.x, rig.bones[3].base.y, support, 0.]
        };
        if bend_hocks {
            let hocks = [8, 14].map(|i| rig.hock_skin(&pose, i, self.morph.limbs.long_leg).to_cols_array());
            self.queue.write_buffer(&self.camera, 64 * 38 + 384, bytemuck::cast_slice(&hocks));
        }
        let back = match action {
            BodyAction::Stretch => {
                let waist = rig.bones[1].base;
                [waist.x, waist.y, rig.bones[6].base.y, -skeleton::Skeleton::stretch_open(action_time)]
            }
            BodyAction::Wash => dorsal_arc(rig, &pose, rise),
            _ => [0.; 4],
        };
        self.queue.write_buffer(&self.camera, 64 * 38 + 336, bytemuck::cast_slice(&[shift.extend(0.).to_array(), throat, back]));
        let aspect = w as f32 / h as f32;
        // The body, rump and face presets frame the individual in rig units.
        // Keep the study camera in common physical units for size comparisons.
        let scale = match camera_anchor {
            5 => 4.75 / self.geometry.whole.distance(aspect),
            2..=4 => 1.,
            _ => self.scale,
        };
        let closeup = ((3.6 - distance) / 1.9).clamp(0., 1.);
        // Match the settled skull anchor while the muzzle changes head span.
        let head_shift = self.geometry.rig.bones[3].base + self.preview_shift - vec3(0.71, 1.16, 0.);
        let center = match camera_anchor {
            1 => vec3(0.04, 0.11, 0.), // soles
            2 => {
                // A zero-length tail still has an attachment on the rump.
                let tail = &self.geometry.rig.bones[18];
                pose[18].transform_point3(tail.base.lerp(tail.tip, 0.5))
            }
            3 | 6 => vec3(0.06, 1.05 / scale, 0.), // keep orbit on the body even when zooming
            4 => vec3(0.91, 1.21, 0.) + head_shift,
            5 => self.geometry.whole.center,
            _ => vec3(0.06, 1.05 / scale, 0.).lerp(vec3(0.91, 1.26, 0.) + head_shift, closeup),
        };
        let skull = self.geometry.rig.bones[3].base;
        let travel = pose[3].transform_point3(skull) - skull;
        let follow = match camera_anchor {
            1 | 2 => 0.,
            4 => 1.,
            3 | 5 | 6 => 0.34,
            _ => 0.34 + 0.66 * closeup,
        };
        // Allow room for the toes as the hocks turn back. Keep detail
        // views and the fixed floor camera at their selected distances.
        let margin = if matches!(action, BodyAction::Kick) && matches!(camera_anchor, 0 | 3 | 5 | 6) {
            0.12 * kick::flight(action_time)
        } else if matches!(action, BodyAction::Stretch) && matches!(camera_anchor, 0 | 3 | 5 | 6) {
            0.08 * (1. - pose[8].x_axis.x)
        } else {
            0.24 * rise
        };
        // A tighter seated portrait leaves less room for raised ears or
        // fully extended toes. Ease out with the existing gesture envelope.
        let room = if camera_anchor == 5 { scale.max(1.).powi(2) } else { 1. };
        let framing = if camera_anchor == 5 { gesture_frame(action, action_time, aspect) } else { None };
        let zoom = framing.map_or(margin * room, |(z, _)| z * room.sqrt());
        let distance = distance * (1. + zoom * (1. - closeup));
        let tracking = if matches!(action, BodyAction::Rear | BodyAction::Wash | BodyAction::Stretch | BodyAction::Doze | BodyAction::Kick) { follow } else { 0. };
        // In square views the extended hind feet need more room behind
        // the hips than the head following alone leaves them.
        let rear_space = if let Some((_, offset)) = framing {
            offset * (1. - closeup)
        } else if matches!(action, BodyAction::Kick) && matches!(camera_anchor, 0 | 3 | 6) {
            0.50 * ((1.4 - aspect) / 0.4).clamp(0., 1.) * kick::flight(action_time) * (1. - closeup)
        } else {
            0.
        };
        let center = center + travel * tracking + vec3(pan_x, pan_y, pan_z) / scale - Vec3::X * rear_space;
        let eye = center
            + distance / (scale * aspect.min(1.))
                * vec3(
                    yaw.sin() * pitch.cos(),
                    pitch.sin(),
                    yaw.cos() * pitch.cos(),
                );
        let m =
            Mat4::perspective_rh(0.64, aspect, 0.03, 60.) * Mat4::look_at_rh(eye, center, Vec3::Y);
        self.view_projection = m;
        self.pose = pose;
        self.queue
            .write_buffer(&self.camera, 0, bytemuck::cast_slice(&m.to_cols_array()));
        if self.background.is_none() {
            let whole = self.geometry.whole;
            self.stage.place(&self.queue, m, &self.geometry.rig, &pose, whole.center, 0.35 + whole.length.max(whole.height) * 1.05);
        }
        let matrices = pose.map(|m| m.to_cols_array());
        self.queue
            .write_buffer(&self.camera, 64, bytemuck::cast_slice(&matrices));
        let mut dt = (time - self.last_time).clamp(0., 0.1);
        // Damped inertial response to the acceleration of the head turn.
        while dt > 0. {
            let h = dt.min(1. / 120.);
            self.speed += (0.32 * (1.4 * time).sin() - 20. * self.lag - 5. * self.speed) * h;
            self.lag += self.speed * h;
            dt -= h;
        }
        self.last_time = time;
        self.queue.write_buffer(
            &self.camera,
            64 * 38,
            bytemuck::cast_slice(&[
                self.lag,
                eye.x,
                eye.y,
                eye.z,
                sniff * sniff_gain,
                lip * sniff_gain,
                whisker * sniff_gain,
                self.iris_gold,
                closure,
                membrane,
                if folded { 0. } else { 1. },
                self.iris_value,
            ]),
        );
        let frame = self
            .surface
            .get_current_texture()
            .map_err(|e| e.to_string())?;
        let target = frame.texture.create_view(&Default::default());
        let mut encoder = self.device.create_command_encoder(&Default::default());
        if matches!(mode, 7..=30) && self.geometry.cards.as_ref().map(|c| c.2) != Some(mode) {
            let stride = std::mem::size_of::<model::Vertex>() as u64;
            let roots = if mode == 20 {
                std::borrow::Cow::Owned(self.geometry.area_roots.repeat(2))
            } else if mode >= 8 {
                std::borrow::Cow::Borrowed(self.geometry.area_roots.as_slice())
            } else {
                std::borrow::Cow::Owned((0..self.geometry.skin_end / 36).map(|i| i*36).collect())
            };
            let root_count = roots.len() as u32;
            let fleece = matches!(mode, 18 | 20) && self.morph.long_hair();
            let count = root_count * if fleece || matches!(mode, 21..=29) { 12 } else { 6 };
            let root_buffer = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("fur card source offsets"), contents: bytemuck::cast_slice(&roots),
                usage: wgpu::BufferUsages::STORAGE,
            });
            let cards = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("fur card vertices"),
                size: u64::from(count)*stride,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::STORAGE,
                mapped_at_creation: false,
            });
            let shader = self.device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("generate fur cards"),
                source: wgpu::ShaderSource::Wgsl(include_str!("fur_cards.wgsl").into()),
            });
            let pipeline = self.device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some("generate fur cards"), layout: None, module: &shader,
                entry_point: Some(match mode { _ if fleece => "generate_fleece", 9 | 11 | 12 | 13 | 14 | 16 | 18 | 20 | 30 => "generate_scattered", 15 | 17 | 19 => "generate_reverse", 22..=29 => "generate_varied_length", 21 => "generate_curved", 10 => "generate_centered", _ => "generate" }), compilation_options: Default::default(), cache: None,
            });
            let group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None, layout: &pipeline.get_bind_group_layout(0), entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: &self.geometry.vertices, offset: 0,
                        size: wgpu::BufferSize::new(stride * u64::from(self.geometry.skin_end)),
                    })},
                    wgpu::BindGroupEntry {binding: 1, resource: cards.as_entire_binding()},
                    wgpu::BindGroupEntry {binding: 2, resource: root_buffer.as_entire_binding()},
                ],
            });
            let mut compute = encoder.begin_compute_pass(&Default::default());
            compute.set_pipeline(&pipeline);
            compute.set_bind_group(0, &group, &[]);
            compute.dispatch_workgroups(root_count.div_ceil(64), 1, 1);
            drop(compute);
            self.geometry.cards = Some((cards,count,mode));
        }
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &target,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(self.background.unwrap_or(wgpu::Color::BLACK)),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: self.depth.as_ref().unwrap(),
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.),
                        store: if matches!(mode,18..=30) { wgpu::StoreOp::Store } else { wgpu::StoreOp::Discard },
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            if self.background.is_none() { self.stage.draw(&mut pass); }
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bindings, &[]);
            pass.set_vertex_buffer(0, self.geometry.vertices.slice(..));
            if matches!(action, BodyAction::Chin | BodyAction::Mount) {
                pass.draw(0..chin::BOWL_VERTICES, 42..43);
            }
            match mode {
                7..=17 => {
                    pass.draw(0..self.geometry.body_end, 0..1);
                    if let Some((cards, count, _)) = &self.geometry.cards {
                        if mode >= 16 {
                            pass.set_pipeline(&self.transparent_pipeline);
                            pass.set_bind_group(0, &self.transparent_bindings, &[]);
                        }
                        pass.set_vertex_buffer(0, cards.slice(..));
                        let instance = match mode { 14..=17 => 25, 13 => 24, 12 => 23, 11 => 22, _ => 21 };
                        pass.draw(0..*count, instance..instance+1);
                    }
                }
                5 | 6 => {
                    pass.draw(0..self.geometry.body_end, 0..1);
                    let instance = if mode == 6 { 21 } else { 17 };
                    pass.draw(self.geometry.body_end..self.geometry.fur_end, instance..instance + 1);
                }
                18..=30 => {
                    pass.draw(0..self.geometry.body_end, 34..35);
                    if self.morph.winter_coat > 0. || self.morph.face_plush_mm > 0. || self.morph.long_hair() {
                        for &i in piles { pass.draw(0..self.geometry.skin_end, i..i + 1); }
                    }
                }
                3 => pass.draw(0..self.geometry.body_end, 0..1),
                4 => {
                    pass.draw(0..self.geometry.body_end, 0..1);
                    pass.draw(0..self.geometry.skin_end, 1..17);
                    pass.draw(self.geometry.fur_end..self.geometry.lid_coat_end, 1..17);
                }
                2 => pass.draw(self.geometry.lid_coat_end..self.geometry.count, 20..21),
                1 => {
                    pass.draw(0..self.geometry.skin_end, 18..19);
                    pass.draw(self.geometry.skin_end..self.geometry.body_end, 19..20);
                }
                _ => {
                    pass.draw(0..self.geometry.body_end, 0..1);
                    pass.draw(0..self.geometry.skin_end, 1..17);
                    pass.draw(self.geometry.body_end..self.geometry.fur_end, 17..18);
                    pass.draw(self.geometry.fur_end..self.geometry.lid_coat_end, 1..17);
                }
            }
        }
        if matches!(mode,18..=30) {
            let (_, view, bindings) = self.accumulation.get_or_insert_with(|| {
                let texture = self.device.create_texture(&wgpu::TextureDescriptor {
                    label: Some("fur optical depth"), size: wgpu::Extent3d {width: self.config.width, height: self.config.height, depth_or_array_layers: 1},
                    mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2,
                    format: wgpu::TextureFormat::Rgba16Float, usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING, view_formats: &[],
                });
                let view = texture.create_view(&Default::default());
                let bindings = self.device.create_bind_group(&wgpu::BindGroupDescriptor {label: None, layout: &self.resolve_pipeline.get_bind_group_layout(0),
                    entries: &[wgpu::BindGroupEntry {binding: 0, resource: wgpu::BindingResource::TextureView(&view)}]});
                (texture,view,bindings)
            });
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("accumulate fur"), color_attachments: &[Some(wgpu::RenderPassColorAttachment {view, resolve_target: None, depth_slice: None,
                    ops: wgpu::Operations {load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),store: wgpu::StoreOp::Store}})],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {view: self.depth.as_ref().unwrap(), depth_ops: None, stencil_ops: None}),
                timestamp_writes: None, occlusion_query_set: None,
            });
            pass.set_pipeline(&self.accumulation_pipeline);
            pass.set_bind_group(0,&self.accumulation_bindings,&[]);
            // Only the outer half of long fleece needs partial coverage.
            // The opaque pass retains the short facial and ear tufts.
            if self.morph.long_hair() {
                pass.set_vertex_buffer(0, self.geometry.vertices.slice(..));
                for &i in piles { if i >= 38 { pass.draw(0..self.geometry.skin_end, i..i + 1); } }
            }
            if let Some((cards,count,_)) = &self.geometry.cards {
                pass.set_vertex_buffer(0,cards.slice(..));
                let instance = match mode { 23..=29 => mode + 3, 30 => 33, _ => 25 };
                pass.draw(0..*count,instance..instance+1);
            }
            drop(pass);
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("resolve fur"),color_attachments: &[Some(wgpu::RenderPassColorAttachment {view: &target,resolve_target: None,depth_slice: None,
                    ops: wgpu::Operations {load: wgpu::LoadOp::Load,store: wgpu::StoreOp::Store}})],
                depth_stencil_attachment: None,timestamp_writes: None,occlusion_query_set: None,
            });
            pass.set_pipeline(&self.resolve_pipeline);
            pass.set_bind_group(0,&*bindings,&[]);
            pass.draw(0..3,0..1);
        }
        self.queue.submit(Some(encoder.finish()));
        frame.present();
        if self.first_frame.is_none() {
            let done = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
            self.first_frame = Some(done.clone());
            self.queue.on_submitted_work_done(move || done.store(true, std::sync::atomic::Ordering::Release));
        }
        Ok(settling)
    }
}

#[cfg(test)]
mod contact_tests;

#[cfg(test)]
mod neck_coat_tests {
    #[test]
    fn instep_diagonal_respects_the_fold() {
        let a = Vec3::ZERO;
        let b = Vec3::X;
        let c = 2. * Vec3::X + Vec3::Y;
        let d = Vec3::X + Vec3::Y;
        assert!(prefer_cross_edge([a,b,c,d]));
        assert!(!prefer_cross_edge([b,c,d,a]));
        assert!(!prefer_cross_edge([a,a,c,d]));
        assert!(!prefer_cross_edge([a,b,c,d + Vec3::Z]));
        assert!(!prefer_cross_edge([a,b,c,0.5 * b + 0.1 * Vec3::Y]));
    }




    #[test]
    fn dorsal_arc_follows_both_washes_and_releases() {
        for sample in species::all() {
            let m = &sample.shape;
            let rest = skeleton::Skeleton::new(m);
            for crouch in [0., m.crouch, 1.] {
                let rig = rest.settled(&rest.crouch(m, crouch));
                let mut last = 0_f32;
                let mut pulls = Vec::new();
                for frame in 0..=336 {
                    let mut pose = rig.pose(0., 0., 0., 0., false);
                    let (lift, _) = rig.wash(&mut pose, frame as f32 / 60., m.ear_disc);
                    let arc = dorsal_arc(&rig, &pose, lift);
                    let height = arc[3];
                    assert!(arc.iter().all(|v| v.is_finite()));
                    assert!((height - last).abs() < 0.02, "{} {frame}", sample.key);
                    last = height;
                    if frame == 0 || frame == 336 {
                        assert_eq!(arc, [0.; 4]);
                    }
                    if matches!(frame, 124 | 162 | 215) {
                        pulls.push(height);
                    }
                    if height > 0. {
                        // The pelvic share is constant at the rising peak
                        // of the quartic derivative, then decreases over
                        // u = 0.325..0.575, where its own slope is at most 4.2.
                        let slope = height * arc[0].hypot(arc[1]) * 1.7 * 16. / (3. * 3_f32.sqrt());
                        assert!(slope < 0.6, "{} {frame} {slope}", sample.key);
                    }
                }
                assert!(pulls[0] > pulls[1] && pulls[2] > pulls[1],
                    "{} {crouch} {pulls:?}", sample.key);
            }
        }
    }


    use super::*;

    #[test]
    fn head_and_neck_stay_welded_when_rearing() {
        let m = species::shape("japanese").unwrap();
        let rig = skeleton::Skeleton::new(&m);
        let settle = rig.crouch(&m, m.crouch);
        let r = rig.settled(&settle);
        let (mut mesh, _, end, carried) = model::generate_posed(&m, &rig, Some(&settle), false);
        for (v, &by) in mesh[..end].iter_mut().zip(&carried) {
            let point = settle[by as usize].transform_point3(Vec3::from_array(v.p));
            v.p = point.to_array();
            if by == 3 && v.bind[1] == 0. {
                v.bind = r.bind(point);
            }
        }
        bind_body(&mut mesh[..end], &carried[..end], &r, CoatFrame::Surface);
        let mut pose = r.pose(0., 0., 0., 0., false);
        r.rear(&mut pose, 1.6);
        let neck: Vec<_> = mesh[..end].iter().filter(|v| {
            v.p[1] > 0.6 && (0.15..0.72).contains(&v.p[0])
        }).collect();
        let points: Vec<_> = neck.iter().map(|v| Vec3::from_array(v.p)).collect();
        let (first, indices) = simplify::weld(&points, 1e-5, |_| 0);
        assert!(first.len() < neck.len());
        for (v, i) in neck.iter().zip(indices) {
            let gap = skinned(v, &pose).distance(skinned(neck[first[i as usize]], &pose));
            assert!(gap < 0.0001, "neck gap {gap} at {:?}", v.p);
        }
    }

    // Share the generated skin across the prone and upright checks.
    // Intersect the actual triangles with the sagittal plane. A welded
    // surface can still double back through itself between jaw and breast.
    #[test]
    fn reared_throat_section_stays_open_and_stretched_belly_reaches_floor() {
        let mixed = [
            ("compact-wide", species::mix(&species::row(&[0,0,0,0,0,1,0,0,3])).unwrap()),
            ("compact", species::mix(&species::row(&[0,0,1,0,0,0,0,1,0])).unwrap()),
            ("compact-wool", species::mix(&species::row(&[0,0,0,1,0,0,0,0,1])).unwrap()),
        ];
        let samples = species::all();
        for (key, m) in samples.iter().map(|s| (&s.key[..], &s.shape))
            .chain(mixed.iter().map(|(key, m)| (*key, m))) {
            let rig = skeleton::Skeleton::new(m);
            let to = rig.crouch(m, m.crouch);
            let r = rig.settled(&to);
            let (mut mesh, count, end, carried) = model::generate_posed(m, &rig, Some(&to), false);
            let settled = Settled {
                to: &to,
                carried: &carried,
                pinna_start: end,
                rig: &r,
            };
            groom_geometry(&mut mesh, count, &rig, m, false, end, Some(&settled));
            let skin = &mesh[..count];
            let mut r = r;
            r.fit_stretch_sole(skin);
            let drop = stretch_drop(&r, skin);
            let tuck = stretch_tuck(&r, skin, drop);
            let toes: Vec<_> = skin.iter()
                .filter(|v| matches!(v.bind[0] as usize, 19..=22 | 28..=31))
                .collect();
            assert!(!toes.is_empty());
            for frame in 0..=384 {
                let mut pose = r.pose(0., 0., 0., 0., false);
                r.stretch(&mut pose, frame as f32 / 60., drop, m.limbs.long_leg, tuck);
                let low = toes.iter().map(|v| skinned(v, &pose).y).fold(f32::INFINITY, f32::min);
                assert!(low >= 0., "{key} digit floor {low} at frame {frame}");
            }
            let mut sleeping = r.pose(0.,0.,0.,0.,false);
            r.stretch(&mut sleeping, 3., drop, m.limbs.long_leg, tuck);
            // A vertical ray ahead of a wide folded ankle must leave
            // the paw before entering the thigh, on both sides.
            if foot_release(m) > 0.99 {
                for foot in [8, 14] {
                    let ankle = r.bones[foot].base;
                    let ray = ankle + Vec3::X * (0.60 * m.hindfoot);
                    let mut hits = Vec::new();
                    for tri in mesh[..end].chunks_exact(3) {
                        let [a, b, c] = [0, 1, 2].map(|k| Vec3::from_array(tri[k].p) - ray);
                        let cross = |u: Vec3, v: Vec3| u.x * v.z - u.z * v.x;
                        let d = cross(b - a, c - a);
                        if d.abs() < 1e-10 { continue; }
                        let u = cross(b, c) / d;
                        let v = cross(c, a) / d;
                        if u >= 0. && v >= 0. && u + v <= 1. {
                            hits.push(ankle.y + u*a.y + v*b.y + (1.-u-v)*c.y);
                        }
                    }
                    hits.sort_by(f32::total_cmp);
                    hits.dedup_by(|a,b| (*a-*b).abs() < 1e-5);
                    assert!(hits.len() >= 4 && hits[1] < 0.168 && hits[2] > 0.168,
                            "{key} foot {foot}: {hits:?}");
                }
            }
            // Compare the same triangles on both sides before and after
            // tucking. A continuous warp can still flip a thin mesh face.
            let mut sides = [0; 2];
            for tri in skin.chunks_exact(3) {
                if !tri.iter().any(|v| v.chart_n[0] < 0.) { continue; }
                let mut open = [Vec3::ZERO; 3];
                let mut rest = open;
                for (i, v) in tri.iter().enumerate() {
                    rest[i] = Vec3::from_array(v.p);
                    open[i] = rest[i] - Vec3::X * v.chart_n[0];
                    assert!(live_skin_point(v, &sleeping).distance(open[i]) < 1e-6, "{key} instep");
                    assert!(Vec3::from_array(v.n).is_finite() && Vec3::from_array(v.groom).is_finite());
                }
                let face = |[a, b, c]: [Vec3; 3]| (b-a).cross(c-a);
                assert!(face(rest).dot(face(open)) >= 0., "{key} reversed instep");
                sides[(rest[0].z > 0.) as usize] += 1;
            }
            assert!(sides.iter().all(|&count| count > 0), "{key} missing instep");
            let chin = skin.iter().filter(|v| v.bind[0] == 3. && v.p[0] > r.bones[3].base.x)
                .map(|v| skinned(v, &sleeping).y).reduce(f32::min).unwrap();
            assert!((0.0..0.18).contains(&chin), "{key} chin {chin} tuck {tuck}");
            let gap = belly_clearance(&r, skin, drop);
            assert!((0.005..0.025).contains(&gap), "{key} belly height {gap}");
            // Check the contact skin beyond each knuckle, including any
            // residual pull from the forearm after weight diffusion.
            for (paw, first, last) in [(11, 45, 334), (17, 24, 355)] {
                let knuckle = r.bones[paw].tip;
                let pads: Vec<_> = skin.iter().filter(|v| {
                    v.p[1] < 0.04 && v.p[0] > knuckle.x
                        && (v.p[2] - knuckle.z).abs() < 0.08
                }).map(|v| (v, skinned(v, &sleeping))).collect();
                assert!(!pads.is_empty(), "{key} missing forepaw {paw}");
                let mut slip = 0_f32;
                for frame in first..=last {
                    let mut pose = r.pose(0., 0., 0., 0., false);
                    r.stretch(&mut pose, frame as f32 / 60., drop, m.limbs.long_leg, tuck);
                    for &(v, at_rest) in &pads {
                        slip = slip.max(skinned(v, &pose).distance(at_rest));
                    }
                }
                assert!(slip < 0.01, "{key} paw {paw} pad drift {slip}");
            }
            // Test both heels during the outward sweep and the return.
            // Joint positions alone miss skin folding through the floor.
            for foot in [8, 14] {
                let heel: Vec<_> = skin.iter().filter_map(|v| {
                    let [a, b, t] = v.bind;
                    let [c, d, u, w] = v.extra_skin;
                    let mut shin = 0.;
                    let mut paw = 0.;
                    let mut thigh = 0.;
                    for (id, weight) in [(a, 1.-t-u-w), (b, t), (c, u), (d, w)] {
                        if id == foot as f32 { paw += weight; }
                        if id == (foot - 1) as f32 { shin += weight; }
                        if id == (foot - 2) as f32 { thigh += weight; }
                    }
                    (paw > 0. && shin + thigh > 0. || shin > 0. && thigh > 0.).then_some((v, shin, paw, thigh))
                }).collect();
                assert!(!heel.is_empty());
                for frame in (7..=28).chain([45]).chain(68..=89) {
                    let mut pose = r.pose(0., 0., 0., 0., false);
                    r.stretch(&mut pose, frame as f32 / 15., drop, m.limbs.long_leg, tuck);
                    let correction = r.hock_skin(&pose, foot, m.limbs.long_leg);
                    // Include the same transient weight transfer as the vertex shader.
                    let t = (-pose[foot].x_axis.y / 0.65).clamp(0., 1.);
                    let turn = foot_release(m) * t * t * (3. - 2. * t);
                    let smooth = |x: f32| {
                        let x = x.clamp(0., 1.);
                        x*x*(3. - 2.*x)
                    };
                    let ankle = r.bones[foot].base;
                    let pivot = pose[foot].transform_point3(ankle);
                    let broad = smooth(2. * foot_release(m) - 1.);
                    let axis = pose[foot].x_axis;
                    let fan = smooth(ankle.z.signum() * axis.z / 0.3)
                        * (1. - smooth((-axis.x - 0.4) / 0.5));
                    let minimum = heel.iter().map(|&(v, shin, paw, thigh)| {
                        let p = live_skin_point(v, &pose).extend(1.);
                        let u = Vec3::new(
                            (v.p[0] - v.chart_n[0].min(0.) - ankle.x - 0.14) / 0.075,
                            (v.p[1] - 0.17) / 0.062,
                            (v.p[2].abs() - ankle.z.abs() - 0.06) / 0.06,
                        );
                        let share = broad * fan * smooth(1. - u.length_squared());
                        let lower = smooth((0.20 - p.y) / 0.06);
                        let total = paw + shin + thigh;
                        let da = (lower * total - paw) * share;
                        let db = (0.75 * (1. - lower) * total - shin) * share;
                        // Use a convex combination even at full transfer, where
                        // subtracting the two deltas loses the last bits of thigh.
                        let thigh = (1. - share) * thigh + share * 0.25 * (1. - lower) * total;
                        let (paw, shin) = (paw + da, shin + db);
                        assert!(paw.min(shin).min(thigh) >= -1e-6);
                        let lateral = (p.z.abs() - r.bones[foot].base.z.abs()) / model::INSTEP_WIDTH;
                        let inner = (-lateral).clamp(0., 1.);
                        let medial = inner * inner;
                        let edge = (3. * lateral - 1.).clamp(0., 1.);
                        let rim = edge * edge * (3. - 2. * edge);
                        let shin_share = (shin - thigh).max(0.) * (1. - rim);
                        let support = 0.5 * (-pose[foot].x_axis.x).max(0.) * (1. - medial) * (1. - shin_share);
                        let fold = model::INSTEP_RADIUS * turn * 4. * paw * shin
                            * (support - 4. * thigh * medial);
                        let moved = thigh * turn * (1. - medial) * (paw + shin) * paw / (paw + 0.01);
                        assert!((0. ..=thigh + 1e-6).contains(&moved));
                        let slide = (pose[foot] - pose[foot - 2]) * p;
                        let mix = 4. * shin * (paw + moved);
                        let region = 1. - smooth((p.x - r.bones[foot].base.x - 0.14) / 0.16);
                        let compact = 1. - smooth((m.limbs.long_leg - 0.25) / 0.15);
                        let slip = smooth(t) * region * compact * smooth(foot_release(m) / 0.25) * (thigh - moved);
                        assert!(moved + slip * (paw + shin) <= thigh + 1e-6);
                        // Compact heel slip is horizontal, so it preserves this height.
                        let offset = skin_at(v, &pose, p.truncate()) - pivot
                            + (slide * (moved + da) + (pose[foot - 1] - pose[foot - 2]) * p * db
                                + (correction * p) * mix).truncate() + Vec3::Y * fold;
                        let crest = smooth((offset.y - 0.018) / 0.06)
                            * (1. - smooth((offset.x.abs() - 0.04) / 0.10));
                        pivot.y + offset.y - 0.016 * smooth(t) * broad * crest * (paw + moved + shin)
                    }).fold(f32::INFINITY, f32::min);
                    assert!(minimum.is_finite() && minimum >= 0.,
                        "{key} foot {foot} frame {frame} heel height {minimum}");
                }
            }
            let shoulder = r.bones[1].tip;
            let skull = r.bones[3].base;
            let faces: Vec<_> = mesh[..end]
                .chunks_exact(3)
                .filter(|tri| {
                    tri.iter().any(|v| v.p[2] > 0.)
                        && tri.iter().any(|v| v.p[2] <= 0.)
                        && tri
                            .iter()
                            .any(|v| v.p[0] >= shoulder.x - 0.28 && v.p[1] <= skull.y - 0.06)
                })
                .collect();

            for frame in 0..=216 {
                let mut pose = r.pose(0., 0., 0., 0., false);
                let t = frame as f32 / 60.;
                r.rear(&mut pose, t);
                let support = utatchi::throat_support(t);
                // Mirror the shader on the midline. There is no lateral falloff
                // here, and the presets have no independent dewlap displacement.
                let point = |v: &model::Vertex| {
                    let p = Vec3::from_array(v.p);
                    let smooth = |x: f32| {
                        let x = x.clamp(0., 1.);
                        x * x * (3. - 2. * x)
                    };
                    let h = p.y - skull.y;
                    let share = support
                        * smooth((p.x - shoulder.x + 0.27) / 0.20)
                        * smooth((h + 0.72) / 0.37)
                        * smooth((-0.15 - h) / 0.075);
                    let [a, b, t] = v.bind;
                    let [c, d, u, w] = v.extra_skin;
                    let mut q = skinned(v, &pose);
                    for (id, weight) in [(a, 1. - t - u - w), (b, t), (c, u), (d, w)] {
                        if id == 1. || id == 2. {
                            q += share
                                * weight
                                * (pose[3].transform_point3(p) - pose[id as usize].transform_point3(p));
                        }
                    }
                    q
                };
                let mut lines = Vec::new();
                for tri in &faces {
                    let mut cuts = [glam::Vec2::ZERO; 2];
                    let mut hits = 0;
                    for i in 0..3 {
                        let (a, b) = (&tri[i], &tri[(i + 1) % 3]);
                        if (a.p[2] > 0.) != (b.p[2] > 0.) {
                            cuts[hits] = point(a)
                                .lerp(point(b), a.p[2] / (a.p[2] - b.p[2]))
                                .truncate();
                            hits += 1;
                        }
                    }
                    if hits == 2 {
                        lines.push((cuts[0], cuts[1]));
                    }
                }
                assert!(!lines.is_empty());
                for (i, &(a, b)) in lines.iter().enumerate() {
                    for &(c, d) in &lines[..i] {
                        if a.y.max(b.y) < c.y.min(d.y) || c.y.max(d.y) < a.y.min(b.y) {
                            continue;
                        }
                        let across = |a: glam::Vec2, b: glam::Vec2, c, d| {
                            let n = (b - a).normalize_or_zero().perp();
                            n.dot(c - a) > 1e-5 && n.dot(d - a) < -1e-5
                                || n.dot(d - a) > 1e-5 && n.dot(c - a) < -1e-5
                        };
                        assert!(
                            !(across(a, b, c, d) && across(c, d, a, b)),
                            "{key} frame {frame} {a} {b} {c} {d}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn dewlap_grows_under_the_chin_without_following_the_paws() {
        let mut m = species::shape("lop").unwrap();
        let rig = skeleton::Skeleton::new(&m);
        let settle = rig.crouch(&m, m.crouch);
        let posed = rig.settled(&settle);
        let fold = posed.pose_with_fold(0., 0., 0.6, 1., 1.);
        let mut previous = None;
        for amount in [0., 0.5, 1.] {
            m.dewlap = amount;
            let (mut mesh, _, end, carried) = model::generate_posed(&m, &rig, Some(&settle), false);
            for (v, &b) in mesh[..end].iter_mut().zip(&carried) {
                v.p = settle[b as usize].transform_point3(Vec3::from_array(v.p)).to_array();
            }
            bind_body(&mut mesh[..end], &carried[..end], &posed, CoatFrame::Surface);
            if amount == 1. {
                // Check the exposed midline against the bottom of the
                // jaw in the actual mesh, including the upright correction.
                let mut up = posed.pose(0., 0., 0., 0., false);
                posed.rear(&mut up, 1.6);
                let support = dewlap::Fold::new(&m, &rig).unwrap();
                let pivot = dewlap::Fold::pivot(&posed);
                let back = settle[1].inverse();
                let mut chin = f32::INFINITY;
                let mut edge = Vec3::splat(f32::NEG_INFINITY);
                for v in &mesh[..end] {
                    let p = Vec3::from_array(v.p);
                    if p.z.abs() > 0.025 { continue; }
                    let q = skinned(v, &up);
                    if v.bind[0] == 3. && p.x > 0.7 { chin = chin.min(q.y); }
                    let w = support.support(v, back);
                    if w > 0.8 {
                        let d = p - pivot;
                        edge = edge.max(q + w * (d - up[1].transform_vector3(d)));
                    }
                }
                assert!(chin.is_finite() && edge.is_finite());
                assert!(edge.y < chin && edge.x > 0.14, "edge {edge:?}, chin {chin}");
            }
            let mut front = 0_f32;
            for v in &mesh[..end] {
                let p = Vec3::from_array(v.p);
                if p.x < 0.51 || !(0.24..0.414).contains(&p.y) || p.z.abs() > 0.18 { continue; }
                front = front.max(p.x);
                let q = skinned(v, &fold);
                assert!(q.distance(p) < model::SKIN_STEP, "dewlap {amount} at {p:?}");
            }
            assert!(front > 0.51);
            if let Some(last) = previous {
                assert!(front > last + model::SKIN_STEP, "dewlap {amount} hidden in breast");
            }
            previous = Some(front);
        }
    }

    #[test]
    fn folding_paws_does_not_stretch_the_chest_across_the_legs() {
        let m = species::shape("snowshoe").unwrap();
        let rig = skeleton::Skeleton::new(&m);
        let settle = rig.crouch(&m, m.crouch);
        let posed = rig.settled(&settle);
        let (mut mesh, _, end, carried) = model::generate_posed(&m, &rig, Some(&settle), false);
        for (v, &b) in mesh[..end].iter_mut().zip(&carried) {
            v.p = settle[b as usize].transform_point3(Vec3::from_array(v.p)).to_array();
        }
        bind_body(&mut mesh[..end], &carried[..end], &posed, CoatFrame::Surface);
        for step in 0..=4 {
            let pose = posed.pose_with_fold(0., 0., 0., 1., step as f32 / 4.);
            let mut worst = 0_f32;
            let mut chest_samples = 0;
            for tri in mesh[..end].chunks_exact(3) {
                if tri[0].p[1] > 0.70 { continue; }
                let sample = |i: usize| {
                    let v = &tri[i];
                    let p = Vec3::from_array(v.p);
                    let q = skinned(v, &pose);
                    assert!(q.is_finite());
                    (p, q)
                };
                let points = [sample(0), sample(1), sample(2)];
                for i in 0..3 {
                    let (p, q) = points[i];
                    let (r, s) = points[(i + 1) % 3];
                    // Between the throat and the elbow the old upper-arm
                    // binding carried the chest almost three cells upward.
                    if (0.38..0.65).contains(&p.x) && (0.52..0.63).contains(&p.y) && p.z.abs() < 0.18 {
                        chest_samples += 1;
                        assert!(p.distance(q) < 0.5 * model::SKIN_STEP, "fold {step}/4 pulled chest at {p:?}");
                    }
                    worst = worst.max(q.distance(s) - p.distance(r));
                }
            }
            assert!(chest_samples > 0);
            assert!(worst < 3. * model::SKIN_STEP, "fold {step}/4 stretched an edge by {worst}");
        }
    }

    #[test]
    fn compact_throat_recedes_smoothly_below_the_chin() {
        for key in ["amami", "lop", "dwarf"] {
            let m = species::shape(key).unwrap();
            let rig = skeleton::Skeleton::new(&m);
            let pose = rig.crouch(&m, m.crouch);
            let (mesh, skin, _, carried) = model::generate_posed(&m, &rig, Some(&pose), false);
            // Sample the anterior skin, not the neck bone. A low throat bulge
            // used to move the silhouette forward 0.21 in just 0.12 of height.
            let front = |y: f32| mesh[..skin].iter().zip(&carried)
                .map(|(v, &b)| pose[b as usize].transform_point3(Vec3::from_array(v.p)))
                .filter(|p| p.z.abs() < 0.018 && (p.y - y).abs() < 0.012)
                .map(|p| p.x).reduce(f32::max).unwrap();
            assert!(front(0.36) - front(0.24) < 0.14);
            assert!(front(0.54) - front(0.36) > 0.20);
        }
    }

    #[test]
    fn sitting_tail_does_not_colour_the_back() {
        let morph = species::shape("arctic").unwrap();
        let rig = skeleton::Skeleton::new(&morph);
        let pose = rig.crouch(&morph, morph.crouch);
        let (mesh, _, _, carried) = model::generate_posed(&morph, &rig, Some(&pose), false);
        let settled = rig.settled(&pose);
        let mut tip = false;
        // Across the pelvis above the tail, paired hip masses must not
        // project past the centre and leave a deep groove along the back.
        let mut mid = f32::INFINITY;
        let mut flank = f32::INFINITY;
        for (v, by) in mesh.iter().zip(carried) {
            if by == 18 {
                assert_eq!(&v.bind[..2], &[0., 18.]);
                assert!((0. ..=1.).contains(&v.bind[2]));
                tip |= v.bind[2] > 0.9;
            } else if by == 0 {
                let p = pose[0].transform_point3(Vec3::from_array(v.p));
                assert!(!settled.bind(p)[..2].contains(&18.));
                if (p.y - 0.62).abs() < 0.02 {
                    if p.z.abs() < 0.02 { mid = mid.min(p.x); }
                    if (p.z.abs() - 0.10).abs() < 0.02 { flank = flank.min(p.x); }
                }
            }
        }
        assert!(mid.is_finite() && flank.is_finite() && mid <= flank + 0.01);
        assert!(tip, "no skin follows the tail tip");
    }

    #[test]
    fn angora_idle_neck_preserves_groom_length() {
        let morph = crate::species::shape("angora").unwrap();
        let rig = skeleton::Skeleton::new(&morph);
        let (mesh, skin_count) = model::generate(&morph, &rig);
        let mut samples = 0;
        let mut max_loss = 0.0_f32;
        let peak = std::f32::consts::FRAC_PI_2 / 1.4;
        let poses = [rig.pose(peak, 0., 0., 0., false), rig.pose(-peak, 0., 0., 0., false)];
        for mut vertex in mesh.into_iter().take(skin_count) {
            if vertex.bind[1] == 0. {
                vertex.bind = rig.bind(Vec3::from_array(vertex.p));
            }
            let [first, second, w] = vertex.bind;
            if !matches!((first as usize, second as usize), (2, 3) | (3, 2)) { continue; }
            coat::groom(&mut vertex, &rig, &morph, false);
            let flow = Vec3::from_array(vertex.groom);
            if flow.length_squared() < 1e-12 { continue; }
            for pose in &poses {
                let v = pose[first as usize].transform_vector3(flow)
                    .lerp(pose[second as usize].transform_vector3(flow), w);
                max_loss = max_loss.max(1. - v.length() / flow.length());
            }
            samples += 1;
        }
        println!("neck skin entries {samples}, maximum fractional loss {max_loss}");
        assert!(samples > 0);
        assert!(max_loss <= 1. - 0.08_f32.cos() + 1e-6);
    }
}

#[cfg(test)]
mod coat_input_tests {
    use super::*;

    #[test]
    fn extra_ear_hairs_grow_only_from_the_base_on_both_sides() {
        let morph = crate::species::shape("pika").unwrap();
        let rig = skeleton::Skeleton::new(&morph);
        let mut ears = Vec::new();
        for side in [-1., 1.] {
            model::pinna(&mut ears, &morph, side, false);
        }
        model::cranial_transform(&mut ears, &morph);
        for v in &mut ears {
            coat::groom(v, &rig, &morph, false);
        }
        let mut roots = Vec::new();
        add_ear_roots(&mut roots, &ears, 0);
        for bone in [4., 5.] {
            assert!(roots.iter().any(|&i| ears[i as usize].bind[1] == bone));
        }
        for index in roots {
            let v = ears[index as usize];
            assert!(v.eye_uv_side[1] < 0.5);
            assert!(v.groom[1] > 0., "uv {:?}, normal {:?}, groom {:?}", v.eye_uv_side, v.n, v.groom);
        }
    }

    #[test]
    fn chin_fringe_tapers_before_the_muzzle() {
        for sample in crate::species::all() {
            let m = &sample.shape;
            let rig = skeleton::Skeleton::new(m);
            let shaft = |x| {
                let mut v = model::vertex(Vec3::new(x, 0.94, 0.), -Vec3::Y, Vec3::ONE);
                // Unmarked body skin also carries the oral chart coordinates.
                v.eye_uv_side = [0., 0.94, 3.];
                coat::groom(&mut v, &rig, m, false);
                Vec3::from_array(v.groom) * (coat::PILE_MM * m.scale / m.pile_mm)
            };
            let back = shaft(0.84);
            let front = shaft(1.08);
            assert!(back.is_finite() && front.is_finite());
            // A mane or a fleece grows a beard under the jaw.
            if !m.long_hair() {
                assert!(back.x < -0.03 && back.y < 0., "{} {back:?}", sample.key);
                assert!(back.length() > front.length(), "{} {front:?}", sample.key);
            }
        }
    }

    #[test]
    fn brisket_keeps_a_raised_pile_between_the_legs() {
        for sample in crate::species::all() {
            let m = &sample.shape;
            let rig = skeleton::Skeleton::new(m);
            for x in [0.0, 0.25, 0.53] {
                let mut v = model::vertex(Vec3::new(x, 0.39, 0.), -Vec3::Y, Vec3::ONE);
                coat::groom(&mut v, &rig, m, false);
                let hair = Vec3::from_array(v.groom) * (coat::PILE_MM * m.scale / m.pile_mm);
                assert!(hair.is_finite() && -hair.y > 0.009, "{} {x} {hair:?}", sample.key);
                if m.trunk_wool == 0. {
                    assert!(hair.x < -0.030, "{} {x} {hair:?}", sample.key);
                }
            }
        }
    }

    #[test]
    fn dorsal_pile_points_forward_and_clears_the_skin() {
        for sample in crate::species::all() {
            let m = &sample.shape;
            let rig = skeleton::Skeleton::new(m);
            for side in [-1., 1.] {
                let limbs = rig.limbs(side);
                for foot in [&limbs[2], &limbs[5]] {
                    let mut p = foot.base.lerp(foot.tip, 0.8);
                    p.y = 0.14;
                    let mut v = model::vertex(p, Vec3::Y, Vec3::ONE);
                    coat::groom(&mut v, &rig, m, false);
                    let hair = Vec3::from_array(v.groom) * (coat::PILE_MM * m.scale / m.pile_mm);
                    assert!(hair.x > 0.018 && hair.y > 0.010, "{} {p:?} {hair:?}", sample.key);
                }
            }
        }
    }

    #[test]
    fn representative_card_sources_have_groom_and_skin_bindings() {
        for (species, morph) in [
            ("mountain", crate::species::shape("mountain").unwrap()),
            ("angora", crate::species::shape("angora").unwrap()),
        ] {
            let rig = skeleton::Skeleton::new(&morph);
            let (mesh, skin_count) = model::generate(&morph, &rig);
            let roots = area_roots(&mesh[..skin_count], skin_count / 36);
            for (region, target) in [
                ("cheek", Vec3::new(0.95, 1.12, 0.23)),
                ("central chest", Vec3::new(0.78, 0.81, 0.0)),
                ("chest", Vec3::new(0.58, 0.78, 0.22)),
                ("ear edge", Vec3::new(0.60, 1.355 + morph.ear * 0.75, 0.35)),
            ] {
                let center = |offset: u32| {
                    mesh[offset as usize..offset as usize + 3].iter()
                        .map(|v| Vec3::from_array(v.p)).sum::<Vec3>() / 3.
                };
                let offset = *roots.iter().min_by(|&&a, &&b| {
                    center(a).distance_squared(target).total_cmp(&center(b).distance_squared(target))
                }).unwrap();
                let mut lengths = Vec::new();
                let mut bindings = Vec::new();
                for mut v in mesh[offset as usize..offset as usize + 3].iter().copied() {
                    if v.bind[1] == 0. { v.bind = rig.bind(Vec3::from_array(v.p)); }
                    coat::groom(&mut v, &rig, &morph, false);
                    let length = Vec3::from_array(v.groom).length();
                    assert!(length.is_finite() && length > 0., "{species} {region}");
                    assert!(v.bind[..2].iter().all(|&bone| (0.0..37.0).contains(&bone) && bone.fract() == 0.));
                    assert!((0.0..=1.0).contains(&v.bind[2]));
                    if region == "central chest" {
                        let point = Vec3::from_array(v.p);
                        assert!(point.x >= 0.56 && point.z.abs() < 0.05);
                        let root = |folded| {
                            let pose = rig.pose(0., 0., 0., 0., folded);
                            let [a, b, weight] = v.bind;
                            pose[a as usize].transform_point3(point)
                                .lerp(pose[b as usize].transform_point3(point), weight)
                        };
                        let shift = root(false).distance(root(true));
                        println!("{species} central chest fold displacement: {shift}");
                        assert!(shift < 1e-5, "{species} central chest follows folded leg");
                    }
                    lengths.push(length);
                    bindings.push(v.bind);
                }
                println!("{species} {region}: {offset} {:?} {lengths:?} {bindings:?}", center(offset));
            }
        }
    }
}

#[cfg(test)]
mod motion_tests;

#[cfg(test)]
mod uniform_tests {
    /// Every field of the shader's `Scene` with its offset; each is aligned to its element.
    fn offsets() -> std::collections::HashMap<String, u64> {
        let source = include_str!("study.wgsl");
        let body = source.split("struct Scene {").nth(1).unwrap().split('}').next().unwrap();
        let body = body.replace(">,", ">;").replace("f, ", "f; ").replace("u, ", "u; ").replace("32, ", "32; ");
        let (mut at, mut found) = (0, std::collections::HashMap::new());
        for field in body.split(';') {
            let (name, kind) = field.trim().split_once(':').unwrap();
            let (element, count) = match kind.trim().strip_prefix("array<") {
                Some(rest) => { let (e, n) = rest.trim_end_matches('>').split_once([',', ';']).unwrap(); (e, n.parse().unwrap()) }
                None => (kind.trim(), 1),
            };
            let size: u64 = match element { "mat4x4f" => 64, "vec4f" | "vec4u" => 16, "f32" | "u32" => 4, other => panic!("{other}") };
            at = u64::next_multiple_of(at, size.min(16));
            found.insert(name.to_string(), at);
            at += size * count;
        }
        found.insert("end".into(), at);
        found
    }
    #[test]
    fn the_blocks_after_the_bib_are_written_where_the_shader_reads_them() {
        let at = offsets();
        assert_eq!(at["drift"], super::DRIFT);
        assert_eq!(at["paleEar"], super::PALE_EAR);
        assert_eq!(at["points"], super::PALE_EAR + 16);
        assert_eq!(at["broken"], super::BROKEN);
        assert_eq!(at["end"], super::BROKEN + 16);
    }
}
