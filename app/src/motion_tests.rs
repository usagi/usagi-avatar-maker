//! Cross-action regression: sample the same fitted skin, joint chains and
//! dewlap response while changing the proportions of a seated rabbit.
use super::*;
use crate::skeleton::Skeleton;

#[test]
#[ignore = "builds three fitted skins per body and samples all actions at 60 Hz"]
fn motion_matrix() {
    std::thread::scope(|scope| {
        for amount in [0., 0.5, 1.] {
            scope.spawn(move || check_amount(amount));
        }
    });
}

fn check_amount(amount: f32) {
    let all = species::all();
    let mut cases: Vec<_> = all.iter().map(|s| s.shape.clone()).collect();
    for w in [
        species::row(&[0, 0, 0, 0, 0, 1, 0, 0, 1]),
        species::row(&[0, 0, 0, 0, 1, 0, 0, 0, 1]),
        vec![1; all.len()],
    ] {
        cases.push(species::mix(&w).unwrap())
    }
    for (id, m) in cases.iter_mut().enumerate() {
        m.dewlap = amount;
        let rest = Skeleton::new(m);
        let to = rest.crouch(m, m.crouch);
        let mut r = rest.settled(&to);
        let (mut mesh, count, end, carried) = model::generate_posed(m, &rest, Some(&to), false);
        let settled = Settled {
            to: &to,
            carried: &carried,
            pinna_start: end,
            rig: &r,
        };
        groom_geometry(&mut mesh, count, &rest, m, false, end, Some(&settled));
        let wash = wash::Fit::new(&r, m.ear_disc, &mesh[..end], &mesh[end..count]);
        let chin = chin::Fit::new(&r, &mesh[..end], m);
        let doze = doze::Fit::new(&r, &mesh[..count], m);
        r.fit_stretch_sole(&mesh[..count]);
        let drop = stretch_drop(&r, &mesh[..count]);
        let tuck = stretch_tuck(&r, &mesh[..count], drop);
        for (action, n) in [216, 87, 336, 384, 408, 228, 111, 204]
            .into_iter()
            .enumerate()
        {
            let mut last = r.pose(0., 0., 0., 0., false);
            let mut fold = dewlap::Motion::default();
            let mut gap = (0f32, 0, 0);
            let mut low = (1f32, 0, 0);
            let mut jump = (0f32, 0, 0);
            for f in 0..=n {
                let t = f as f32 / 60.;
                let quiet = match action {
                    4 => doze::quiet(t),
                    5 => chin::quiet(t),
                    _ => 0.,
                };
                let mut p = r.pose(t, 0., 0., quiet, false);
                match action {
                    0 => {
                        r.rear(&mut p, t);
                    }
                    1 => r.thump(&mut p, t),
                    2 => {
                        r.wash_fitted(&mut p, t, m.ear_disc, &wash);
                    }
                    3 => {
                        r.stretch(&mut p, t, drop, m.limbs.long_leg, tuck);
                    }
                    4 => {
                        doze.pose(&r, &mut p, t);
                    }
                    5 => {
                        chin.pose(&r, &mut p, t);
                    }
                    6 => r.kick(&mut p, t, m.ear_disc),
                    7 => {
                        r.mount(&mut p, t, amount);
                    }
                    _ => unreachable!(),
                }
                let (offset, _) = fold.step(&r, &p, amount, 1. / 60.);
                assert!(offset.length() <= 0.03501 * amount);
                for (i, b) in r.bones.iter().enumerate() {
                    let tip = p[i].transform_point3(b.tip);
                    let g = p[i]
                        .transform_point3(b.base)
                        .distance(p[b.parent].transform_point3(b.base));
                    let j = tip.distance(last[i].transform_point3(b.tip));
                    assert!(p[i].is_finite());
                    if g > gap.0 {
                        gap = (g, f, i)
                    }
                    if j > jump.0 {
                        jump = (j, f, i)
                    }
                    if i >= 19 && tip.y < low.0 {
                        low = (tip.y, f, i)
                    }
                }
                last = p;
            }
            assert!(
                gap.0 < 1e-4,
                "body {id} fold {amount} action {action} joint {gap:?}"
            );
            assert!(
                low.0 > 0.,
                "body {id} fold {amount} action {action} toes {low:?}"
            );
            println!("matrix {id} {amount} {action} {gap:?} {low:?} {jump:?}");
        }
    }
}
