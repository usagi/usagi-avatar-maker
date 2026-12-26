//! Grow a mane round the head of a short-haired body, and stand a velvet coat on end.
//! Form soft locks once in the rest groom, shared by the shells and individual hairs.
//! Comb the bib around the wrists in rest space, leaving the short toe coat intact.
//! Taper transferred fleece near the paws when the host has a deep, low trunk.
//! Guard hairs sample the same ordered triangles from flat or indexed skin.
//! Retain only hairs shortened by ear contact so a later edit can release them.
//! Ear contact may be evaluated in disjoint height bands while limb weights settle.
//! Cull ear triangles by their bounds before testing the individual hairs.
//! Let belly hairs hang between long limbs and slope the fleece over the nape.
//! Chest and belly overlap. Apply the strongest local trim only once.
//! Keep the brisket comb and trim off the short, forward-growing paw coat.
//! Turn the forearm coat over the wrist before fanning across the knuckles.
//! Hind soles follow the four toe rays. Pigment and pile depth are independent.
//! Forepaw fur gathers toward the four distal rays, preserving a soft sole.
//! Short hair at the lip grades into longer, backward-lying hair under the jaw.
//! A short coat follows the tail axis and turns with its attachment to the pelvis.
//! On short muzzles the hair fans across each lip and thins at its moving edge.
//! Comb the coat on the unposed skin. On round ears the blade supplies a
//! length and direction at each follicle independently of the lining colour.
//! Long wool follows the round outline of the whole trunk across the
//! shoulder and thigh. Comb the ruff and nape as one fan scaled by chest width,
//! keeping shaft length independent of the turn. Short pile follows the local skin normal.
use crate::model::Vertex;
use glam::{vec3, Vec3};

/// The pile on the trunk of the animal the groom's lengths were set for, in millimetres at one
/// model unit to 200 mm (0.095 units).
pub const PILE_MM: f32 = 19.;

/// Where a mane grows, 0 to 1, by the chart of the unposed skin: the cheeks behind the eye, the upper
/// forehead round the ears, the nape, the shoulders and the breast. The face stays short. The same as
/// `mane_region` in study.wgsl.
pub fn mane_region(p: Vec3) -> f32 {
    let smooth = |t: f32| { let t = t.clamp(0., 1.); t * t * (3. - 2. * t) };
    let head = smooth((p.y - 0.97) / 0.11);
    let face = 0.70 + 0.10 * smooth((p.y - 1.34) / 0.10);
    (1. - smooth((p.x - face) / 0.13) * head) * smooth((p.x - 0.10) / 0.32) * smooth((p.y - 0.56) / 0.30) * (1. - smooth((p.x - 0.98) / 0.12))
}

// Follicle region is attached to the unposed skin. Length is in model units.
/// Tufts to a model unit in a tousled coat.
const TUFTS: f32 = 15.;
pub fn groom(v: &mut Vertex, rig: &crate::skeleton::Skeleton, morph: &crate::model::Morphology, legacy_coat: bool) {
    groom_off_ground(v, rig, morph, legacy_coat, false)
}

