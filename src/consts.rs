//! Settings. Everything is measured in game pixels; the screen shows several
//! screen pixels per game pixel so the drawings keep their detail.

pub const VIEW_W: f32 = 160.0; // what the camera shows, in game pixels
pub const VIEW_H: f32 = 120.0;
pub const BG: [u8; 3] = [0xe7, 0x6e, 0x35]; // the clay
pub const THREAD: [u8; 3] = [0xf7, 0xf7, 0xf7];
pub const THREAD_WIDTH: f32 = 0.6;

/// A drawing: `w` x `h` is the size of one frame in game pixels (must match
/// what tools/sprites.py prints). Sheets face right, frames side by side.
pub struct Kind {
    pub file: &'static str,
    pub w: f32,
    pub h: f32,
    pub frames: u32,
}

const fn kind(file: &'static str, w: f32, h: f32, frames: u32) -> Kind {
    Kind { file, w, h, frames }
}

// Both actors' sheets have the body centred in the frame.
pub const MINOTAUR: Kind = kind("minotaur_run.png", 28.0, 27.0, 8);
pub const MINOTAUR_FRAME_TIME: f32 = 0.1;
pub const MINOTAUR_SPEED: f32 = 36.0;
// Pawing the ground as he takes aim: standing as in the first running frame,
// his back leg scraping. Eight frames, so one AIM_TIME plays it through once.
pub const PAW: Kind = kind("minotaur_paw.png", 21.0, 27.0, 8);
pub const KNEEL: Kind = kind("minotaur_kneel.png", 26.0, 22.0, 1);
// The leap: crouch, up, over and down, once per jump. The frame is taller than
// the running one, with the ground on its bottom edge.
pub const JUMP: Kind = kind("minotaur_jump.png", 21.0, 46.0, 8);
pub const JUMP_UP: (u32, u32) = (3, 5); // the frames in which his feet are off the ground
pub const THESEUS: Kind = kind("theseus.png", 9.0, 18.0, 8);
pub const THESEUS_FRAME_TIME: f32 = 0.09;
pub const THESEUS_SPEED: f32 = 60.0;
// The part of Theseus that walls stop: all of him, head to toe, so his head is
// never drawn over the wall above. A pixel narrower than the frame each side:
// x, y, w, h.
pub const THESEUS_BOX: [f32; 4] = [1.0, 0.0, 7.0, 18.0];
// The stab: the sword out and back once per thrust. The frame is wider than the
// walking one, with his head in the middle of both.
pub const STAB: Kind = kind("theseus_stab.png", 14.0, 18.0, 8);
pub const KEY: Kind = kind("key.png", 14.0, 3.3, 1);
pub const SPOOL: Kind = kind("spool.png", 5.0, 12.0, 1);
pub const PADLOCK: Kind = kind("padlock.png", 7.9, 10.0, 1);
pub const WALLS: &str = "walls.png"; // 3 tiles: band across, band down, block
pub const MENU: &str = "menu.jpg"; // the drawing behind the menu

pub const TITLE: &str = "ΜΙΝΩΣ";

/// A mode on the menu. `hp`: sword hits to kill the minotaur, one each time
/// he's down. `maze`: the labyrinth is this many cells each way (odd, so it has
/// a centre).
pub struct Mode {
    pub label: &'static str,
    pub hp: i32,
    pub maze: i32,
}

// Human is the easy one and Hero the hard one (the menu doesn't say so).
pub const MODES: [Mode; 2] = [Mode { label: "HUMAN", hp: 3, maze: 11 }, Mode { label: "HERO", hp: 5, maze: 15 }];

pub const VOLUME: f32 = 0.8; // everything together
pub const MUSIC_FADE: f32 = 0.5; // seconds the music takes to fade out
pub const HEAR_NEAR: f32 = 40.0; // the minotaur is at full volume this close,
pub const HEAR_FAR: f32 = 160.0; // and faintest this far
pub const HEAR_FAINT: f32 = 0.15; // how much of him is heard from far away
pub const MOO_CHANCE: f32 = 0.5; // how often he lows when he stops to stand
pub const DROP_DELAY: f32 = 0.4; // seconds after the last hit until the key lands
pub const VICTORY_DELAY: f32 = 1.4; // seconds the lock takes to open before the fanfare

pub const WALK_TIME: (f32, f32) = (1.5, 4.0); // minotaur: seconds walking before stopping, while Theseus is outside
pub const IDLE_TIME: (f32, f32) = (0.8, 2.5); // minotaur: seconds standing still between walks
pub const AIM_TIME: f32 = 0.8; // minotaur: seconds he paws the ground before a charge
pub const CHARGE_SPEED: f32 = 80.0; // minotaur: faster than Theseus, but in a straight line
// The minotaur gets worse as he's wounded, after this many hits. In Human the
// third hit kills him, so only in Hero does he live to charge faster.
pub const JUMP_HITS: i32 = 1; // he may leap the thread instead of tripping
pub const QUICK_AIM_HITS: i32 = 2; // he takes aim more quickly
pub const LOOSE_HITS: i32 = 2; // he leaves his room, and brings down the walls he charges into
pub const FAST_CHARGE_HITS: i32 = 3; // he charges faster
pub const QUICK_AIM_TIME: f32 = 0.4; // minotaur: seconds he paws the ground once he aims quickly
pub const HUNT_RANGE: f32 = 96.0; // minotaur: once loose, he goes for Theseus from this far off, walls or not
pub const FAST_CHARGE_SPEED: f32 = 110.0; // minotaur: his charge once it's faster
pub const JUMP_CHANCE: f32 = 0.5; // minotaur: how often he leaps the thread, once he does
pub const JUMP_TIME: f32 = 0.6; // minotaur: seconds a leap takes, crouch to landing
pub const DAZE_TIME: f32 = 1.0; // minotaur: seconds he stands dazed after running into a wall
pub const REST_TIME: (f32, f32) = (0.8, 2.5); // minotaur: seconds he stands after getting back up
pub const FALL_TIME: f32 = 3.0; // minotaur: seconds on one knee after tripping, unless he's hit first
pub const FADE_TIME: f32 = 1.0; // minotaur: seconds his body takes to fade once dead
pub const SHAKE_TIME: f32 = 0.25; // screen shake on a fall, hit, death or the gate slamming
pub const HURT_BLINK: f32 = 0.4; // seconds he blinks after a hit, back on his feet but shaken
pub const ATTACK_TIME: f32 = 0.2; // seconds the thrust lasts (Theseus can't move)
pub const ATTACK_COOLDOWN: f32 = 0.15; // pause before the next thrust
pub const RESTART_DELAY: f32 = 0.4; // seconds Theseus lies dead before a new labyrinth can start

pub const TILE: f32 = 8.0; // pixels per map tile
pub const CELL: i32 = 4; // tiles per maze cell: 3 floor + 1 wall
pub const OUTSIDE: i32 = 3; // tiles of open ground below the entrance
pub const LIGHT_R: f32 = 30.0; // radius Theseus can see clearly
pub const LIGHT_FADE: f32 = 15.0; // fade to black beyond that

// The menu: top of each line's letters, and the size of a font pixel.
pub const TITLE_Y: f32 = 7.0;
pub const TITLE_SIZE: f32 = 2.0;
pub const MODES_Y: f32 = 78.0;
pub const MODES_STEP: f32 = 21.0;
pub const MODES_SIZE: f32 = 2.0;
