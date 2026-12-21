//! Shows the game. The camera looks at VIEW_W x VIEW_H game pixels, drawn at
//! the largest whole number of screen pixels per game pixel that fits the
//! window, so tiles meet without seams; the rest of the window stays black.
//!
//! Game positions have y pointing down and Bevy's world has it pointing up, so
//! everything is placed at (x, -y): see [`at`].

use std::collections::HashMap;
use std::f32::consts::FRAC_PI_2;

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::RenderLayers;
use bevy::camera::{ScalingMode, Viewport};
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::window::PrimaryWindow;

use crate::assets;
use crate::consts::*;
use crate::font;
use crate::game::{Game, Gate, Minotaur, Scene, State, Theseus};
use crate::geom::{Area, rand};
use crate::input::Touchpad;

pub fn plugin(app: &mut App) {
    app.insert_resource(Screen { zoom: 1.0, origin: Vec2::ZERO })
        .add_systems(Startup, setup)
        .add_systems(Update, (fit, cut_walls, build_walls, draw, draw_thread).chain().in_set(crate::Step::Show));
}

const INK: Color = Color::BLACK; // walls, gate, text, darkness

fn clay() -> Color {
    Color::srgb_u8(BG[0], BG[1], BG[2])
}

/// What lies over what. The labyrinth first, then what is fixed to the screen.
mod z {
    pub const WALLS: f32 = 0.0;
    pub const GATE: f32 = 1.0;
    pub const THREAD: f32 = 2.0;
    pub const PADLOCK: f32 = 3.0;
    pub const SPOOL: f32 = 4.0;
    // Whoever stands lower on screen is in front.
    pub const BEHIND: f32 = 5.0;
    pub const THESEUS: f32 = 6.0;
    pub const IN_FRONT: f32 = 7.0;
    pub const KEY: f32 = 8.0;
    pub const DARK: f32 = 10.0;

    pub const CLAY: f32 = -10.0;
    pub const CARRIED: f32 = 20.0;
    pub const BANNER: f32 = 22.0;
    pub const MENU: f32 = 30.0;
}

/// How the game is laid out on the window.
#[derive(Resource)]
pub struct Screen {
    /// Screen pixels per game pixel.
    pub zoom: f32,
    /// The view's top-left corner on the window, in screen pixels.
    pub origin: Vec2,
}

impl Screen {
    /// A point of the window (in screen pixels) as game pixels of the view.
    pub fn to_game(&self, point: Vec2) -> Vec2 {
        (point - self.origin) / self.zoom
    }

    /// Onto a whole screen pixel.
    fn snap(&self, v: f32) -> f32 {
        (v * self.zoom).round() / self.zoom
    }
}

/// The drawings.
#[derive(Resource)]
struct Art {
    sheets: HashMap<&'static str, Handle<Image>>,
    /// The three wall tiles side by side, as drawn...
    walls: Handle<Image>,
    /// ...and cut apart once loaded, so they can't bleed into each other.
    wall_tiles: Option<[Handle<Image>; 3]>,
}

#[derive(Component)]
struct GameCamera;

/// Everything in the labyrinth hangs from this.
#[derive(Component)]
struct World;

#[derive(Component)]
struct WallSprite;

/// A straight piece of the thread: which one, counting from the spool.
#[derive(Component)]
struct ThreadPiece(usize);

/// What an entity shows, for [`draw`] to keep up with the game.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Show {
    // In the labyrinth.
    World,
    Gate,
    Padlock,
    Spool,
    Minotaur,
    Shadow,
    Theseus,
    Key,
    Dark,
    // Fixed to the screen.
    Menu,
    ModePlaque(usize),
    ModeText(usize),
    Carried,
    Banner,
    YouDied,
    YouWin,
    PressR,
    Tap,
    EscMenu,
    // Touch controls, over the whole window.
    Stick,
    Knob,
    SwordButton,
    MenuButton,
}

/// A w x h box with its top-left corner at (x, y) in game pixels.
fn at(x: f32, y: f32, w: f32, h: f32, z: f32) -> Transform {
    Transform::from_xyz(x + w / 2.0, -(y + h / 2.0), z)
}

fn block(color: Color, area: Area, z: f32) -> (Sprite, Transform) {
    (Sprite::from_color(color, Vec2::new(area.w, area.h)), at(area.x, area.y, area.w, area.h, z))
}

