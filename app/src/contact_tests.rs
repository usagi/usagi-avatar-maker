use super::*;

#[test]
fn partial_ears_trail_at_the_tip_and_settle_on_the_skull() {
    let n = species::all().len();
    for (body, face) in [(1, 1), (7, 7), (8, 1), (2, 7)] {
        for pct in [0, 25, 40, 50, 60, 75, 100] {
            let mut w = vec![0; 3 * n];
            w[body] = 100;
            w[n + 1] = 100 - pct;
            w[n + 7] = pct;
            w[2 * n + face] = 100;
            let m = species::design(&w).unwrap();
            let rest = skeleton::Skeleton::new(&m);
            let r = rest.settled(&rest.crouch(&m, m.crouch));
            for (ear, time) in [(5, 2.67), (4, 4.19)] {
                let b = &r.bones[ear];
                let displacement = |t, washing| {
                    let mut p = r.pose(0., 0., 0., 0., false);
                    if washing {
                        r.wash(&mut p, t, m.ear_disc);
                    } else {
                        r.rear(&mut p, t);
                    }
                    let offset = |v| p[ear].transform_point3(v).distance(p[3].transform_point3(v));
                    assert!(offset(b.base) < 1e-5);
                    offset(b.tip) / b.tip.distance(b.base)
                };
                for (action, t) in [(BodyAction::Rear, 0.68), (BodyAction::Wash, time)] {
                    let mut p = r.pose(0., 0., 0., 0., false);
                    match action {
                        BodyAction::Rear => { r.rear(&mut p, t); }
                        _ => { r.wash(&mut p, t, m.ear_disc); }
                    }
                    let flex = pinna_motion::offsets(&r, &p, action, t);
                    let offset = |u| {
                        let mut v: model::Vertex = bytemuck::Zeroable::zeroed();
                        v.bind = [3., ear as f32, 1.];
                        v.eye_uv_side = [0., u, -1.5];
                        v.p = b.base.lerp(b.tip, u).to_array();
                        pinna_motion::point(&v, &p, &flex).distance(skinned(&v, &p))
                    };
                    assert_eq!(offset(0.3), 0.);
                    if pct == 0 || pct == 100 {
                        assert_eq!(offset(1.), 0.);
                    } else {
                        assert!(offset(1.) > offset(0.65) && offset(0.65) > 0.001);
                    }
                }
                for delta in [displacement(1.84, false), displacement(time, true)] {
                    assert!(delta < 0.19);
                    assert_eq!(delta > 0.001, pct > 0 && pct < 100);
                }
                assert!(displacement(3.15, false) < 1e-5);
                assert!(displacement(time + 0.20, true) < 1e-5);
            }
        }
    }
}

// Cross the actual paw edges against the skinned pinna triangles.
// Counts are edge hits, not independent contact patches.
fn crossings(paw: &[[Vec3; 3]], ear: &[[Vec3; 3]]) -> usize {
    let mut hits = 0;
    let mut sorted: Vec<_> = ear
        .iter()
        .map(|&[a, b, c]| (a.min(b).min(c), a.max(b).max(c), a, b - a, c - a))
        .collect();
    sorted.sort_unstable_by(|a, b| a.0.y.total_cmp(&b.0.y));
    let span = sorted.iter().map(|v| v.1.y - v.0.y).fold(0f32, f32::max);
    for tri in paw {
        let [a, b, c] = *tri;
        let lo = a.min(b).min(c);
        let hi = a.max(b).max(c);
        let first = sorted.partition_point(|v| v.0.y < lo.y - span);
        for &(min, max, o, u, v) in &sorted[first..] {
            if min.y > hi.y {
                break;
            }
            if min.cmpgt(hi).any() || max.cmplt(lo).any() {
                continue;
            }
            for (x, y) in [(a, b), (b, c), (c, a)] {
                let d = y - x;
                let h = d.cross(v);
                let det = u.dot(h);
                if det.abs() < 1e-12 {
                    continue;
                }
                let s = x - o;
                let q = s.cross(u);
                let (i, j, t) = (s.dot(h) / det, d.dot(q) / det, v.dot(q) / det);
                if i >= 0. && j >= 0. && i + j <= 1. && t > 0. && t < 1. {
                    hits += 1
                }
            }
        }
    }
    hits
}