/// The same, for skin that may have left the ground. Trunk wool stops short of the ground under the
/// sitting rabbit. `lifted` says this skin is carried off the ground in the pose it will be shown in
/// (the rump and thighs of the upright export), so the wool does not stop there.
pub fn groom_off_ground(v: &mut Vertex, rig: &crate::skeleton::Skeleton, morph: &crate::model::Morphology, legacy_coat: bool, lifted: bool) {
    // Regions are read on the chart head; off the head it equals the position.
    let p = Vec3::from_array(v.chart);
    let n = Vec3::from_array(v.n);
    let smooth = |t: f32| { let t = t.clamp(0., 1.); t * t * (3. - 2. * t) };
    // The underside of the mandible belongs to the short facial coat on every species.
    let jaw = smooth((p.x - 0.76) / 0.15) * smooth((p.y - 0.85) / 0.07);
    let head = smooth((p.y - 0.88) / 0.28).max(jaw) * smooth((p.x - 0.40) / 0.36);
    let rostral = smooth((p.x - 0.92) / 0.22);
    let face = 0.020 - 0.007 * rostral;
    let cheek = (-((p.x - 0.80) / 0.16).powi(2) - ((p.y - 1.14) / 0.14).powi(2)).exp()
        * (0.35 + 0.65 * n.z.abs());
    let bib = (-((p.x - 0.58) / 0.20).powi(2) - ((p.y - 0.78) / 0.24).powi(2) - (p.z / 0.16).powi(2)).exp() * n.x.max(0.);
    let cheek_gain = 0.032 + (0.024 - 0.032) * morph.winter_coat;
    // Tufts and partings of a tousled coat, off the feet, the ears, the lids and the lips.
    let tousled = if matches!(v.eye_uv_side[2], 0. | 3.) && morph.tousle > 0. {
        // A long fleece gathers into its own locks further down.
        morph.tousle * (1. - (morph.trunk_wool / 0.32).clamp(0., 1.)) * smooth((p.y - 0.14) / 0.16) * (1. - smooth((p.x - 0.96) / 0.14) * smooth((p.y - 0.86) / 0.1))
            * smooth((vec3((p.x - 0.863) / 0.128, (p.y - 1.278) / 0.102, 0.).length() - 1.1) / 0.8).max(smooth((0.09 - p.z.abs()) / 0.04))
    } else { 0. };
    let mut length = 0.072 * (1. - head) + face * head + cheek_gain * cheek + 0.012 * morph.breast_tuft * bib;
    // Broad caudal cheek coat frames the orbit without inflating the lower lid.
    let mantle = (-((p.x - 0.79) / 0.17).powi(2) - ((p.y - 1.23) / 0.16).powi(2)).exp() * n.z.abs();
    let behind_eye = ((0.95 - p.x) / 0.12).clamp(0., 1.);
    length += morph.cheek_nap * mantle * behind_eye;
    // More hair over the crown and the nape, where it stands up between and behind the ears.
    let nape = tousled * smooth((p.x - 0.34) / 0.14) * (1. - smooth((p.x - 0.74) / 0.16)) * smooth((p.y - 1.10) / 0.20);
    length += 0.030 * nape;
    // The trial lets the crown and bridge run caudally before they part.
    let fan = (p.z * (12. - 7. * morph.winter_coat)).tanh();
    let mut flow =
        vec3(-0.94, -0.34, 0.).lerp(vec3(-0.65, 0.52 - 1.12 * fan.abs(), 0.70 * fan), head);
    // Trial: the bridge and crown run back with a mild divergence.
    let trial_flow = morph.winter_coat;
    flow = flow.lerp(vec3(-0.85, 0.30 - 0.75 * fan.abs(), 0.28 * fan), head * trial_flow);
    flow = flow.lerp(vec3(-0.82, -0.52, 0.28 * fan), bib);
    let [z, y, tag] = v.eye_uv_side;
    if tag == 2.5 {
        let attachment = v.tip;
        let short = vec3(-0.85, 0.32 * (p.y - 1.281).signum(), 0.10 * fan);
        flow = flow.lerp(short, attachment);
        length = z * (length + attachment * (0.009 - length));
    }
    if tag == 2. {
        // Upper and lower margins converge caudally; the cheek coat falls below them.
        let toward_cheek = vec3(-0.90, -0.26 - 0.34 * y.clamp(-1., 1.), 0.12 * fan);
        flow = flow.lerp(toward_cheek, z);
        length += z * (0.010 - length);
    }
    // Continue the same lay across the moving lids and stationary cheek.
    // Leave the hairless margin and the longer outer cheek at their own lengths.
    if tag == 0. || tag == 2. || tag == 2.5 {
        let dx = (p.x - 0.863) / 0.125;
        let dy = (p.y - 1.278) / 0.105;
        let radius = dx.hypot(dy);
        let fade = ((1.55 - radius) / 0.8).clamp(0., 1.);
        let zone = morph.winter_coat * fade * fade * (3. - 2. * fade)
            * ((p.z.abs() - 0.085) / 0.075).clamp(0., 1.);
        let sweep = (2.8 * dy).tanh();
        let lay = vec3(-1., -0.18 + 0.62 * dx.clamp(-1., 1.) * sweep, 0.10 * fan);
        flow = flow.lerp(lay, zone);
        let short = 0.010 + 0.010 * (-dy).clamp(0., 1.);
        let coverage = if tag == 2.5 { z } else { 1. };
        length += zone * (length.min(short * coverage) - length);
    }
    let short_lip = (morph.lip_detail - crate::family::detail(&morph.head_weights)).max(0.);
    if tag > 3. && y < 1.26 {
        let area = (tag - 3.) * ((1.26 - y) / 0.07).clamp(0., 1.);
        let opening = crate::model::nostril_height(z);
        let rim = (-((y - opening) / 0.017).powi(2) - ((z.abs() - 0.045) / 0.051).powi(4)).exp();
        let cleft = (-(z / 0.014).powi(2) - ((y - 1.076) / 0.026).powi(4)).exp();
        let pad = ((opening - y) / 0.026).clamp(0., 1.);
        let spread = (z / 0.032).tanh();
        let lay = vec3(-0.18, -0.95 + 0.55 * pad, spread * (0.25 + 0.8 * pad));
        let lip_y = 1.054 - 0.017 * (1. - (-(z / 0.046).powi(2)).exp());
        let lip_fold = (-((y - lip_y) / 0.010).powi(2) - (z / 0.070).powi(2)).exp();
        let laid = (morph.winter_coat + short_lip).min(1.);
        let outward = vec3(-0.38, -0.64 + 0.46 * pad, spread * (0.35 + 0.95 * pad));
        flow = flow.lerp(lay.lerp(outward, laid), area);
        let lip_nap = laid * pad * ((y - lip_y + 0.008) / 0.016).clamp(0., 1.);
        let short = (0.008 + 0.013 * pad) * (1. - 0.68 * lip_nap) * (1. - 0.92 * rim.max(cleft));
        length += area * (short * (1. - 0.24 * laid * lip_fold) - length);
    }
    if tag >= 3. && short_lip > 0. {
        // The chin is covered by short hair. Long downward strands from
        // the pads would otherwise bridge the moving lower lip.
        let chin = smooth((p.x - 0.92) / 0.13) * (1. - smooth((y - 1.02) / 0.08));
        let cleft = (-((y - 1.071) / 0.036).powi(4) - (z / 0.021).powi(2)).exp();
        length *= 1. - short_lip * (0.62 * chin).max(0.82 * cleft);
    }
    if tag >= 3. && morph.winter_coat > 0. {
        // A band of reclining hairs joins the whisker pad to the longer cheek coat.
        let distance = (1.15 - p.x).max(0.).hypot(z);
        let transition = (-((distance - 0.17) / 0.105).powi(4)
            - ((y - 1.115) / 0.082).powi(4)).exp() * morph.winter_coat;
        let back = ((distance - 0.06) / 0.24).clamp(0., 1.);
        let sweep = vec3(-0.32 - back, -0.16 - 0.28 * back, (z / 0.03).tanh());
        flow = flow.lerp(sweep, transition);
        length += transition * (0.008 + 0.022 * back - length);
    }
    let smooth = |t: f32| { let t = t.clamp(0., 1.); t * t * (3. - 2. * t) };
    let mut ear_sleek = 0.;
    if matches!(v.bind[1] as usize, 4 | 5) {
        let side = p.z.signum();
        let pe = crate::model::ear_unseat(morph, p, side);
        let (_, hollow) = crate::model::ear_seat_bone(morph, vec3(0.62, 0., side * 0.785), side);
        let (_, lay) = crate::model::ear_seat_bone(morph, vec3(-0.22, 1., side * 0.12), side);
        let u = ((pe.y - 1.30) / 0.13).clamp(0., 1.);
        let blend = u * u * (3. - 2. * u);
        let inner = n.dot(hollow.normalize_or_zero()).max(0.);
        if tag != -1.25 {
            flow = flow.lerp(lay.normalize_or_zero(), 0.45 + 0.55 * blend);
            let sleek = 0.011 - 0.0085 * inner;
            length += blend * (sleek - length);
            length *= 1. - 0.72 * inner * ((pe.y - 1.33) / 0.07).clamp(0., 1.) * (1. - blend);
        }
    }
    if tag == -1.5 {
        // Crown-coloured basal cuff runs onto the lower pinna; free margins lie flat and sleek,
        // while the translucent inner scapha keeps only a very short velvety down.
        let toward_tip = Vec3::from_array(v.groom).normalize_or_zero();
        let angle = std::f32::consts::TAU * z;
        let lip = angle.cos();
        let inside = angle.sin().max(0.);
        let carriage = morph.ear_carriage.clamp(0., 1.);
        let base_cuff = 1. - smooth((y - 0.08 - 0.14 * carriage * (1. - inside)) / (0.20 + 0.16 * carriage));
        let margin = smooth((lip.abs() - 0.68) / 0.26);
        let scapha = smooth((inside - 0.12) / 0.38) * (1. - base_cuff) * (1. - margin);
        let tip_shingled = toward_tip.lerp(vec3(-0.18, 1., 0.).normalize(), 0.35 * (1. - inside)).normalize_or_zero();
        if tip_shingled.length_squared() > 1e-6 {
            flow = flow.lerp(tip_shingled, 0.65 + 0.35 * morph.winter_coat);
        }
        let fringe = lip.abs() * (0.86 + 0.14 * lip);
        let fringe_length = 0.002 + 0.006 * morph.winter_coat;
        let cuff_length = 0.013 + 0.005 * morph.winter_coat;
        let lop_plush = carriage * (1. - 0.88 * inside) * (0.018 + 0.010 * (1. - y));
        let blade_length = (0.0045 + fringe_length * fringe) * (1. - 0.38 * y * y) + lop_plush;
        let scapha_down = 0.0014 + 0.0018 * morph.winter_coat;
        let target_len = blade_length + base_cuff * (cuff_length - blade_length);
        let target_len = target_len + scapha * (scapha_down - target_len);
        length += (target_len - length) * (0.80 + 0.20 * morph.winter_coat);
        ear_sleek = smooth((y - 0.10) / 0.18) * (1. - 0.58 * carriage * (1. - inside));
    } else if tag == -1.25 {
        let comb = Vec3::from_array(v.groom);
        flow = comb.normalize_or_zero();
        // The attachment wraps underneath the cup. Keep the nap short on
        // that return surface, where a long shaft would point into the cheek.
        let lining = smooth((n.y + 0.75) / 0.55);
        length = comb.length();
        length = length.min(0.008) + (length - 0.008).max(0.) * lining;
        ear_sleek = 0.42 * smooth((y - 0.16) / 0.24);
    }
    let mut limb_rise = 0.;
    let mut fore_zone = 0.;
    let mut paw_zone = 0.;
    if p.y < 0.72 {
        let smooth = |t: f32| {
            let t = t.clamp(0., 1.);
            t * t * (3. - 2. * t)
        };
        let limbs = rig.limbs(p.z.signum());
        let arm = &limbs[3];
        let a_axis = arm.tip - arm.base;
        let a_len2 = a_axis.length_squared().max(1e-6);
        let a_along = ((p - arm.base).dot(a_axis) / a_len2).clamp(0., 1.);
        let a_dist = p.distance(arm.base + a_along * a_axis);
        let arm_fade = smooth((a_along - 0.35) / 0.55) * smooth((0.14 - a_dist) / 0.07) * smooth((p.z.abs() - 0.45 * morph.chest_width) / 0.06);
        let forearm = &limbs[4];
        let axis = forearm.tip - forearm.base;
        let along = ((p - forearm.base).dot(axis) / axis.length_squared()).clamp(0., 1.);
        let distance = p.distance(forearm.base + along * axis);
        let fore_lat = smooth((p.z.abs() - (0.36 * morph.chest_width).max(0.075)) / 0.055);
        let fore = fore_lat * smooth((0.21 - distance) / 0.11) * smooth((0.72 - p.y) / 0.15);
        flow = flow.lerp(axis.normalize(), (fore + 0.55 * arm_fade).clamp(0., 1.));
        length += fore * (0.049 - 0.007 * along - length);
        // Turn around the wrist onto the dorsum, retaining fuller plantar fur.
        let wrist = forearm.tip;
        let distal = smooth((wrist.y + 0.105 - p.y + 0.82 * (p.x - wrist.x)) / 0.14);
        let front = smooth((p.x - 0.25) / 0.16);
        let paw = front * distal + (1. - front) * smooth((0.28 - p.y) / 0.16);
        let plantar = (-n.y).clamp(0., 1.);
        let center = limbs[2].base.z * (1. - front) + wrist.z * front;
        let across = ((p.z - center) / 0.09).clamp(-1., 1.);
        let dorsum = front * smooth((p.x - wrist.x) / 0.14) * (1. - plantar);
        flow = flow.lerp(vec3(1., -0.12 - 0.16 * dorsum,
            0.16 * fan + across * (0.40 * plantar + 0.24 * dorsum)), paw);
        let sole_width = 1. - smooth(((p.z - center).abs() - 0.11) / 0.045);
        let sole_height = smooth((0.14 - p.y) / 0.06);
        let brush = morph.plantar_brush * plantar * sole_width * sole_height;
        length += paw * (0.041 + 0.001 * plantar + 0.012 * brush - length);
        let tuft = front * paw * sole_width * smooth((p.x - wrist.x - 0.105) / 0.11);
        if tuft > 0. {
            let spacing = 0.024 + 0.012 * smooth((p.x - wrist.x - 0.145) / 0.125);
            let z = (p.z - wrist.z) / spacing;
            let ray = (z.floor() + 0.5).clamp(-1.5, 1.5);
            let edge = (z - ray).clamp(-0.5, 0.5);
            flow.z += tuft * (0.14 * across - 0.75 * edge - flow.z);
            length *= 1. - tuft * (0.08 + 0.95 * edge * edge);
        }
        limb_rise = 0.19 * fore.max(paw) * (1. - plantar);
        fore_zone = fore;
        paw_zone = paw;
        // Follow the widening fan between the metatarsal heads and
        // the tips. Fade between rays rather than drawing toe stripes.
        let foot = &limbs[2];
        let span = (p.x - foot.base.x) / (2. * morph.hindfoot);
        let hind = (1. - front) * paw * sole_height * sole_width;
        let pad = hind * plantar;
        let toes = hind * smooth((span - 0.57) / 0.26);
        let mut seam = 0.;
        if toes > 0. {
            let spacing = morph.hind_toe_spacing * (0.66 + 0.34 * smooth((span - 0.70) / 0.30));
            let z = (p.z - center) / spacing;
            let ray = (z.floor() + 0.5).clamp(-1.5, 1.5);
            let edge = (z - ray).clamp(-0.5, 0.5);
            seam = toes * smooth((edge.abs() - 0.18) / 0.32);
            flow.z += toes * (0.07 * ray - 0.68 * edge - flow.z);
            length *= 1. + 0.10 * toes - 0.18 * seam;
        }
        limb_rise += 0.21 * pad;
        let wear = 0.55 + 0.45 * smooth((span - 0.04) / 0.53)
            - 0.29 * smooth((span - 0.78) / 0.22);
        let coverage = paw * plantar * sole_width * sole_height;
        let tint = Vec3::ONE.lerp(vec3(0.82, 0.75, 0.65),
            morph.sole_tint * coverage * wear) * (1. - 0.07 * seam);
        v.c = (Vec3::from_array(v.c) * tint).to_array();
    }
    // On the trunk the coat stands: a dense pile about as deep as the underfur
    // is long (some 15 mm on a hare; the pile hair over it reaches 25 mm), so the
    // outline of the animal lies a centimetre outside its skin. Elsewhere the
    // hair lies along the skin. The trunk is the same region the summer coat
    // shortens.
    let smooth = |t: f32| { let t = t.clamp(0., 1.); t * t * (3. - 2. * t) };
    let mut stand = smooth((p.y - 0.15) / 0.32) * (1. - smooth((p.x - 0.53) / 0.38));
    if p.y < 0.82 {
        let limbs = rig.limbs(p.z.signum());
        let thigh = &limbs[0];
        let shin = &limbs[1];
        let t_axis = thigh.tip - thigh.base;
        let t_len2 = t_axis.length_squared().max(1e-6);
        let t_u = (p - thigh.base).dot(t_axis) / t_len2;
        let t_proj = thigh.base + t_u.clamp(0., 1.) * t_axis;
        let d_thigh = p.distance(t_proj);
        let s_axis = shin.tip - shin.base;
        let s_u = ((p - shin.base).dot(s_axis) / s_axis.length_squared().max(1e-6)).clamp(0., 1.);
        let d_shin = p.distance(shin.base + s_u * s_axis);
        let lateral = smooth((p.z.abs() - 0.52 * morph.chest_width) / 0.08);
        let haunch_on = lateral
            * smooth((p.y - 0.24) / 0.10)
            * smooth((0.17 - d_thigh) / 0.08).max(smooth((0.13 - d_shin) / 0.06));
        flow = flow.lerp(vec3(-0.72, -0.68, 0.08 * fan), 0.55 * haunch_on);
        let t_dir = t_axis / t_len2.sqrt();
        let t_perp = vec3(-t_dir.y, t_dir.x, 0.);
        let rel = p - thigh.base;
        let perp = rel.dot(t_perp);
        let along_ok = smooth((t_u + 0.10) / 0.25) * smooth((1.05 - t_u) / 0.25);
        let crease_band = (-((perp - 0.115) / 0.055).powi(2)).exp();
        let crease_lat = smooth((p.z.abs() - 0.48 * morph.chest_width) / 0.07);
        let haunch_fold = crease_lat * along_ok * crease_band;
        stand *= 1. - 0.52 * haunch_fold;
        length *= 1. - 0.18 * haunch_fold;
    }
    let sleek = 1. - (morph.trunk_wool / 0.32).clamp(0., 1.);
    let off_limb = 1. - fore_zone.max(paw_zone);
    let ventral = if lifted { 0. } else { ((-n.y - 0.25) / 0.60).clamp(0., 1.) * sleek * off_limb };
    let breast_front = ((n.x - 0.25) / 0.65).clamp(0., 1.) * (1. - head) * sleek;
    let breast_low = if lifted { 0. } else {
        off_limb * smooth((p.x - 0.26) / 0.24) * smooth((0.68 - p.y) / 0.22) * sleek * (1. - 0.55 * morph.winter_coat)
    };
    let under_chest = if lifted { 0. } else {
        off_limb * smooth((p.x - 0.08) / 0.20) * (1. - smooth((p.x - 0.80) / 0.16))
            * smooth((0.88 - p.y) / 0.20) * smooth((0.06 - n.y) / 0.35) * sleek
    };
    flow = flow.lerp(vec3(-0.96, -0.14, 0.12 * fan), (0.55 * breast_low + 0.72 * under_chest).min(0.88));
    stand *= (1. - 0.55 * ventral) * (1. - 0.42 * breast_front) * (1. - 0.45 * breast_low)
        * (1. - 0.72 * under_chest) * (1. - 0.75 * fore_zone.max(paw_zone));
    // On a compact pet breed the short coat lies close over the round of the back and rump
    // and over the breast, whose outline shows no separate tufts.
    let close = 0.62 * (1. - smooth((p.x - 0.12) / 0.34)) + 0.55 * smooth((p.x - 0.42) / 0.16) * (1. - head);
    stand = stand * (1. - 0.55 * nape) + 0.55 * nape;
    let close = close * (1. - 0.5 * tousled);
    stand *= 1. - close * morph.haunch * (1. - (morph.trunk_wool / 0.32).clamp(0., 1.));
    let under_trim = 0.15 + 0.27 * sleek * (1. - 0.5 * morph.winter_coat);
    // These masks describe the same compressed coat between the forelegs.
    // A compact pet breed rests its belly on the floor in a full coat.
    let full = 1. - 0.9 * morph.haunch;
    let trim = (under_trim * ventral * (1. - head)).max(0.24 * breast_low).max(0.32 * under_chest) * full;
    length *= 1. - trim;
    length += 0.023 * stand * (1. - bib).max(0.) * (length / 0.072).min(1.);
    // The lengths above are those of a hare one model unit to 200 mm; the species gives its own
    // pile in millimetres (`Morphology::pile_mm`).
    length *= morph.pile_mm / (PILE_MM * morph.scale);
    let rise = (0.29 * (1. - 0.14 * under_chest) + 0.51 * stand + limb_rise) * (1. - 0.68 * ear_sleek);
    // The hair of a rex is one length and stands nearly upright, off the ears and the lips.
    let velvet = morph.velvet * (1. - ear_sleek) * (1. - 0.9 * paw_zone) * (1. - 0.5 * fore_zone) * if matches!(tag, 0. | 2. | 2.5) { 1. } else if tag >= 3. { 0.4 } else { 0. };
    let rise = rise + velvet * (0.86 - rise).max(0.);
    let tangent = (flow - n * n.dot(flow)) * (1. - rise * rise).sqrt() / 0.96;
    let coat_mask = 1. + v.tip.min(0.);
    let torso = ((0.69 - p.x) / 0.23).clamp(0., 1.) * if lifted { 1. } else { ((p.y - 0.24) / 0.26).clamp(0., 1.) };
    let chest = 0.72 * (-((p.x - 0.73) / 0.23).powi(2) - ((p.y - 0.81) / 0.21).powi(2) - (p.z / 0.22).powi(2)).exp();
    let limb_wool = fore_zone.max(0.65 * paw_zone);
    let cheek_wool = (-((p.x - 0.80) / 0.17).powi(2) - ((p.y - 1.18) / 0.18).powi(2)).exp()
        * smooth((p.z.abs() - 0.06) / 0.12);
    let mut wool = Vec3::ZERO;
    if morph.trunk_wool > 0. && !matches!(tag, -1.5 | -1.25) {
        let lay = 0.84 * n + 0.54 * tangent;
        if legacy_coat {
            wool = morph.trunk_wool * torso * lay;
        } else {
            // Local normals fan apart at the haunch and point under the
            // jaw on the brisket. Comb across those folds and down the sides.
            // The tail has its own short coat. Taper the fleece before
            // the tip, and let gravity in the renderer finish the drape.
            let rump = smooth((p.x - rig.bones[18].base.x + 0.12) / 0.26);
            // Bridge the shoulder and lower cheek, away from the eye and ear roots.
            let lateral = (p.z / morph.chest_width.max(0.01)).clamp(-1., 1.);
            let ruff = smooth((p.x - 0.19) / 0.36) * (1. - smooth((p.x - 0.60) / 0.22))
                * smooth((p.y - 0.76) / 0.23) * (1. - smooth((p.y - 1.08) / 0.19))
                * smooth((lateral.abs() - 0.10) / 0.45);
            // The head and back occupy different regions of the coat
            // chart. Lay the dorsal tips forward before the neck seam,
            // then taper the shorter nape fibers below the poll.
            let crest = smooth((p.x + 0.23) / 0.48) * (1. - smooth((p.x - 0.49) / 0.17))
                * smooth((p.y - 0.88) / 0.22) * (1. - smooth((p.y - 1.28) / 0.12))
                * (1. - smooth((lateral.abs() - 0.30) / 0.70));
            // Let the two fields overlap without a trough at their crossover.
            let collar = crest + (1. - crest) * ruff;
            let mantle = (torso.max(chest) * (1. - head)).max(collar) * rump;
            let outward = vec3((p.x - 0.06) * 0.48, p.y - 0.60, 1.8 * p.z).normalize_or_zero();
            let sweep = outward * 0.85 + vec3(-0.08, 0.06 - 0.30 * chest, 0.);
            let mut direction = lay.lerp(sweep, 0.85 * smooth(mantle / 0.55));
            if collar > 0. {
                let fan = vec3(0.44 - 0.28 * ruff, 0.62 * crest - 0.16 * ruff, lateral);
                let reach = direction.length() * (1. - collar) + (0.84 + 0.12 * ruff) * collar;
                direction = direction.lerp(fan.normalize_or_zero(), collar).normalize_or_zero() * reach;
            }
            wool = morph.trunk_wool * mantle.max(0.24 * limb_wool).max(0.20 * cheek_wool) * direction;
            // Converge neighbours across the lay, never along the shaft. Warp the
            // two phases so the same follicles stay together without straight rows.
            let locks = smooth((p.y - 0.46) / 0.30) * smooth((mantle - 0.38) / 0.5)
                * (1. - limb_wool) * (1. - head);
            if locks > 0. {
                let u = 48. * p.x + 15. * p.y + 1.6 * (17. * p.z + 9. * p.x).sin();
                let v = 53. * p.y - 31. * p.z.abs() + 1.4 * (13. * p.x - 8. * p.y).sin();
                let gather = vec3(-u.sin(), -v.sin(), 0.58 * v.sin() * (p.z / 0.08).clamp(-1., 1.));
                let axis = direction.normalize_or_zero();
                wool += 0.033 * locks * morph.trunk_wool * (gather - axis * gather.dot(axis));
            }
        }
    }
    // In the rest chart, a deep trunk on short legs leaves less space for
    // the hanging half of the fleece. Keep the guard coat and upper mantle.
    if morph.trunk_wool > 0. && !lifted {
        let room = (morph.limbs.femur - morph.body_depth).max(0.);
        let drape = 0.5 * morph.trunk_wool;
        if room < drape {
            let low = 1. - smooth((p.y - 0.42) / 0.32);
            wool *= 1. - low * (1. - room / drape);
        }
    }
    // A mane stands out round the head from an axis through the neck, leaning back from the face and
    // down over the breast. The hair is shorter where it borders the face and on the shoulders.
    if morph.mane > 0. && !matches!(tag, -1.5 | -1.25) {
        let limbs = fore_zone.max(paw_zone);
        let region = mane_region(p) * (1. - limbs);
        if region > 0. {
            let along = ((p.x - 0.35) * 0.894 + (p.y - 0.85) * 0.447).clamp(0., 0.67);
            let out = (p - vec3(0.35 + 0.894 * along, 0.85 + 0.447 * along, 0.)).normalize_or(n);
            let low = 1. - smooth((p.y - 0.86) / 0.24);
            let crown = smooth((p.y - 1.34) / 0.10);
            // The breast swells forward in a ball: its upper hair stands out, its lower hair hangs.
            let ball = low * smooth((p.y - 0.62) / 0.26) * n.x.max(0.);
            let direction = (out * (1. - 0.30 * low) + (0.35 + 0.9 * ball) * n
                + vec3(-0.12 + 0.30 * low + 0.35 * crown, -0.18 - 0.25 * low + 0.35 * ball + 0.18 * crown, 0.9 * crown * (p.z / 0.12).clamp(-1., 1.))).normalize_or(n);
            // Neighbours lean together into locks of uneven length.
            let lock = |k: f32| crate::export::noise(p * vec3(11., 9., 11.) + Vec3::splat(k)) - 0.5;
            let comb = (direction + 0.40 * vec3(lock(0.), lock(31.), lock(67.))).normalize_or(direction);
            wool += morph.mane * region * (1. + 0.4 * lock(11.)) * comb;
        }
    }
    v.tip = 0.;
    // The long mantle is separate from the short fur already combed over
    // the knuckles. Follow each wrist in the rest chart, never a fixed plane
    // in the animated pose. Keep the bib full between and above the arms.
    if morph.trunk_wool > 0. && p.y < 0.88 && !legacy_coat {
        let wrist = rig.limbs(p.z.signum())[4].tip;
        let front = smooth((p.x - wrist.x + 0.24) / 0.23);
        let cuff = smooth((p.y - wrist.y - 0.05) / 0.32);
        let paw = paw_zone * front;
        wool *= (1. - paw) * (1. - fore_zone * (1. - cuff));
        let compact = 1. - smooth((morph.limbs.femur - morph.body_depth) / (0.5 * morph.trunk_wool));
        let lane = 1. - smooth((p.z - wrist.z).abs() / (0.8 * morph.chest_width));
        let lower = 1. - smooth((p.y - 0.37) / 0.51);
        let fold = compact * lane * lower * smooth((p.x - wrist.x + 0.34) / 0.30);
        let sweep = vec3(-0.46, -0.18, 0.48 * (p.z / morph.chest_width).clamp(-1.,1.));
        wool = wool.lerp(sweep * wool.length(), fold);
    }
    // Preserve a soft fringe behind the chin. Taper toward the moving
    // lip in chart space, keeping the lip, ear and cheek grooms intact.
    if matches!(tag, 0. | 3.) && p.y > 0.54 && p.y < 1.10 {
        let throat = smooth((p.x - 0.39) / 0.23) * (1. - smooth((p.x - 0.77) / 0.14))
            * smooth((p.y - 0.54) / 0.22) * (1. - smooth((p.y - 0.94) / 0.16));
        let pile = morph.pile_mm / (PILE_MM * morph.scale);
        let limit = pile * (0.025 + 0.024 * (1. - smooth((p.x - 0.60) / 0.27)));
        length -= morph.limbs.compact_front * throat * (length - limit).max(0.);
        let fringe = smooth((p.x - 0.60) / 0.19) * (1. - smooth((p.x - 0.86) / 0.19))
            * smooth((p.y - 0.71) / 0.16) * smooth((1.10 - p.y) / 0.10)
            * smooth((-n.y - 0.08) / 0.55);
        length += fringe * (0.046 * pile - length).max(0.);
    }
    let mut hair = length * (rise * n + 0.96 * tangent) + wool;
    if tousled > 0. {
        // A parting runs where the field crosses its middle, and the
        // tips on both sides turn away from it.
        let field = |p: Vec3| crate::export::noise(p * TUFTS);
        let (at, e) = (field(p) - 0.5, 0.004);
        let slope = vec3(field(p + e * Vec3::X), field(p + e * Vec3::Y), field(p + e * Vec3::Z)) - (at + 0.5);
        let away = (slope - n * n.dot(slope)).normalize_or_zero() * at.signum();
        let part = 1. - smooth(at.abs() / 0.20);
        hair += tousled * length * (0.38 * part * smooth(at.abs() / 0.03) * away + (0.10 - 0.12 * part) * n);
    }
    // A long-legged sitter leaves room for an apron between the legs.
    // Fade into the pressed coat on the brisket and inner thighs.
    if !lifted && morph.limbs.long_leg > 0. && p.y < 0.72 {
        let apron = smooth((p.x + 0.49) / 0.38) * (1. - smooth((p.x - 0.04) / 0.38))
            * smooth((p.y - 0.22) / 0.20) * smooth((0.72 - p.y) / 0.18)
            * smooth((-n.y - 0.08) / 0.66) * off_limb;
        if apron > 0. {
            let pile = morph.pile_mm / (PILE_MM * morph.scale);
            // Keep the same short pile budget as the flanks. Turn the
            // lay downwards instead of stacking length on the existing pile.
            let hanging = vec3(-0.035, -0.084, 0.013 * fan) * pile;
            hair = hair.lerp(hanging, apron * morph.limbs.long_leg * (1. - morph.crouch) * sleek);
        }
    }
    if v.bind[1] == 18. && morph.limbs.tail_down > 0. {
        // Groom in bind space, before the seated pose folds the tail down.
        let tail = &rig.bones[18];
        let axis = (tail.tip - tail.base).normalize_or_zero();
        let lay = axis - n * n.dot(axis);
        let brush = (0.032 * n + 0.039 * lay) * (morph.pile_mm / (PILE_MM * morph.scale));
        hair = hair.lerp(brush, morph.limbs.tail_down * v.bind[2]);
    }
    v.groom = (coat_mask * hair).to_array();
}

