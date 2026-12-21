//! Tiny pixel font, just the letters we need, and the plaques text sits on.

use crate::consts::*;
use crate::geom::Area;

/// The rows of a letter, top to bottom: `#` is ink.
fn glyph(ch: char) -> &'static [&'static str] {
    match ch {
        // 5 rows, mostly 3 wide.
        'A' => &["###", "#.#", "###", "#.#", "#.#"],
        'C' => &["###", "#..", "#..", "#..", "###"],
        'D' => &["##.", "#.#", "#.#", "#.#", "##."],
        'E' => &["###", "#..", "##.", "#..", "###"],
        'H' => &["#.#", "#.#", "###", "#.#", "#.#"],
        'I' => &["###", ".#.", ".#.", ".#.", "###"],
        'M' => &["#...#", "##.##", "#.#.#", "#...#", "#...#"],
        'N' => &["#..#", "##.#", "#.##", "#..#", "#..#"],
        'O' => &["###", "#.#", "#.#", "#.#", "###"],
        'P' => &["###", "#.#", "###", "#..", "#.."],
        'R' => &["##.", "#.#", "##.", "#.#", "#.#"],
        'S' => &["###", "#..", "###", "..#", "###"],
        'T' => &["###", ".#.", ".#.", ".#.", ".#."],
        'U' => &["#.#", "#.#", "#.#", "#.#", "###"],
        'W' => &["#...#", "#...#", "#.#.#", "#.#.#", ".#.#."],
        'Y' => &["#.#", "#.#", ".#.", ".#.", ".#."],
        ' ' => &["...", "...", "...", "...", "..."],
        // Greek capitals for the title, 7 rows tall so omega and sigma have
        // room. Mu, iota and nu look like M, I and N but are different characters.
        'Μ' => &["#...#", "##.##", "#.#.#", "#.#.#", "#...#", "#...#", "#...#"],
        'Ι' => &["###", ".#.", ".#.", ".#.", ".#.", ".#.", "###"],
        'Ν' => &["#...#", "##..#", "##..#", "#.#.#", "#..##", "#..##", "#...#"],
        'Ω' => &[".###.", "#...#", "#...#", "#...#", "#...#", ".#.#.", "##.##"],
        'Σ' => &["#####", ".#...", "..#..", "...#.", "..#..", ".#...", "#####"],
        _ => panic!("no letter {ch:?} in the font"),
    }
}

/// A line of text as a grid of font pixels.
pub struct Bitmap {
    pub w: usize,
    pub h: usize,
    /// Row by row from the top: true is ink.
    pub ink: Vec<bool>,
}

/// Size of a line of text in font pixels: letters one pixel apart.
pub fn text_size(text: &str) -> (usize, usize) {
    let w: usize = text.chars().map(|ch| glyph(ch)[0].len() + 1).sum();
    let h = text.chars().map(|ch| glyph(ch).len()).max().unwrap_or(0);
    (w.saturating_sub(1), h)
}

pub fn bitmap(text: &str) -> Bitmap {
    let (w, h) = text_size(text);
    let mut ink = vec![false; w * h];
    let mut x = 0;
    for ch in text.chars() {
        let rows = glyph(ch);
        for (j, row) in rows.iter().enumerate() {
            for (i, c) in row.bytes().enumerate() {
                ink[j * w + x + i] = c == b'#';
            }
        }
        x += rows[0].len() + 1;
    }
    Bitmap { w, h, ink }
}

/// Where a line of text goes on the screen, centred, its top at `y`: `size`
/// game pixels per font pixel.
pub fn text_box(text: &str, y: f32, size: f32) -> Area {
    let (w, h) = text_size(text);
    let w = w as f32 * size;
    Area::new(((VIEW_W - w) / 2.0).round(), y, w, h as f32 * size)
}

/// The plaque behind a line of text: two font pixels of margin all round.
pub fn plaque_box(text: &str, y: f32, size: f32) -> Area {
    let (w, h) = text_size(text);
    let w = (w + 4) as f32 * size;
    Area::new(((VIEW_W - w) / 2.0).round(), y - 2.0 * size, w, (h + 4) as f32 * size)
}

/// Top of the letters of a mode on the menu.
pub fn mode_y(i: usize) -> f32 {
    MODES_Y + i as f32 * MODES_STEP
}

/// The plaque of a mode on the menu: a click or tap on it starts that mode.
pub fn mode_box(i: usize) -> Area {
    plaque_box(MODES[i].label, mode_y(i), MODES_SIZE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_text_in_the_game_has_its_letters() {
        for text in [TITLE, "HUMAN", "HERO", "YOU DIED", "YOU WIN", "PRESS R", "ESC MENU", "TAP", "MENU"] {
            let map = bitmap(text);
            assert_eq!(map.ink.len(), map.w * map.h);
            assert!(map.ink.iter().any(|&on| on));
        }
    }

    #[test]
    fn plaques_sit_where_the_menu_expects() {
        assert_eq!(text_size("HERO"), (15, 5));
        assert_eq!(plaque_box("HERO", 99.0, 2.0), Area::new(61.0, 95.0, 38.0, 18.0));
        assert_eq!(text_size(TITLE), (27, 7));
    }
}
