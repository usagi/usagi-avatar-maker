//! The upright T-pose for the Humanoid rig.
//!
//! The rabbit is generated crouching on four feet. Here its bones are turned
//! until the spine stands, the hind limbs hang straight and the forelimbs
//! reach sideways with the palms down, and the skin follows by its weights.
//! Unity's Humanoid also wants bones that the crouching skeleton lacks: a root
//! at the pelvis and the shoulders. They carry no skin.
use glam::{Mat4, Quat, Vec3};

pub struct Stance {
    /// Name, parent (-1 for the root), base and tip, in model units.
    pub bones: Vec<(String, i32, Vec3, Vec3)>,
    /// Unity's human bone names with the bones that play them.
    pub human: Vec<(String, String)>,
    /// Where each bone of the crouching skeleton went, and its index among `bones`.
    pub matrices: Vec<Mat4>,
    /// Where the skin that each of those bones carries went. The thigh's differs from its bone's:
    /// the thigh is modelled as a plate of muscle that lies in the fore-and-aft plane of the
    /// crouching rabbit, while its bone leans outwards from the hip joint to the knee. With the
    /// bone hung straight down the plate would lean instead, its upper end standing off the
    /// pelvis, so the plate is turned about the middle of the bone until it hangs along it.
    pub skin: Vec<Mat4>,
    pub index: Vec<u32>,
}

impl Stance {
    /// How each of `bones` turns to bring the rabbit from the T-pose back to the crouch it was
    /// generated in. The bones added for Unity turn with what they are part of, the root with
    /// the pelvis and a shoulder with the chest that is its parent: left unturned, they would
    /// hold the start of the spine and the shoulder joints where they were in the T-pose.
    ///
    /// A bone turns back by what placed its skin, which for the thigh is not what placed the bone
    /// (see `skin`). Turned back as its bone was, the thigh's plate of muscle would lean out from
    /// the trunk by the angle it was turned to hang along the bone, and the crouching rabbit
    /// would hold its thighs out like a frog. Turned back as its skin was, the plate lies along
    /// the trunk as it was generated; the knee then comes nearer the middle than it was.
    pub fn back(&self) -> Vec<Quat> {
        let mut back = vec![Quat::IDENTITY; self.bones.len()];
        for (i, stood) in self.skin.iter().enumerate() {
            back[self.index[i] as usize] = stood.inverse().to_scale_rotation_translation().1;
        }
        let own: Vec<usize> = self.index.iter().map(|&i| i as usize).collect();
        for j in 0..back.len() {
            if own.contains(&j) { continue; }
            back[j] = if self.bones[j].1 < 0 { back[own[0]] } else { back[self.bones[j].1 as usize] };
        }
        back
    }
}

/// Turn `from` onto `to` and, about `to`, the side axis `side` onto `side_to`.
fn aim(from: Vec3, side: Vec3, to: Vec3, side_to: Vec3) -> Quat {
    let (from, to) = (from.normalize(), to.normalize());
    let swing = Quat::from_rotation_arc(from, to);
    let across = |v: Vec3| (v - to * to.dot(v)).normalize_or_zero();
    let (now, want) = (across(swing * side), across(side_to));
    let twist = to.dot(now.cross(want)).atan2(now.dot(want));
    Quat::from_axis_angle(to, twist) * swing
}

const FORELIMB: [usize; 6] = [9, 10, 11, 15, 16, 17];

/// Minimum standing midline toe clearance and minimum hip joint lateral offset.
const CLEAR: f32 = 0.058;
const MIN_HIP_Z: f32 = 0.152;

