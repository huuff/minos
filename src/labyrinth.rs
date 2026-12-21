//! The labyrinth: a maze of cells around the minotaur's room, as a grid of tiles.

use bevy::math::Vec2;

use crate::consts::*;
use crate::geom::Area;

/// Which tile of the wall drawing goes on a wall: straight runs get the meander
/// band, along the run; corners, junctions and wall ends get the block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WallTile {
    Across = 0,
    Down = 1,
    Block = 2,
}

pub struct Labyrinth {
    /// The maze is `cells` x `cells`.
    pub cells: i32,
    /// Its middle cell.
    pub mid: i32,
    /// Map size in tiles.
    pub tw: i32,
    pub th: i32,
    /// And in pixels.
    pub world: Vec2,
    /// The room's floor, in pixels.
    pub room: Area,
    /// The entrance: a gap in the bottom wall.
    pub gate: Area,
    /// Outside wall corners, nudged 1px into the floor: where a thread can catch.
    pub corners: Vec<Vec2>,
    wall: Vec<bool>,
}

impl Labyrinth {
    /// A new labyrinth, `cells` cells each way. The minotaur's room is the
    /// three cells round the middle in both directions.
    pub fn generate(cells: i32) -> Self {
        let mid = cells / 2;
        let (room_lo, room_hi) = (mid - 1, mid + 1);
        let tw = cells * CELL + 1;
        let th = cells * CELL + 1 + OUTSIDE;
        let room_side = ((room_hi - room_lo + 1) * CELL - 1) as f32 * TILE;
        let room =
            Area::new((room_lo * CELL + 1) as f32 * TILE, (room_lo * CELL + 1) as f32 * TILE, room_side, room_side);
        let mut lab = Labyrinth {
            cells,
            mid,
            tw,
            th,
            world: Vec2::new(tw as f32 * TILE, th as f32 * TILE),
            room,
            gate: Area::new((mid * CELL + 1) as f32 * TILE, (cells * CELL) as f32 * TILE, 3.0 * TILE, TILE),
            corners: Vec::new(),
            // Solid, except the open ground below the bottom wall.
            wall: (0..tw * th).map(|i| i / tw <= cells * CELL).collect(),
        };

        let in_room = |cx: i32, cy: i32| cx >= room_lo && cx <= room_hi && cy >= room_lo && cy <= room_hi;

        // Depth-first maze over every cell outside the room.
        let mut seen: Vec<bool> = (0..cells * cells).map(|i| in_room(i % cells, i / cells)).collect();
        let start = (mid, cells - 1);
        let mut stack = vec![start];
        seen[(start.1 * cells + start.0) as usize] = true;
        lab.carve_cell(start);
        while let Some(&cur) = stack.last() {
            let next: Vec<(i32, i32)> = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .map(|(dx, dy)| (cur.0 + dx, cur.1 + dy))
                .filter(|&(x, y)| x >= 0 && y >= 0 && x < cells && y < cells && !seen[(y * cells + x) as usize])
                .collect();
            if next.is_empty() {
                stack.pop();
                continue;
            }
            let n = next[fastrand::usize(..next.len())];
            seen[(n.1 * cells + n.0) as usize] = true;
            lab.carve_cell(n);
            lab.carve_between(cur, n);
            stack.push(n);
        }

        // The room, with doors on two different sides.
        lab.floor(room_lo * CELL + 1, room_lo * CELL + 1, room_hi * CELL + 3, room_hi * CELL + 3);
        let mut sides = [0, 1, 2, 3];
        fastrand::shuffle(&mut sides);
        for side in &sides[..2] {
            let c = fastrand::i32(room_lo..=room_hi);
            let (inside, outside) = match side {
                0 => ((c, room_lo), (c, room_lo - 1)),
                1 => ((c, room_hi), (c, room_hi + 1)),
                2 => ((room_lo, c), (room_lo - 1, c)),
                _ => ((room_hi, c), (room_hi + 1, c)),
            };
            lab.carve_between(inside, outside);
        }

        // Entrance in the middle of the bottom wall.
        lab.floor(mid * CELL + 1, cells * CELL, mid * CELL + 3, cells * CELL);
        lab.find_corners();
        lab
    }

