//! Boxes, points and a few numbers. The y axis points down, as in the drawings.

use bevy::math::Vec2;

/// A box: top-left corner and size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Area {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub fn overlaps(&self, o: &Area) -> bool {
        self.x < o.x + o.w && o.x < self.x + self.w && self.y < o.y + o.h && o.y < self.y + self.h
    }

    pub fn contains(&self, p: Vec2) -> bool {
        p.x >= self.x && p.x < self.x + self.w && p.y >= self.y && p.y < self.y + self.h
    }

    pub fn centre(&self) -> Vec2 {
        Vec2::new(self.x + self.w / 2.0, self.y + self.h / 2.0)
    }
}

/// Which side of the line o->a the point b lies on (and how far).
pub fn cross(o: Vec2, a: Vec2, b: Vec2) -> f32 {
    (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x)
}

/// -1, 0 or 1. (`f32::signum` has no zero.)
pub fn sign(v: f32) -> i8 {
    if v > 0.0 {
        1
    } else if v < 0.0 {
        -1
    } else {
        0
    }
}

/// Does the segment p->q cross the box? (Liang-Barsky clipping)
pub fn segment_hits(p: Vec2, q: Vec2, r: &Area) -> bool {
    let (mut t0, mut t1) = (0.0f32, 1.0f32);
    let d = q - p;
    let checks = [(-d.x, p.x - r.x), (d.x, r.x + r.w - p.x), (-d.y, p.y - r.y), (d.y, r.y + r.h - p.y)];
    for (pp, qq) in checks {
        if pp == 0.0 {
            if qq < 0.0 {
                return false;
            }
            continue;
        }
        let t = qq / pp;
        if pp < 0.0 {
            if t > t1 {
                return false;
            }
            t0 = t0.max(t);
        } else {
            if t < t0 {
                return false;
            }
            t1 = t1.min(t);
        }
    }
    true
}

/// A number somewhere in the range.
pub fn rand((lo, hi): (f32, f32)) -> f32 {
    lo + fastrand::f32() * (hi - lo)
}

/// True this often (0 never, 1 always).
pub fn chance(p: f32) -> bool {
    fastrand::f32() < p
}
