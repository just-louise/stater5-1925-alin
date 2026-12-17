pub const EPS: f64 = 1e-6;

pub type Mat2 = [[f64; 2]; 2];
pub type Vec3 = [f64; 3];

/// PROGRAM 8 (Minggu 10): Periksa syarat subruang pada sampel.
///
/// `in_set` adalah aturan keanggotaan himpunan bagian dari R^3.
/// Kembalikan `true` hanya jika ketiga syarat terpenuhi pada sampel:
/// 1. vektor nol anggota himpunan,
/// 2. untuk setiap pasangan sampel yang anggota, u + v juga anggota,
/// 3. untuk setiap skalar dan sampel yang anggota, k * u juga anggota.
///
/// Sampel yang bukan anggota diabaikan. Skalar `NaN` atau ±∞ membuat hasil `false`.
/// Hasil `true` hanya berlaku untuk sampel yang diperiksa.
pub fn is_subspace_under_samples(
    in_set: impl Fn(Vec3) -> bool,
    samples: &[Vec3],
    scalars: &[f64],
) -> bool {
    if !scalars.iter().all(|k| k.is_finite()) || !in_set([0.0; 3]) {
        return false;
    }
    let members: Vec<Vec3> = samples.iter().copied().filter(|&s| in_set(s)).collect();
    let scaled_ok = members
        .iter()
        .all(|u| scalars.iter().all(|&k| in_set(u.map(|x| k * x))));
    // Pasangan (u, v) mencakup u == v dan anggota yang berbeda.
    let sums_ok = members
        .iter()
        .all(|u| members.iter().all(|v| in_set([u[0] + v[0], u[1] + v[1], u[2] + v[2]])));
    scaled_ok && sums_ok
}

fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// PROGRAM 10 (Minggu 12): Ortogonalisasi dan normalisasi Gram-Schmidt di R^3.
///
/// Kembalikan `[e1, e2, e3]` yang ortonormal dan menjangkau ruang yang sama
/// dengan vektor input, dengan `e1` sejajar `v1` dan `span(e1, e2) = span(v1, v2)`.
/// Tanda tiap vektor basis bebas.
/// Kembalikan `None` jika ada residual yang normanya <= EPS atau ada masukan
/// yang tidak berhingga.
pub fn gram_schmidt_3d(v1: Vec3, v2: Vec3, v3: Vec3) -> Option<[Vec3; 3]> {
    if ![v1, v2, v3].iter().flatten().all(|x| x.is_finite()) {
        return None;
    }
    let mut basis: Vec<Vec3> = Vec::with_capacity(3);
    for v in [v1, v2, v3] {
        let mut u = v;
        for e in &basis {
            let p = dot(u, *e);
            u = [u[0] - p * e[0], u[1] - p * e[1], u[2] - p * e[2]];
        }
        let norm = dot(u, u).sqrt();
        if norm <= EPS {
            return None;
        }
        basis.push(u.map(|x| x / norm));
    }
    Some([basis[0], basis[1], basis[2]])
}

/// PROGRAM 11 (Minggu 13): Transformasi linear pada vektor, T(v) = A v.
///
/// `col0` dan `col1` adalah kolom pertama dan kedua dari A.
pub fn apply_linear_transform(col0: [f64; 2], col1: [f64; 2], v: [f64; 2]) -> [f64; 2] {
    [
        col0[0] * v[0] + col1[0] * v[1],
        col0[1] * v[0] + col1[1] * v[1],
    ]
}

/// Transformasi linear pada ruang matriks 2 x 2, T(M) = A M B.
///
/// `a`, `m`, `b` disimpan baris per baris: `a[0]` adalah baris pertama A.
/// Perkalian dari kiri (A) dan dari kanan (B) keduanya diterapkan.
pub fn apply_matrix_operator(a: Mat2, m: Mat2, b: Mat2) -> Mat2 {
    let mul = |x: Mat2, y: Mat2| -> Mat2 {
        std::array::from_fn(|i| std::array::from_fn(|j| x[i][0] * y[0][j] + x[i][1] * y[1][j]))
    };
    mul(mul(a, m), b)
}