fn picture(image: Handle<Image>, area: Area, z: f32) -> (Sprite, Transform) {
    let sprite = Sprite { image, custom_size: Some(Vec2::new(area.w, area.h)), ..default() };
    (sprite, at(area.x, area.y, area.w, area.h, z))
}

fn rgba_image(w: usize, h: usize, pixels: Vec<u8>, sampler: ImageSampler) -> Image {
    let size = Extent3d { width: w as u32, height: h as u32, depth_or_array_layers: 1 };
    let mut image =
        Image::new(size, TextureDimension::D2, pixels, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::default());
    image.sampler = sampler;
    image
}

/// A line of text in white, one texel per font pixel, to be tinted.
fn text_image(text: &str) -> Image {
    let map = font::bitmap(text);
    let pixels = map.ink.iter().flat_map(|&ink| [255, 255, 255, if ink { 255 } else { 0 }]).collect();
    rgba_image(map.w, map.h, pixels, ImageSampler::nearest())
}

/// A line of text centred on the screen, its top at `y`.
fn label(images: &mut Assets<Image>, text: &str, y: f32, size: f32, color: Color, z: f32) -> (Sprite, Transform) {
    let (mut sprite, place) = picture(images.add(text_image(text)), font::text_box(text, y, size), z);
    sprite.color = color;
    (sprite, place)
}

/// How dark black paint of this opacity looks, in a renderer that blends light
/// rather than paint: keeps fades looking as they would painted on a canvas.
fn paint(opacity: f32) -> f32 {
    1.0 - (1.0 - opacity).powf(2.2)
}

/// A white image whose opacity at each point comes from `opacity(x, y)`, with
/// x and y from -1 to 1 across it.
fn shape_image(side: usize, opacity: impl Fn(f32, f32) -> f32) -> Image {
    let mut pixels = Vec::with_capacity(side * side * 4);
    for j in 0..side {
        for i in 0..side {
            let (x, y) = ((i as f32 + 0.5) / side as f32 * 2.0 - 1.0, (j as f32 + 0.5) / side as f32 * 2.0 - 1.0);
            pixels.extend([255, 255, 255, (opacity(x, y).clamp(0.0, 1.0) * 255.0) as u8]);
        }
    }
    rgba_image(side, side, pixels, ImageSampler::linear())
}

/// Darkness around Theseus: a clear circle, a fade, then black. Twice the size
/// of the view, so it covers the screen wherever on it he stands.
fn dark_image() -> Image {
    const PER_PIXEL: f32 = 2.0; // texels per game pixel: the fade is smooth, so few will do
    let (w, h) = ((VIEW_W * 2.0 * PER_PIXEL) as usize, (VIEW_H * 2.0 * PER_PIXEL) as usize);
    let mut pixels = Vec::with_capacity(w * h * 4);
    for j in 0..h {
        for i in 0..w {
            let from_centre = Vec2::new(i as f32 + 0.5 - w as f32 / 2.0, j as f32 + 0.5 - h as f32 / 2.0) / PER_PIXEL;
            let dark = ((from_centre.length() - LIGHT_R) / LIGHT_FADE).clamp(0.0, 1.0);
            pixels.extend([0, 0, 0, (paint(dark) * 255.0).round() as u8]);
        }
    }
    rgba_image(w, h, pixels, ImageSampler::linear())
}

/// Smooth edges, for the thread above all. Not on Android, where it makes some
/// phones fail. Both cameras draw on the window, so they must agree on it.
fn smoothing() -> Msaa {
    if cfg!(target_os = "android") { Msaa::Off } else { Msaa::Sample4 }
}

