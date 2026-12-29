//! Les angles du jeu (EtLibInit, EtSin, EtCos, EtGetAngle, EtGetDist) : en
//! degrés, les sinus et les cosinus lus dans une table au dixième de degré.

/// La valeur du dixième de degré atteint, d'un tour à l'autre.
fn step(degrees: f32) -> i32 {
    let mut a = degrees;
    while a < 0.0 {
        a += 360.0;
    }
    while a >= 360.0 {
        a -= 360.0;
    }
    (a * 10.0) as i32
}

/// Les deux pi du jeu : celui de la table, et celui d'EtGetAngle.
const TABLE_PI: f64 = f64::from_bits(0x4009_21FB_5441_1744);
const PI: f64 = f64::from_bits(0x4009_21FB_0000_0000);

/// EtSin.
pub fn sin(degrees: f32) -> f32 {
    truncated(entry(step(degrees)).sin())
}

/// EtCos.
pub fn cos(degrees: f32) -> f32 {
    truncated(entry(step(degrees)).cos())
}

/// Un double en simple précision, arrondi vers zéro comme sur la PS2.
fn truncated(v: f64) -> f32 {
    let near = v as f32;
    if f64::from(near).abs() > v.abs() { f32::from_bits(near.to_bits() - 1) } else { near }
}

/// L'angle (radians) d'une case de la table.
fn entry(k: i32) -> f64 {
    TABLE_PI * f64::from(k) / 1800.0
}

/// EtGetAngle : la direction de `to` vue de `from`, de 0 à 360 degrés dans le
/// sens inverse des aiguilles d'une montre (y vers le bas).
fn angle(from: (f32, f32), to: (f32, f32)) -> f32 {
    let mut a = (f64::atan2(-f64::from(to.1 - from.1), f64::from(to.0 - from.0)) / PI * 180.0) as f32;
    while a < 0.0 {
        a += 360.0;
    }
    a
}

/// GP_AngleProc2 : un point tourné de `degrees` (sens des aiguilles
/// d'une montre) autour d'un pivot, sa distance multipliée par `scale`.
pub fn turn(point: (i32, i32), pivot: (i32, i32), degrees: i32, scale: f32) -> (f32, f32) {
    let (p, c) = ((point.0 as f32, point.1 as f32), (pivot.0 as f32, pivot.1 as f32));
    let (dx, dy) = (p.0 - c.0, p.1 - c.1);
    let dist = (f64::from(scale) * f64::from(dy * dy + dx * dx).sqrt()) as f32;
    // Le jeu prend l'angle du pivot vu du point, et recule de la distance.
    let a = angle(p, c) - degrees as f32;
    (c.0 - dist * sin(a + 90.0), c.1 + dist * sin(a))
}