/// A hanging ear lies on the coat of the cheek, the neck and the shoulder and presses it down:
/// no hair comes out through the ear or round its edge to lie over its outer face. Each hair is
/// followed from its follicle to its tip, and it ends a little short of the place where it would
/// meet the ear's surface, or where it would come out beside the head further than the ear's
/// inner face does there (seen from the side, within the ear's outline and a cell around it).
/// Pressed hair really lies over, keeping its length; ending it is the nearest thing a groom of
/// straight hairs has. `skin` is the body's skin and `ears` the ears' own, both as triangles.
/// Standing ears touch no coat, and the caller skips the search for them.
pub fn press_under_ears(skin: &mut [Vertex], ears: &[Vertex]) {
    press_band(skin, ears, f32::NEG_INFINITY..f32::INFINITY, None);
}

pub(crate) fn press_band(skin: &mut [Vertex], ears: &[Vertex], band: std::ops::Range<f32>, mut released: Option<&mut Vec<u32>>) {
    const CELL: f32 = 0.015;
    const STEPS: usize = 8;
    let corners: Vec<[Vec3; 3]> = ears.chunks_exact(3).map(|t| [0, 1, 2].map(|i| Vec3::from_array(t[i].p))).collect();
    let (low, high) = corners.iter().flatten().fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(*p), h.max(*p)));
    // Seen from the side: how far out the inner face of each ear lies, cell by cell.
    let cell = |p: Vec3| (((p.x - low.x) / CELL) as i32, ((p.y - low.y) / CELL) as i32, p.z > 0.);
    let mut inner = std::collections::HashMap::new();
    for p in corners.iter().flatten() {
        let out = inner.entry(cell(*p)).or_insert(f32::INFINITY);
        *out = p.z.abs().min(*out);
    }
    let ear_at = |p: Vec3| {
        let (x, y, side) = cell(p);
        (-1..=1).flat_map(|i| (-1..=1).map(move |j| (i, j))).filter_map(|(i, j)| inner.get(&(x + i, y + j, side))).copied().fold(f32::INFINITY, f32::min)
    };
    // The minimum positive meeting distance is used only along the
    // follicle-to-tip segment. Group adjacent pinna triangles into small
    // boxes, then a balanced tree. Never approximate the actual crossing.
    if corners.is_empty() { return; }
    struct Node {
        low: Vec3,
        high: Vec3,
        first: usize,
        end: usize,
        skip: usize,
    }
    fn partition(tris: &mut [[Vec3;3]], nodes: &mut Vec<Node>, first: usize) {
        let (lo, hi) = tris.iter().flatten().fold((Vec3::MAX, Vec3::MIN),
            |(lo, hi), &p| (lo.min(p), hi.max(p)));
        let root = nodes.len();
        // Inflate to cover roundoff at triangle edges, including grazing hits.
        nodes.push(Node { low: lo - 0.0001, high: hi + 0.0001,
            first, end: first + tris.len(), skip: 0 });
        if tris.len() > 8 {
            let span = hi - lo;
            let axis = if span.x >= span.y.max(span.z) { 0 } else if span.y >= span.z { 1 } else { 2 };
            let mid = tris.len()/2;
            tris.select_nth_unstable_by(mid, |a,b| {
                let center = |t: &[Vec3;3]| t[0][axis] + t[1][axis] + t[2][axis];
                center(a).total_cmp(&center(b))
            });
            let (l, r) = tris.split_at_mut(mid);
            partition(l, nodes, first);
            partition(r, nodes, first + mid);
        }
        nodes[root].skip = nodes.len();
    }
    let mut corners = corners;
    let mut nodes = Vec::new();
    partition(&mut corners, &mut nodes, 0);
    // Adjacent triangles can share a follicle. Both position and hair
    // vector must be bit-identical, including at split normals and seams.
    let mut recent = vec![None; 2048];
    for (i,v) in skin.iter_mut().enumerate() {
        if !band.contains(&v.p[1]) { continue; }
        let (p, hair) = (Vec3::from_array(v.p), Vec3::from_array(v.groom));
        let mut set = |v: &mut Vertex, groom: [f32;3]| {
            if let Some(stream) = released.as_mut() {
                if v.groom.map(f32::to_bits) != groom.map(f32::to_bits) {
                    stream.push(i as u32);
                    stream.extend(v.groom.map(f32::to_bits));
                }
            }
            v.groom = groom;
        };
        let reach = hair.length();
        if reach == 0. || p.cmplt(low - reach).any() || p.cmpgt(high + reach).any() { continue; }
        let key = (v.p.map(f32::to_bits), v.groom.map(f32::to_bits));
        let [x,y,z] = key.0;
        let slot = ((x ^ y.rotate_left(13) ^ z.rotate_left(24)).wrapping_mul(0x9e3779b9) >> 21) as usize;
        if let Some((input, result)) = recent[slot] {
            if input == key { set(v,result); continue; }
        }
        // Where along the hair (0 at the follicle, 1 at the tip) it first meets the ear.
        let mut met = f32::INFINITY;
        let tip = p + hair;
        let (lo, hi) = (p.min(tip), p.max(tip));
        let mut index = 0;
        while index < nodes.len() {
            let node = &nodes[index];
            if lo.cmpgt(node.high).any() || hi.cmplt(node.low).any() {
                index = node.skip;
                continue;
            }
            index += 1;
            if node.skip != index { continue; }
            for [a, b, c] in &corners[node.first..node.end] {
                let (ab, ac) = (*b - *a, *c - *a);
                let h = hair.cross(ac);
                let det = ab.dot(h);
                if det.abs() < 1e-12 { continue; }
                let s = p - *a;
                let u = s.dot(h) / det;
                let q = s.cross(ab);
                let w = hair.dot(q) / det;
                let t = ac.dot(q) / det;
                if u >= 0. && w >= 0. && u + w <= 1. && t > 0. && t < met { met = t; }
            }
        }
        // Skin that lies further out than the ear is not under it.
        if p.z.abs() < ear_at(p) {
            for step in 1..=STEPS {
                let t = step as f32 / STEPS as f32;
                let at = p + t * hair;
                if at.z.abs() > ear_at(at) { met = met.min(t - 1. / STEPS as f32); break; }
            }
        }
        // A hair pressed at its follicle keeps a stub: no hair at all would read as bare skin and lose
        // the colour of the coat.
        if met <= 1. { set(v,(hair * (PRESSED * met.max(0.02))).to_array()); }
        recent[slot] = Some((key, v.groom));
    }
}
/// How much of the way to the ear pressed hair is left to run. The guard hairs grown from this
/// groom reach up to 1.9 times its length (`guard_hairs`), and they too have to end under the ear.
const PRESSED: f32 = 0.45;

