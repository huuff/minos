//! Ariadne's thread, kept taut: a chain of wall corners from the spool to
//! Theseus. When its last straight piece would cut through a wall it wraps the
//! corner it swept into; when Theseus swings back past that corner it unwraps.

use bevy::math::Vec2;

use crate::geom::{cross, sign};
use crate::labyrinth::Labyrinth;

/// A point the thread is held at: the spool, or a corner it bends round.
#[derive(Clone, Copy, Debug)]
pub struct Knot {
    pub at: Vec2,
    /// Which way the thread turns here: 1 or -1 (0 at the spool).
    turn: i8,
}

pub struct Thread {
    /// The spool, then the wall corners the thread is wrapped around.
    pub knots: Vec<Knot>,
}

fn in_triangle(c: Vec2, a: Vec2, b: Vec2, d: Vec2) -> bool {
    let (s1, s2, s3) = (cross(a, b, c), cross(b, d, c), cross(d, a, c));
    (s1 >= 0.0 && s2 >= 0.0 && s3 >= 0.0) || (s1 <= 0.0 && s2 <= 0.0 && s3 <= 0.0)
}

impl Thread {
    pub fn new(spool: Vec2) -> Self {
        Thread { knots: vec![Knot { at: spool, turn: 0 }] }
    }

    /// Theseus' belt moved from `prev` to `cur`: unwrap and wrap corners as needed.
    pub fn update(&mut self, lab: &Labyrinth, prev: Vec2, cur: Vec2) {
        // Unwrap: the thread straightens once Theseus swings back past the last corner.
        while self.knots.len() >= 2 {
            let c = self.knots[self.knots.len() - 1];
            let a = self.knots[self.knots.len() - 2];
            if sign(cross(a.at, c.at, cur)) == -c.turn {
                self.knots.pop();
            } else {
                break;
            }
        }
        // Wrap: if the last piece now cuts through a wall, catch it on a corner.
        for _ in 0..8 {
            let p = self.knots[self.knots.len() - 1].at;
            if !lab.blocked(p, cur) {
                break;
            }
            // The corner it swept into lies in the triangle (pivot, before,
            // after); take the first one met when turning from the old direction.
            let mut best = None;
            let mut best_score = f32::INFINITY;
            for &c in &lab.corners {
                if c == p || !in_triangle(c, p, prev, cur) {
                    continue;
                }
                let dot = (prev - p).dot(c - p);
                let angle = cross(p, prev, c).atan2(dot).abs();
                if angle < best_score {
                    best_score = angle;
                    best = Some(c);
                }
            }
            if best.is_none() {
                // Fallback for big jumps: a corner both ends can see, closest to the line.
                for &c in &lab.corners {
                    if lab.blocked(p, c) || lab.blocked(c, cur) {
                        continue;
                    }
                    let score = cross(p, cur, c).abs();
                    if score < best_score {
                        best_score = score;
                        best = Some(c);
                    }
                }
            }
            let Some(best) = best else { break };
            let turn = sign(cross(p, best, cur));
            self.knots.push(Knot { at: best, turn: if turn == 0 { 1 } else { turn } });
        }
    }

    /// The walls changed: pull the thread taut again, by running its end along
    /// where it lay. Each straight piece is swept in small steps from where it
    /// started, so the corner it started at is the first one it can catch on.
    pub fn retighten(&mut self, lab: &Labyrinth, end: Vec2) {
        let lay: Vec<Vec2> = self.points(end).collect();
        self.knots.truncate(1);
        for piece in lay.windows(2) {
            let (from, to) = (piece[0], piece[1]);
            let steps = (from.distance(to) / 2.0).ceil().max(1.0);
            for i in 1..=steps as i32 {
                self.update(lab, from, from.lerp(to, i as f32 / steps));
            }
        }
    }

    /// Every point of the thread, ending at `end` (Theseus' belt).
    pub fn points(&self, end: Vec2) -> impl Iterator<Item = Vec2> + '_ {
        self.knots.iter().map(|k| k.at).chain(std::iter::once(end))
    }

    /// Every straight piece of the thread, ending at `end`.
    pub fn segments(&self, end: Vec2) -> Vec<(Vec2, Vec2)> {
        let points: Vec<Vec2> = self.points(end).collect();
        points.windows(2).map(|w| (w[0], w[1])).collect()
    }
}
