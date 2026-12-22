//! The rules. Theseus enters a dark labyrinth to find the minotaur, who roams
//! the room at its centre. Once Theseus steps into the room he charges like a
//! bull: he paws the ground while he takes aim, runs straight at where Theseus
//! stood until he hits a wall, and needs a moment to come round. Ariadne's
//! thread runs taut from a spool at the entrance to Theseus, bending only
//! around wall corners it wraps on. Once he is inside the labyrinth, the gate
//! locks behind him. If the minotaur runs over the thread he trips and drops to
//! one knee. The charge is what kills: caught by it Theseus dies, but he can
//! brush past a minotaur who is roaming, taking aim or dazed. Theseus faces
//! left or right and thrusts his sword that way; it only hurts the minotaur
//! while he's down. A hit brings him straight back to his feet, and three kill
//! him. Wounded, he gets worse: after one hit he may leap over the thread
//! instead of tripping, and after two he takes aim more quickly and breaks
//! loose. Loose, he roams the whole labyrinth and goes for Theseus whenever he
//! is near, walls or not; the wall that stops his charge falls down, all but
//! the outer wall. The minotaur drops a key: carry it back along the thread to
//! the padlock on the gate to win.
//!
//! The game opens on a menu: the title over a drawing of the labyrinth, and the
//! modes to pick from. Human is the game above. In Hero the labyrinth is bigger
//! and the minotaur takes five hits, charging faster after the third.
//!
//! Nothing here draws or plays anything: view.rs shows this state, and sounds
//! are asked for through the [`Mixer`].

use std::f32::consts::TAU;

use bevy::math::Vec2;
use bevy::prelude::Resource;

use crate::consts::*;
use crate::geom::{Area, chance, rand, segment_hits};
use crate::labyrinth::Labyrinth;
use crate::sound::{Mixer, Sound, Voice};
use crate::thread::Thread;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene {
    /// Until a mode is picked.
    Menu,
    Game,
}

/// What the player did since the last frame, whatever they did it with.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct Input {
    /// The way Theseus is being steered; any length, zero for standing still.
    pub dir: Vec2,
    /// Thrust the sword.
    pub attack: bool,
    /// A new labyrinth, after winning or dying.
    pub restart: bool,
    /// Back to the menu.
    pub menu: bool,
    /// On the menu: move the highlight this many modes down.
    pub step: i32,
    /// On the menu: start the highlighted mode.
    pub confirm: bool,
    /// On the menu: start this mode (it was clicked or tapped).
    pub pick: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    // Idle and Walk while Theseus is outside; Aim, Charge and Dazed once he's in.
    Idle,
    Walk,
    Aim,
    Charge,
    /// After a wall or a fall.
    Dazed,
}

/// What the thread ahead will do to the minotaur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    Trip,
    Jump,
}

pub struct Minotaur {
    pub x: f32,
    pub y: f32,
    /// The sheets face right; flipped = facing left.
    pub flip: bool,
    pub state: State,
    /// Seconds left in that state.
    pub timer: f32,
    /// Walking or charging: only then can he trip.
    pub moving: bool,
    pub anim_time: f32,
    /// The way he walks or charges.
    pub dir: Vec2,
    /// Seconds left of a leap over the thread.
    pub jump: f32,
    /// Settled once for each time he comes to the thread.
    pub fate: Option<Fate>,
    /// Seconds left on one knee.
    pub fallen: f32,
    /// Just got up: ignore the thread until his feet are clear.
    pub immune: bool,
    pub hp: i32,
    max_hp: i32,
    /// Seconds left of the blink after a hit.
    pub hurt: f32,
    pub dead: bool,
    pub dead_time: f32,
}

impl Minotaur {
    fn new(room: &Area, hp: i32) -> Self {
        Minotaur {
            x: room.x + (room.w - MINOTAUR.w) / 2.0,
            y: room.y + (room.h - MINOTAUR.h) / 2.0,
            flip: false,
            state: State::Idle,
            timer: rand(IDLE_TIME),
            moving: false,
            anim_time: 0.0,
            dir: Vec2::ZERO,
            jump: 0.0,
            fate: None,
            fallen: 0.0,
            immune: false,
            hp,
            max_hp: hp,
            hurt: 0.0,
            dead: false,
            dead_time: 0.0,
        }
    }

    fn set_state(&mut self, state: State, timer: f32) {
        self.state = state;
        self.timer = timer;
        self.moving = matches!(state, State::Walk | State::Charge);
        self.anim_time = 0.0;
    }

    /// His legs are going: walking, charging, or pawing the ground as he takes aim.
    pub fn stamping(&self) -> bool {
        self.moving || self.state == State::Aim
    }

    /// How many times he's been hit.
    pub fn hits(&self) -> i32 {
        self.max_hp - self.hp
    }

    /// How fast he goes: walking, charging, or charging once he's badly wounded.
    fn speed(&self) -> f32 {
        if self.state != State::Charge {
            MINOTAUR_SPEED
        } else if self.hits() >= FAST_CHARGE_HITS {
            FAST_CHARGE_SPEED
        } else {
            CHARGE_SPEED
        }
    }

    /// His feet: bottom rows of the sprite, across both legs.
    pub fn feet(&self) -> Area {
        Area::new(self.x + 8.0, self.y + MINOTAUR.h - 3.0, 12.0, 3.0)
    }

    /// His body, for running Theseus down and for the sword: tighter than the
    /// sprite, so horns and tail don't count. On one knee he's lower and wider.
    pub fn body(&self) -> Area {
        if self.fallen <= 0.0 {
            Area::new(self.x + 8.0, self.y + 7.0, 12.0, MINOTAUR.h - 7.0)
        } else {
            Area::new(self.x + 5.0, self.y + MINOTAUR.h - 20.0, 18.0, 20.0)
        }
    }

    pub fn centre(&self) -> Vec2 {
        Vec2::new(self.x + MINOTAUR.w / 2.0, self.y + MINOTAUR.h / 2.0)
    }