// Guard hairs sit above the dense shell undercoat. Seeded area sampling
// keeps the number of roots independent of marching-tetrahedron slivers.
pub fn guard_hairs(skin: &[Vertex]) -> Vec<Vertex> {
    guard_samples(skin.len(), |i| &skin[i])
}

pub(crate) fn guard_samples<'a>(count: usize, at: impl Fn(usize) -> &'a Vertex) -> Vec<Vertex> {
    let mut out = Vec::new();
    let mut state = 1729u32;
    let mut random = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        (state >> 8) as f32 / 16777216.
    };
    for i in (0..count / 3).map(|i| 3*i) {
        let tri = [at(i), at(i+1), at(i+2)];
        let a = Vec3::from_array(tri[0].p);
        let b = Vec3::from_array(tri[1].p);
        let c = Vec3::from_array(tri[2].p);
        let lid = tri[0].eye_uv_side[2] == 2.5;
        let is_ear = matches!(tri[0].eye_uv_side[2], -1.5 | -1.25);
        if tri[0].eye_uv_side[2] == -1.5 {
            let avg_u: f32 = tri.iter().map(|corner| corner.eye_uv_side[1]).sum::<f32>() / 3.;
            let avg_inside: f32 = tri.iter().map(|corner| (std::f32::consts::TAU * corner.eye_uv_side[0]).sin()).sum::<f32>() / 3.;
            if avg_u > 0.24 && avg_inside > -0.10 { continue; }
        }
        let density = if lid {
            4400. + 11000. * tri[0].twitch[1].abs().min(0.045) / 0.045
        } else if is_ear {
            3200.
        } else {
            4400.
        };
        let count = ((b - a).cross(c - a).length() * density + random()) as usize;
        for _ in 0..count {
            let u = random().sqrt();
            let w = u * random();
            let root = a * (1. - u) + b * (u - w) + c * w;
            let mut v = *tri[0];
            v.twitch = (Vec3::from_array(tri[0].twitch) * (1. - u)
                + Vec3::from_array(tri[1].twitch) * (u - w)
                + Vec3::from_array(tri[2].twitch) * w)
                .to_array();
            let weights = [1. - u, u - w, w];
            // The ear turns around its base; a shaft on the fold needs the
            // interpolated head/ear weight of its follicle.
            if matches!(v.bind[1] as usize, 4 | 5)
                && tri.iter().all(|corner| corner.bind[..2] == v.bind[..2])
            {
                v.bind[2] = tri.iter().zip(weights).map(|(corner, w)| corner.bind[2] * w).sum();
            }
            let interp = |attr: fn(&Vertex) -> [f32; 3]| -> Vec3 {
                tri.iter()
                    .zip(weights)
                    .map(|(v, k)| k * Vec3::from_array(attr(v)))
                    .sum()
            };
            let n = interp(|v| v.n).normalize_or_zero();
            let chart = interp(|v| v.chart);
            // The shaft and its follicle share the same live motion mask.
            v.chart_n = interp(|v| v.chart_n).to_array();
            let groom = interp(|v| v.groom);
            if groom.length_squared() < 1e-8 {
                continue;
            }
            let side = n.cross(groom).normalize_or_zero();
            let width = (0.00048 + 0.0006 * random()) * if lid { 0.51 } else { 1. };
            if v.eye_uv_side[2] == -1.5 {
                v.eye_uv_side[1] = interp(|v| v.eye_uv_side).y;
            }
            if lid || v.eye_uv_side[2] == -1.25 || tri.iter().all(|corner| corner.eye_uv_side[2] >= 3.) {
                v.eye_uv_side = interp(|v| v.eye_uv_side).to_array();
            }
            let length = if is_ear { 0.92 + 0.34 * random() } else { 1.06 + 0.82 * random() };
            let variation = 0.90 + 0.15 * random();
            let base = interp(|v| v.c) * variation;
            let drift = (random() - 0.5) * if is_ear { 0.14 } else { 0.28 };
            let arch = if is_ear { 0.08 } else { 0.26 };
            // Raise the shaft out of the undercoat, then sweep its tip back.
            for (offset, t) in [
                (-1., 0.),
                (1., 0.),
                (-0.52, 0.58),
                (1., 0.),
                (0.52, 0.58),
                (-0.52, 0.58),
                (-0.52, 0.58),
                (0.52, 0.58),
                (0., 1.),
            ] {
                let mut h = v;
                h.n = n.to_array();
                h.groom = groom.to_array();
                let bow = groom.length() * (arch * n * t * (1. - t) + side * drift * t * t);
                h.p = (root + width * offset * side + bow).to_array();
                h.chart = (chart + width * offset * side + bow).to_array();
                h.c = (base * (0.82 + 0.22 * t)).to_array();
                h.tip = t * length;
                out.push(h)
            }
        }
    }
    out
}

