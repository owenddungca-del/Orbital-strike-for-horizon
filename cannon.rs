//! Strike patterns. Pure Rust, no game calls.
//! The numbers are my own, not copied from the datapack.

#[derive(Clone, Copy, Debug)]
pub struct Tnt {
    pub pos: [f64; 3],
    pub fuse: u32, // ticks, 20 = 1 second
}

/// Rings of TNT above the target.
pub fn nuke(t: [f64; 3]) -> Vec<Tnt> {
    let y = t[1] + 40.0;
    let mut out = vec![Tnt { pos: [t[0], y, t[2]], fuse: 80 }];
    for ring in 1..=6u32 {
        let r = f64::from(ring) * 4.0;
        let n = ring * 8;
        for i in 0..n {
            let a = std::f64::consts::TAU * f64::from(i) / f64::from(n);
            out.push(Tnt { pos: [t[0] + r * a.cos(), y, t[2] + r * a.sin()], fuse: 80 });
        }
    }
    out
}

/// A column of TNT from the target downward, to drill a shaft.
pub fn stab(t: [f64; 3], bottom: f64) -> Vec<Tnt> {
    let mut out = Vec::new();
    let mut y = t[1];
    while y > bottom {
        out.push(Tnt { pos: [t[0], y, t[2]], fuse: 20 });
        y -= 2.0;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counts() {
        assert_eq!(nuke([0.0, 64.0, 0.0]).len(), 169);
        assert_eq!(stab([0.0, 64.0, 0.0], -64.0).len(), 64);
    }
}