fn setup(mut commands: Commands, server: Res<AssetServer>, mut images: ResMut<Assets<Image>>) {
    let images = &mut *images;
    let sheet = |kind: &Kind| server.load::<Image>(assets::path(kind.file));
    let art = Art {
        sheets: [&MINOTAUR, &PAW, &KNEEL, &JUMP, &THESEUS, &STAB]
            .into_iter()
            .map(|kind| (kind.file, sheet(kind)))
            .collect(),
        walls: server.load(assets::path(WALLS)),
        wall_tiles: None,
    };
    // Soft-edged shapes: a disc, and a ring a tenth of its radius thick.
    let disc = images.add(shape_image(64, |x, y| (1.0 - x.hypot(y)) * 32.0));
    let ring = images.add(shape_image(128, |x, y| (0.05 - (x.hypot(y) - 0.94).abs()) * 64.0));
    let whole = |kind: &Kind| Area::new(0.0, 0.0, kind.w, kind.h);

    // The labyrinth. The walls and the thread are added as they come.
    commands.spawn((World, Show::World, Transform::default(), Visibility::Hidden)).with_children(|world| {
        world.spawn((Show::Gate, Transform::default(), Visibility::Hidden)).with_children(|gate| {
            let (w, h) = (3.0 * TILE, TILE);
            gate.spawn(block(INK, Area::new(0.0, 1.0, w, 1.0), 0.0)); // rails
            gate.spawn(block(INK, Area::new(0.0, h - 2.0, w, 1.0), 0.0));
            for bar in 0..8 {
                gate.spawn(block(INK, Area::new(1.5 + 3.0 * bar as f32, 0.0, 1.0, h), 0.0));
            }
        });
        world.spawn((Show::Padlock, picture(sheet(&PADLOCK), whole(&PADLOCK), z::PADLOCK)));
        world.spawn((Show::Spool, picture(sheet(&SPOOL), whole(&SPOOL), z::SPOOL)));
        // A shadow under the minotaur while he's in the air.
        let mut shadow = picture(disc.clone(), Area::new(0.0, 0.0, 14.0, 3.0), z::BEHIND);
        shadow.0.color = INK.with_alpha(paint(0.3));
        world.spawn((Show::Shadow, shadow));
        world.spawn((Show::Minotaur, picture(art.sheets[MINOTAUR.file].clone(), whole(&MINOTAUR), z::BEHIND)));
        world.spawn((Show::Theseus, picture(art.sheets[THESEUS.file].clone(), whole(&THESEUS), z::THESEUS)));
        world.spawn((Show::Key, picture(sheet(&KEY), whole(&KEY), z::KEY)));
        let dark = Area::new(0.0, 0.0, VIEW_W * 2.0, VIEW_H * 2.0);
        world.spawn((Show::Dark, picture(images.add(dark_image()), dark, z::DARK)));
    });

    // The camera sees the view with its own position at the top-left corner,
    // so what hangs from it is placed in screen pixels and stays put.
    let lens = OrthographicProjection {
        scaling_mode: ScalingMode::Fixed { width: VIEW_W, height: VIEW_H },
        viewport_origin: Vec2::new(0.0, 1.0),
        ..OrthographicProjection::default_2d()
    };
    commands.spawn((GameCamera, Camera2d, Projection::Orthographic(lens), smoothing())).with_children(|screen| {
        screen.spawn(block(clay(), Area::new(0.0, 0.0, VIEW_W, VIEW_H), z::CLAY));

        // The menu: the whole drawing, as tall as the screen (its clay carries
        // on to the sides), the title and the modes.
        screen.spawn((Show::Menu, Transform::default(), Visibility::Inherited)).with_children(|menu| {
            let drawing = Area::new((VIEW_W - VIEW_H) / 2.0, 0.0, VIEW_H, VIEW_H);
            menu.spawn(picture(server.load(assets::path(MENU)), drawing, z::MENU));
            // Text on a framed plaque so it reads over the drawing.
            let mut plaque = |text: &str, y: f32, size: f32, mode: Option<usize>| {
                let area = font::plaque_box(text, y, size);
                let frame = Area::new(area.x - 1.0, area.y - 1.0, area.w + 2.0, area.h + 2.0);
                menu.spawn(block(INK, frame, z::MENU + 0.1));
                let mut fill = menu.spawn(block(clay(), area, z::MENU + 0.2));
                if let Some(mode) = mode {
                    fill.insert(Show::ModePlaque(mode));
                }
                let mut letters = menu.spawn(label(images, text, y, size, INK, z::MENU + 0.3));
                if let Some(mode) = mode {
                    letters.insert(Show::ModeText(mode));
                }
            };
            plaque(TITLE, TITLE_Y, TITLE_SIZE, None);
            for (i, mode) in MODES.iter().enumerate() {
                plaque(mode.label, font::mode_y(i), MODES_SIZE, Some(i));
            }
        });

        // The key he carries, on a patch of clay in the corner so it shows in the dark.
        screen.spawn((Show::Carried, Transform::default(), Visibility::Hidden)).with_children(|carried| {
            carried.spawn(block(clay(), Area::new(3.0, 3.0, KEY.w + 4.0, KEY.h + 4.0), z::CARRIED));
            carried.spawn(picture(sheet(&KEY), Area::new(5.0, 5.0, KEY.w, KEY.h), z::CARRIED + 0.1));
        });

        // How it ended: top of the screen, clear of the bodies.
        screen.spawn((Show::Banner, Transform::default(), Visibility::Hidden)).with_children(|banner| {
            banner.spawn(block(clay(), Area::new(VIEW_W / 2.0 - 34.0, 10.0, 68.0, 35.0), z::BANNER));
            let lines = [
                (Show::YouDied, "YOU DIED", 14.0, 2.0),
                (Show::YouWin, "YOU WIN", 14.0, 2.0),
                (Show::PressR, "PRESS R", 28.0, 1.0),
                (Show::Tap, "TAP", 28.0, 1.0),
                (Show::EscMenu, "ESC MENU", 36.0, 1.0),
            ];
            for (show, text, y, size) in lines {
                banner.spawn((show, label(images, text, y, size, INK, z::BANNER + 0.1), Visibility::Hidden));
            }
        });
    });

    // Touch controls, drawn by a camera of their own over the whole window,
    // in window points from its centre.
    let over = RenderLayers::layer(1);
    let ghost = Color::WHITE.with_alpha(0.3);
    let on_top = Camera { order: 1, clear_color: ClearColorConfig::None, ..default() };
    commands.spawn((Camera2d, on_top, smoothing(), over.clone()));
    for (show, image) in [(Show::Stick, &ring), (Show::Knob, &disc), (Show::SwordButton, &ring)] {
        let sprite = Sprite { image: image.clone(), color: ghost, ..default() };
        commands.spawn((show, sprite, Visibility::Hidden, over.clone()));
    }
    // The button's parts are laid out in font pixels and scaled to fit.
    commands.spawn((Show::MenuButton, Transform::default(), Visibility::Hidden, over.clone())).with_children(
        |button| {
            let (w, h) = font::text_size("MENU");
            let (w, h) = (w as f32 + 4.0, h as f32 + 4.0);
            button.spawn((Sprite::from_color(ghost, Vec2::new(w, h)), over.clone()));
            let letters = Sprite {
                image: images.add(text_image("MENU")),
                custom_size: Some(Vec2::new(w - 4.0, h - 4.0)),
                color: INK.with_alpha(0.6),
                ..default()
            };
            button.spawn((letters, Transform::from_xyz(0.0, 0.0, 1.0), over.clone()));
        },
    );

    commands.insert_resource(art);
}

