//! Minos: Theseus, a thread and a minotaur.
//!
//! game.rs holds the rules, with labyrinth.rs and thread.rs; none of them
//! knows about Bevy's world. Each frame input.rs says what the player did,
//! the game moves on, audio.rs plays what it asked to hear and view.rs shows it.

use bevy::asset::AssetMetaCheck;
use bevy::prelude::*;
use bevy::window::{MonitorSelection, WindowMode, WindowResolution};

mod assets;
mod audio;
pub mod consts;
pub mod font;
pub mod game;
pub mod geom;
pub mod input;
pub mod labyrinth;
pub mod sound;
pub mod thread;
mod view;

use game::{Game, Input};
use sound::Mixer;

/// The parts of a frame, in order.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Step {
    Input,
    Play,
    Hear,
    Show,
}

#[bevy_main]
pub fn main() {
    app().run();
}

/// What a web page runs once it has loaded the game.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
fn start() {
    main();
}

/// The whole game, ready to run.
pub fn app() -> App {
    let mut mixer = Mixer::default();
    let game = Game::new(&mut mixer);
    let mut window = Window {
        title: "Minos".into(),
        // Eight screen pixels per game pixel, until the window is resized.
        resolution: WindowResolution::new(1280, 960),
        ..default()
    };
    if cfg!(target_os = "android") {
        // A phone has no windows: the game takes the whole screen.
        window.mode = WindowMode::BorderlessFullscreen(MonitorSelection::Primary);
        window.resizable = false;
    }
    if cfg!(target_arch = "wasm32") {
        // On a web page (web/index.html) the game fills the page's canvas.
        window.canvas = Some("#screen".into());
        window.fit_canvas_to_parent = true;
    }
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin { primary_window: Some(window), ..default() })
            // Everything is built in (assets.rs), so there are no .meta files to look for.
            .set(AssetPlugin { meta_check: AssetMetaCheck::Never, ..default() }),
    );
    app.add_plugins((assets::plugin, input::plugin, audio::plugin, view::plugin))
        .insert_resource(ClearColor(Color::BLACK))
        .insert_resource(mixer)
        .insert_resource(game)
        .configure_sets(Update, (Step::Input, Step::Play, Step::Hear, Step::Show).chain())
        .add_systems(Update, play.in_set(Step::Play));
    app
}

fn play(time: Res<Time>, input: Res<Input>, mut game: ResMut<Game>, mut mixer: ResMut<Mixer>) {
    game.frame(&input, time.delta_secs(), &mut mixer);
}