#[cfg(test)]
#[test]
fn sole_tint_and_brush_are_independent() {
    for sample in crate::species::all() {
        let mut m = sample.shape.clone();
        let rig = crate::skeleton::Skeleton::new(&m);
        let foot = &rig.bones[8];
        let point = vec3(foot.base.x + m.hindfoot, 0.025, foot.base.z);
        let mut probe = |brush, tint| {
            m.plantar_brush = brush;
            m.sole_tint = tint;
            let mut v = crate::model::vertex(point, -Vec3::Y, Vec3::ONE);
            groom(&mut v, &rig, &m, false);
            v
        };
        let plain = probe(0., 0.);
        let thick = probe(1.7, 0.);
        let warm = probe(1.7, 1.);
        assert_eq!(plain.c, thick.c);
        assert_eq!(thick.groom, warm.groom);
        assert!(warm.c[2] < thick.c[2] && warm.c[2] >= 0.65);
        assert!(Vec3::from_array(thick.groom).length() > Vec3::from_array(plain.groom).length());
    }
}

#[test]
fn wool_leaves_short_foretoes_and_upper_mantle_independent() {
    for host in crate::species::all() {
        let m = host.shape.clone();
        let rig = crate::skeleton::Skeleton::new(&m);
        for side in [-1.,1.] {
            let wrist = rig.limbs(side)[4].tip;
            let at = |point, wool| {
                let mut shape = m.clone();
                shape.trunk_wool = wool;
                let mut v = crate::model::vertex(point, Vec3::Y, Vec3::ONE);
                groom(&mut v, &rig, &shape, false);
                Vec3::from_array(v.groom)
            };
            let toe = wrist + vec3(0.17,0.,0.);
            let back = vec3(0.,1.,0.10 * side);
            assert!(at(toe,0.32).distance(at(toe,0.)) < 1e-5, "{}",host.id);
            assert!(at(back,0.32).distance(at(back,0.)) > 0.1, "{}",host.id);
        }
    }
}

#[test]
fn nape_and_ruff_turn_without_a_gap() {
    for host in crate::species::all() {
        let mut m = host.shape.clone();
        m.trunk_wool = 0.32;
        let rig = crate::skeleton::Skeleton::new(&m);
        for side in [-1., 1.] {
            // Walk the upper shoulder from the spine towards the cheek.
            let mut last: Option<Vec3> = None;
            for i in 0..=100 {
                let t = i as f32 / 100.;
                let point = vec3(0.42 + 0.14 * t, 1.15 - 0.10 * t, side * m.chest_width * t);
                let n = vec3(0., 1. - t, side * t).normalize();
                let mut v = crate::model::vertex(point, n, Vec3::ONE);
                groom(&mut v, &rig, &m, false);
                let hair = Vec3::from_array(v.groom);
                assert!(hair.length() > 0.6 * m.trunk_wool, "{} {i} {hair:?}", host.id);
                if let Some(prev) = last {
                    assert!(hair.distance(prev) < 0.025, "{} {i} {hair:?}", host.id);
                }
                last = Some(hair);
            }
        }
    }
}