    /// Badly enough wounded to leave his room and break walls.
    pub fn loose(&self) -> bool {
        self.hits() >= LOOSE_HITS
    }

    /// The part of him that walls stop, were he at `x`, `y`: narrower than his
    /// frame, and his head may overlap the wall above: he is taller than the
    /// passages are wide.
    fn bulk_at(x: f32, y: f32) -> Area {
        Area::new(x + 7.0, y + 9.0, MINOTAUR.w - 14.0, MINOTAUR.h - 9.0)
    }

    /// Can he stand here? Not in a wall nor in the gateway, and not outside
    /// his room until he is loose.
    fn fits(&self, lab: &Labyrinth, bulk: &Area) -> bool {
        let room = &lab.room;
        let in_room = bulk.x >= room.x
            && bulk.y >= room.y
            && bulk.x + bulk.w <= room.x + room.w
            && bulk.y + bulk.h <= room.y + room.h;
        (in_room || self.loose()) && !lab.hits_wall(bulk) && !bulk.overlaps(&lab.gate)
    }

    /// Step along his direction, a pixel at a time, so he ends up against
    /// whatever stops him. Returns where that was: to the side (x), above or
    /// below (y).
    fn step(&mut self, lab: &Labyrinth, speed: f32, dt: f32) -> (bool, bool) {
        let mut left = speed * dt;
        let (mut side, mut end) = (false, false);
        while left > 0.0 {
            let by = self.dir * left.min(1.0);
            left -= 1.0;
            if by.x == 0.0 || self.fits(lab, &Self::bulk_at(self.x + by.x, self.y)) {
                self.x += by.x;
            } else {
                side = true;
            }
            if by.y == 0.0 || self.fits(lab, &Self::bulk_at(self.x, self.y + by.y)) {
                self.y += by.y;
            } else {
                end = true;
            }
        }
        (side, end)
    }

    /// How far ahead on his way the thread crosses the path of his feet,
    /// looking up to `reach` pixels on; infinity if it doesn't.
    fn thread_ahead(&self, thread: &[(Vec2, Vec2)], reach: f32) -> f32 {
        let feet = self.feet();
        let mut d = 0.0;
        while d <= reach {
            let ahead = Area::new(feet.x + self.dir.x * d, feet.y + self.dir.y * d, feet.w, feet.h);
            if thread.iter().any(|&(p, q)| segment_hits(p, q, &ahead)) {
                return d;
            }
            d += 2.0;
        }
        f32::INFINITY
    }
}

pub struct Theseus {
    pub x: f32,
    pub y: f32,
    pub moving: bool,
    pub anim_time: f32,
    pub dead: bool,
    pub dead_time: f32,
    /// The sheets face right; flipped = facing left.
    pub flip: bool,
    /// Seconds left of the thrust under way.
    pub attack: f32,
    cooldown: f32,
    has_hit: bool,
}

impl Theseus {
    /// The part of him that walls stop: all of him, head to toe.
    pub fn bulk(&self) -> Area {
        self.bulk_at(self.x, self.y)
    }

    fn bulk_at(&self, x: f32, y: f32) -> Area {
        let [bx, by, w, h] = THESEUS_BOX;
        Area::new(x + bx, y + by, w, h)
    }

    /// His body, for the charge to catch: tighter than the sprite, so his
    /// sword doesn't count.
    pub fn body(&self) -> Area {
        Area::new(self.x + 2.0, self.y + 4.0, 5.0, THESEUS.h - 4.0)
    }

    /// Where the thread is tied on him.
    pub fn belt(&self) -> Vec2 {
        Vec2::new(self.x + 4.5, self.y + 11.5)
    }

    pub fn centre(&self) -> Vec2 {
        Vec2::new(self.x + THESEUS.w / 2.0, self.y + THESEUS.h / 2.0)
    }