#[test]
fn independent_contact() {
    let cases = [
        (7, 7, 7),
        (1, 7, 1),
        (8, 1, 7),
        (7, 8, 8),
        (8, 7, 2),
        (1, 1, 1),
        (5, 7, 2),
        (8, 7, 1),
    ];
    let fractions = [25, 40, 50, 60, 75];
    for ((body, ear, face), mix) in cases
        .into_iter()
        .map(|c| (c, None))
        .chain(fractions.map(|pct| ((1, 7, 7), Some(pct))))
    {
        let (m, r, mesh, end, count) = contact_mesh(body, ear, face, mix);
        let paw: Vec<_> = mesh[..end]
            .chunks_exact(3)
            .filter(|tri| {
                tri.iter().any(|v| {
                    v.bind[..2]
                        .iter()
                        .any(|&k| matches!(k as u8, 16 | 17 | 32..=36))
                })
            })
            .collect();
        let blade: Vec<_> = mesh[end..count]
            .chunks_exact(3)
            .filter(|tri| tri[0].bind[1] == 5.)
            .collect();
        assert!(!paw.is_empty() && !blade.is_empty());
        let neck: Vec<_> = mesh[..end]
            .iter()
            .filter(|v| v.p[1] > 0.6 && (0.15..0.72).contains(&v.p[0]))
            .collect();
        let points: Vec<_> = neck.iter().map(|v| Vec3::from_array(v.p)).collect();
        let (first, indices) = simplify::weld(&points, 1e-5, |_| 0);
        let fit = wash::Fit::new(&r, m.ear_disc, &mesh[..end], &mesh[end..count]);
        let mut gap = 0f32;

        let skull: Vec<_> = mesh[..end]
            .chunks_exact(3)
            .filter(|tri| tri[0].bind[0] == 3. && tri[0].p[2] > 0.)
            .collect();
        let rim: Vec<_> = blade
            .iter()
            .copied()
            .filter(|tri| tri[0].eye_uv_side[1] > 0.52)
            .collect();
        if ear == 7 && face == 1 {
            let cheeks: Vec<_> = mesh[..end]
                .chunks_exact(3)
                .filter(|tri| tri[0].bind[0] == 3.)
                .collect();
            let free: Vec<_> = mesh[end..count]
                .chunks_exact(3)
                .filter(|tri| tri[0].eye_uv_side[1] >= 0.32)
                .collect();
            assert!(!cheeks.is_empty() && !free.is_empty());
            let chin = chin::Fit::new(&r, &mesh[..end], &m);
            let doze = doze::Fit::new(&r, &mesh[..count], &m);
            let drop = stretch_drop(&r, &mesh[..count]);
            let tuck = stretch_tuck(&r, &mesh[..count], drop);
            for (action, n) in [216, 87, 336, 384, 408, 228, 111, 204, 336]
                .into_iter()
                .enumerate()
            {
                let mut hits = 0;
                for frame in (0..=n).step_by(if action == 2 || action == 6 { 3 } else { 12 }) {
                    let t = frame as f32 / 60.;
                    let quiet = match action {
                        4 => doze::quiet(t),
                        5 => chin::quiet(t),
                        _ => 0.,
                    };
                    let mut pose = r.pose(t, 0., 0., quiet, false);
                    match action {
                        0 => {
                            r.rear(&mut pose, t);
                        }
                        1 => r.thump(&mut pose, t),
                        2 => {
                            r.wash_fitted(&mut pose, t, m.ear_disc, &fit);
                        }
                        3 => {
                            r.stretch(&mut pose, t, drop, m.limbs.long_leg, tuck);
                        }
                        4 => {
                            doze.pose(&r, &mut pose, t);
                        }
                        5 => {
                            chin.pose(&r, &mut pose, t);
                        }
                        6 => r.kick(&mut pose, t, m.ear_disc),
                        7 => {
                            r.mount(&mut pose, t, m.dewlap);
                        }
                        _ => {}
                    }
                    let motion = match action {
                        0 => BodyAction::Rear,
                        2 => BodyAction::Wash,
                        _ => BodyAction::Rest,
                    };
                    let flex = pinna_motion::offsets(&r, &pose, motion, t);
                    let local = pose[3].inverse();
                    let posed = |tris: &[&[model::Vertex]]| {
                        tris.iter()
                            .map(|tri| {
                                std::array::from_fn(|i| {
                                    local.transform_point3(pinna_motion::point(&tri[i], &pose, &flex))
                                })
                            })
                            .collect::<Vec<_>>()
                    };
                    let blade = posed(&free);
                    let head = posed(&cheeks);
                    let count = crossings(&head, &blade);
                    if count > 0 {
                        println!("action {action} frame {frame} {count}");
                    }
                    hits += count;
                }
                assert_eq!(hits, 0, "cheek intersections during action {action}");
            }
        }
        let mut head_hits = 0;
        let mut baseline = 0;
        let mut before = 0;
        let mut after = 0;
        let mut sampled = 0;
        let mut opposite = 0;
        let lop = ear == 7 && (body != 1 || mix.is_some());
        let left: Vec<_> = mesh[..end]
            .chunks_exact(3)
            .filter(|tri| {
                lop && tri.iter().any(|v| {
                    v.bind[..2]
                        .iter()
                        .any(|&k| matches!(k as u8, 10 | 11 | 23..=27))
                })
            })
            .collect();
        let other: Vec<_> = mesh[end..count]
            .chunks_exact(3)
            .filter(|tri| lop && tri[0].bind[1] == 4.)
            .collect();
        let mut step = 0f32;
        let mut last = r.pose(0., 0., 0., 0., false);
        let mut max_distance = 0f32;
        for frame in 0..=336 {
            let t = frame as f32 / 60.;
            let mut p = r.pose(0., 0., 0., 0., false);
            let mut raw = p;
            r.wash_fitted(&mut p, t, m.ear_disc, &fit);
            for k in [11, 17, 23, 32] {
                let tip = r.bones[k].tip;
                step = step.max(
                    p[k].transform_point3(tip)
                        .distance(last[k].transform_point3(tip)),
                );
            }
            last = p;
            let flex = pinna_motion::offsets(&r, &p, BodyAction::Wash, t);
            let posed = |tris: &[&[model::Vertex]], pose: &[Mat4]| {
                tris.iter()
                    .map(|tri| std::array::from_fn(|i| pinna_motion::point(&tri[i], pose, &flex)))
                    .collect::<Vec<_>>()
            };
            // Keep the historical pull counts comparable. Check the entire
            // free oscillation separately, including its second reversal.
            if lop {
                for (j, hand, surface) in [(0, &left, &other), (1, &paw, &blade)] {
                    let free = t - wash::START[j] - 1.30;
                    if (0.0..0.38).contains(&free) {
                        assert_eq!(crossings(&posed(hand, &p), &posed(surface, &p)), 0,
                            "released ear {body}/{ear}/{face} {mix:?} at {t}");
                    }
                }
            }
            // The second pull starts 1.52 s after the first one.
            if lop && (169..=248).contains(&frame) {
                opposite += crossings(&posed(&left, &p), &posed(&other, &p));
            }
            if !(78..=156).contains(&frame) || (!lop && frame % 3 != 0) {
                continue;
            }
            for (v, &i) in neck.iter().zip(&indices) {
                gap = gap.max(skinned(v, &p).distance(skinned(neck[first[i as usize]], &p)));
            }
            if ear == 7 && frame % 6 == 0 {
                head_hits += crossings(&posed(&skull, &p), &posed(&rim, &p));
            }
            let surface = posed(&blade, &p);
            r.wash(&mut raw, t, m.ear_disc);
            if ear == 7 && frame % 6 == 0 {
                baseline += crossings(&posed(&skull, &raw), &posed(&rim, &raw));
            }
            before += crossings(&posed(&paw, &raw), &posed(&blade, &raw));
            let hand = posed(&paw, &p);
            let hits = crossings(&hand, &surface);
            after += hits;
            if frame % 3 == 0 {
                sampled += hits;
            }
            if (105..=132).contains(&frame) {
                // An arm that never reaches the ear would also avoid all hits.
                let mut nearest = 1f32;
                for (tri, v) in hand.iter().zip(&paw).step_by(5) {
                    if v[0].bind[0] < 17. {
                        continue;
                    }
                    for e in surface.iter().step_by(7) {
                        nearest = nearest.min(tri[0].distance(e[0]));
                    }
                }
                max_distance = max_distance.max(nearest);
            }
        }
        println!("{body}{ear}{face} {mix:?} neck {gap:.6} head {baseline}->{head_hits} crossings {before}->{after} 20Hz {sampled} opposite {opposite} step {step:.4} hand {max_distance:.4}");
        // A reduction by moving the ear into the cheek is not acceptable.
        assert!(head_hits <= baseline);
        if mix == Some(50) || (body, ear, face) == (5, 7, 2) {
            assert!(sampled < 616 && opposite < before / 10);
        }
        if lop && matches!(body, 7 | 8) {
            if body == 8 {
                assert_eq!((after, opposite), (0, 0), "palm crossed the hanging ear");
            }
            // Preserve both strokes at 60 Hz. Every third frame misses
            // brief forearm contact as the ear slides past the wrist.
            assert!(after == 0 && opposite <= 4, "{after} / {opposite}");
            assert!(after < before / 10);
            assert!(opposite < before / 10);
            assert!(!left.is_empty() && !other.is_empty());
        }
        assert!(gap < 0.0001);
        assert!(after * 2 < before);
        assert!(max_distance < 0.08);
        assert!(step < 0.11);
    }
}