/// `bones`: parent, base and tip of the 37 bones of `Skeleton::new`, with `names` from `package::bone_names`.
pub fn stand(bones: &[(usize, Vec3, Vec3)], names: &[String], wool: f32) -> Stance {
    let wool = wool.clamp(0., 1.);
    // The skin of the upright rabbit is made where the bones stand, as one surface around all the
    // masses. Keep inner toes cleanly separated across the midline and hips wide enough that
    // inner thighs never fuse or stretch webs during walking/sitting motions.
    // Bones 19 to 22 are the toes of the hind foot on the side of negative z.
    let inner = |at: &dyn Fn(usize) -> (Vec3, Vec3)| (19..=22).map(|i| { let (base, tip) = at(i); (-base.z).min(-tip.z) }).fold(f32::MAX, f32::min);
    let straight = stand_apart(bones, names, 0., wool);
    let hung = |i: usize| (straight.matrices[i].transform_point3(bones[i].1), straight.matrices[i].transform_point3(bones[i].2));
    let hip_z = straight.matrices[6].transform_point3(bones[6].1).z.abs();
    let short = (CLEAR - inner(&hung)).max(MIN_HIP_Z - hip_z).max(0.015);
    stand_apart(bones, names, short, wool)
}

/// `apart`: how far each hind limb is moved outwards at the hip.
fn stand_apart(bones: &[(usize, Vec3, Vec3)], names: &[String], apart: f32, wool: f32) -> Stance {
    let mut matrices = vec![Mat4::IDENTITY; bones.len()];
    for (i, &(parent, base, tip)) in bones.iter().enumerate() {
        let before = if parent == i { Mat4::IDENTITY } else { matrices[parent] };
        let side = base.z.signum();
        // Direction of the bone and of its side axis in the T-pose; None follows the parent.
        let target = match i {
            0 | 1 => Some((Vec3::Y, Vec3::Z)),
            2 => Some((Vec3::new(0.25, 1., 0.), Vec3::Z)),
            // The head keeps looking ahead.
            3 => Some((tip - base, Vec3::Z)),
            6 | 7 | 12 | 13 => Some((-Vec3::Y, Vec3::Z)),
            // The hind foot stays as it stood on the ground.
            8 | 14 => Some((tip - base, Vec3::Z)),
            // Forelimbs reach sideways. The side axis of the crouching limb turns back, which leaves the palm down.
            _ if FORELIMB.contains(&i) => Some((Vec3::Z * side, -Vec3::X)),
            18 => Some((Vec3::new(-0.88, 0.47, 0.), Vec3::Z)),
            _ => None,
        };
        let turn = match target {
            // A bone without length has no direction to turn (the tail of an animal that shows none).
            Some(_) if tip.distance_squared(base) < 1e-12 => Quat::IDENTITY,
            Some((to, side_to)) => {
                let side_axis = if FORELIMB.contains(&i) { Vec3::Z * side } else { Vec3::Z };
                aim(before.transform_vector3(tip - base), before.transform_vector3(side_axis), to, side_to)
            }
            None => Quat::IDENTITY,
        };
        let at = before.transform_point3(base);
        let aside = if matches!(i, 6 | 12) {
            Vec3::new(-0.085, 0.035, side * apart)
        } else if matches!(i, 9 | 15) {
            let chest_top = matrices[1].transform_point3(bones[1].2);
            Vec3::new(
                (chest_top.x + (at.x - chest_top.x) * 0.15) - at.x,
                (chest_top.y - 0.085).min(at.y) - at.y,
                side * (0.025 + 0.055 * wool),
            )
        } else if i == 18 && tip.distance_squared(base) > 1e-12 {
            let (pelvis_base, pelvis_tip) = (matrices[0].transform_point3(bones[0].1), matrices[0].transform_point3(bones[0].2));
            let pelvis_len = (pelvis_tip.y - pelvis_base.y).max(0.1);
            let sacrum_y = pelvis_base.y + (pelvis_len * 0.16).max(0.065);
            let sacrum_x = pelvis_base.x - (pelvis_len * 0.65).clamp(0.32, 0.44) - 0.08 * wool;
            Vec3::new(sacrum_x.min(at.x) - at.x, sacrum_y.max(at.y) - at.y, 0.)
        } else {
            Vec3::ZERO
        };
        matrices[i] = Mat4::from_translation(at + aside) * Mat4::from_quat(turn) * Mat4::from_translation(-at) * before;
    }
    let posed = |i: usize| (matrices[i].transform_point3(bones[i].1), matrices[i].transform_point3(bones[i].2));
    let (pelvis, waist) = posed(0);
    let mut out = vec![("Hips".to_string(), -1, pelvis, pelvis.lerp(waist, 0.3))];
    for (i, &(parent, ..)) in bones.iter().enumerate() {
        let (mut base, tip) = posed(i);
        let name = if i == 0 { "Spine".to_string() } else { names[i].clone() };
        // The spine turns a little above the pelvis; thighs and tail hang from the pelvis itself.
        if i == 0 { base = base.lerp(tip, 0.3); }
        let parent = match i {
            0 | 6 | 12 | 18 => 0,
            9 => bones.len() as i32 + 1,
            15 => bones.len() as i32 + 2,
            _ => parent as i32 + 1,
        };
        out.push((name, parent, base, tip));
    }
    let (_, neck) = posed(1);
    for (side, arm) in [("L", 9), ("R", 15)] {
        let (shoulder, _) = posed(arm);
        let base = neck.lerp(shoulder, 0.35) - Vec3::Y * 0.03;
        out.push((format!("Shoulder.{side}"), 2, base, shoulder));
    }
    for (side, foot) in [("L", 8), ("R", 14)] {
        let (heel, toe) = posed(foot);
        let forward = (toe - heel).normalize_or(Vec3::X);
        out.push((format!("Toes.{side}"), foot as i32 + 1, toe, toe + forward * 0.08));
    }
    let mut human: Vec<(String, String)> = ["Hips", "Spine", "Chest", "Neck", "Head"].iter().map(|b| (b.to_string(), b.to_string())).collect();
    for (side, long) in [("L", "Left"), ("R", "Right")] {
        for (h, b) in [("UpperLeg", "Thigh"), ("LowerLeg", "Shin"), ("Foot", "Foot"), ("Toes", "Toes"), ("Shoulder", "Shoulder"), ("UpperArm", "UpperArm"), ("LowerArm", "Forearm"), ("Hand", "Hand")] {
            human.push((format!("{long}{h}"), format!("{b}.{side}")));
        }
    }
    let mut skin = matrices.clone();
    for i in [6, 12] {
        let (_, base, tip) = bones[i];
        let (to_base, to_tip) = posed(i);
        let plate = matrices[i].transform_vector3(Vec3::new(tip.x - base.x, tip.y - base.y, 0.));
        skin[i] = Mat4::from_translation(to_base) * Mat4::from_quat(Quat::from_rotation_arc(plate.normalize(), (to_tip - to_base).normalize())) * Mat4::from_translation(-to_base) * matrices[i];
    }
    Stance { bones: out, human, index: (1..=bones.len() as u32).collect(), matrices, skin }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stance_is_a_t_pose() {
        let m = crate::head_export::preset("mountain");
        let rig = crate::skeleton::Skeleton::new(&m);
        let bones: Vec<_> = rig.bones.iter().map(|b| (b.parent, b.base, b.tip)).collect();
        let stance = stand(&bones, &crate::package::bone_names(), 0.0);
        let bone = |name: &str| stance.bones.iter().find(|b| b.0 == name).unwrap_or_else(|| panic!("{name}"));
        let along = |name: &str| (bone(name).3 - bone(name).2).normalize();
        assert!(along("Spine").dot(Vec3::Y) > 0.999 && along("Chest").dot(Vec3::Y) > 0.999);
        assert!(along("Thigh.L").dot(-Vec3::Y) > 0.999 && along("Shin.R").dot(-Vec3::Y) > 0.999);
        // The innermost hind toes keep at least `CLEAR` from the midline.
        let toe = |i: usize| stance.matrices[i].transform_point3(bones[i].2).z;
        assert!(-toe(19) >= CLEAR - 1e-4 && toe(28) >= CLEAR - 1e-4);
        assert!(along("UpperArm.L").dot(-Vec3::Z) > 0.999 && along("Forearm.R").dot(Vec3::Z) > 0.999);
        // Left is the animal's left: negative z.
        assert!(bone("Hand.L").2.z < bone("Shoulder.L").2.z && bone("Shoulder.L").2.z < 0.);
        assert!(bone("UpperArm.L").2.y < bone("Neck").2.y, "shoulders must sit below the neck base");
        assert!(bone("Tail").2.x < bone("Hips").2.x - 0.30, "tail must sit behind the pelvis surface");
        assert!(bone("Tail").2.y > bone("Thigh.L").2.y, "tail must sit on the sacrum above the hip joints");
        assert!(bone("Toes.L").2.x > bone("Foot.L").2.x + 0.15 && bone("Toes.R").2.x > bone("Foot.R").2.x + 0.15, "toes must sit forward of ankles");
        // Feet under the pelvis, head above the chest, every human bone present, parents resolvable.
        assert!(bone("Foot.L").2.y < bone("Shin.L").2.y && bone("Head").2.y > bone("Chest").3.y - 1e-4);
        for (_, name) in &stance.human { bone(name); }
        assert_eq!(stance.human.len(), 21);
        for (i, b) in stance.bones.iter().enumerate() { assert!(b.1 < stance.bones.len() as i32 && b.1 != i as i32); }
        // Turned back, every bone lies as it did on the crouching rabbit, and each joint is where
        // it was, measured from the pelvis: the turns are passed down from parent to child.
        let back = stance.back();
        // A parent may come later in the list than its child.
        fn place(j: usize, bones: &[(String, i32, Vec3, Vec3)], back: &[Quat]) -> Vec3 {
            let parent = bones[j].1;
            if parent < 0 { return Vec3::ZERO; }
            place(parent as usize, bones, back) + back[parent as usize] * (bones[j].2 - bones[parent as usize].2)
        }
        let at: Vec<Vec3> = (0..stance.bones.len()).map(|j| place(j, &stance.bones, &back)).collect();
        for (i, &(_, base, tip)) in bones.iter().enumerate() {
            let j = stance.index[i] as usize;
            let now = &stance.bones[j];
            if matches!(i, 6 | 12) {
                // The thigh goes back as its skin was placed: its plate of muscle lies fore and aft
                // again, so the bone no longer leans out to the knee.
                let lies = back[j] * (now.3 - now.2);
                assert!(lies.z.abs() < 1e-3 && (lies.truncate().normalize()).dot((tip - base).truncate().normalize()) > 0.9999, "{} lies otherwise", now.0);
                continue;
            }
            assert!((back[j] * (now.3 - now.2)).normalize().dot((tip - base).normalize()) > 0.9999, "{} lies otherwise", now.0);
            // The thighs were moved under the torso, shoulders shifted onto the upper chest,
            // the tail lifted onto the sacrum, and the spine starts above the pelvis.
            if !matches!(i, 0 | 6..=36) {
                assert!((at[j] - at[1]).distance(base - (bones[0].1).lerp(bones[0].2, 0.3)) < 1e-3, "{} is elsewhere", now.0);
            }
        }
        // Bones keep their lengths.
        for (i, &(_, base, tip)) in bones.iter().enumerate().skip(1) {
            let now = &stance.bones[i + 1];
            assert!(((now.3 - now.2).length() - (tip - base).length()).abs() < 1e-4, "{}", now.0);
        }
        // Long-wool breeds widen shoulder anchors and extend the tail base further behind the rump.
        let angora = crate::head_export::preset("angora");
        let arig = crate::skeleton::Skeleton::new(&angora);
        let abones: Vec<_> = arig.bones.iter().map(|b| (b.parent, b.base, b.tip)).collect();
        let names = crate::package::bone_names();
        let bare = stand(&abones, &names, 0.0);
        let woolly = stand(&abones, &names, 1.0);
        let find_b = |s: &Stance, n: &str| s.bones.iter().find(|b| b.0 == n).unwrap().2;
        assert!(find_b(&woolly, "UpperArm.L").z.abs() >= find_b(&bare, "UpperArm.L").z.abs() + 0.05);
        assert!(find_b(&woolly, "Tail").x <= find_b(&bare, "Tail").x - 0.07);
    }
}