    fn floor(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
        for y in y0..=y1 {
            for x in x0..=x1 {
                self.wall[(y * self.tw + x) as usize] = false;
            }
        }
    }

    fn carve_cell(&mut self, (cx, cy): (i32, i32)) {
        self.floor(cx * CELL + 1, cy * CELL + 1, cx * CELL + 3, cy * CELL + 3);
    }

    fn carve_between(&mut self, a: (i32, i32), b: (i32, i32)) {
        if a.0 != b.0 {
            let x = a.0.max(b.0) * CELL;
            self.floor(x, a.1 * CELL + 1, x, a.1 * CELL + 3);
        } else {
            let y = a.1.max(b.1) * CELL;
            self.floor(a.0 * CELL + 1, y, a.0 * CELL + 3, y);
        }
    }

    fn inside(&self, tx: i32, ty: i32) -> bool {
        tx >= 0 && ty >= 0 && tx < self.tw && ty < self.th
    }

    /// A wall tile of the map itself.
    fn built(&self, tx: i32, ty: i32) -> bool {
        self.inside(tx, ty) && self.wall[(ty * self.tw + tx) as usize]
    }

    /// Is this tile solid? Everything off the map is.
    pub fn is_wall(&self, tx: i32, ty: i32) -> bool {
        !self.inside(tx, ty) || self.wall[(ty * self.tw + tx) as usize]
    }

    pub fn is_wall_at(&self, p: Vec2) -> bool {
        self.is_wall((p.x / TILE).floor() as i32, (p.y / TILE).floor() as i32)
    }

    pub fn hits_wall(&self, a: &Area) -> bool {
        let x0 = (a.x / TILE).floor() as i32;
        let x1 = ((a.x + a.w - 0.001) / TILE).floor() as i32;
        let y0 = (a.y / TILE).floor() as i32;
        let y1 = ((a.y + a.h - 0.001) / TILE).floor() as i32;
        (y0..=y1).any(|ty| (x0..=x1).any(|tx| self.is_wall(tx, ty)))
    }

    /// Knock down the walls the box overlaps, all but the outer wall. Returns
    /// whether any fell.
    pub fn knock_down(&mut self, a: &Area) -> bool {
        let x0 = ((a.x / TILE).floor() as i32).max(1);
        let x1 = (((a.x + a.w - 0.001) / TILE).floor() as i32).min(self.tw - 2);
        let y0 = ((a.y / TILE).floor() as i32).max(1);
        let y1 = (((a.y + a.h - 0.001) / TILE).floor() as i32).min(self.cells * CELL - 1);
        let mut fell = false;
        for ty in y0..=y1 {
            for tx in x0..=x1 {
                fell |= std::mem::take(&mut self.wall[(ty * self.tw + tx) as usize]);
            }
        }
        if fell {
            self.find_corners();
        }
        fell
    }

    /// Does a wall stand between the two points?
    pub fn blocked(&self, p: Vec2, q: Vec2) -> bool {
        let n = (p.distance(q) * 2.0).ceil() as i32;
        (1..n).any(|i| self.is_wall_at(p + (q - p) * i as f32 / n as f32))
    }

