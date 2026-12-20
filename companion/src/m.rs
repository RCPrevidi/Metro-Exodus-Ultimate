//! Small maths in the game's own convention: a bone's quaternion (x y z w) turns a vector as the CONJUGATE of the usual
//! formula (checked against the arm lengths), so everything here goes through `rot`.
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
/// bone space -> parent space
pub fn rot(q: Q, v: V3) -> V3 { r(conj(q), v) }
/// parent space -> bone space
pub fn unrot(q: Q, v: V3) -> V3 { r(q, v) }
fn qm(a: Q, b: Q) -> Q {
    [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]
}
/// parent * child, both in the game's convention
pub fn chain(p: Q, c: Q) -> Q { conj(qm(conj(p), conj(c))) }