/// Fit the view to the window: the largest whole-number zoom, centred.
fn fit(
    window: Single<&Window, With<PrimaryWindow>>,
    mut camera: Single<&mut Camera, With<GameCamera>>,
    mut screen: ResMut<Screen>,
) {
    let size = window.physical_size();
    if size.x == 0 || size.y == 0 {
        return;
    }
    let zoom = (size.x as f32 / VIEW_W).min(size.y as f32 / VIEW_H).floor().max(1.0);
    let view = (Vec2::new(VIEW_W, VIEW_H) * zoom).as_uvec2().min(size);
    let origin = (size - view) / 2;
    let fits = camera.viewport.as_ref().is_some_and(|v| v.physical_position == origin && v.physical_size == view);
    if !fits {
        camera.viewport = Some(Viewport { physical_position: origin, physical_size: view, ..default() });
        screen.zoom = zoom;
        screen.origin = origin.as_vec2();
    }
}

/// Once the wall drawing has loaded, cut its three tiles apart.
fn cut_walls(mut art: ResMut<Art>, mut images: ResMut<Assets<Image>>) {
    if art.wall_tiles.is_some() {
        return;
    }
    let Some(sheet) = images.get(&art.walls) else { return };
    let Some(data) = &sheet.data else { return };
    let (side, width) = (sheet.height() as usize, sheet.width() as usize);
    let texel = data.len() / (side * width); // bytes
    let format = sheet.texture_descriptor.format;
    let tiles: Vec<Image> = (0..3)
        .map(|tile| {
            let rows = data.chunks_exact(width * texel);
            let pixels = rows.flat_map(|row| &row[tile * side * texel..(tile + 1) * side * texel]).copied().collect();
            let size = Extent3d { width: side as u32, height: side as u32, depth_or_array_layers: 1 };
            Image::new(size, TextureDimension::D2, pixels, format, RenderAssetUsages::default())
        })
        .collect();
    let mut tiles = tiles.into_iter().map(|tile| images.add(tile));
    art.wall_tiles = Some(std::array::from_fn(|_| tiles.next().expect("three tiles")));
}