fn contact_mesh(
    body: usize,
    ear: usize,
    face: usize,
    mix: Option<u32>,
) -> (
    model::Morphology,
    skeleton::Skeleton,
    Vec<model::Vertex>,
    usize,
    usize,
) {
    let n = species::all().len();
    let mut w = vec![0; 3 * n];
    w[body] = 1;
    w[n + ear] = 1;
    w[2 * n + face] = 1;
    if (body, ear, face) == (5, 7, 2) {
        w[8] = 1;
        w[n + 1] = 1;
        w[2 * n + 7] = 1;
    }
    if let Some(pct) = mix {
        for row in w.chunks_exact_mut(n) {
            row[1] = 100 - pct;
            row[7] = pct;
        }
    }
    let m = species::design(&w).unwrap();
    let rest = skeleton::Skeleton::new(&m);
    let to = rest.crouch(&m, m.crouch);
    let r = rest.settled(&to);
    let (mut mesh, count, end, carried) = model::generate_posed(&m, &rest, Some(&to), false);
    for (i, v) in mesh[..count].iter_mut().enumerate() {
        let by = if i < end {
            carried[i] as usize
        } else if v.bind[2] < 0.5 {
            3
        } else {
            v.bind[1] as usize
        };
        let x = to[by].transform_point3(Vec3::from_array(v.p));
        v.p = x.to_array();
        if by == 3 && v.bind[1] == 0. {
            v.bind = r.bind(x);
        }
    }
    bind_body(&mut mesh[..end], &carried[..end], &r, CoatFrame::Surface);
    round_axillae(&mut mesh[..end], &r);
    (m, r, mesh, end, count)
}