/// MINGGU 14: Nilai eigen matriks 2 x 2 dari persamaan karakteristik.
///
/// `det(A - lambda I) = lambda^2 - tr(A) lambda + det(A) = 0`.
/// Kembalikan `Some((kecil, besar))` terurut menaik. Diskriminan dalam toleransi
/// EPS dianggap nol. Kembalikan `None` jika nilai eigen kompleks atau masukan tak hingga.
pub fn eigenvalues_2x2(a: Mat2) -> Option<(f64, f64)> {
    if !a.iter().flatten().all(|x| x.is_finite()) {
        return None;
    }
    let tr = a[0][0] + a[1][1];
    let det = a[0][0] * a[1][1] - a[0][1] * a[1][0];
    let disc = tr * tr - 4.0 * det;
    if !tr.is_finite() || !det.is_finite() || !disc.is_finite() || disc < -EPS {
        return None;
    }
    let sqrt_disc = if disc <= EPS { 0.0 } else { disc.sqrt() };
    Some((0.5 * (tr - sqrt_disc), 0.5 * (tr + sqrt_disc)))
}

/// MINGGU 14: Satu vektor basis ruang eigen untuk `lambda`, yaitu penyelesaian
/// tak nol dari `(A - lambda I) x = 0`.
///
/// Kembalikan `None` jika `lambda` bukan nilai eigen dari A.
/// Kelipatan skalar tak nol dari vektor eigen juga merupakan jawaban yang benar.
pub fn eigenspace_basis_2x2(a: Mat2, lambda: f64) -> Option<[f64; 2]> {
    if !lambda.is_finite() || !a.iter().flatten().all(|x| x.is_finite()) {
        return None;
    }
    let (m00, m01) = (a[0][0] - lambda, a[0][1]);
    let (m10, m11) = (a[1][0], a[1][1] - lambda);
    let scale = m00.abs().max(m01.abs()).max(m10.abs()).max(m11.abs());
    if scale <= EPS {
        return Some([1.0, 0.0]);
    }
    let det_m = m00 * m11 - m01 * m10;
    if !det_m.is_finite() || det_m.abs() > EPS * scale.max(1.0) {
        return None;
    }
    if m00.hypot(m01) >= m10.hypot(m11) {
        Some([-m01, m00])
    } else {
        Some([-m11, m10])
    }
}

/// MINGGU 14: Periksa apakah `v` bukan nol adalah vektor eigen untuk `lambda`.
///
/// Syaratnya `||v|| > EPS` dan `||A v - lambda v|| <= tol * ||v||`.
/// Di atas ambang norma tersebut, toleransi residu bersifat relatif terhadap
/// skala vektor. Kembalikan `false` jika ada masukan yang tidak berhingga
/// atau jika `tol < 0`.
pub fn verify_eigenvector(a: Mat2, lambda: f64, v: [f64; 2], tol: f64) -> bool {
    if !lambda.is_finite()
        || !tol.is_finite()
        || tol < 0.0
        || !v[0].is_finite()
        || !v[1].is_finite()
        || !a.iter().flatten().all(|x| x.is_finite())
    {
        return false;
    }
    let max_abs = v[0].abs().max(v[1].abs());
    if max_abs == 0.0 {
        return false;
    }
    let u = [v[0] / max_abs, v[1] / max_abs];
    let u_norm = u[0].hypot(u[1]);
    if max_abs <= EPS && u_norm * max_abs <= EPS {
        return false;
    }
    let w = [u[0] / u_norm, u[1] / u_norm];
    let r0 = a[0][0] * w[0] + a[0][1] * w[1] - lambda * w[0];
    let r1 = a[1][0] * w[0] + a[1][1] * w[1] - lambda * w[1];
    r0.is_finite() && r1.is_finite() && r0.hypot(r1) <= tol
}

#[cfg(test)]
mod tests;