/// Draw the walls again whenever they change: a new labyrinth, or one fell.
fn build_walls(
    mut commands: Commands,
    game: Res<Game>,
    art: Res<Art>,
    world: Single<Entity, With<World>>,
    old: Query<Entity, With<WallSprite>>,
    mut built: Local<u32>,
) {
    let Some(tiles) = &art.wall_tiles else { return };
    if *built == game.lab_serial {
        return;
    }
    *built = game.lab_serial;
    for wall in &old {
        commands.entity(wall).despawn();
    }
    commands.entity(*world).with_children(|world| {
        for (tx, ty, tile) in game.lab.walls() {
            let area = Area::new(tx as f32 * TILE, ty as f32 * TILE, TILE, TILE);
            // Each kind of tile on a level of its own, to be drawn in one go.
            let z = z::WALLS + tile as usize as f32 * 0.01;
            world.spawn((WallSprite, picture(tiles[tile as usize].clone(), area, z)));
        }
    });
}

/// One frame of a sheet.
struct Pose {
    kind: &'static Kind,
    frame: u32,
    x: f32,
    y: f32,
    opacity: f32,
}

fn minotaur_pose(m: &Minotaur) -> Option<Pose> {
    if m.hurt > 0.0 && (m.hurt * 20.0).floor() as i32 % 2 == 1 {
        return None; // blink after a hit
    }
    let pose = |kind: &'static Kind, frame: u32, opacity: f32| {
        // Whatever the size of the frame: centred, feet on the same ground.
        Some(Pose { kind, frame, x: m.x + (MINOTAUR.w - kind.w) / 2.0, y: m.y + MINOTAUR.h - kind.h, opacity })
    };
    if m.fallen > 0.0 || m.dead {
        // On one knee, feet where they were; fading away once dead.
        let fade = if m.dead { 1.0 - m.dead_time / FADE_TIME } else { 1.0 };
        return if fade > 0.0 { pose(&KNEEL, 0, fade) } else { None };
    }
    if m.jump > 0.0 {
        return pose(&JUMP, leap_frame(m), 1.0);
    }
    let frame = |kind: &Kind| (m.anim_time / MINOTAUR_FRAME_TIME) as u32 % kind.frames;
    match m.state {
        State::Aim => pose(&PAW, frame(&PAW), 1.0),
        _ if m.moving => pose(&MINOTAUR, frame(&MINOTAUR), 1.0),
        _ => pose(&MINOTAUR, 0, 1.0),
    }
}

/// The leap, played once through.
fn leap_frame(m: &Minotaur) -> u32 {
    (((1.0 - m.jump / JUMP_TIME) * JUMP.frames as f32) as u32).min(JUMP.frames - 1)
}

fn theseus_pose(t: &Theseus) -> Pose {
    let pose = |kind: &'static Kind, frame: u32| Pose {
        kind,
        frame,
        x: t.x + (THESEUS.w - kind.w) / 2.0,
        y: t.y,
        opacity: 1.0,
    };
    if t.dead {
        pose(&THESEUS, 0) // the standing frame; draw() lays him down
    } else if t.attack > 0.0 {
        // The stab, played once through over the thrust.
        pose(&STAB, (((1.0 - t.attack / ATTACK_TIME) * STAB.frames as f32) as u32).min(STAB.frames - 1))
    } else {
        pose(&THESEUS, if t.moving { (t.anim_time / THESEUS_FRAME_TIME) as u32 % THESEUS.frames } else { 0 })
    }
}

fn shown(yes: bool) -> Visibility {
    if yes { Visibility::Inherited } else { Visibility::Hidden }
}

