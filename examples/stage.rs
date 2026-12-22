//! Stages a moment of the game and holds it there, to check by eye how it is
//! drawn without having to play up to it:
//!
//!     cargo run --example stage -- kneel
//!
//! The moments: gate, wall, aim, kneel, leap, slain, dead, won, touch.

use bevy::prelude::*;
use minos::consts::*;
use minos::game::{Game, Gate, Input, State};
use minos::input::Touchpad;
use minos::sound::Mixer;

#[derive(Resource)]
struct Moment(String);

fn main() {
    let moment = std::env::args().nth(1).unwrap_or_else(|| "kneel".into());
    minos::app().insert_resource(Moment(moment)).add_systems(First, hold).run();
}

fn hold(
    moment: Res<Moment>,
    mut game: ResMut<Game>,
    mut mixer: ResMut<Mixer>,
    mut pad: ResMut<Touchpad>,
    mut started: Local<bool>,
) {
    if !*started {
        *started = true;
        game.frame(&Input { pick: Some(0), ..default() }, 0.0, &mut mixer);
    }
    let game = &mut *game;
    let (room, gate) = (game.lab.room, game.lab.gate);
    let (m, t) = (&mut game.minotaur, &mut game.theseus);

    // In the room: the minotaur standing still, Theseus to his left, facing him.
    (m.x, m.y) = (room.x + 44.0, room.y + 30.0);
    (m.state, m.timer, m.moving, m.fallen, m.jump, m.flip) = (State::Dazed, 10.0, false, 0.0, 0.0, true);
    (t.x, t.y, t.flip) = (m.x - 14.0, m.y + MINOTAUR.h - THESEUS.h, false);
    game.gate = Gate::Locked;

    match moment.0.as_str() {
        // Just inside the locked gate.
        "gate" => (t.x, t.y) = (gate.x + 14.0, gate.y - THESEUS.h - 6.0),
        // As far into the room's top-left corner as the walls let him.
        "wall" => (t.x, t.y) = (room.x - THESEUS_BOX[0], room.y - THESEUS_BOX[1]),
        // Pawing the ground, for as long as you look.
        "aim" => m.state = State::Aim,
        "kneel" => m.fallen = 1.0,
        "leap" => (m.jump, m.x) = (JUMP_TIME * 0.5, m.x + 10.0),
        // Half faded away, the key at his feet.
        "slain" => {
            (m.dead, m.dead_time, m.fallen) = (true, 0.5, 1.0);
            game.key = Some(Vec2::new(m.x + (MINOTAUR.w - KEY.w) / 2.0, m.y + MINOTAUR.h - KEY.h - 1.0));
        }
        "dead" => (t.dead, t.dead_time, m.x) = (true, 1.0, m.x + 6.0),
        "won" => {
            (t.x, t.y) = (gate.x + 14.0, gate.y - THESEUS.h + 1.0);
            (game.won, game.has_key, game.gate) = (true, true, Gate::Unlocked);
        }
        // The touch controls, and what the banner says on a touch screen.
        "touch" => (pad.shown, t.dead, t.dead_time, m.x) = (true, true, 1.0, m.x + 6.0),
        "touch-play" => pad.shown = true,
        other => panic!("no moment called {other:?}"),
    }
}
