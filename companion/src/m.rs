pub type V3 = [f32; 3];
pub type Q = [f32; 4];
pub fn add(a: V3, b: V3) -> V3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
pub fn sub(a: V3, b: V3) -> V3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn mul(a: V3, s: f32) -> V3 { [a[0] * s, a[1] * s, a[2] * s] }
pub fn dot(a: V3, b: V3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
pub fn cross(a: V3, b: V3) -> V3 { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
pub fn len(a: V3) -> f32 { dot(a, a).sqrt() }
pub fn fin(a: V3) -> bool { a.iter().all(|x| x.is_finite()) }
fn r(q: Q, v: V3) -> V3 {
    let u = [q[0], q[1], q[2]];
    let t = mul(cross(u, v), 2.0);
    add(add(v, mul(t, q[3])), cross(u, t))
}
pub fn conj(q: Q) -> Q { [-q[0], -q[1], -q[2], q[3]] }
pub fn rot(q: Q, v: V3) -> V3 { r(conj(q), v) }
pub fn unrot(q: Q, v: V3) -> V3 { r(q, v) }
fn qm(a: Q, b: Q) -> Q {
    [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]
}
pub fn chain(p: Q, c: Q) -> Q { conj(qm(conj(p), conj(c))) }

pub fn square_to(a: V3) -> V3 {
    let other = if a[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
    let k = cross(a, other);
    mul(k, 1.0 / len(k))
}

pub fn turn_onto(v: V3, a: V3, b: V3) -> V3 {
    let cos = dot(a, b).clamp(-1.0, 1.0);
    let k = cross(a, b);
    let sin = len(k);
    if sin < 1e-6 {
        if cos > 0.0 { return v; }
        let axis = square_to(a);
        return sub(mul(axis, 2.0 * dot(axis, v)), v);
    }
    let axis = mul(k, 1.0 / sin);
    add(add(mul(v, cos), mul(cross(axis, v), sin)), mul(axis, dot(axis, v) * (1.0 - cos)))
}

pub fn elbow(shoulder: V3, was: V3, hand: V3, upper: f32, fore: f32) -> V3 {
    const NEAR_FULL: f32 = 0.998;
    const ON_LINE: f32 = 0.004;
    let d = len(sub(hand, shoulder));
    if !(d > 1e-6) { return was; }
    let way = mul(sub(hand, shoulder), 1.0 / d);
    if d >= (upper + fore) * NEAR_FULL { return sub(hand, mul(way, fore)); }
    let along = ((upper * upper - fore * fore + d * d) / (2.0 * d)).clamp(-upper, upper);
    let off = (upper * upper - along * along).max(0.0).sqrt();
    let old = sub(sub(was, shoulder), mul(way, dot(sub(was, shoulder), way)));
    let side = if len(old) > ON_LINE { mul(old, 1.0 / len(old)) } else {
        let down = sub([0.0, -1.0, 0.0], mul(way, -way[1]));
        if len(down) > 1e-3 { mul(down, 1.0 / len(down)) } else { square_to(way) }
    };
    add(shoulder, add(mul(way, along), mul(side, off)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unit(v: V3) -> V3 { mul(v, 1.0 / len(v)) }
    fn close(a: V3, b: V3, tol: f32) -> bool { len(sub(a, b)) < tol }
    fn old_turn(v: V3, a: V3, b: V3) -> V3 {
        let k = cross(a, b);
        let c = dot(a, b);
        add(add(mul(v, c), cross(k, v)), mul(k, dot(k, v) / (1.0 + c)))
    }
    fn dirs() -> Vec<V3> {
        let mut out = vec![];
        for i in 0..12 {
            for j in 0..6 {
                let (t, p) = (i as f32 * 0.5236, j as f32 * 0.5236 + 0.1);
                out.push([p.sin() * t.cos(), p.cos(), p.sin() * t.sin()]);
            }
        }
        let opposite: Vec<V3> = out.iter().map(|v| mul(*v, -1.0)).collect();
        out.extend(opposite);
        out
    }

    #[test]
    fn turn_brings_a_onto_b() {
        for a in dirs() { for b in dirs() {
            assert!(close(turn_onto(a, a, b), b, 1e-4), "a {a:?} b {b:?}");
        } }
    }
    #[test]
    fn turn_keeps_length_and_handedness() {
        let (x, y, z) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
        for a in dirs() { for b in dirs() {
            let t = |v| turn_onto(v, a, b);
            assert!((len(t([0.3, -0.7, 0.2])) - len([0.3, -0.7, 0.2])).abs() < 1e-4);
            assert!(close(cross(t(x), t(y)), t(z), 1e-4), "a {a:?} b {b:?}");
        } }
    }
    #[test]
    fn turn_matches_the_old_formula_where_it_was_right() {
        for a in dirs() { for b in dirs() {
            if dot(a, b) < -0.99 { continue; }
            let v = [0.4, 0.1, -0.9];
            assert!(close(turn_onto(v, a, b), old_turn(v, a, b), 1e-4), "a {a:?} b {b:?}");
        } }
    }
    #[test]
    fn turn_opposite_is_a_half_turn_not_a_mirror() {
        let a = unit([0.2, 0.9, -0.1]);
        let b = mul(a, -1.0);
        let (x, y, z) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
        let t = |v| turn_onto(v, a, b);
        assert!(close(t(a), b, 1e-5));
        assert!(close(cross(t(x), t(y)), t(z), 1e-5));
        assert!(!close(cross(mul(x, -1.0), mul(y, -1.0)), mul(z, -1.0), 1e-5));
    }
    #[test]
    fn turn_same_direction_changes_nothing() {
        let a = unit([0.3, -0.2, 0.9]);
        assert_eq!(turn_onto([1.0, 2.0, 3.0], a, a), [1.0, 2.0, 3.0]);
    }

    #[test]
    fn elbow_keeps_both_bone_lengths_in_reach() {
        let (s, up, fo) = ([0.0, 1.4, 0.0], 0.33, 0.31);
        for t in dirs() { for k in 1..10 {
            let d = 0.03 + (up + fo - 0.03) * 0.99 * k as f32 / 10.0;
            let hand = add(s, mul(t, d));
            let e = elbow(s, add(s, [0.05, -0.3, 0.1]), hand, up, fo);
            assert!(fin(e));
            if d > (up - fo).abs() + 1e-3 && d < (up + fo) * 0.998 {
                assert!((len(sub(e, s)) - up).abs() < 1e-4, "upper at d {d}");
                assert!((len(sub(hand, e)) - fo).abs() < 1e-4, "fore at d {d}");
            }
        } }
    }
    #[test]
    fn elbow_bends_to_the_side_it_was_on() {
        let (s, hand) = ([0.0, 1.4, 0.0], [0.0, 1.4, 0.45]);
        for side in [[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 1.0, 0.0]] {
            let was = add(add(s, [0.0, 0.0, 0.2]), mul(side, 0.2));
            let e = elbow(s, was, hand, 0.33, 0.31);
            assert!(dot(sub(e, s), side) > 0.05, "side {side:?} gave {e:?}");
        }
    }
    #[test]
    fn elbow_out_of_reach_stretches_the_upper_arm() {
        let (s, hand) = ([0.0, 1.4, 0.0], [0.0, 1.4, 0.9]);
        let e = elbow(s, [0.1, 1.2, 0.3], hand, 0.33, 0.31);
        assert!(close(e, [0.0, 1.4, 0.59], 1e-5));
    }
    #[test]
    fn elbow_on_the_line_goes_down_and_vertical_arm_stays_finite() {
        let s = [0.0, 1.4, 0.0];
        let e = elbow(s, [0.0, 1.4, 0.2], [0.0, 1.4, 0.4], 0.33, 0.31);
        assert!(e[1] < 1.4);
        let e = elbow(s, [0.0, 1.2, 0.0], [0.0, 1.0, 0.0], 0.33, 0.31);
        assert!(fin(e) && (len(sub(e, s)) - 0.33).abs() < 1e-4);
    }
    #[test]
    fn elbow_degenerate_inputs_stay_finite() {
        let s = [0.0, 1.4, 0.0];
        assert_eq!(elbow(s, [0.1, 1.2, 0.0], s, 0.33, 0.31), [0.1, 1.2, 0.0]);
        assert!(fin(elbow(s, s, [0.0, 1.4, 0.01], 0.33, 0.31)));
        assert_eq!(elbow(s, [0.1, 1.2, 0.0], [f32::NAN, 0.0, 0.0], 0.33, 0.31), [0.1, 1.2, 0.0]);
    }
}