fn draw(
    game: Res<Game>,
    screen: Res<Screen>,
    art: Res<Art>,
    pad: Res<Touchpad>,
    images: Res<Assets<Image>>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut camera: Single<&mut Transform, (With<GameCamera>, Without<Show>)>,
    mut things: Query<(&Show, &mut Visibility, &mut Transform, Option<&mut Sprite>)>,
) {
    let (m, t, lab) = (&game.minotaur, &game.theseus, &game.lab);
    let in_game = game.scene == Scene::Game;
    let over = in_game && (t.dead || game.won);
    let snap = |v: f32| screen.snap(v);

    // Camera centred on Theseus, kept inside the world.
    let mut eye = Vec2::ZERO;
    if in_game {
        eye = (t.centre() - Vec2::new(VIEW_W, VIEW_H) / 2.0).clamp(Vec2::ZERO, lab.world - Vec2::new(VIEW_W, VIEW_H));
        eye = Vec2::new(snap(eye.x), snap(eye.y));
        if game.shaking {
            eye += Vec2::new(rand((-1.0, 1.0)).round(), rand((-1.0, 1.0)).round());
        }
    }
    camera.translation = Vec3::new(eye.x, -eye.y, 0.0);

    // The touch controls are placed in window points from the window's centre.
    let size = window.size();
    let on_window = |point: Vec2, z: f32| Vec3::new(point.x - size.x / 2.0, size.y / 2.0 - point.y, z);

    let minotaur = minotaur_pose(m);
    // Whoever stands lower on screen is in front.
    let minotaur_z = if m.y + MINOTAUR.h <= t.y + THESEUS.h { z::BEHIND } else { z::IN_FRONT };

    for (show, mut visible, mut place, sprite) in &mut things {
        // Put a pose on a sprite: the frame of its sheet, at its size.
        let pose = |pose: &Pose, flip: bool, z: f32, place: &mut Transform, sprite: Option<Mut<Sprite>>| {
            let Some(mut sprite) = sprite else { return };
            let kind = pose.kind;
            sprite.image = art.sheets[kind.file].clone();
            sprite.custom_size = Some(Vec2::new(kind.w, kind.h));
            sprite.flip_x = flip;
            sprite.color = Color::WHITE.with_alpha(pose.opacity);
            sprite.rect = images.get(&sprite.image).map(|sheet| {
                let (w, h) = (sheet.width() as f32 / kind.frames as f32, sheet.height() as f32);
                Rect::new(pose.frame as f32 * w, 0.0, (pose.frame + 1) as f32 * w, h)
            });
            *place = at(snap(pose.x), snap(pose.y), kind.w, kind.h, z);
        };
        match *show {
            Show::World => *visible = shown(in_game),
            Show::Gate => {
                *visible = shown(game.gate == Gate::Locked);
                place.translation = Vec3::new(lab.gate.x, -lab.gate.y, z::GATE);
            }
            Show::Padlock => {
                *visible = shown(game.gate == Gate::Locked);
                *place =
                    at(lab.gate.x + (lab.gate.w - PADLOCK.w) / 2.0, lab.gate.y - 1.0, PADLOCK.w, PADLOCK.h, z::PADLOCK);
            }
            Show::Spool => {
                *place = at(game.spool.x - SPOOL.w / 2.0, game.spool.y - SPOOL.h / 2.0, SPOOL.w, SPOOL.h, z::SPOOL);
            }
            Show::Minotaur => {
                *visible = shown(minotaur.is_some());
                if let Some(minotaur) = &minotaur {
                    pose(minotaur, m.flip, minotaur_z, &mut place, sprite);
                }
            }
            Show::Shadow => {
                // Under him while his feet are off the ground.
                let airborne = m.jump > 0.0 && (JUMP_UP.0..=JUMP_UP.1).contains(&leap_frame(m));
                *visible = shown(airborne && minotaur.as_ref().is_some_and(|pose| pose.kind.file == JUMP.file));
                let centre = Vec2::new(snap(m.x) + MINOTAUR.w / 2.0, snap(m.y) + MINOTAUR.h - 1.0);
                place.translation = Vec3::new(centre.x, -centre.y, minotaur_z - 0.5);
            }
            Show::Theseus => {
                pose(&theseus_pose(t), t.flip, z::THESEUS, &mut place, sprite);
                if t.dead {
                    // Lying on the ground: the standing frame turned a quarter.
                    let (x, y) = (snap(t.x) + THESEUS.w / 2.0, snap(t.y) + THESEUS.h - THESEUS.w / 2.0);
                    place.translation = Vec3::new(x, -y, z::THESEUS);
                    place.rotation = Quat::from_rotation_z(if t.flip { -FRAC_PI_2 } else { FRAC_PI_2 });
                }
            }
            Show::Key => {
                *visible = shown(game.key.is_some());
                if let Some(key) = game.key {
                    *place = at(snap(key.x), snap(key.y), KEY.w, KEY.h, z::KEY);
                }
            }
            Show::Dark => {
                let centre = t.centre();
                place.translation = Vec3::new(centre.x, -centre.y, z::DARK);
            }

            Show::Menu => *visible = shown(!in_game),
            // The chosen mode is inked in.
            Show::ModePlaque(mode) => {
                if let Some(mut sprite) = sprite {
                    sprite.color = if mode == game.choice { INK } else { clay() };
                }
            }
            Show::ModeText(mode) => {
                if let Some(mut sprite) = sprite {
                    sprite.color = if mode == game.choice { clay() } else { INK };
                }
            }
            Show::Carried => *visible = shown(in_game && game.has_key),
            Show::Banner => *visible = shown(over),
            Show::YouDied => *visible = shown(t.dead),
            Show::YouWin => *visible = shown(!t.dead),
            Show::PressR | Show::EscMenu => *visible = shown(!pad.shown),
            Show::Tap => *visible = shown(pad.shown),

            Show::Stick | Show::Knob => {
                *visible = shown(pad.shown && in_game && pad.stick.is_some());
                if let (Some((_, from, to)), Some(mut sprite)) = (pad.stick, sprite) {
                    let reach = Touchpad::stick_reach(size);
                    let (point, radius, z) = match *show {
                        Show::Stick => (from, reach, 0.0),
                        _ => (from + (to - from).clamp_length_max(reach), reach * 0.45, 1.0),
                    };
                    sprite.custom_size = Some(Vec2::splat(radius * 2.0));
                    place.translation = on_window(point, z);
                }
            }
            Show::SwordButton => {
                *visible = shown(pad.shown && in_game && !over);
                let (centre, radius) = Touchpad::sword_button(size);
                if let Some(mut sprite) = sprite {
                    sprite.custom_size = Some(Vec2::splat(radius * 2.0));
                }
                place.translation = on_window(centre, 0.0);
            }
            Show::MenuButton => {
                *visible = shown(pad.shown && in_game);
                let button = Touchpad::menu_button(size);
                place.translation = on_window(button.centre(), 0.0);
                place.scale = Vec3::splat(button.h / (font::text_size("MENU").1 as f32 + 4.0));
            }
        }
    }
}

