//! Plays what the game asked the [`Mixer`] for.

use bevy::audio::{PlaybackMode, Volume};
use bevy::prelude::*;
use bevy::window::AppLifecycle;

use crate::assets;
use crate::consts::VOLUME;
use crate::sound::{Mixer, Play, Sound};

/// Seconds a loop takes to follow a change of volume.
const GLIDE: f32 = 0.05;
/// Seconds one-shots take to fade when they're all cut short.
const CUT: f32 = 0.05;
/// With no sound card a one-shot never starts, and so never ends: give up on
/// it after this many seconds.
const NEVER_STARTED: f32 = 30.0;

pub fn plugin(app: &mut App) {
    app.init_resource::<Waiting>()
        .add_systems(Startup, load)
        .add_systems(Update, (mix, fade, sleep).chain().in_set(crate::Step::Hear));
}

/// Every recording, in the order of [`Sound::ALL`].
#[derive(Resource)]
struct Clips(Vec<Handle<AudioSource>>);

impl Clips {
    fn of(&self, sound: Sound) -> Handle<AudioSource> {
        let i = Sound::ALL.iter().position(|&s| s == sound).expect("every sound is in ALL");
        self.0[i].clone()
    }
}

/// Sounds asked for with a delay, until it's their turn.
#[derive(Resource, Default)]
struct Waiting(Vec<Play>);

/// A sound played once.
#[derive(Component)]
struct OneShot {
    play: Play,
    age: f32,
}

/// A looping sound: its slot in [`Mixer::loops`], and how loud it is right now.
#[derive(Component)]
struct Looping {
    slot: usize,
    volume: f32,
}

/// Fading away over `total` seconds; gone when `left` runs out.
#[derive(Component)]
struct Fading {
    from: Option<f32>,
    left: f32,
    total: f32,
}

impl Fading {
    fn over(seconds: f32) -> Self {
        Fading { from: None, left: seconds, total: seconds }
    }
}

fn load(mut commands: Commands, server: Res<AssetServer>) {
    commands.insert_resource(Clips(Sound::ALL.iter().map(|s| server.load(assets::path(s.clip().0))).collect()));
}

fn linear(volume: f32) -> Volume {
    Volume::Linear(volume * VOLUME)
}

fn mix(
    mut commands: Commands,
    time: Res<Time>,
    clips: Res<Clips>,
    mut mixer: ResMut<Mixer>,
    mut waiting: ResMut<Waiting>,
    mut one_shots: Query<(Entity, &mut OneShot, Has<AudioSink>), Without<Fading>>,
    mut loops: Query<(Entity, &mut Looping, Option<&mut AudioSink>), Without<Fading>>,
) {
    let dt = time.delta_secs();
    let mixer = &mut *mixer;

    // Cut short whatever was playing or waiting before the cut was asked for;
    // what is in the queue came after it.
    if std::mem::take(&mut mixer.cut_one_shots) {
        waiting.0.clear();
        for (entity, ..) in &one_shots {
            commands.entity(entity).insert(Fading::over(CUT));
        }
    }
    for (voice, seconds) in mixer.stops.drain(..) {
        waiting.0.retain(|p| p.voice != voice);
        for (entity, shot, _) in &one_shots {
            if shot.play.voice == voice {
                commands.entity(entity).insert(Fading::over(seconds));
            }
        }
    }

    // Start what's due.
    for play in &mut waiting.0 {
        play.delay -= dt;
    }
    waiting.0.append(&mut mixer.queue);
    let mut live = Vec::new(); // every voice playing or about to
    waiting.0.retain(|&play| {
        if play.delay > 0.0 {
            return true;
        }
        live.push(play.voice);
        let volume = linear(play.sound.clip().1 * play.volume);
        commands.spawn((
            AudioPlayer(clips.of(play.sound)),
            PlaybackSettings { mode: PlaybackMode::Despawn, volume, ..default() },
            OneShot { play, age: 0.0 },
        ));
        false
    });

    // Forget the voices that have ended: their entities are gone.
    live.extend(waiting.0.iter().map(|p| p.voice));
    for (entity, mut shot, started) in &mut one_shots {
        shot.age += dt;
        if !started && shot.age > NEVER_STARTED {
            commands.entity(entity).despawn();
        } else {
            live.push(shot.play.voice);
        }
    }
    mixer.live.retain(|voice| live.contains(voice));

    // The loops: start, follow the volume asked for, or fade out.
    let mut running = [false; Sound::LOOPS.len()];
    for (entity, mut looping, sink) in &mut loops {
        let want = mixer.loops[looping.slot];
        if !want.on {
            commands.entity(entity).remove::<Looping>().insert(Fading::over(want.fade));
            continue;
        }
        running[looping.slot] = true;
        let target = Sound::LOOPS[looping.slot].clip().1 * want.volume;
        looping.volume += (target - looping.volume) * (1.0 - (-dt / GLIDE).exp());
        if let Some(mut sink) = sink {
            sink.set_volume(linear(looping.volume));
        }
    }
    for (slot, &sound) in Sound::LOOPS.iter().enumerate() {
        let want = mixer.loops[slot];
        if want.on && !running[slot] {
            let volume = sound.clip().1 * want.volume;
            commands.spawn((
                AudioPlayer(clips.of(sound)),
                PlaybackSettings { mode: PlaybackMode::Loop, volume: linear(volume), ..default() },
                Looping { slot, volume },
            ));
        }
    }
}

fn fade(mut commands: Commands, time: Res<Time>, mut fading: Query<(Entity, &mut Fading, Option<&mut AudioSink>)>) {
    for (entity, mut fading, sink) in &mut fading {
        fading.left -= time.delta_secs();
        match sink {
            Some(mut sink) if fading.left > 0.0 => {
                let from = *fading.from.get_or_insert_with(|| sink.volume().to_linear());
                sink.set_volume(Volume::Linear(from * fading.left / fading.total));
            }
            // Over, or it never started.
            _ => commands.entity(entity).despawn(),
        }
    }
}

/// Silence the game while it's in the background (a phone's home screen).
fn sleep(mut lifecycle: MessageReader<AppLifecycle>, sinks: Query<&AudioSink>) {
    for event in lifecycle.read() {
        for sink in &sinks {
            match event {
                AppLifecycle::WillSuspend | AppLifecycle::Suspended => sink.pause(),
                AppLifecycle::WillResume | AppLifecycle::Running => sink.play(),
                AppLifecycle::Idle => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::audio::{AudioSource, Decodable};

    use super::*;

    /// The formats the recordings are in are among those compiled into Bevy.
    #[test]
    fn every_recording_can_be_decoded() {
        for sound in Sound::ALL {
            let file = sound.clip().0;
            let source = AudioSource { bytes: assets::bytes(file).into() };
            assert_eq!(source.decoder().take(1000).count(), 1000, "{file} is too short, or not sound");
        }
    }
}