// Measure absolute edge growth so tiny triangles along the marching
// lattice do not dominate the result through division by a short edge.
#[test]
fn axilla() {
    for (body, ear, face) in [(8, 7, 1), (7, 7, 7), (5, 7, 2)]
        .into_iter()
        .chain((0..9).filter(|&i| i != 7).map(|i| (i, i, i)))
    {
        let (m, r, mesh, end, count) = contact_mesh(body, ear, face, None);
        let fit = wash::Fit::new(&r, m.ear_disc, &mesh[..end], &mesh[end..count]);
        for wash in [true, false] {
            let mut peak = 0f32;
            let mut excess = 0.;
            let mut where_at = (Vec3::ZERO, [0.; 3]);
            for t in if wash {
                [1.45, 1.6, 1.81, 2.1, 3.12, 3.33]
            } else {
                [0.6, 0.9, 1.25, 1.6, 2.4, 3.0]
            } {
                let mut pose = r.pose(0., 0., 0., 0., false);
                if wash {
                    r.wash_fitted(&mut pose, t, m.ear_disc, &fit);
                } else {
                    r.rear(&mut pose, t);
                }
                for tri in mesh[..end].chunks_exact(3) {
                    if !tri.iter().any(|v| {
                        v.bind[..2]
                            .iter()
                            .any(|&b| matches!(b as u8,9..=11|15..=17))
                    }) {
                        continue;
                    }
                    for i in 0..3 {
                        let (a, b) = (&tri[i], &tri[(i + 1) % 3]);
                        let x = Vec3::from_array(a.p);
                        let growth = skinned(a, &pose).distance(skinned(b, &pose))
                            - x.distance(Vec3::from_array(b.p));
                        assert!(growth.is_finite());
                        if growth > peak {
                            peak = growth;
                            where_at = (x, a.bind);
                        }
                        excess += (growth - 0.02).max(0.);
                    }
                }
            }
            println!("ax {body}{ear}{face} {wash} {peak:.4} {excess:.2} {where_at:?}");
            assert!(peak > 0. && peak < 0.16);
            // The inner wrist of the dwarf used to catch on the last
            // chest-weighted edge during a wash (peak growth 0.0776).
            if wash && (body, ear, face) == (2, 2, 2) {
                assert!(peak < 0.073, "wrist growth {peak} at {where_at:?}");
            }
            assert!(excess < if wash { 350. } else { 50. });
        }
    }
}