    /// Every wall of the map: its tile, and which drawing goes on it.
    pub fn walls(&self) -> impl Iterator<Item = (i32, i32, WallTile)> + '_ {
        (0..self.th)
            .flat_map(move |ty| (0..self.tw).map(move |tx| (tx, ty)))
            .filter(|&(tx, ty)| self.built(tx, ty))
            .map(|(tx, ty)| (tx, ty, self.wall_tile(tx, ty)))
    }

    fn wall_tile(&self, tx: i32, ty: i32) -> WallTile {
        let (left, right) = (self.built(tx - 1, ty), self.built(tx + 1, ty));
        let (up, down) = (self.built(tx, ty - 1), self.built(tx, ty + 1));
        if left && right && !up && !down {
            WallTile::Across
        } else if up && down && !left && !right {
            WallTile::Down
        } else {
            WallTile::Block
        }
    }

    fn find_corners(&mut self) {
        // [tile offset from this grid point, direction away from that tile]
        const AROUND: [(i32, i32, f32, f32); 4] =
            [(-1, -1, 1.0, 1.0), (0, -1, -1.0, 1.0), (-1, 0, 1.0, -1.0), (0, 0, -1.0, -1.0)];
        let mut corners = Vec::new();
        for vy in 0..=self.th {
            for vx in 0..=self.tw {
                let mut solid = AROUND.iter().filter(|(dx, dy, ..)| self.is_wall(vx + dx, vy + dy));
                // Only outside corners can catch a thread.
                if let (Some(&(_, _, ox, oy)), None) = (solid.next(), solid.next()) {
                    corners.push(Vec2::new(vx as f32 * TILE + ox, vy as f32 * TILE + oy));
                }
            }
        }
        self.corners = corners;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every floor tile of the maze can be walked to from the entrance.
    #[test]
    fn every_floor_tile_is_reachable() {
        for (seed, cells) in (0..40).flat_map(|s| [(s, 11), (s, 15)]) {
            fastrand::seed(seed);
            let lab = Labyrinth::generate(cells);
            let start = (lab.mid * CELL + 2, cells * CELL + 1);
            assert!(!lab.is_wall(start.0, start.1));
            let mut seen = vec![false; (lab.tw * lab.th) as usize];
            let mut todo = vec![start];
            seen[(start.1 * lab.tw + start.0) as usize] = true;
            while let Some((x, y)) = todo.pop() {
                for (nx, ny) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                    if !lab.is_wall(nx, ny) && !seen[(ny * lab.tw + nx) as usize] {
                        seen[(ny * lab.tw + nx) as usize] = true;
                        todo.push((nx, ny));
                    }
                }
            }
            for ty in 0..lab.th {
                for tx in 0..lab.tw {
                    assert!(
                        lab.is_wall(tx, ty) || seen[(ty * lab.tw + tx) as usize],
                        "seed {seed}, {cells} cells: floor at {tx},{ty} is cut off"
                    );
                }
            }
        }
    }

    #[test]
    fn sizes_match_the_mode() {
        let lab = Labyrinth::generate(11);
        assert_eq!((lab.tw, lab.th), (45, 48));
        assert_eq!(lab.room, Area::new(136.0, 136.0, 88.0, 88.0));
        assert_eq!(lab.gate, Area::new(168.0, 352.0, 24.0, 8.0));
        // The gate is a gap, and the room is open floor.
        assert!(!lab.hits_wall(&lab.gate));
        assert!(!lab.hits_wall(&lab.room));
    }

    #[test]
    fn walls_fall_but_not_the_outer_wall() {
        fastrand::seed(2);
        let mut lab = Labyrinth::generate(11);
        let room = lab.room;
        // The room's top wall, where it is solid.
        let tx = (0..11).map(|i| (room.x / TILE) as i32 + i).find(|&tx| lab.is_wall(tx, 16)).unwrap();
        let wall = Area::new(tx as f32 * TILE, 16.0 * TILE, TILE, TILE);
        let corners = lab.corners.len();
        assert!(lab.knock_down(&wall));
        assert!(!lab.hits_wall(&wall));
        assert_ne!(lab.corners.len(), corners, "the thread can catch on the broken ends");
        assert!(!lab.knock_down(&wall), "nothing left to fall");
        // The outer wall stands, the bottom one included.
        for edge in [Area::new(0.0, 0.0, lab.world.x, TILE), Area::new(0.0, 0.0, TILE, 44.0 * TILE)] {
            assert!(!lab.knock_down(&edge));
        }
        let bottom = Area::new(TILE, 44.0 * TILE, 5.0 * TILE, TILE);
        assert!(lab.hits_wall(&bottom) && !lab.knock_down(&bottom) && lab.hits_wall(&bottom));
    }
}