/// The thread: a thin strip for each straight piece, from the spool to Theseus.
fn draw_thread(
    mut commands: Commands,
    game: Res<Game>,
    world: Single<Entity, With<World>>,
    mut pieces: Query<(&ThreadPiece, &mut Sprite, &mut Transform, &mut Visibility)>,
    mut made: Local<usize>,
) {
    let thread = game.thread.segments(game.theseus.belt());
    // Keep a few pieces spare, so one is there the moment the thread bends again.
    if *made < thread.len() + 8 {
        let colour = Color::srgb_u8(THREAD[0], THREAD[1], THREAD[2]);
        commands.entity(*world).with_children(|world| {
            for i in *made..*made + 16 {
                world.spawn((ThreadPiece(i), Sprite::from_color(colour, Vec2::ZERO), Visibility::Hidden));
            }
        });
        *made += 16;
    }
    for (piece, mut sprite, mut place, mut visible) in &mut pieces {
        *visible = shown(piece.0 < thread.len());
        if let Some(&(p, q)) = thread.get(piece.0) {
            let (middle, along) = ((p + q) / 2.0, q - p);
            // A little longer than the piece, so the bends are filled in.
            sprite.custom_size = Some(Vec2::new(along.length() + THREAD_WIDTH, THREAD_WIDTH));
            place.translation = Vec3::new(middle.x, -middle.y, z::THREAD);
            place.rotation = Quat::from_rotation_z(-along.y.atan2(along.x));
        }
    }
}