    /// Where the sword reaches, on the side he's facing.
    fn sword(&self) -> Area {
        let x = if self.flip { self.x - 5.0 } else { self.x + 4.0 };
        Area::new(x, self.y + 7.0, 10.0, 6.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gate {
    /// Until Theseus is inside.
    Open,
    Locked,
    Unlocked,
}

#[derive(Resource)]
pub struct Game {
    pub scene: Scene,
    /// The mode highlighted on the menu.
    pub choice: usize,
    /// The mode being played.
    mode: usize,
    pub lab: Labyrinth,
    /// Goes up whenever the walls change, so they get drawn again.
    pub lab_serial: u32,
    pub minotaur: Minotaur,
    pub theseus: Theseus,
    /// Seconds of screen shake left.
    shake: f32,
    /// The screen shakes this frame.
    pub shaking: bool,
    /// Where the thread starts (centre of the spool).
    pub spool: Vec2,
    pub thread: Thread,
    pub gate: Gate,
    /// Where the dropped key lies.
    pub key: Option<Vec2>,
    pub has_key: bool,
    pub won: bool,
    /// The minotaur's voice: one moo or bellow at a time.
    lowing: Option<Voice>,
    /// The whoosh of the thrust under way.
    swing: Option<Voice>,
    /// Counted, to take the two whooshes in turn.
    thrusts: u32,
}

/// How loud the minotaur sounds to Theseus: 1 nearby, fading to HEAR_FAINT far off.
fn heard(m: &Minotaur, t: &Theseus) -> f32 {
    let dist = m.centre().distance(t.centre());
    ((HEAR_FAR - dist) / (HEAR_FAR - HEAR_NEAR)).clamp(HEAR_FAINT, 1.0)
}

/// The minotaur lows or bellows, cutting off whatever he was voicing.
fn low(lowing: &mut Option<Voice>, sound: Sound, volume: f32, mixer: &mut Mixer) {
    mixer.stop(*lowing, 0.1);
    *lowing = Some(mixer.play(sound, volume, 0.0));
}

/// Now and then he lows, unless he still is.
fn maybe_low(lowing: &mut Option<Voice>, volume: f32, mixer: &mut Mixer) {
    if mixer.done(*lowing) && chance(MOO_CHANCE) {
        low(lowing, Sound::Chillbull, volume, mixer);
    }
}

impl Game {
    pub fn new(mixer: &mut Mixer) -> Self {
        let mut game = Game {
            scene: Scene::Menu,
            choice: 0,
            mode: 0,
            lab: Labyrinth::generate(MODES[0].maze),
            lab_serial: 0,
            minotaur: Minotaur::new(&Area::new(0.0, 0.0, 0.0, 0.0), 0),
            theseus: Theseus {
                x: 0.0,
                y: 0.0,
                moving: false,
                anim_time: 0.0,
                dead: false,
                dead_time: 0.0,
                flip: false,
                attack: 0.0,
                cooldown: 0.0,
                has_hit: false,
            },
            shake: 0.0,
            shaking: false,
            spool: Vec2::ZERO,
            thread: Thread::new(Vec2::ZERO),
            gate: Gate::Open,
            key: None,
            has_key: false,
            won: false,
            lowing: None,
            swing: None,
            thrusts: 0,
        };
        game.reset(mixer);
        game
    }

    pub fn mode(&self) -> &'static Mode {
        &MODES[self.mode]
    }

    /// A new labyrinth, with everyone back at the start.
    pub fn reset(&mut self, mixer: &mut Mixer) {
        mixer.stop_one_shots();
        let mode = self.mode();
        self.lab = Labyrinth::generate(mode.maze);
        self.lab_serial += 1;
        let lab = &self.lab;
        let entrance_x = (lab.mid * CELL + 2) as f32 * TILE + TILE / 2.0; // centre of the entrance
        let ground_y = (lab.cells * CELL + 1) as f32 * TILE; // top of the open ground
        self.spool = Vec2::new(entrance_x - 12.0, ground_y + 11.0);
        self.minotaur = Minotaur::new(&lab.room, mode.hp);
        self.theseus = Theseus {
            x: entrance_x - THESEUS.w / 2.0,
            y: ground_y + 4.0,
            moving: false,
            anim_time: 0.0,
            dead: false,
            dead_time: 0.0,
            flip: false,
            attack: 0.0,
            cooldown: 0.0,
            has_hit: false,
        };
        self.thread = Thread::new(self.spool);
        self.gate = Gate::Open;
        self.key = None;
        self.has_key = false;
        self.won = false;
        self.shake = 0.0;
    }

    fn start(&mut self, mixer: &mut Mixer) {
        self.mode = self.choice;
        self.reset(mixer);
        self.scene = Scene::Game;
    }

    /// One frame: what the player asked for, then `dt` seconds of the world.
    pub fn frame(&mut self, input: &Input, dt: f32, mixer: &mut Mixer) {
        let dt = dt.min(0.1);
        self.shaking = false;
        match self.scene {
            Scene::Menu => {
                let modes = MODES.len() as i32;
                self.choice = (self.choice as i32 + input.step).rem_euclid(modes) as usize;
                if let Some(pick) = input.pick.filter(|&i| i < MODES.len()) {
                    self.choice = pick;
                    self.start(mixer);
                } else if input.confirm && input.step == 0 {
                    self.start(mixer);
                }
            }
            Scene::Game => {
                if input.attack {
                    self.start_attack(mixer);
                }
                let over = (self.theseus.dead && self.theseus.dead_time > RESTART_DELAY) || self.won;
                if input.restart && over {
                    self.reset(mixer);
                }
                if input.menu {
                    // Back to the menu, to pick a mode again.
                    mixer.stop_one_shots();
                    self.scene = Scene::Menu;
                }
            }
        }
        self.update_loops(mixer);
        if self.scene == Scene::Menu {
            return;
        }

        // Only a charge kills. It is one as long as he set off on this frame
        // charging, so the frame a wall stops him on counts: Theseus with his
        // back to that wall is run down like anyone else.
        let charging = self.minotaur.state == State::Charge;
        self.update_minotaur(dt, mixer);
        self.update_theseus(input.dir, dt, mixer);
        self.update_quest(mixer);
        let (m, t) = (&self.minotaur, &mut self.theseus);
        if charging && !t.dead && !m.dead && m.fallen <= 0.0 && m.body().overlaps(&t.body()) {
            t.dead = true;
            t.moving = false;
            self.shake = SHAKE_TIME;
            mixer.play(Sound::Defeat, 1.0, 0.0);
        }
        self.shaking = self.shake > 0.0;
        if self.shaking {
            self.shake -= dt;
        }
    }

    /// Music and the loops that follow what's going on, set every frame. The
    /// music stops for the jingle when the game is won or lost.
    fn update_loops(&self, mixer: &mut Mixer) {
        let in_game = self.scene == Scene::Game;
        let (m, t) = (&self.minotaur, &self.theseus);
        mixer.set_loop(Sound::MenuMusic, !in_game, 1.0, MUSIC_FADE);
        mixer.set_loop(Sound::MainMusic, in_game && !t.dead && !self.won, 1.0, MUSIC_FADE);
        mixer.set_loop(Sound::Walk, in_game && t.moving, 1.0, 0.1);
        mixer.set_loop(Sound::Run, in_game && m.stamping() && m.jump <= 0.0, heard(m, t), 0.1);
    }

    fn update_minotaur(&mut self, dt: f32, mixer: &mut Mixer) {
        let m = &mut self.minotaur;
        if m.hurt > 0.0 {
            m.hurt -= dt;
        }
        if m.dead {
            m.dead_time += dt;
            return;
        }
        if m.fallen > 0.0 {
            m.fallen -= dt;
            if m.fallen <= 0.0 {
                m.immune = true;
                m.set_state(State::Dazed, rand(REST_TIME));
            }
            return;
        }
        let before = m.feet();
        // Theseus is in his room, or near enough to a minotaur on the loose.
        let t = &self.theseus;
        let near = m.loose() && m.centre().distance(t.centre()) < HUNT_RANGE;
        let prey = !t.dead && (near || t.bulk().overlaps(&self.lab.room));
        m.timer -= dt;
        match m.state {
            State::Idle => {
                if prey {
                    let time = if m.hits() >= QUICK_AIM_HITS { QUICK_AIM_TIME } else { AIM_TIME };
                    m.set_state(State::Aim, time);
                    maybe_low(&mut self.lowing, 1.0, mixer);
                } else if m.timer <= 0.0 {
                    m.dir = Vec2::from_angle(fastrand::f32() * TAU);
                    m.flip = m.dir.x < 0.0;
                    m.set_state(State::Walk, rand(WALK_TIME));
                }
            }
            State::Walk => {
                // Roaming: he bounces off the walls.
                m.anim_time += dt;
                let (side, end) = m.step(&self.lab, MINOTAUR_SPEED, dt);
                if side {
                    m.dir.x = -m.dir.x;
                    m.flip = m.dir.x < 0.0;
                }
                if end {
                    m.dir.y = -m.dir.y;
                }
                if prey {
                    m.set_state(State::Idle, 0.0);
                } else if m.timer <= 0.0 {
                    m.set_state(State::Idle, rand(IDLE_TIME));
                    maybe_low(&mut self.lowing, heard(m, &self.theseus), mixer);
                }
            }
            State::Aim => {
                // Pawing the ground, turned towards Theseus. When the time is up
                // he fixes on where Theseus stands, feet to feet, and goes.
                let t = &self.theseus;
                m.anim_time += dt;
                m.flip = t.x + THESEUS.w / 2.0 < m.x + MINOTAUR.w / 2.0;
                if !prey {
                    m.set_state(State::Idle, rand(IDLE_TIME));
                } else if m.timer <= 0.0 {
                    let to = Vec2::new(t.x + (THESEUS.w - MINOTAUR.w) / 2.0 - m.x, t.y + THESEUS.h - MINOTAUR.h - m.y);
                    let dist = to.length();
                    m.dir = to / if dist == 0.0 { 1.0 } else { dist };
                    m.set_state(State::Charge, 0.0);
                }
            }
            State::Charge => {
                // Straight on, whatever Theseus does, until a wall stops him.
                let speed = m.speed();
                m.anim_time += dt * speed / MINOTAUR_SPEED;
                let (side, end) = m.step(&self.lab, speed, dt);
                if side || end {
                    // On the loose, he brings down the wall that stopped him.
                    let on =
                        Vec2::new(if side { m.dir.x.signum() } else { 0.0 }, if end { m.dir.y.signum() } else { 0.0 });
                    let fell = m.loose() && self.lab.knock_down(&Minotaur::bulk_at(m.x + on.x, m.y + on.y));
                    if fell {
                        self.lab_serial += 1;
                        self.thread.retighten(&self.lab, self.theseus.belt());
                    }
                    m.set_state(State::Dazed, DAZE_TIME);
                    self.shake = SHAKE_TIME;
                    let crash = if fell { 1.0 } else { 0.7 };
                    mixer.play(Sound::Hit, crash * heard(m, &self.theseus), 0.0);
                }
            }
            State::Dazed => {
                if m.timer <= 0.0 {
                    m.set_state(State::Idle, rand(IDLE_TIME));
                }
            }
        }

        // The thread. In a leap nothing trips him, and when he lands the thread
        // under him doesn't count until he is clear of it.
        let m = &mut self.minotaur;
        if m.jump > 0.0 {
            m.jump -= dt;
            if m.jump <= 0.0 {
                m.immune = true;
            }
            return;
        }
        // Everything his feet passed over this frame counts, so a fast charge
        // can't skip across it.
        let after = m.feet();
        let swept = Area::new(
            before.x.min(after.x),
            before.y.min(after.y),
            (after.x - before.x).abs() + after.w,
            (after.y - before.y).abs() + after.h,
        );
        let thread = self.thread.segments(self.theseus.belt());
        let on_thread = thread.iter().any(|&(p, q)| segment_hits(p, q, &swept));
        if m.immune && !on_thread {
            m.immune = false;
        }
        if !m.moving || m.immune {
            m.fate = None;
            return;
        }
        // Moving, with the thread under his feet or just ahead: it trips him
        // when he reaches it, unless he's wounded and leaps it. Settled once for
        // each time he comes to the thread. He starts early enough to leave the
        // ground as he gets there.
        let takeoff = JUMP_TIME * JUMP_UP.0 as f32 / JUMP.frames as f32; // seconds of crouch before his feet lift
        let speed = m.speed();
        let ahead = if on_thread { 0.0 } else { m.thread_ahead(&thread, speed * takeoff) };
        if ahead.is_infinite() {
            m.fate = None;
            return;
        }
        let leaps = m.hits() >= JUMP_HITS;
        let fate = *m.fate.get_or_insert_with(|| if leaps && chance(JUMP_CHANCE) { Fate::Jump } else { Fate::Trip });
        if fate == Fate::Jump {
            // With the thread closer than that he cuts the crouch short.
            m.jump = JUMP_TIME - (takeoff - ahead / speed).clamp(0.0, takeoff);
            m.fate = None;
        } else if on_thread {
            m.set_state(State::Dazed, 0.0);
            m.fate = None;
            m.fallen = FALL_TIME;
            self.shake = SHAKE_TIME;
            mixer.stop(self.lowing, 0.1);
            mixer.play(Sound::Fall, 1.0, 0.0);
        }
    }

    fn start_attack(&mut self, mixer: &mut Mixer) {
        let t = &mut self.theseus;
        if t.dead || self.minotaur.dead || t.attack > 0.0 || t.cooldown > 0.0 {
            return;
        }
        t.attack = ATTACK_TIME;
        t.has_hit = false;
        t.moving = false;
        let whoosh = if self.thrusts % 2 == 1 { Sound::Swing2 } else { Sound::Swing1 };
        self.thrusts += 1;
        self.swing = Some(mixer.play(whoosh, 1.0, 0.0));
    }

    fn update_theseus(&mut self, steer: Vec2, dt: f32, mixer: &mut Mixer) {
        let t = &mut self.theseus;
        if t.dead {
            t.dead_time += dt;
            return;
        }
        if t.cooldown > 0.0 {
            t.cooldown -= dt;
        }
        if t.attack > 0.0 {
            t.attack -= dt;
            if t.attack <= 0.0 {
                t.cooldown = ATTACK_COOLDOWN;
            }
            // One hit per thrust, and only while he's down.
            let m = &mut self.minotaur;
            if !t.has_hit && !m.dead && m.fallen > 0.0 && t.sword().overlaps(&m.body()) {
                t.has_hit = true;
                m.hp -= 1;
                m.hurt = HURT_BLINK;
                if m.hp <= 0 {
                    // He dies where he knelt and drops the key at his feet.
                    m.dead = true;
                    self.key = Some(Vec2::new(m.x + (MINOTAUR.w - KEY.w) / 2.0, m.y + MINOTAUR.h - KEY.h - 1.0));
                    mixer.play(Sound::Drop, 1.0, DROP_DELAY);
                } else {
                    // Wounded, he is straight back on his feet, shaken for a moment.
                    m.fallen = 0.0;
                    m.immune = true;
                    m.set_state(State::Dazed, HURT_BLINK);
                }
                self.shake = SHAKE_TIME;
                mixer.stop(self.swing, 0.03); // the blade bites instead of whistling past
                mixer.play(Sound::Sword, 1.0, 0.0);
                mixer.play(Sound::Hit, 1.0, 0.0);
                low(&mut self.lowing, Sound::Illbull, 1.0, mixer);
            }
            return;
        }
        if steer.x != 0.0 {
            t.flip = steer.x < 0.0; // face the way he last walked sideways
        }
        let len = steer.length();
        t.moving = len > 0.0;
        if !t.moving {
            t.anim_time = 0.0;
            return;
        }
        t.anim_time += dt;
        let step = steer * (THESEUS_SPEED * dt / len); // same speed on diagonals
        let before = t.belt();
        // One axis at a time, so he slides along walls: never into a wall,
        // nor through the locked gate.
        let (lab, gate) = (&self.lab, self.gate);
        let free = |bulk: Area| !lab.hits_wall(&bulk) && !(gate == Gate::Locked && bulk.overlaps(&lab.gate));
        if free(t.bulk_at(t.x + step.x, t.y)) {
            t.x += step.x;
        }
        if free(t.bulk_at(t.x, t.y + step.y)) {
            t.y += step.y;
        }
        self.thread.update(&self.lab, before, t.belt());
    }

    /// The key, the gate and the padlock.
    fn update_quest(&mut self, mixer: &mut Mixer) {
        let t = &self.theseus;
        if t.dead || self.won {
            return;
        }
        let feet = t.bulk();
        let gate = self.lab.gate;
        let reach = Area::new(feet.x - 1.0, feet.y - 1.0, feet.w + 2.0, feet.h + 2.0);
        if self.key.is_some_and(|key| reach.overlaps(&Area::new(key.x, key.y, KEY.w, KEY.h))) {
            self.key = None;
            self.has_key = true;
            mixer.play(Sound::Collect, 1.0, 0.0);
        }
        // The gate slams shut once he is wholly inside.
        if self.gate == Gate::Open && feet.y + feet.h < gate.y - 1.0 {
            self.gate = Gate::Locked;
            self.shake = SHAKE_TIME;
            mixer.play(Sound::Slam, 1.0, 0.0);
        }
        // Walking up to the padlock with the key opens it.
        let at_gate = Area::new(feet.x, feet.y, feet.w, feet.h + 1.5).overlaps(&gate);
        if self.gate == Gate::Locked && self.has_key && at_gate {
            self.gate = Gate::Unlocked;
            self.won = true;
            self.shake = SHAKE_TIME;
            mixer.play(Sound::Unlock, 1.0, 0.0);
            mixer.play(Sound::Victory, 1.0, VICTORY_DELAY);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;

    use super::*;
    use crate::geom::cross;

    const DT: f32 = 1.0 / 60.0;

    fn new_game(seed: u64, mode: usize) -> (Game, Mixer) {
        fastrand::seed(seed);
        let mut mixer = Mixer::default();
        let mut game = Game::new(&mut mixer);
        game.frame(&Input { pick: Some(mode), ..Input::default() }, DT, &mut mixer);
        assert_eq!(game.scene, Scene::Game);
        (game, mixer)
    }

    fn asked_for(mixer: &Mixer, sound: Sound) -> bool {
        mixer.queue.iter().any(|p| p.sound == sound)
    }

    fn tile_of(p: Vec2) -> (i32, i32) {
        ((p.x / TILE).floor() as i32, (p.y / TILE).floor() as i32)
    }

    /// Steer Theseus tile by tile along the shortest way to `goal`, calling
    /// `each` after every frame.
    fn walk_to(game: &mut Game, mixer: &mut Mixer, goal: (i32, i32), mut each: impl FnMut(&Game)) {
        let start = tile_of(game.theseus.bulk().centre());
        let lab = &game.lab;
        let index = |(x, y): (i32, i32)| (y * lab.tw + x) as usize;
        // Only by tiles he can stand in the middle of: he is taller than a tile.
        let bulk = game.theseus.bulk();
        let fits = |(x, y): (i32, i32)| {
            let (cx, cy) = ((x as f32 + 0.5) * TILE, (y as f32 + 0.5) * TILE);
            !lab.hits_wall(&Area::new(cx - bulk.w / 2.0, cy - bulk.h / 2.0, bulk.w, bulk.h))
        };
        let mut from = vec![None; (lab.tw * lab.th) as usize];
        let mut todo = VecDeque::from([start]);
        from[index(start)] = Some(start);
        while let Some((x, y)) = todo.pop_front() {
            for next in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                if !lab.is_wall(next.0, next.1) && fits(next) && from[index(next)].is_none() {
                    from[index(next)] = Some((x, y));
                    todo.push_back(next);
                }
            }
        }
        let mut path = vec![goal];
        while *path.last().unwrap() != start {
            path.push(from[index(*path.last().unwrap())].expect("the goal can be reached"));
        }
        for (tx, ty) in path.into_iter().rev() {
            let target = Vec2::new((tx as f32 + 0.5) * TILE, (ty as f32 + 0.5) * TILE);
            for frame in 0.. {
                let off = target - game.theseus.bulk().centre();
                if off.abs().max_element() <= 0.6 {
                    break;
                }
                assert!(frame < 600, "stuck on the way to tile {tx},{ty}");
                let axis = |v: f32| if v.abs() > 0.6 { v.signum() } else { 0.0 };
                let input = Input { dir: Vec2::new(axis(off.x), axis(off.y)), ..Input::default() };
                game.frame(&input, DT, mixer);
                each(game);
            }
        }
    }

    #[test]
    fn menu_picks_a_mode() {
        let mut mixer = Mixer::default();
        let mut game = Game::new(&mut mixer);
        game.frame(&Input::default(), DT, &mut mixer);
        assert_eq!((game.scene, game.choice), (Scene::Menu, 0));
        assert!(mixer.loops[0].on, "menu music");
        game.frame(&Input { step: 1, ..Input::default() }, DT, &mut mixer);
        assert_eq!(game.choice, 1);
        game.frame(&Input { step: 1, ..Input::default() }, DT, &mut mixer);
        assert_eq!(game.choice, 0, "wraps round");
        game.frame(&Input { step: -1, ..Input::default() }, DT, &mut mixer);
        game.frame(&Input { confirm: true, attack: true, ..Input::default() }, DT, &mut mixer);
        assert_eq!(game.scene, Scene::Game);
        assert_eq!((game.mode().label, game.lab.cells, game.minotaur.hp), ("HERO", 15, 5));
        assert!(!mixer.loops[0].on && mixer.loops[1].on, "labyrinth music");
        assert_eq!(game.theseus.attack, 0.0, "starting the game is not a thrust");
        game.frame(&Input { menu: true, ..Input::default() }, DT, &mut mixer);
        assert_eq!(game.scene, Scene::Menu);
    }

    #[test]
    fn the_gate_locks_behind_theseus() {
        let (mut game, mut mixer) = new_game(1, 0);
        let up = Input { dir: Vec2::new(0.0, -1.0), ..Input::default() };
        let mut frames = 0;
        while game.gate == Gate::Open {
            game.frame(&up, DT, &mut mixer);
            frames += 1;
            assert!(frames < 200, "never got inside");
        }
        assert!(asked_for(&mixer, Sound::Slam));
        assert!(game.shaking);
        // And there is no way back out.
        let down = Input { dir: Vec2::new(0.0, 1.0), ..Input::default() };
        for _ in 0..200 {
            game.frame(&down, DT, &mut mixer);
        }
        let feet = game.theseus.bulk();
        assert!(feet.y + feet.h <= game.lab.gate.y + 0.01, "walked through the locked gate");
        assert!(!game.won);
    }

    /// Into the room and back out again: the thread never cuts through a wall,
    /// and it is all wound back in at the end.
    #[test]
    fn the_thread_bends_round_corners() {
        for seed in 0..12 {
            let (mut game, mut mixer) = new_game(seed, (seed % 2) as usize);
            game.minotaur.dead = true; // nobody home
            let home = tile_of(game.theseus.bulk().centre());
            let room = tile_of(game.lab.room.centre());
            let mut most = 0;
            let taut = |game: &Game| {
                for (p, q) in game.thread.segments(game.theseus.belt()) {
                    assert!(!game.lab.blocked(p, q), "seed {seed}: thread through a wall, {p} to {q}");
                }
            };
            walk_to(&mut game, &mut mixer, room, |game| {
                taut(game);
                most = most.max(game.thread.knots.len());
            });
            assert!(most > 2, "seed {seed}: the thread never wrapped a corner");
            assert!(game.theseus.bulk().overlaps(&game.lab.room));
            // Back to just inside the gate (it is locked now).
            walk_to(&mut game, &mut mixer, (home.0, home.1 - 4), taut);
            assert!(game.thread.knots.len() <= 2, "seed {seed}: {} knots left", game.thread.knots.len());
        }
    }

    /// The wall the thread last bent round is knocked down under it.
    #[test]
    fn the_thread_stays_taut_when_walls_fall() {
        for seed in 0..12 {
            let (mut game, mut mixer) = new_game(seed, (seed % 2) as usize);
            game.minotaur.dead = true;
            let home = tile_of(game.theseus.bulk().centre());
            let room = tile_of(game.lab.room.centre());
            walk_to(&mut game, &mut mixer, room, |_| ());
            let belt = game.theseus.belt();
            // Where it bends: a corner it runs straight past, or within a pixel
            // of (corners sit a pixel off their walls), may or may not hold it.
            let bends = |game: &Game| {
                let mut points: Vec<Vec2> = game.thread.points(belt).collect();
                let off_line =
                    |p: &[Vec2], i: usize| cross(p[i - 1], p[i], p[i + 1]).abs() / p[i - 1].distance(p[i + 1]).max(1.0);
                while let Some(i) = (1..points.len() - 1).find(|&i| off_line(&points, i) <= 1.0) {
                    points.remove(i);
                }
                points
            };
            let lay = bends(&game);
            game.thread.retighten(&game.lab, belt);
            assert_eq!(bends(&game), lay, "seed {seed}: it was taut already");

            let corner = game.thread.knots.last().unwrap().at;
            assert!(game.lab.knock_down(&Area::new(corner.x - 2.0, corner.y - 2.0, 4.0, 4.0)), "seed {seed}");
            game.thread.retighten(&game.lab, belt);
            assert!(game.thread.knots.iter().all(|k| k.at != corner), "seed {seed}: bent round a wall that fell");
            let taut = |game: &Game| {
                for (p, q) in game.thread.segments(game.theseus.belt()) {
                    assert!(!game.lab.blocked(p, q), "seed {seed}: thread through a wall, {p} to {q}");
                }
            };
            taut(&game);
            walk_to(&mut game, &mut mixer, (home.0, home.1 - 4), taut);
            assert!(game.thread.knots.len() <= 2, "seed {seed}: {} knots left", game.thread.knots.len());
        }
    }

    /// Theseus stands still in the passage above the room, a solid wall
    /// between him and a minotaur with this many wounds.
    fn behind_the_wall(seed: u64, hits: i32) -> (Game, Mixer) {
        let (mut game, mut mixer) = new_game(seed, 0);
        let (lab, mid) = (&game.lab, game.lab.mid);
        let wall = (mid - 1) * CELL; // the row of tiles over the room
        let cx = (mid - 1..=mid + 1).find(|cx| lab.is_wall(cx * CELL + 2, wall)).expect("a side has one door");
        game.theseus.x = (cx * CELL + 2) as f32 * TILE;
        game.theseus.y = (wall - 3) as f32 * TILE + 2.0;
        // The thread comes from behind him, out of the minotaur's way.
        game.thread = Thread::new(game.theseus.belt() - Vec2::new(0.0, 4.0));
        game.gate = Gate::Locked;
        game.minotaur.hp -= hits;
        mixer.queue.clear();
        (game, mixer)
    }

    #[test]
    fn the_minotaur_keeps_to_his_room() {
        for seed in 0..6 {
            let (mut game, mut mixer) = behind_the_wall(seed, 1);
            let serial = game.lab_serial;
            let room = game.lab.room;
            for _ in 0..1200 {
                game.frame(&Input::default(), DT, &mut mixer);
                let m = &game.minotaur;
                assert!(matches!(m.state, State::Idle | State::Walk), "seed {seed}: {:?}", m.state);
                let bulk = Minotaur::bulk_at(m.x, m.y);
                assert!(!game.lab.hits_wall(&bulk) && bulk.overlaps(&room), "seed {seed}: he got out, {bulk:?}");
                assert!(bulk.y >= room.y && bulk.y + bulk.h <= room.y + room.h, "seed {seed}: through a door");
                assert!(bulk.x >= room.x && bulk.x + bulk.w <= room.x + room.w, "seed {seed}: through a door");
            }
            assert_eq!(game.lab_serial, serial);
        }
    }

    #[test]
    fn two_hits_and_the_minotaur_breaks_loose() {
        for seed in 0..6 {
            let (mut game, mut mixer) = behind_the_wall(seed, 2);
            let serial = game.lab_serial;
            let over_room = (game.lab.mid - 1) * CELL;
            let walls = |game: &Game| game.lab.walls().count();
            let before = walls(&game);
            let mut frames = 0;
            while game.lab_serial == serial {
                game.frame(&Input::default(), DT, &mut mixer);
                frames += 1;
                assert!(frames < 600, "seed {seed}: no wall fell");
            }
            // The wall is down where he ran into it, and it stopped him all the same.
            let m = &game.minotaur;
            let hole = tile_of(m.centre());
            assert!(!game.lab.is_wall(hole.0, over_room), "seed {seed}: no hole over him");
            assert!(walls(&game) < before && m.state == State::Dazed && game.shaking, "seed {seed}");
            assert!(asked_for(&mixer, Sound::Hit) && !game.theseus.dead);
            // Then he is through it and on Theseus.
            let mut out = false;
            for _ in 0..1200 {
                game.frame(&Input::default(), DT, &mut mixer);
                let m = &game.minotaur;
                let bulk = Minotaur::bulk_at(m.x, m.y);
                assert!(!game.lab.hits_wall(&bulk), "seed {seed}: in a wall, {bulk:?}");
                out |= !bulk.overlaps(&game.lab.room);
            }
            assert!(game.theseus.dead, "seed {seed}: the wall saved him");
            assert!(out, "seed {seed}: he never left his room");
            // The outer wall is still whole.
            let lab = &game.lab;
            assert!((0..lab.tw).all(|tx| lab.is_wall(tx, 0)) && (0..lab.cells * CELL).all(|ty| lab.is_wall(0, ty)));
        }
    }

    /// A minotaur crossing the thread at a run, somewhere in his room.
    fn charge_over_thread(seed: u64, hits: i32) -> (Game, Mixer) {
        let (mut game, mut mixer) = new_game(seed, 1);
        let room = game.lab.room;
        // Theseus stands by the right wall, the thread running across the room to him.
        game.theseus.x = room.x + room.w - 12.0;
        game.theseus.y = room.y + room.h / 2.0;
        game.thread = Thread::new(Vec2::new(room.x + 2.0, room.y + room.h / 2.0 + 11.5));
        game.gate = Gate::Locked;
        let m = &mut game.minotaur;
        (m.x, m.y) = (room.x + 20.0, room.y);
        m.hp -= hits;
        m.dir = Vec2::new(0.0, 1.0);
        m.set_state(State::Charge, 0.0);
        mixer.queue.clear();
        (game, mixer)
    }

    #[test]
    fn the_thread_trips_a_charging_minotaur() {
        let (mut game, mut mixer) = charge_over_thread(3, 0);
        for _ in 0..120 {
            game.frame(&Input::default(), DT, &mut mixer);
            if game.minotaur.fallen > 0.0 {
                break;
            }
        }
        assert!(game.minotaur.fallen > 0.0, "he ran over the thread without tripping");
        assert!(asked_for(&mixer, Sound::Fall));
        assert!(!game.theseus.dead);
        // Left alone, he gets up again and isn't tripped by the thread under him.
        for _ in 0..(FALL_TIME / DT) as usize + 2 {
            game.frame(&Input::default(), DT, &mut mixer);
        }
        assert!(game.minotaur.fallen <= 0.0 && game.minotaur.immune);
    }

    #[test]
    fn a_wounded_minotaur_may_leap_the_thread() {
        let (mut leaps, mut trips) = (0, 0);
        for seed in 0..40 {
            let (mut game, mut mixer) = charge_over_thread(seed, 1);
            let mut leapt = false;
            for _ in 0..120 {
                game.frame(&Input::default(), DT, &mut mixer);
                let m = &game.minotaur;
                leapt |= m.jump > 0.0;
                if m.fallen > 0.0 || m.state == State::Dazed {
                    break;
                }
            }
            if game.minotaur.fallen > 0.0 {
                assert!(!leapt, "seed {seed}: tripped in mid-air");
                trips += 1;
            } else {
                assert!(leapt, "seed {seed}: neither tripped nor leapt");
                leaps += 1;
            }
        }
        assert!(leaps > 5 && trips > 5, "{leaps} leaps, {trips} trips");
    }

    #[test]
    fn three_hits_then_the_key_opens_the_gate() {
        let (mut game, mut mixer) = new_game(7, 0);
        game.gate = Gate::Locked;
        // Theseus stands just left of the minotaur, facing him.
        let (mx, my) = (game.minotaur.x, game.minotaur.y);
        game.theseus.x = mx - 2.0;
        game.theseus.y = my + MINOTAUR.h - THESEUS.h;
        let thrust = Input { attack: true, ..Input::default() };

        // On his feet the sword does nothing.
        game.minotaur.set_state(State::Dazed, 10.0);
        game.theseus.x = mx - 8.0;
        game.frame(&thrust, DT, &mut mixer);
        assert_eq!(game.minotaur.hp, 3);
        for _ in 0..30 {
            game.frame(&Input::default(), DT, &mut mixer);
        }
        assert!(!game.theseus.dead);

        for hit in 1..=3 {
            game.minotaur.fallen = FALL_TIME;
            game.minotaur.set_state(State::Dazed, 0.0);
            game.frame(&thrust, DT, &mut mixer);
            assert_eq!(game.minotaur.hp, 3 - hit, "hit {hit}");
            // Holding the button doesn't hit twice in one thrust.
            for _ in 0..30 {
                game.frame(&Input::default(), DT, &mut mixer);
            }
            if hit < 3 {
                assert!(game.minotaur.fallen <= 0.0 && !game.minotaur.dead, "back on his feet");
                game.minotaur.set_state(State::Dazed, 10.0);
            }
        }
        assert!(game.minotaur.dead);
        assert!(asked_for(&mixer, Sound::Illbull));
        let key = game.key.expect("he drops the key");

        // Pick the key up, then take it to the gate.
        game.theseus.x = key.x;
        game.theseus.y = key.y - THESEUS.h + 2.0;
        game.frame(&Input::default(), DT, &mut mixer);
        assert!(game.has_key && game.key.is_none());
        let gate = game.lab.gate;
        game.theseus.x = gate.x + 8.0;
        game.theseus.y = gate.y - THESEUS.h - 4.0;
        let down = Input { dir: Vec2::new(0.0, 1.0), ..Input::default() };
        for _ in 0..120 {
            game.frame(&down, DT, &mut mixer);
        }
        assert!(game.won && game.gate == Gate::Unlocked);
        assert!(asked_for(&mixer, Sound::Unlock) && asked_for(&mixer, Sound::Victory));
        assert!(!mixer.loops[1].on, "the music stops for the fanfare");

        // R starts again.
        let serial = game.lab_serial;
        game.frame(&Input { restart: true, ..Input::default() }, DT, &mut mixer);
        assert!(!game.won && game.lab_serial == serial + 1 && game.minotaur.hp == 3);
    }

    #[test]
    fn the_minotaur_kills_only_in_a_charge() {
        let (mut game, mut mixer) = new_game(5, 0);
        // Restart does nothing while the game is still on.
        let serial = game.lab_serial;
        game.frame(&Input { restart: true, ..Input::default() }, DT, &mut mixer);
        assert_eq!(game.lab_serial, serial);

        // Theseus stands right on him: nothing happens, whatever else he is doing.
        game.theseus.x = game.minotaur.x + 10.0;
        game.theseus.y = game.minotaur.y + 8.0;
        for state in [State::Idle, State::Walk, State::Aim, State::Dazed] {
            game.minotaur.set_state(state, 10.0);
            game.frame(&Input::default(), DT, &mut mixer);
            assert!(game.minotaur.body().overlaps(&game.theseus.body()), "{state:?}: they no longer touch");
            assert!(!game.theseus.dead, "{state:?} killed him");
        }

        // A charge does kill. The thread Theseus trails is under them both and
        // would trip him first, so he is as he is just after a fall: past minding it.
        game.minotaur.immune = true;
        game.minotaur.set_state(State::Charge, 0.0);
        game.frame(&Input::default(), DT, &mut mixer);
        assert!(game.theseus.dead);
        assert!(asked_for(&mixer, Sound::Defeat));
        // Not straight away, so a key still held from the fight doesn't skip the ending.
        game.frame(&Input { restart: true, ..Input::default() }, DT, &mut mixer);
        assert_eq!(game.lab_serial, serial);
        for _ in 0..30 {
            game.frame(&Input::default(), DT, &mut mixer);
        }
        game.frame(&Input { restart: true, ..Input::default() }, DT, &mut mixer);
        assert_eq!(game.lab_serial, serial + 1);
        assert!(!game.theseus.dead);
    }

    /// Theseus walks in on a roaming minotaur, who takes aim and charges at him.
    #[test]
    fn the_minotaur_charges_at_theseus() {
        let (mut game, mut mixer) = new_game(11, 0);
        let room = game.lab.room;
        game.theseus.x = room.x + 4.0;
        game.theseus.y = room.y + 4.0;
        let mut states = vec![game.minotaur.state];
        for _ in 0..600 {
            game.frame(&Input::default(), DT, &mut mixer);
            if *states.last().unwrap() != game.minotaur.state {
                states.push(game.minotaur.state);
            }
            if game.theseus.dead {
                break;
            }
        }
        assert!(states.windows(2).any(|w| w == [State::Aim, State::Charge]), "{states:?}");
        assert!(game.theseus.dead, "standing still in his room is fatal: {states:?}");
    }
}
