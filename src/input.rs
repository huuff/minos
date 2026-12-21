//! Keyboard, mouse and touch, turned into what the game understands.
//!
//! | Key | Action |
//! | --- | --- |
//! | WASD / arrows | Move |
//! | Space / J | Thrust the sword |
//! | R | New labyrinth, after winning or dying |
//! | Esc | Back to the menu |
//!
//! On a touch screen: drag anywhere on the left half to walk, tap the right
//! half to thrust, tap after winning or dying for a new labyrinth, and the
//! MENU button (or the phone's back button) goes back to the menu.

use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::consts::MODES;
use crate::font::mode_box;
use crate::game::{Game, Input, Scene};
use crate::geom::Area;
use crate::view::Screen;

pub fn plugin(app: &mut App) {
    app.init_resource::<Input>().init_resource::<Touchpad>().add_systems(Update, gather.in_set(crate::Step::Input));
}

/// The touch controls. Everything is in window points, from the top-left.
#[derive(Resource, Default)]
pub struct Touchpad {
    /// A finger has been on the screen more recently than a key was pressed:
    /// show the controls.
    pub shown: bool,
    /// The finger steering Theseus: which one, where it came down, where it is.
    pub stick: Option<(u64, Vec2, Vec2)>,
}

impl Touchpad {
    /// The controls are sized by the window's height, so they suit any screen.
    fn unit(window: Vec2) -> f32 {
        window.y / 10.0
    }

    /// How far the stick's knob goes from where the finger came down.
    pub fn stick_reach(window: Vec2) -> f32 {
        Self::unit(window) * 1.3
    }

    /// The button that says where to tap to thrust: centre and radius.
    pub fn sword_button(window: Vec2) -> (Vec2, f32) {
        let u = Self::unit(window);
        (Vec2::new(window.x - 2.2 * u, window.y - 2.6 * u), 1.2 * u)
    }

    pub fn menu_button(window: Vec2) -> Area {
        let u = Self::unit(window);
        Area::new(window.x - 2.7 * u, 0.4 * u, 2.3 * u, 1.0 * u)
    }

    /// The way the stick is pushed: nothing until it's clear of the middle.
    fn steer(&self, window: Vec2) -> Vec2 {
        let Some((_, from, to)) = self.stick else { return Vec2::ZERO };
        let push = to - from;
        if push.length() < Self::stick_reach(window) * 0.25 { Vec2::ZERO } else { push.normalize() }
    }
}

fn gather(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    mut presses: MessageReader<KeyboardInput>,
    window: Single<&Window, With<PrimaryWindow>>,
    screen: Res<Screen>,
    game: Res<Game>,
    mut pad: ResMut<Touchpad>,
    mut input: ResMut<Input>,
    mut exit: MessageWriter<AppExit>,
) {
    *input = Input::default();
    let size = window.size();
    let on_menu = game.scene == Scene::Menu;
    // A mode on the menu under this point of the window, if any.
    let mode_at = |point: Vec2| {
        let point = screen.to_game(point * window.scale_factor());
        (0..MODES.len()).find(|&i| mode_box(i).contains(point))
    };

    // Keys as they go down, repeats included: holding Space keeps thrusting.
    for press in presses.read().filter(|p| p.state == ButtonState::Pressed) {
        // A phone's back button: back to the menu, and out of the game from there.
        if matches!(press.logical_key, Key::BrowserBack | Key::GoBack) {
            // A web page has nothing to go out to.
            if on_menu && !cfg!(target_arch = "wasm32") {
                exit.write(AppExit::Success);
            }
            input.menu = true;
            continue;
        }
        pad.shown = false;
        match press.key_code {
            KeyCode::Space => (input.attack, input.confirm) = (true, true),
            KeyCode::KeyJ => input.attack = true,
            KeyCode::Enter | KeyCode::NumpadEnter => input.confirm = true,
            KeyCode::KeyR => input.restart = true,
            KeyCode::Escape => input.menu = true,
            KeyCode::ArrowUp | KeyCode::KeyW => input.step -= 1,
            KeyCode::ArrowDown | KeyCode::KeyS => input.step += 1,
            _ => {}
        }
    }

    // Keys held down steer.
    let held = |a, b| (keys.pressed(a) || keys.pressed(b)) as i32 as f32;
    input.dir = Vec2::new(
        held(KeyCode::KeyD, KeyCode::ArrowRight) - held(KeyCode::KeyA, KeyCode::ArrowLeft),
        held(KeyCode::KeyS, KeyCode::ArrowDown) - held(KeyCode::KeyW, KeyCode::ArrowUp),
    );

    // A click on a mode starts it.
    if on_menu
        && mouse.just_pressed(MouseButton::Left)
        && let Some(point) = window.cursor_position()
    {
        input.pick = mode_at(point);
    }

    // Fingers.
    for touch in touches.iter_just_pressed() {
        pad.shown = true;
        let point = touch.position();
        if on_menu {
            input.pick = input.pick.or(mode_at(point));
        } else if Touchpad::menu_button(size).contains(point) {
            input.menu = true;
        } else {
            input.restart = true;
            if point.x >= size.x / 2.0 {
                input.attack = true;
            } else if pad.stick.is_none() {
                pad.stick = Some((touch.id(), point, point));
            }
        }
    }
    pad.stick = match pad.stick {
        Some((id, from, _)) if !on_menu => touches.get_pressed(id).map(|touch| (id, from, touch.position())),
        _ => None,
    };
    if input.dir == Vec2::ZERO {
        input.dir = pad.steer(size);
    }
}
